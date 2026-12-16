// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Unwind tables in the object files `kavach build` writes (decision
//! 0065, step 1; decision 0074): what the system needs to walk back
//! through compiled Kavach code when a panic unwinds to the start of its
//! task (spec 9.1). Cranelift describes each function's frame; this
//! writes the descriptions as the platform wants them: `.eh_frame` on
//! Linux (through `gimli`), and `.pdata` with `.xdata` on Windows, whose
//! codes `winx64.rs` writes.

use cranelift_codegen::CompiledCode;
use cranelift_codegen::ir::{AbiParam, InstBuilder, StackSlot, types};
use cranelift_codegen::isa::unwind::UnwindInfo;
use cranelift_codegen::isa::{CallConv, TargetIsa};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use cranelift_object::ObjectProduct;
use cranelift_object::object::write::{Object, Relocation, SectionId, StandardSegment, SymbolId};
use cranelift_object::object::{RelocationEncoding, RelocationFlags, RelocationKind, SectionKind};
use gimli::write::{Address, EhFrame, EndianVec, FrameTable, Writer};

/// How the system walks back through one function.
pub(crate) enum Frame {
    /// Linux and macOS: Cranelift's description, written as `.eh_frame`.
    SystemV(UnwindInfo),
    /// Windows: the function's `UNWIND_INFO` bytes (`winx64.rs`).
    Windows(Vec<u8>),
}

impl Frame {
    /// The frame of a compiled function; `None` when it has none to undo.
    pub(crate) fn of(code: &CompiledCode, isa: &dyn TargetIsa) -> Option<Frame> {
        match code.create_unwind_info(isa) {
            Ok(Some(UnwindInfo::WindowsX64(_))) => {
                crate::winx64::unwind_info(&code.buffer.unwind_info).map(Frame::Windows)
            }
            Ok(Some(info)) => Some(Frame::SystemV(info)),
            _ => None,
        }
    }
}

/// A compiled function: its frame, its code's size, and where in the
/// frame it keeps what a panic lets go of (`cleanup.rs`), as bytes from
/// the frame pointer.
pub(crate) struct Unwound {
    pub(crate) id: FuncId,
    pub(crate) frame: Frame,
    pub(crate) size: u32,
    pub(crate) holds: Vec<i32>,
}

/// Each defined function, gathered as the functions are compiled; and the
/// function the system calls for a frame that holds something.
#[derive(Default)]
pub(crate) struct Unwinds {
    pub(crate) functions: Vec<Unwound>,
    pub(crate) handler: Option<FuncId>,
    /// Each program function's calls, by its number (`cleanup::calls`).
    pub(crate) calls: Vec<Vec<(u32, u32)>>,
}

/// The runtime's handler of a frame a panic unwinds
/// (`runtime/native/src/unwind_cleanup.rs`).
pub(crate) const HANDLER: &str = "kv_unwind_frame";

impl Unwinds {
    /// The compiled function `id`, which keeps what a panic lets go of in
    /// `slots`; nothing when it has no frame to undo.
    pub(crate) fn add(
        &mut self,
        isa: &dyn TargetIsa,
        id: FuncId,
        code: &CompiledCode,
        slots: &[StackSlot],
    ) {
        if let Some(frame) = Frame::of(code, isa) {
            self.functions.push(Unwound {
                id,
                frame,
                size: code.code_info().total_size,
                holds: crate::cleanup::places(code, slots),
            });
        }
    }

    /// Defines the handler in `module`, when a function needs it: it only
    /// calls the runtime's. The unwind tables name a function by its
    /// distance in 32 bits, which reaches this one wherever the runtime is.
    pub(crate) fn add_handler(&mut self, module: &mut dyn Module) -> Result<(), String> {
        if self.functions.iter().all(|f| f.holds.is_empty()) {
            return Ok(());
        }
        let mut sig = module.make_signature();
        let params: &[types::Type] = match module.isa().default_call_conv() {
            // Windows: the exception, the frame, its registers, its tables.
            CallConv::WindowsFastcall => &[types::I64; 4],
            // Elsewhere: the version, the phase, the language, the
            // exception, the frame.
            _ => &[types::I32, types::I32, types::I64, types::I64, types::I64],
        };
        sig.params.extend(params.iter().copied().map(AbiParam::new));
        sig.returns.push(AbiParam::new(types::I32));
        let runtimes =
            (module.declare_function(HANDLER, Linkage::Import, &sig)).map_err(|e| e.to_string())?;
        let own = (module.declare_function("kv_on_unwind", Linkage::Local, &sig))
            .map_err(|e| e.to_string())?;
        let mut ctx = module.make_context();
        ctx.func.signature = sig;
        let mut fctx = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fctx);
        let block = b.create_block();
        b.append_block_params_for_function_params(block);
        b.switch_to_block(block);
        let args = b.block_params(block).to_vec();
        let runtimes = module.declare_func_in_func(runtimes, b.func);
        let call = b.ins().call(runtimes, &args);
        let results = b.inst_results(call).to_vec();
        b.ins().return_(&results);
        b.seal_all_blocks();
        b.finalize();
        (module.define_function(own, &mut ctx)).map_err(|e| format!("kv_on_unwind: {e:?}"))?;
        self.handler = Some(own);
        Ok(())
    }
}

