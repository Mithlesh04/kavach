// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! H.264's parameter sets (decision 0331): the sequence and picture
//! sets read for VA-API's decoders (the standard's 7.3.2.1 and 7.3.2.2),
//! with their scaling lists, and the ones Kavach's encoder writes.

// Used by the VA-API code on Linux; elsewhere only its tests run.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use super::bits::{Reader, Writer};

/// The scaling lists a picture uses, in zigzag order as the stream
/// keeps them: six 4×4 and two 8×8 (luma intra and inter).
pub(crate) type Lists = ([[u8; 16]; 6], [[u8; 64]; 2]);

const FLAT: Lists = ([[16; 16]; 6], [[16; 64]; 2]);

const INTRA_4: [u8; 16] = [
    6, 13, 13, 20, 20, 20, 28, 28, 28, 28, 32, 32, 32, 37, 37, 42,
];
const INTER_4: [u8; 16] = [
    10, 14, 14, 20, 20, 20, 24, 24, 24, 24, 27, 27, 27, 30, 30, 34,
];
const INTRA_8: [u8; 64] = [
    6, 10, 10, 13, 11, 13, 16, 16, 16, 16, 18, 18, 18, 18, 18, 23, 23, 23, 23, 23, 23, 25, 25, 25,
    25, 25, 25, 25, 27, 27, 27, 27, 27, 27, 27, 27, 29, 29, 29, 29, 29, 29, 29, 31, 31, 31, 31, 31,
    31, 33, 33, 33, 33, 33, 36, 36, 36, 36, 38, 38, 38, 40, 40, 42,
];
const INTER_8: [u8; 64] = [
    9, 13, 13, 15, 13, 15, 17, 17, 17, 17, 19, 19, 19, 19, 19, 21, 21, 21, 21, 21, 21, 22, 22, 22,
    22, 22, 22, 22, 24, 24, 24, 24, 24, 24, 24, 24, 25, 25, 25, 25, 25, 25, 25, 27, 27, 27, 27, 27,
    27, 28, 28, 28, 28, 28, 30, 30, 30, 30, 32, 32, 32, 33, 33, 35,
];

/// Where each zigzag place lands in raster order, 4×4 and 8×8.
pub(crate) const ZIGZAG_4: [usize; 16] = [0, 1, 4, 8, 5, 2, 3, 6, 9, 12, 13, 10, 7, 11, 14, 15];
pub(crate) const ZIGZAG_8: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// A sequence parameter set: what VA-API and the reference rules use.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sps {
    pub profile_idc: u8,
    pub level_idc: u8,
    pub chroma_format_idc: u32,
    pub bit_depth_luma: u32,
    pub bit_depth_chroma: u32,
    pub lists: Option<Lists>,
    pub log2_max_frame_num: u32,
    pub poc_type: u32,
    pub log2_max_poc_lsb: u32,
    pub delta_pic_order_always_zero: bool,
    pub offset_for_non_ref_pic: i32,
    pub offset_for_top_to_bottom_field: i32,
    pub offset_for_ref_frame: Vec<i32>,
    pub max_num_ref_frames: u32,
    pub gaps_allowed: bool,
    pub width_mbs: u32,
    pub height_mbs: u32,
    pub frame_mbs_only: bool,
    pub mb_adaptive: bool,
    pub direct_8x8_inference: bool,
    /// Left, right, top and bottom, in pixels.
    pub crop: [u32; 4],
    /// Pictures a decoder may hold before showing one, from the VUI.
    pub reorder: Option<u32>,
}

/// A picture parameter set.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pps {
    pub sps_id: u32,
    pub cabac: bool,
    pub bottom_field_pic_order_present: bool,
    pub num_ref_idx_default: [u32; 2],
    pub weighted_pred: bool,
    pub weighted_bipred_idc: u32,
    pub pic_init_qp_minus26: i32,
    pub pic_init_qs_minus26: i32,
    pub chroma_qp_index_offset: i32,
    pub deblocking_filter_control_present: bool,
    pub constrained_intra_pred: bool,
    pub redundant_pic_cnt_present: bool,
    pub transform_8x8: bool,
    pub lists: Option<Lists>,
    pub second_chroma_qp_index_offset: i32,
}

