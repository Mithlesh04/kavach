// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! H.264 slice headers (the standard's 7.3.3), read for VA-API's
//! decoders (decision 0331): what VA-API's slice parameters hold, the
//! changes to the reference lists, and how the picture marks its
//! references.

// Used by the VA-API code on Linux; elsewhere only its tests run.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use super::bits::Reader;
use super::h264_sets::{Pps, Sps};

/// Slice types, `slice_type % 5`.
pub(crate) const P: u32 = 0;
pub(crate) const B: u32 = 1;
pub(crate) const I: u32 = 2;
pub(crate) const SP: u32 = 3;
pub(crate) const SI: u32 = 4;

/// One list's prediction weights: luma (weight, offset), then chroma's
/// two (weight, offset) pairs, for each reference.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Weights {
    pub luma: Vec<(i32, i32)>,
    pub chroma: Vec<[(i32, i32); 2]>,
}

/// A slice header: what decoding a slice needs.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Slice {
    pub nal_ref_idc: u32,
    pub idr: bool,
    pub first_mb: u32,
    pub kind: u32,
    pub pps_id: u32,
    pub frame_num: u32,
    pub idr_pic_id: u32,
    pub poc_lsb: u32,
    pub delta_poc_bottom: i32,
    pub delta_poc: [i32; 2],
    pub direct_spatial_mv_pred: bool,
    /// References active in lists 0 and 1.
    pub active: [u32; 2],
    /// Each list's changes: (`modification_of_pic_nums_idc`, its number).
    pub changes: [Vec<(u32, u32)>; 2],
    pub luma_log2_denom: u32,
    pub chroma_log2_denom: u32,
    /// Whether the slice carries weights, and each list's.
    pub weighted: bool,
    pub weights: [Weights; 2],
    pub no_output_of_prior_pics: bool,
    pub long_term_reference: bool,
    /// Adaptive marking: (`memory_management_control_operation`, its
    /// first number, its second); none for the sliding window.
    pub marking: Option<Vec<(u32, u32, u32)>>,
    pub cabac_init_idc: u32,
    pub qp_delta: i32,
    pub deblocking_idc: u32,
    pub alpha_div2: i32,
    pub beta_div2: i32,
    /// Where the slice's data starts, in bits from the unit's header
    /// byte, the emulation prevention bytes left out.
    pub data_bit: usize,
}

/// The sequence and picture sets a slice names, by number.
pub(crate) struct Sets<'a> {
    pub sps: &'a [Option<Sps>],
    pub pps: &'a [Option<Pps>],
}

impl Sets<'_> {
    /// The sets of picture set `id`.
    pub(crate) fn of(&self, id: u32) -> Result<(&Sps, &Pps), String> {
        let pps = self.pps.get(id as usize).and_then(Option::as_ref);
        let pps = pps.ok_or("an H.264 slice names no picture parameter set")?;
        let sps = self.sps.get(pps.sps_id as usize).and_then(Option::as_ref);
        Ok((
            sps.ok_or("an H.264 slice names no sequence parameter set")?,
            pps,
        ))
    }
}