impl Unwound {
    /// What the handler reads to find the places: how many there are, then
    /// each one's distance from the frame the system gives it. That is the
    /// frame pointer, but on Windows the saved registers' start.
    pub(crate) fn held(&self) -> Vec<u8> {
        let below = match &self.frame {
            Frame::Windows(bytes) => i32::from(bytes[3] >> 4) * 16,
            Frame::SystemV(_) => 0,
        };
        let count = self.holds.len() as i32;
        std::iter::once(count)
            .chain(self.holds.iter().map(|at| at + below))
            .flat_map(i32::to_le_bytes)
            .collect()
    }

    /// On Windows, the function's unwind codes, naming the handler when it
    /// holds something: then also where the handler's address goes in them,
    /// with what the handler reads after it.
    pub(crate) fn codes(&self) -> Option<(Vec<u8>, Option<u64>)> {
        let Frame::Windows(codes) = &self.frame else {
            return None;
        };
        let mut codes = codes.clone();
        if self.holds.is_empty() {
            return Some((codes, None));
        }
        // `UNW_FLAG_UHANDLER`: called as the frame is unwound.
        codes[0] |= 2 << 3;
        let at = codes.len() as u64;
        codes.extend([0; 4]);
        codes.extend(self.held());
        Some((codes, Some(at)))
    }
}

/// Adds the unwind tables for `unwinds` to `product`'s object file.
pub(crate) fn write(
    product: &mut ObjectProduct,
    isa: &dyn TargetIsa,
    unwinds: Unwinds,
) -> Result<(), String> {
    let handler = unwinds.handler.map(|id| product.function_symbol(id));
    let functions: Vec<(SymbolId, Unwound)> = (unwinds.functions.into_iter())
        .map(|f| (product.function_symbol(f.id), f))
        .collect();
    let obj = &mut product.object;
    if functions
        .iter()
        .any(|(_, f)| matches!(f.frame, Frame::Windows(_)))
    {
        windows(obj, &functions, handler);
        return Ok(());
    }
    system_v(obj, isa, &functions, handler)
}

/// `.eh_frame`: a CIE, and an FDE for each function, whose address is
/// relative to where it is written (PC-relative), so a
/// position-independent executable needs no fix-ups at load time. The
/// functions that hold something have a CIE of their own, which names the
/// handler, and each its places in `.gcc_except_table`.
fn system_v(
    obj: &mut Object<'static>,
    isa: &dyn TargetIsa,
    functions: &[(SymbolId, Unwound)],
    handler: Option<SymbolId>,
) -> Result<(), String> {
    let Some(mut cie) = isa.create_systemv_cie() else {
        return Ok(());
    };
    let near = gimli::DwEhPe(gimli::DW_EH_PE_pcrel.0 | gimli::DW_EH_PE_sdata4.0);
    cie.fde_address_encoding = near;
    let segment = obj.segment_name(StandardSegment::Data).to_vec();
    let mut symbols: Vec<SymbolId> = functions.iter().map(|(s, _)| *s).collect();
    let mut table = FrameTable::default();
    let plain = table.add_cie(cie.clone());
    let mut holding = None;
    if let Some(handler) = handler {
        let name = b".gcc_except_table".to_vec();
        let places = obj.add_section(segment.clone(), name, SectionKind::ReadOnlyData);
        symbols.extend([handler, obj.section_symbol(places)]);
        let at = Address::Symbol {
            symbol: functions.len(),
            addend: 0,
        };
        cie.personality = Some((near, at));
        cie.lsda_encoding = Some(near);
        holding = Some((table.add_cie(cie), places));
    }
    for (n, (_, f)) in functions.iter().enumerate() {
        if let Frame::SystemV(UnwindInfo::SystemV(u)) = &f.frame {
            let mut fde = u.to_fde(Address::Symbol {
                symbol: n,
                addend: 0,
            });
            match holding.filter(|_| !f.holds.is_empty()) {
                Some((cie, places)) => {
                    let at = obj.append_section_data(places, &f.held(), 4);
                    fde.lsda = Some(Address::Symbol {
                        symbol: functions.len() + 1,
                        addend: at as i64,
                    });
                    table.add_fde(cie, fde);
                }
                None => {
                    table.add_fde(plain, fde);
                }
            }
        }
    }
    let mut eh = EhFrame(Relocating::default());
    table.write_eh_frame(&mut eh).map_err(|e| e.to_string())?;
    let Relocating { data, relocs } = eh.0;
    let section = obj.add_section(segment, b".eh_frame".to_vec(), SectionKind::ReadOnlyData);
    obj.append_section_data(section, data.slice(), 8);
    for r in relocs {
        let kind = match r.pc_relative {
            true => RelocationKind::Relative,
            false => RelocationKind::Absolute,
        };
        relocate(
            obj,
            section,
            r.offset as u64,
            symbols[r.symbol],
            r.addend,
            kind,
            r.size,
        );
    }
    Ok(())
}

