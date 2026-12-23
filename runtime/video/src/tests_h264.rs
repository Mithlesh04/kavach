// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The H.264 work VA-API leaves to Kavach (decision 0331), tested with
//! no GPU: the parameter sets the encoder writes read back, slice
//! headers read, and the reference pictures' order counts, lists and
//! marking.

use super::bits::{Reader, Writer};
use super::h264_refs::{Dpb, Ref};
use super::h264_sets::{Pps, Sps, read_pps, read_sps, write_sets};
use super::h264_slice::{self as slice, Sets, Slice};

/// The units of Annex B bytes, each from its header byte.
fn units(data: &[u8]) -> Vec<&[u8]> {
    super::packets::units(data)
}

/// The sets the encoder writes for `profile`, read back.
fn sets(profile: u8, width: u32, height: u32) -> (Sps, Pps) {
    let written = write_sets(profile, 40, (width, height), 30);
    let found = units(&written);
    assert_eq!(found.len(), 2);
    assert_eq!([found[0][0], found[1][0]], [0x67, 0x68]);
    let mut r = Reader::new(found[0]);
    r.bits(8).unwrap();
    let (id, sps) = read_sps(&mut r).expect("a sequence set");
    assert_eq!(id, 0);
    let mut table = vec![None; 32];
    table[0] = Some(sps.clone());
    let mut r = Reader::new(found[1]);
    r.bits(8).unwrap();
    let (id, pps) = read_pps(&mut r, &table).expect("a picture set");
    assert_eq!(id, 0);
    (sps, pps)
}

#[test]
fn the_encoders_parameter_sets_read_back() {
    let (sps, pps) = sets(100, 1080, 1920);
    assert_eq!((sps.profile_idc, sps.level_idc), (100, 40));
    assert_eq!((sps.width_mbs, sps.height_mbs), (68, 120));
    // 1,080 is 1,088 less 8 pixels on the right.
    assert_eq!(sps.crop, [0, 8, 0, 0]);
    assert_eq!((sps.chroma_format_idc, sps.bit_depth_luma), (1, 8));
    assert_eq!((sps.poc_type, sps.log2_max_frame_num), (2, 8));
    assert_eq!((sps.max_num_ref_frames, sps.reorder), (1, Some(0)));
    assert!(sps.frame_mbs_only && sps.lists.is_none());
    assert!(pps.cabac && pps.transform_8x8 && pps.deblocking_filter_control_present);
    assert_eq!(pps.num_ref_idx_default, [1, 1]);
    let (sps, pps) = sets(66, 640, 360);
    assert_eq!(
        (sps.width_mbs, sps.height_mbs, sps.crop),
        (40, 23, [0, 0, 0, 8])
    );
    assert!(!pps.cabac && !pps.transform_8x8);
}

#[test]
fn scaling_lists_follow_the_fallback_rules() {
    let mut w = Writer::default();
    w.bits(100, 8);
    w.bits(0, 8);
    w.bits(40, 8);
    w.ue(0);
    w.ue(1);
    w.ue(0);
    w.ue(0);
    w.flag(false);
    w.flag(true);
    // List 0 asks for the default (its first delta gives 0); list 1 is
    // left out, so it is list 0; list 3 is given flat; the rest left out.
    w.flag(true);
    w.se(-8);
    w.flag(false);
    w.flag(false);
    w.flag(true);
    w.se(8);
    for _ in 1..16 {
        w.se(0);
    }
    for _ in 4..8 {
        w.flag(false);
    }
    // Frame numbers, order count type 0, its bits, one reference, no
    // gaps, 2 × 2 macroblocks of frames, no cropping and no VUI.
    for v in [0, 0, 1, 1] {
        w.ue(v);
    }
    w.flag(false);
    w.ue(1);
    w.ue(1);
    for on in [true, true, false, false] {
        w.flag(on);
    }
    let unit = w.unit(0x67);
    let mut r = Reader::new(&unit[4..]);
    r.bits(8).unwrap();
    let (_, sps) = read_sps(&mut r).expect("read");
    let (four, eight) = sps.lists.expect("lists");
    assert_eq!(four[0][..4], [6, 13, 13, 20]);
    assert_eq!(four[1], four[0]);
    assert_eq!(four[2], four[0]);
    assert_eq!(four[3], [16; 16]);
    assert_eq!(four[4], [16; 16]);
    assert_eq!(eight[0][..3], [6, 10, 10]);
    assert_eq!(eight[1][..3], [9, 13, 13]);
}