/// Reads the header of slice `unit` (from its header byte, type 1 or 5).
pub(crate) fn read(unit: &[u8], sets: &Sets) -> Result<Slice, String> {
    let mut r = Reader::new(unit);
    let header = r.bits(8)?;
    let mut s = Slice {
        nal_ref_idc: header >> 5 & 3,
        idr: header & 0x1f == 5,
        first_mb: r.ue()?,
        kind: r.ue()? % 5,
        pps_id: r.ue()?,
        ..Slice::default()
    };
    let (sps, pps) = sets.of(s.pps_id)?;
    s.frame_num = r.bits(sps.log2_max_frame_num)?;
    if !sps.frame_mbs_only && r.flag()? {
        return Err("interlaced H.264 (fields) isn't supported on Linux".into());
    }
    if s.idr {
        s.idr_pic_id = r.ue()?;
    }
    if sps.poc_type == 0 {
        s.poc_lsb = r.bits(sps.log2_max_poc_lsb)?;
        if pps.bottom_field_pic_order_present {
            s.delta_poc_bottom = r.se()?;
        }
    }
    if sps.poc_type == 1 && !sps.delta_pic_order_always_zero {
        s.delta_poc[0] = r.se()?;
        if pps.bottom_field_pic_order_present {
            s.delta_poc[1] = r.se()?;
        }
    }
    if pps.redundant_pic_cnt_present {
        r.ue()?;
    }
    if s.kind == B {
        s.direct_spatial_mv_pred = r.flag()?;
    }
    s.active = pps.num_ref_idx_default;
    if matches!(s.kind, P | SP | B) && r.flag()? {
        s.active[0] = r.ue()? + 1;
        if s.kind == B {
            s.active[1] = r.ue()? + 1;
        }
    }
    let lists = match s.kind {
        I | SI => 0,
        B => 2,
        _ => 1,
    };
    s.active[lists..].fill(0);
    if s.active.iter().any(|&n| n > 32) {
        return Err("an H.264 slice has too many references".into());
    }
    for list in 0..lists {
        if r.flag()? {
            loop {
                let idc = r.ue()?;
                if idc == 3 {
                    break;
                }
                if idc > 2 || s.changes[list].len() > 32 {
                    return Err("an H.264 slice's list changes are broken".into());
                }
                s.changes[list].push((idc, r.ue()?));
            }
        }
    }
    s.weighted = (pps.weighted_pred && matches!(s.kind, P | SP))
        || (pps.weighted_bipred_idc == 1 && s.kind == B);
    if s.weighted {
        read_weights(&mut r, &mut s, lists, sps.chroma_format_idc != 0)?;
    }
    if s.nal_ref_idc != 0 {
        read_marking(&mut r, &mut s)?;
    }
    if pps.cabac && !matches!(s.kind, I | SI) {
        s.cabac_init_idc = r.ue()?;
    }
    s.qp_delta = r.se()?;
    if matches!(s.kind, SP | SI) {
        if s.kind == SP {
            r.flag()?;
        }
        r.se()?;
    }
    if pps.deblocking_filter_control_present {
        s.deblocking_idc = r.ue()?;
        if s.deblocking_idc != 1 {
            s.alpha_div2 = r.se()?;
            s.beta_div2 = r.se()?;
        }
    }
    s.data_bit = r.position();
    Ok(s)
}

/// The prediction weight table (7.3.3.2); a reference without weights
/// of its own gets the default ones.
fn read_weights(r: &mut Reader, s: &mut Slice, lists: usize, chroma: bool) -> Result<(), String> {
    s.luma_log2_denom = r.ue()?;
    if chroma {
        s.chroma_log2_denom = r.ue()?;
    }
    if s.luma_log2_denom > 7 || s.chroma_log2_denom > 7 {
        return Err("an H.264 weight table is out of range".into());
    }
    let luma = (1 << s.luma_log2_denom, 0);
    let ch = (1 << s.chroma_log2_denom, 0);
    for list in 0..lists {
        let w = &mut s.weights[list];
        for _ in 0..s.active[list] {
            w.luma.push(match r.flag()? {
                true => (r.se()?, r.se()?),
                false => luma,
            });
            w.chroma.push(match chroma && r.flag()? {
                true => [(r.se()?, r.se()?), (r.se()?, r.se()?)],
                false => [ch, ch],
            });
        }
    }
    Ok(())
}

/// The reference picture marking (7.3.3.3).
fn read_marking(r: &mut Reader, s: &mut Slice) -> Result<(), String> {
    if s.idr {
        s.no_output_of_prior_pics = r.flag()?;
        s.long_term_reference = r.flag()?;
        return Ok(());
    }
    if !r.flag()? {
        return Ok(());
    }
    let mut ops = Vec::new();
    loop {
        let op = r.ue()?;
        if op == 0 {
            break;
        }
        if op > 6 || ops.len() > 66 {
            return Err("an H.264 slice's marking is broken".into());
        }
        let first = match op {
            1 | 2 | 3 | 4 | 6 => r.ue()?,
            _ => 0,
        };
        let second = if op == 3 { r.ue()? } else { 0 };
        ops.push((op, first, second));
    }
    s.marking = Some(ops);
    Ok(())
}