/// `.xdata` with each function's unwind codes, and `.pdata` with its
/// start, end and codes, as image-relative addresses (Windows x64).
fn windows(
    obj: &mut Object<'static>,
    functions: &[(SymbolId, Unwound)],
    handler: Option<SymbolId>,
) {
    let segment = obj.segment_name(StandardSegment::Data).to_vec();
    let xdata = obj.add_section(
        segment.clone(),
        b".xdata".to_vec(),
        SectionKind::ReadOnlyData,
    );
    let pdata = obj.add_section(segment, b".pdata".to_vec(), SectionKind::ReadOnlyData);
    let codes = obj.section_symbol(xdata);
    for (symbol, f) in functions {
        let Some((bytes, handled)) = f.codes() else {
            continue;
        };
        let at = obj.append_section_data(xdata, &bytes, 4);
        let entry = obj.append_section_data(pdata, &[0; 12], 4);
        let image = RelocationKind::ImageOffset;
        if let (Some(place), Some(handler)) = (handled, handler) {
            relocate(obj, xdata, at + place, handler, 0, image, 4);
        }
        relocate(obj, pdata, entry, *symbol, 0, image, 4);
        relocate(obj, pdata, entry + 4, *symbol, i64::from(f.size), image, 4);
        relocate(obj, pdata, entry + 8, codes, at as i64, image, 4);
    }
}

fn relocate(
    obj: &mut Object<'static>,
    section: SectionId,
    offset: u64,
    symbol: SymbolId,
    addend: i64,
    kind: RelocationKind,
    bytes: u8,
) {
    let flags = RelocationFlags::Generic {
        kind,
        encoding: RelocationEncoding::Generic,
        size: bytes * 8,
    };
    let relocation = Relocation {
        offset,
        symbol,
        addend,
        flags,
    };
    // Every symbol here is one this object file defines.
    obj.add_relocation(section, relocation)
        .expect("a relocation the object file can hold");
}

/// A place in `.eh_frame` that holds a function's address.
struct Reloc {
    offset: usize,
    symbol: usize,
    addend: i64,
    size: u8,
    pc_relative: bool,
}

/// A `gimli` writer that leaves room for each address and notes where, so
/// the linker fills it in.
struct Relocating {
    data: EndianVec<gimli::LittleEndian>,
    relocs: Vec<Reloc>,
}

impl Default for Relocating {
    fn default() -> Relocating {
        Relocating {
            data: EndianVec::new(gimli::LittleEndian),
            relocs: Vec::new(),
        }
    }
}

impl Relocating {
    fn note(&mut self, address: Address, size: u8, pc_relative: bool) -> gimli::write::Result<()> {
        match address {
            Address::Constant(v) => self.write_udata(v, size),
            Address::Symbol { symbol, addend } => {
                self.relocs.push(Reloc {
                    offset: self.len(),
                    symbol,
                    addend,
                    size,
                    pc_relative,
                });
                self.write_udata(0, size)
            }
        }
    }
}

impl Writer for Relocating {
    type Endian = gimli::LittleEndian;

