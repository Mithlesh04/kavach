// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! VA-API's H.264 decoders on Linux (decision 0331), with the same
//! calls as Media Foundation's on Windows (`mf_decoder.rs`). Kavach
//! reads each packet's parameter sets and slice headers (`h264_sets.rs`,
//! `h264_slice.rs`), keeps the references (`h264_refs.rs`), hands the
//! driver each picture's parameters and slices, reads the picture back,
//! and gives the pictures in the order they are shown.

use super::Codec;
use super::bits::Reader;
use super::decoding::{Fault, Picture};
use super::h264_refs::{Dpb, Order, Ref};
use super::h264_sets::{Pps, Sps, ZIGZAG_4, ZIGZAG_8, lists_of, read_pps, read_sps};
use super::h264_slice::{self as slice, Sets, Slice};
use super::packets;
use super::va::{Display, zeroed};
use super::va_types::*;

/// The surfaces and context made for one stream's size.
struct Stream {
    context: u32,
    surfaces: Vec<u32>,
    sps: Sps,
}

/// A picture whose slices are being gathered.
struct Building {
    first: Slice,
    order: Order,
    surface: u32,
    sps: Sps,
    time: i64,
}

/// One decoder on one GPU.
pub(crate) struct Decoder {
    d: Display,
    /// The best H.264 profile the driver decodes, and its `profile_idc`.
    profile: (i32, u8),
    sps: Vec<Option<Sps>>,
    pps: Vec<Option<Pps>>,
    stream: Option<Stream>,
    /// Whether the display has had a stream: a new size needs a new one.
    used: bool,
    dpb: Dpb,
    /// Decoded pictures waiting to be shown, with their order counts.
    waiting: Vec<(i32, Picture)>,
    reorder: usize,
    ready: Vec<Picture>,
}

/// `MaxDpbMbs` of `level_idc` (the standard's table A-1).
fn max_dpb_mbs(level: u8) -> u32 {
    match level {
        0..=10 => 396,
        11 => 900,
        12 | 13 | 20 => 2_376,
        21 => 4_752,
        22 | 30 => 8_100,
        31 => 18_000,
        32 => 20_480,
        40 | 41 => 32_768,
        42 => 34_816,
        50 => 110_400,
        51 | 52 => 184_320,
        _ => 696_320,
    }
}

/// Pictures a decoder may hold before it shows one: the VUI's number,
/// else none for Baseline, else as many as the level's buffer holds.
pub(crate) fn reorder(sps: &Sps) -> usize {
    let frames = max_dpb_mbs(sps.level_idc) / (sps.width_mbs * sps.height_mbs).max(1);
    let n = match (sps.reorder, sps.profile_idc) {
        (Some(n), _) => n,
        (None, 66) => 0,
        (None, _) => frames,
    };
    n.min(16) as usize
}

fn bad(why: String) -> Fault {
    Fault::Bad(why)
}

/// A reference as VA-API names it.
fn picture_of(r: &Ref) -> PictureH264 {
    PictureH264 {
        picture_id: r.surface,
        frame_idx: r.long.unwrap_or(r.frame_num),
        flags: if r.long.is_some() {
            LONG_TERM
        } else {
            SHORT_TERM
        },
        top_field_order_cnt: r.top,
        bottom_field_order_cnt: r.bottom,
        reserved: [0; 4],
    }
}

impl Decoder {
    pub(crate) fn open(codec: Codec) -> Result<Self, String> {
        if codec != Codec::H264 {
            return Err("AV1 decoding isn't built for Linux yet".into());
        }
        let d = Display::open()?;
        let profiles = [
            (H264_HIGH, 100),
            (H264_MAIN, 77),
            (H264_CONSTRAINED_BASELINE, 66),
        ];
        let profile = (profiles.into_iter())
            .find(|(p, _)| d.entrypoints(*p).contains(&VLD))
            .ok_or("the GPU's VA-API driver has no H.264 decoder")?;
        Ok(Decoder {
            d,
            profile,
            sps: vec![None; 32],
            pps: vec![None; 256],
            stream: None,
            used: false,
            dpb: Dpb::default(),
            waiting: Vec::new(),
            reorder: 0,
            ready: Vec::new(),
        })
    }