/// Reads one scaling list into `list`: false when the stream asks for
/// the default one.
fn scaling_list(r: &mut Reader, list: &mut [u8]) -> Result<bool, String> {
    let (mut last, mut next) = (8i32, 8i32);
    for (j, value) in list.iter_mut().enumerate() {
        if next != 0 {
            next = (last + r.se()? + 256) % 256;
            if j == 0 && next == 0 {
                return Ok(false);
            }
        }
        *value = if next == 0 { last as u8 } else { next as u8 };
        last = i32::from(*value);
    }
    Ok(true)
}

/// Reads the lists of a set: `fallback` gives list `i` when the stream
/// leaves it out (the standard's rules A and B, 7.4.2.1.1).
fn read_lists(r: &mut Reader, count: usize, fallback: &Lists) -> Result<Lists, String> {
    let mut out = *fallback;
    for i in 0..count.min(8) {
        let given = r.flag()?;
        if i < 6 {
            let default = if i < 3 { INTRA_4 } else { INTER_4 };
            let before = match i {
                0 | 3 => fallback.0[i],
                _ => out.0[i - 1],
            };
            out.0[i] = before;
            if given && !scaling_list(r, &mut out.0[i])? {
                out.0[i] = default;
            }
        } else {
            let default = if i == 6 { INTRA_8 } else { INTER_8 };
            out.1[i - 6] = fallback.1[i - 6];
            if given && !scaling_list(r, &mut out.1[i - 6])? {
                out.1[i - 6] = default;
            }
        }
    }
    Ok(out)
}

/// Rule A's fallbacks: the default lists.
const DEFAULTS: Lists = (
    [INTRA_4, INTRA_4, INTRA_4, INTER_4, INTER_4, INTER_4],
    [INTRA_8, INTER_8],
);

/// The lists a picture uses, sequence's and picture's together.
pub(crate) fn lists_of(sps: &Sps, pps: &Pps) -> Lists {
    pps.lists.or(sps.lists).unwrap_or(FLAT)
}

/// Reads the VUI as far as the reordering it gives (E.1.1).
fn vui(r: &mut Reader) -> Result<Option<u32>, String> {
    if r.flag()? && r.bits(8)? == 255 {
        r.bits(32)?;
    }
    if r.flag()? {
        r.flag()?;
    }
    if r.flag()? {
        r.bits(4)?;
        if r.flag()? {
            r.bits(24)?;
        }
    }
    if r.flag()? {
        r.ue()?;
        r.ue()?;
    }
    if r.flag()? {
        r.bits(32)?;
        r.bits(32)?;
        r.flag()?;
    }
    let nal = r.flag()?;
    if nal {
        hrd(r)?;
    }
    let vcl = r.flag()?;
    if vcl {
        hrd(r)?;
    }
    if nal || vcl {
        r.flag()?;
    }
    r.flag()?;
    if !r.flag()? {
        return Ok(None);
    }
    r.flag()?;
    for _ in 0..4 {
        r.ue()?;
    }
    Ok(Some(r.ue()?))
}

fn hrd(r: &mut Reader) -> Result<(), String> {
    let count = r.ue()? + 1;
    r.bits(8)?;
    for _ in 0..count.min(32) {
        r.ue()?;
        r.ue()?;
        r.flag()?;
    }
    r.bits(20)?;
    Ok(())
}

impl Sps {
    /// Whether the stream says its pictures are shown in the order they
    /// are decoded, so none needs to wait for a later one: by the VUI,
    /// by its order counts (type 2, 8.2.1.3), or as Baseline has no
    /// pictures predicted from later ones.
    #[cfg_attr(not(windows), allow(dead_code))] // Only the Windows decoder asks.
    pub fn in_order(&self) -> bool {
        self.poc_type == 2
            || match self.reorder {
                Some(n) => n == 0,
                None => self.profile_idc == 66,
            }
    }
}