    fn endian(&self) -> Self::Endian {
        gimli::LittleEndian
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    fn write(&mut self, bytes: &[u8]) -> gimli::write::Result<()> {
        self.data.write(bytes)
    }

    fn write_at(&mut self, offset: usize, bytes: &[u8]) -> gimli::write::Result<()> {
        self.data.write_at(offset, bytes)
    }

    fn write_address(&mut self, address: Address, size: u8) -> gimli::write::Result<()> {
        self.note(address, size, false)
    }

    fn write_eh_pointer(
        &mut self,
        address: Address,
        eh_pe: gimli::DwEhPe,
        size: u8,
    ) -> gimli::write::Result<()> {
        let pc_relative = eh_pe.application() == gimli::DW_EH_PE_pcrel;
        // `size` is the address size; the encoding's format says how wide
        // the pointer really is (`sdata4`: 4 bytes).
        let width = match eh_pe.format() {
            gimli::DW_EH_PE_sdata2 | gimli::DW_EH_PE_udata2 => 2,
            gimli::DW_EH_PE_sdata4 | gimli::DW_EH_PE_udata4 => 4,
            gimli::DW_EH_PE_sdata8 | gimli::DW_EH_PE_udata8 => 8,
            _ => size,
        };
        self.note(address, width, pc_relative)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::UserFuncName;
    use cranelift_module::default_libcall_names;
    use cranelift_object::object::{Object as _, ObjectSection as _};
    use cranelift_object::{ObjectBuilder, ObjectModule};

    /// A function that calls another has a frame, and the object file
    /// gets its unwind entry: on Linux an FDE whose address the linker
    /// fills in; on Windows a `.pdata` entry (start, end, codes).
    #[test]
    fn a_compiled_function_gets_an_unwind_entry() {
        let isa = crate::new_isa(!cfg!(windows), false).unwrap();
        let builder = ObjectBuilder::new(isa.clone(), "t", default_libcall_names()).unwrap();
        let mut module = ObjectModule::new(builder);
        let mut sig = module.make_signature();
        sig.returns.push(AbiParam::new(types::I64));
        let callee = module.declare_function("g", Linkage::Import, &sig).unwrap();
        let f = module.declare_function("f", Linkage::Export, &sig).unwrap();
        let mut ctx = module.make_context();
        ctx.func.signature = sig;
        ctx.func.name = UserFuncName::user(0, f.as_u32());
        let mut fctx = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fctx);
        let block = b.create_block();
        b.switch_to_block(block);
        let g = module.declare_func_in_func(callee, b.func);
        let call = b.ins().call(g, &[]);
        let v = b.inst_results(call)[0];
        b.ins().return_(&[v]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(f, &mut ctx).unwrap();
        let code = ctx.compiled_code().unwrap();
        let mut unwinds = Unwinds::default();
        unwinds.add(module.isa(), f, code, &[]);
        let mut product = module.finish();
        write(&mut product, &*isa, unwinds).unwrap();
        let bytes = product.emit().unwrap();
        let file = cranelift_object::object::File::parse(&*bytes).unwrap();
        let section = |name: &str| file.section_by_name(name).unwrap();
        if cfg!(windows) {
            let pdata = section(".pdata");
            assert_eq!(pdata.size(), 12, "one entry: start, end, codes");
            assert_eq!(pdata.relocations().count(), 3);
            assert!(section(".xdata").size() > 0);
        } else {
            let eh = section(".eh_frame");
            assert_eq!(eh.relocations().count(), 1, "the FDE's start");
        }
    }

    /// On Windows a function that holds something names the handler: the
    /// flag, then after its codes room for the handler's address, how many
    /// places, and each from where the saved registers start. One that
    /// holds nothing keeps its codes as they are.
    #[test]
    fn codes_name_the_handler_and_the_places() {
        // Version 1, a prologue of 9 bytes, two codes, the frame pointer
        // 32 bytes above the saved registers.
        let codes = vec![1, 9, 2, 0x25, 1, 2, 3, 4];
        let function = |holds| Unwound {
            id: FuncId::from_u32(0),
            frame: Frame::Windows(codes.clone()),
            size: 64,
            holds,
        };
        assert_eq!(function(vec![]).codes(), Some((codes.clone(), None)));
        let (bytes, at) = function(vec![-40, -48]).codes().unwrap();
        assert_eq!(bytes[0], 1 | 2 << 3);
        assert_eq!(bytes[1..8], codes[1..]);
        assert_eq!(at, Some(8));
        let words: Vec<i32> = (bytes[8..].chunks_exact(4))
            .map(|b| i32::from_le_bytes(b.try_into().unwrap()))
            .collect();
        assert_eq!(words, [0, 2, -8, -16]);
    }
}