    /// Decodes the pictures of packet `data`, shown at `time`: those
    /// ready to be shown.
    pub(crate) fn push(&mut self, data: &[u8], time: i64) -> Result<Vec<Picture>, Fault> {
        let mut building: Option<Building> = None;
        for unit in packets::units(data) {
            match unit[0] & 0x1f {
                7 => {
                    let (id, sps) = read_sps(&mut skip_header(unit)).map_err(bad)?;
                    *self
                        .sps
                        .get_mut(id as usize)
                        .ok_or_else(|| bad("an H.264 set's number is out of range".into()))? =
                        Some(sps);
                }
                8 => {
                    let (id, pps) = read_pps(&mut skip_header(unit), &self.sps).map_err(bad)?;
                    *self
                        .pps
                        .get_mut(id as usize)
                        .ok_or_else(|| bad("an H.264 set's number is out of range".into()))? =
                        Some(pps);
                }
                1 | 5 => {
                    let sets = Sets {
                        sps: &self.sps,
                        pps: &self.pps,
                    };
                    let s = slice::read(unit, &sets).map_err(bad)?;
                    if s.first_mb == 0 {
                        if let Some(b) = building.take() {
                            self.finish_picture(b)?;
                        }
                        building = Some(self.begin(s.clone(), time)?);
                    }
                    if let Some(b) = &building {
                        self.slice(b, &s, unit)?;
                    }
                }
                _ => {}
            }
        }
        if let Some(b) = building {
            self.finish_picture(b)?;
        }
        Ok(std::mem::take(&mut self.ready))
    }

    /// The pictures still waiting, in the order they are shown; the next
    /// packet starts afresh, from a key one.
    pub(crate) fn drain(&mut self) -> Result<Vec<Picture>, Fault> {
        self.show(0);
        self.dpb = Dpb::default();
        Ok(std::mem::take(&mut self.ready))
    }

    /// Shows waiting pictures, lowest order count first, until at most
    /// `keep` wait.
    fn show(&mut self, keep: usize) {
        while self.waiting.len() > keep {
            let k = (0..self.waiting.len())
                .min_by_key(|&k| self.waiting[k].0)
                .unwrap_or(0);
            self.ready.push(self.waiting.remove(k).1);
        }
    }

    /// Starts picture `s`: its stream's surfaces, its order count and a
    /// free surface to decode into.
    fn begin(&mut self, s: Slice, time: i64) -> Result<Building, Fault> {
        let sets = Sets {
            sps: &self.sps,
            pps: &self.pps,
        };
        let (sps, pps) = sets.of(s.pps_id).map_err(bad)?;
        let (sps, pps) = (sps.clone(), pps.clone());
        if sps.chroma_format_idc != 1 || sps.bit_depth_luma != 8 || sps.bit_depth_chroma != 8 {
            return Err(bad("only 8-bit 4:2:0 H.264 is decoded on Linux".into()));
        }
        let needs = match sps.profile_idc {
            66 => 66,
            77 => 77,
            _ => 100,
        };
        if needs > self.profile.1 {
            return Err(Fault::Unavailable(
                "the GPU's H.264 decoder doesn't take this stream's profile".into(),
            ));
        }
        let fits = self.stream.as_ref().is_some_and(|st| {
            (st.sps.width_mbs, st.sps.height_mbs) == (sps.width_mbs, sps.height_mbs)
                && st.sps.max_num_ref_frames >= sps.max_num_ref_frames
        });
        if !fits {
            if !s.idr && self.stream.is_some() {
                return Err(bad(
                    "an H.264 stream changes size without a key picture".into()
                ));
            }
            self.show(0);
            self.make_stream(&sps).map_err(Fault::Unavailable)?;
        }
        if s.idr
            || s.marking
                .as_ref()
                .is_some_and(|m| m.iter().any(|op| op.0 == 5))
        {
            self.show(0);
        }
        self.reorder = reorder(&sps);
        let order = self.dpb.order(&sps, &s);
        let stream = self
            .stream
            .as_ref()
            .ok_or_else(|| bad("no H.264 stream".into()))?;
        let surface = (stream.surfaces.iter())
            .copied()
            .find(|&id| !self.dpb.holds(id))
            .ok_or_else(|| bad("an H.264 stream holds too many references".into()))?;
        let pic = PictureH264 {
            picture_id: surface,
            frame_idx: s.frame_num,
            flags: 0,
            top_field_order_cnt: order.top,
            bottom_field_order_cnt: order.bottom,
            reserved: [0; 4],
        };
        self.d.drop_pending();
        self.picture_params(&sps, &pps, &s, pic)?;
        Ok(Building {
            first: s,
            order,
            surface,
            sps,
            time,
        })
    }