/// Reads a sequence parameter set, `r` past its header byte: its id and
/// the set.
pub(crate) fn read_sps(r: &mut Reader) -> Result<(u32, Sps), String> {
    let profile_idc = r.bits(8)? as u8;
    r.bits(8)?;
    let level_idc = r.bits(8)? as u8;
    let id = r.ue()?;
    let (mut chroma_format_idc, mut depth, mut lists) = (1, (8, 8), None);
    if matches!(
        profile_idc,
        100 | 110 | 122 | 244 | 44 | 83 | 86 | 118 | 128 | 138 | 139 | 134 | 135
    ) {
        chroma_format_idc = r.ue()?;
        if chroma_format_idc == 3 {
            r.flag()?;
        }
        depth = (r.ue()? + 8, r.ue()? + 8);
        r.flag()?;
        if r.flag()? {
            let count = if chroma_format_idc == 3 { 12 } else { 8 };
            lists = Some(read_lists(r, count, &DEFAULTS)?);
        }
    }
    let log2_max_frame_num = r.ue()? + 4;
    let poc_type = r.ue()?;
    let mut s = Sps {
        profile_idc,
        level_idc,
        chroma_format_idc,
        bit_depth_luma: depth.0,
        bit_depth_chroma: depth.1,
        lists,
        log2_max_frame_num,
        poc_type,
        log2_max_poc_lsb: 0,
        delta_pic_order_always_zero: false,
        offset_for_non_ref_pic: 0,
        offset_for_top_to_bottom_field: 0,
        offset_for_ref_frame: Vec::new(),
        max_num_ref_frames: 0,
        gaps_allowed: false,
        width_mbs: 0,
        height_mbs: 0,
        frame_mbs_only: true,
        mb_adaptive: false,
        direct_8x8_inference: false,
        crop: [0; 4],
        reorder: None,
    };
    if poc_type == 0 {
        s.log2_max_poc_lsb = r.ue()? + 4;
    } else if poc_type == 1 {
        s.delta_pic_order_always_zero = r.flag()?;
        s.offset_for_non_ref_pic = r.se()?;
        s.offset_for_top_to_bottom_field = r.se()?;
        for _ in 0..r.ue()?.min(255) {
            s.offset_for_ref_frame.push(r.se()?);
        }
    }
    s.max_num_ref_frames = r.ue()?;
    s.gaps_allowed = r.flag()?;
    s.width_mbs = r.ue()? + 1;
    let map_units = r.ue()? + 1;
    s.frame_mbs_only = r.flag()?;
    s.height_mbs = map_units * if s.frame_mbs_only { 1 } else { 2 };
    if !s.frame_mbs_only {
        s.mb_adaptive = r.flag()?;
    }
    s.direct_8x8_inference = r.flag()?;
    if r.flag()? {
        let (x, y) = (2, if s.frame_mbs_only { 2 } else { 4 });
        s.crop = [r.ue()? * x, r.ue()? * x, r.ue()? * y, r.ue()? * y];
    }
    if r.flag()? {
        s.reorder = vui(r)?;
    }
    if log2_max_frame_num > 16 || s.log2_max_poc_lsb > 16 || poc_type > 2 {
        return Err("an H.264 sequence parameter set is out of range".into());
    }
    Ok((id, s))
}

/// Reads a picture parameter set, `r` past its header byte, with the
/// sequence sets read so far: its id and the set.
pub(crate) fn read_pps(r: &mut Reader, sets: &[Option<Sps>]) -> Result<(u32, Pps), String> {
    let id = r.ue()?;
    let sps_id = r.ue()?;
    let Some(Some(sps)) = sets.get(sps_id as usize) else {
        return Err("an H.264 picture parameter set names no sequence set".into());
    };
    let cabac = r.flag()?;
    let bottom_field_pic_order_present = r.flag()?;
    if r.ue()? > 0 {
        return Err("H.264 slice groups aren't supported on Linux".into());
    }
    let num_ref_idx_default = [r.ue()? + 1, r.ue()? + 1];
    let weighted_pred = r.flag()?;
    let weighted_bipred_idc = r.bits(2)?;
    let pic_init_qp_minus26 = r.se()?;
    let pic_init_qs_minus26 = r.se()?;
    let chroma_qp_index_offset = r.se()?;
    let mut p = Pps {
        sps_id,
        cabac,
        bottom_field_pic_order_present,
        num_ref_idx_default,
        weighted_pred,
        weighted_bipred_idc,
        pic_init_qp_minus26,
        pic_init_qs_minus26,
        chroma_qp_index_offset,
        deblocking_filter_control_present: r.flag()?,
        constrained_intra_pred: r.flag()?,
        redundant_pic_cnt_present: r.flag()?,
        transform_8x8: false,
        lists: None,
        second_chroma_qp_index_offset: chroma_qp_index_offset,
    };
    if r.more() {
        p.transform_8x8 = r.flag()?;
        if r.flag()? {
            let count = 6 + if p.transform_8x8 { 2 } else { 0 };
            let fallback = sps.lists.unwrap_or(DEFAULTS);
            p.lists = Some(read_lists(r, count, &fallback)?);
        }
        p.second_chroma_qp_index_offset = r.se()?;
    }
    if num_ref_idx_default.iter().any(|&n| n > 32) {
        return Err("an H.264 picture parameter set is out of range".into());
    }
    Ok((id, p))
}