/// A slice header's bits for the encoder's own sets, as a unit.
fn slice_unit(header: u8, f: impl FnOnce(&mut Writer)) -> Vec<u8> {
    let mut w = Writer::default();
    f(&mut w);
    // Some slice data after the header.
    w.bits(0xa5, 8);
    w.unit(header)[4..].to_vec()
}

fn read_slice(unit: &[u8], sps: &Sps, pps: &Pps) -> Slice {
    let (mut s, mut p) = (vec![None; 32], vec![None; 256]);
    (s[0], p[0]) = (Some(sps.clone()), Some(pps.clone()));
    slice::read(unit, &Sets { sps: &s, pps: &p }).expect("a slice")
}

#[test]
fn slice_headers_read() {
    let (sps, pps) = sets(100, 64, 64);
    let idr = slice_unit(0x65, |w| {
        w.ue(0);
        w.ue(7);
        w.ue(0);
        w.bits(0, 8);
        w.ue(3);
        w.flag(false);
        w.flag(true);
        w.se(-2);
        w.ue(0);
        w.se(1);
        w.se(-1);
    });
    let s = read_slice(&idr, &sps, &pps);
    assert!(s.idr && s.long_term_reference && s.nal_ref_idc == 3);
    assert_eq!((s.kind, s.idr_pic_id, s.qp_delta), (slice::I, 3, -2));
    assert_eq!((s.alpha_div2, s.beta_div2, s.active), (1, -1, [0, 0]));
    // 8 header bits, then 1+7+1+8+5+1+1+5+1+3+3 for the fields.
    assert_eq!(s.data_bit, 8 + 36);
    let p = slice_unit(0x41, |w| {
        w.ue(0);
        w.ue(5);
        w.ue(0);
        w.bits(1, 8);
        w.flag(true);
        w.ue(1);
        w.flag(true);
        w.ue(0);
        w.ue(0);
        w.ue(3);
        w.flag(true);
        w.ue(1);
        w.ue(0);
        w.ue(0);
        w.ue(1);
        w.se(0);
        w.ue(1);
    });
    let s = read_slice(&p, &sps, &pps);
    assert_eq!((s.kind, s.frame_num, s.active), (slice::P, 1, [2, 0]));
    assert_eq!(s.changes[0], vec![(0, 0)]);
    assert_eq!(s.marking, Some(vec![(1, 0, 0)]));
    assert_eq!((s.cabac_init_idc, s.deblocking_idc), (1, 1));
}

fn pic(surface: u32, frame_num: u32, poc: i32) -> Ref {
    Ref {
        surface,
        frame_num,
        long: None,
        top: poc,
        bottom: poc,
    }
}

fn p_slice(frame_num: u32, active: u32) -> Slice {
    Slice {
        nal_ref_idc: 2,
        kind: slice::P,
        frame_num,
        active: [active, 0],
        ..Slice::default()
    }
}

#[test]
fn p_lists_start_from_the_latest_and_wrap() {
    let (mut sps, _) = sets(100, 64, 64);
    sps.log2_max_frame_num = 4;
    let mut dpb = Dpb::default();
    // Frame numbers 14 and 15 came before the wrap to 0 and 1.
    dpb.refs = vec![pic(1, 14, 0), pic(2, 15, 2), pic(3, 0, 4), pic(4, 1, 6)];
    dpb.refs[0].long = Some(0);
    let [l0, l1] = dpb.lists(&sps, &p_slice(2, 4), 8);
    let order: Vec<u32> = l0.iter().map(|r| r.unwrap().surface).collect();
    assert_eq!(order, [4, 3, 2, 1], "short ones latest first, then long");
    assert!(l1.is_empty());
    // Moving frame 15, three before the current 2, to the front.
    let mut s = p_slice(2, 3);
    s.changes[0] = vec![(0, 2)];
    let [l0, _] = dpb.lists(&sps, &s, 8);
    let order: Vec<u32> = l0.iter().map(|r| r.unwrap().surface).collect();
    assert_eq!(order, [2, 4, 3]);
    // More active than there are references: the rest are missing.
    let [l0, _] = dpb.lists(&sps, &p_slice(2, 6), 8);
    assert_eq!((l0.len(), l0[5]), (6, None));
}