    /// A display, context and surfaces for a stream of `sps`'s size.
    fn make_stream(&mut self, sps: &Sps) -> Result<(), String> {
        if self.used {
            self.stream = None;
            self.d = Display::open()?;
        }
        self.used = true;
        let attrib = ConfigAttrib {
            kind: ATTRIB_RT_FORMAT,
            value: YUV420,
        };
        let config = self.d.config(self.profile.0, VLD, &[attrib])?;
        let (w, h) = (sps.width_mbs * 16, sps.height_mbs * 16);
        let count = sps.max_num_ref_frames.clamp(1, 16) as usize + 1;
        let surfaces = self.d.surfaces(w, h, count)?;
        let context = self.d.context(config, w, h, &surfaces)?;
        self.stream = Some(Stream {
            context,
            surfaces,
            sps: sps.clone(),
        });
        self.dpb = Dpb::default();
        Ok(())
    }

    fn context(&self) -> u32 {
        self.stream.as_ref().map_or(INVALID, |s| s.context)
    }

    /// The picture's parameters and scaling lists, for the driver.
    fn picture_params(
        &mut self,
        sps: &Sps,
        pps: &Pps,
        s: &Slice,
        current: PictureH264,
    ) -> Result<(), Fault> {
        let mut p: DecPicture = zeroed();
        p.curr_pic = current;
        p.reference_frames = [PictureH264::NONE; 16];
        for (k, r) in self.dpb.refs.iter().take(16).enumerate() {
            p.reference_frames[k] = picture_of(r);
        }
        p.picture_width_in_mbs_minus1 = (sps.width_mbs - 1) as u16;
        p.picture_height_in_mbs_minus1 = (sps.height_mbs - 1) as u16;
        p.num_ref_frames = sps.max_num_ref_frames as u8;
        let f = |b: bool, at: u32| u32::from(b) << at;
        p.seq_fields = sps.chroma_format_idc
            | f(sps.gaps_allowed, 3)
            | f(sps.frame_mbs_only, 4)
            | f(sps.mb_adaptive, 5)
            | f(sps.direct_8x8_inference, 6)
            | f(sps.level_idc >= 31, 7)
            | (sps.log2_max_frame_num - 4) << 8
            | sps.poc_type << 12
            | sps.log2_max_poc_lsb.saturating_sub(4) << 14
            | f(sps.delta_pic_order_always_zero, 18);
        p.pic_init_qp_minus26 = pps.pic_init_qp_minus26 as i8;
        p.pic_init_qs_minus26 = pps.pic_init_qs_minus26 as i8;
        p.chroma_qp_index_offset = pps.chroma_qp_index_offset as i8;
        p.second_chroma_qp_index_offset = pps.second_chroma_qp_index_offset as i8;
        p.pic_fields = f(pps.cabac, 0)
            | f(pps.weighted_pred, 1)
            | pps.weighted_bipred_idc << 2
            | f(pps.transform_8x8, 4)
            | f(pps.constrained_intra_pred, 6)
            | f(pps.bottom_field_pic_order_present, 7)
            | f(pps.deblocking_filter_control_present, 8)
            | f(pps.redundant_pic_cnt_present, 9)
            | f(s.nal_ref_idc != 0, 10);
        p.frame_num = s.frame_num as u16;
        let ctx = self.context();
        self.d.param(ctx, PICTURE_PARAMS, &p).map_err(bad)?;
        let lists = lists_of(sps, pps);
        let mut m: IqMatrix = zeroed();
        for (i, list) in lists.0.iter().enumerate() {
            for (j, &v) in list.iter().enumerate() {
                m.scaling_list_4x4[i][ZIGZAG_4[j]] = v;
            }
        }
        for (i, list) in lists.1.iter().enumerate() {
            for (j, &v) in list.iter().enumerate() {
                m.scaling_list_8x8[i][ZIGZAG_8[j]] = v;
            }
        }
        self.d.param(ctx, IQ_MATRIX, &m).map_err(bad)
    }