/// The sequence and picture sets Kavach's encoder writes, each after a
/// start code: `profile_idc` 100 (High), 77 (Main) or 66 (Constrained
/// Baseline), pictures `width` × `height` cropped from whole
/// macroblocks, `fps` a second, I and P pictures only (POC type 2), and
/// BT.709 limited-range colours in the VUI with no reordering.
pub(crate) fn write_sets(profile_idc: u8, level: u8, size: (u32, u32), fps: u32) -> Vec<u8> {
    let (width, height) = size;
    let (mbs_w, mbs_h) = (width.div_ceil(16), height.div_ceil(16));
    let mut w = Writer::default();
    w.bits(u32::from(profile_idc), 8);
    // constraint_set1 for Constrained Baseline, so Main decoders take it.
    w.bits(if profile_idc == 66 { 0xc0 } else { 0 }, 8);
    w.bits(u32::from(level), 8);
    w.ue(0);
    if profile_idc == 100 {
        w.ue(1);
        w.ue(0);
        w.ue(0);
        w.flag(false);
        w.flag(false);
    }
    w.ue(LOG2_MAX_FRAME_NUM - 4);
    w.ue(2);
    w.ue(1);
    w.flag(false);
    w.ue(mbs_w - 1);
    w.ue(mbs_h - 1);
    w.flag(true);
    w.flag(true);
    let crop = (mbs_w * 16 - width) / 2 + (mbs_h * 16 - height) / 2;
    w.flag(crop > 0);
    if crop > 0 {
        w.ue(0);
        w.ue((mbs_w * 16 - width) / 2);
        w.ue(0);
        w.ue((mbs_h * 16 - height) / 2);
    }
    w.flag(true);
    write_vui(&mut w, fps);
    let mut out = w.unit(0x67);
    let mut p = Writer::default();
    p.ue(0);
    p.ue(0);
    p.flag(profile_idc != 66);
    p.flag(false);
    p.ue(0);
    p.ue(0);
    p.ue(0);
    p.flag(false);
    p.bits(0, 2);
    p.se(0);
    p.se(0);
    p.se(0);
    p.flag(true);
    p.flag(false);
    p.flag(false);
    if profile_idc == 100 {
        p.flag(true);
        p.flag(false);
        p.se(0);
    }
    out.extend(p.unit(0x68));
    out
}

/// `log2_max_frame_num` of the encoder's sequence set.
pub(crate) const LOG2_MAX_FRAME_NUM: u32 = 8;

fn write_vui(w: &mut Writer, fps: u32) {
    w.flag(false);
    w.flag(false);
    // Video signal: unspecified format, limited range, BT.709 colours.
    w.flag(true);
    w.bits(5, 3);
    w.flag(false);
    w.flag(true);
    for _ in 0..3 {
        w.bits(1, 8);
    }
    w.flag(false);
    // Timing: two ticks a picture.
    w.flag(true);
    w.bits(1, 32);
    w.bits(2 * fps, 32);
    w.flag(true);
    w.flag(false);
    w.flag(false);
    w.flag(false);
    // Bitstream restriction: nothing reordered, one picture held.
    w.flag(true);
    w.flag(true);
    w.ue(2);
    w.ue(1);
    w.ue(16);
    w.ue(16);
    w.ue(0);
    w.ue(1);
}