#[test]
fn b_lists_go_out_from_the_current_picture() {
    let (sps, _) = sets(100, 64, 64);
    let mut dpb = Dpb::default();
    dpb.refs = vec![pic(1, 0, 0), pic(2, 1, 8), pic(3, 2, 4), pic(4, 3, 12)];
    let s = Slice {
        kind: slice::B,
        frame_num: 4,
        active: [4, 4],
        ..Slice::default()
    };
    let [l0, l1] = dpb.lists(&sps, &s, 6);
    let ids = |l: &[Option<Ref>]| l.iter().map(|r| r.unwrap().surface).collect::<Vec<_>>();
    assert_eq!(ids(&l0), [3, 1, 2, 4]);
    assert_eq!(ids(&l1), [2, 4, 3, 1]);
    // With all before it, the lists would match: list 1's first two swap.
    let [l0, l1] = dpb.lists(&sps, &s, 20);
    assert_eq!(ids(&l0), [4, 2, 3, 1]);
    assert_eq!(ids(&l1), [2, 4, 3, 1]);
}

#[test]
fn marking_keeps_the_window_and_follows_operations() {
    let (mut sps, _) = sets(100, 64, 64);
    sps.max_num_ref_frames = 2;
    let mut dpb = Dpb::default();
    let idr = Slice {
        nal_ref_idc: 3,
        idr: true,
        ..Slice::default()
    };
    let o = dpb.order(&sps, &idr);
    assert_eq!(dpb.mark(&sps, &idr, o, 10), 0);
    for (n, surface) in [(1, 11), (2, 12)] {
        let s = p_slice(n, 1);
        let o = dpb.order(&sps, &s);
        assert_eq!(dpb.mark(&sps, &s, o, surface), 2 * n as i32);
    }
    // The sliding window let the oldest, the key picture, go.
    assert!(!dpb.holds(10) && dpb.holds(11) && dpb.holds(12));
    // Operation 1 drops frame 1 (two before 3); 6 makes 3 long-term.
    let mut s = p_slice(3, 1);
    s.marking = Some(vec![(1, 1, 0), (6, 0, 0)]);
    let o = dpb.order(&sps, &s);
    dpb.mark(&sps, &s, o, 13);
    assert!(!dpb.holds(11));
    assert_eq!(
        dpb.refs.iter().find(|r| r.surface == 13).unwrap().long,
        Some(0)
    );
    // A picture that isn't a reference is counted one before its pair.
    let s = Slice {
        kind: slice::B,
        frame_num: 4,
        ..Slice::default()
    };
    assert_eq!(dpb.order(&sps, &s).top, 7);
    // Operation 5 drops all, and the picture's count starts again.
    let mut s = p_slice(4, 1);
    s.marking = Some(vec![(5, 0, 0)]);
    let o = dpb.order(&sps, &s);
    assert_eq!(dpb.mark(&sps, &s, o, 14), 0);
    assert_eq!(dpb.refs.len(), 1);
}

#[test]
fn order_counts_of_type_0_carry_over_their_lowest_bits() {
    let (mut sps, _) = sets(100, 64, 64);
    (sps.poc_type, sps.log2_max_poc_lsb) = (0, 4);
    let mut dpb = Dpb::default();
    let mut counts = Vec::new();
    for (k, lsb) in [0, 6, 12, 2, 8].into_iter().enumerate() {
        let s = Slice {
            nal_ref_idc: 1,
            idr: k == 0,
            kind: slice::P,
            frame_num: k as u32,
            poc_lsb: lsb,
            ..Slice::default()
        };
        let o = dpb.order(&sps, &s);
        counts.push(dpb.mark(&sps, &s, o, k as u32));
    }
    assert_eq!(counts, [0, 6, 12, 18, 24]);
}