    /// One slice's parameters and bytes, for the driver.
    fn slice(&mut self, b: &Building, s: &Slice, unit: &[u8]) -> Result<(), Fault> {
        let poc = b.order.top.min(b.order.bottom);
        let lists = self.dpb.lists(&b.sps, s, poc);
        let mut p: DecSlice = zeroed();
        p.slice_data_size = unit.len() as u32;
        p.slice_data_bit_offset = s.data_bit as u16;
        p.first_mb_in_slice = s.first_mb as u16;
        p.slice_type = s.kind as u8;
        p.direct_spatial_mv_pred_flag = u8::from(s.direct_spatial_mv_pred);
        p.num_ref_idx_l0_active_minus1 = s.active[0].saturating_sub(1) as u8;
        p.num_ref_idx_l1_active_minus1 = s.active[1].saturating_sub(1) as u8;
        p.cabac_init_idc = s.cabac_init_idc as u8;
        p.slice_qp_delta = s.qp_delta as i8;
        p.disable_deblocking_filter_idc = s.deblocking_idc as u8;
        p.slice_alpha_c0_offset_div2 = s.alpha_div2 as i8;
        p.slice_beta_offset_div2 = s.beta_div2 as i8;
        p.ref_pic_list0 = [PictureH264::NONE; 32];
        p.ref_pic_list1 = [PictureH264::NONE; 32];
        for (k, r) in lists[0].iter().enumerate() {
            p.ref_pic_list0[k] = r.as_ref().map_or(PictureH264::NONE, picture_of);
        }
        for (k, r) in lists[1].iter().enumerate() {
            p.ref_pic_list1[k] = r.as_ref().map_or(PictureH264::NONE, picture_of);
        }
        p.luma_log2_weight_denom = s.luma_log2_denom as u8;
        p.chroma_log2_weight_denom = s.chroma_log2_denom as u8;
        for list in 0..2 {
            let (w, given) = (&mut p.weights[list], &s.weights[list]);
            w.luma_flag = u8::from(s.weighted && !given.luma.is_empty());
            w.chroma_flag =
                u8::from(s.weighted && b.sps.chroma_format_idc != 0 && !given.chroma.is_empty());
            for (k, &(weight, offset)) in given.luma.iter().enumerate() {
                (w.luma_weight[k], w.luma_offset[k]) = (weight as i16, offset as i16);
            }
            for (k, c) in given.chroma.iter().enumerate() {
                for (j, &(weight, offset)) in c.iter().enumerate() {
                    (w.chroma_weight[k][j], w.chroma_offset[k][j]) = (weight as i16, offset as i16);
                }
            }
        }
        let ctx = self.context();
        self.d.param(ctx, SLICE_PARAMS, &p).map_err(bad)?;
        self.d.data(ctx, SLICE_DATA, unit).map_err(bad)
    }

    /// Decodes the gathered picture, reads it back, marks the references
    /// and shows what may be shown.
    fn finish_picture(&mut self, b: Building) -> Result<(), Fault> {
        let ctx = self.context();
        self.d.picture(ctx, b.surface).map_err(bad)?;
        let sps = &b.sps;
        let [left, right, top, bottom] = sps.crop;
        let (w, h) = (sps.width_mbs * 16, sps.height_mbs * 16);
        let (width, height) = (
            w.saturating_sub(left + right),
            h.saturating_sub(top + bottom),
        );
        let area = [left, top, width, height].map(|v| v as usize);
        let nv12 = self.d.download(b.surface, (w, h), area).map_err(bad)?;
        let poc = self.dpb.mark(sps, &b.first, b.order, b.surface);
        let picture = Picture {
            nv12,
            width: width as usize,
            height: height as usize,
            time: b.time,
        };
        self.waiting.push((poc, picture));
        self.show(self.reorder);
        Ok(())
    }
}

/// A reader of a parameter set unit, past its header byte.
fn skip_header(unit: &[u8]) -> Reader {
    let mut r = Reader::new(unit);
    let _ = r.bits(8);
    r
}
