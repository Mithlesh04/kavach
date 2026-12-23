// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! H.264's reference pictures for VA-API's decoders (decision 0331),
//! frames only: each picture's order count (the standard's 8.2.1), the
//! reference lists a slice predicts from (8.2.4), and the marking that
//! keeps or drops references after a picture (8.2.5). VA-API's drivers
//! do none of this; a framework would.

// Used by the VA-API code on Linux; elsewhere only its tests run.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use super::h264_sets::Sps;
use super::h264_slice::{B, Slice};

/// A reference picture: its surface, `frame_num`, `LongTermFrameIdx`
/// when it is a long-term one, and its two fields' order counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ref {
    pub surface: u32,
    pub frame_num: u32,
    pub long: Option<u32>,
    pub top: i32,
    pub bottom: i32,
}

impl Ref {
    pub(crate) fn poc(&self) -> i32 {
        self.top.min(self.bottom)
    }
}

/// A picture's order counts, worked out before it is decoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Order {
    pub top: i32,
    pub bottom: i32,
    msb: i32,
    offset: i32,
}

/// The references kept, and what the next picture's order count needs.
#[derive(Default)]
pub(crate) struct Dpb {
    pub refs: Vec<Ref>,
    /// `MaxLongTermFrameIdx` + 1; 0 for no long-term references.
    long_limit: u32,
    prev_msb: i32,
    prev_lsb: i32,
    prev_offset: i32,
    prev_frame_num: u32,
}

impl Dpb {
    /// Picture `s`'s order counts (8.2.1.1 to 8.2.1.3).
    pub(crate) fn order(&self, sps: &Sps, s: &Slice) -> Order {
        let max_frame = 1i32 << sps.log2_max_frame_num;
        let offset = match () {
            _ if s.idr => 0,
            _ if self.prev_frame_num > s.frame_num => self.prev_offset + max_frame,
            _ => self.prev_offset,
        };
        let frame_num = s.frame_num as i32;
        let reference = s.nal_ref_idc != 0;
        let (top, bottom, msb) = match sps.poc_type {
            0 => {
                let (prev_msb, prev_lsb) = match s.idr {
                    true => (0, 0),
                    false => (self.prev_msb, self.prev_lsb),
                };
                let (max, lsb) = (1i32 << sps.log2_max_poc_lsb, s.poc_lsb as i32);
                let msb = if lsb < prev_lsb && prev_lsb - lsb >= max / 2 {
                    prev_msb + max
                } else if lsb > prev_lsb && lsb - prev_lsb > max / 2 {
                    prev_msb - max
                } else {
                    prev_msb
                };
                (msb + lsb, msb + lsb + s.delta_poc_bottom, msb)
            }
            1 => {
                let cycle = &sps.offset_for_ref_frame;
                let mut abs = if cycle.is_empty() {
                    0
                } else {
                    offset + frame_num
                };
                if !reference && abs > 0 {
                    abs -= 1;
                }
                let mut expected = 0;
                if abs > 0 {
                    let n = cycle.len() as i32;
                    let per_cycle: i32 = cycle.iter().sum();
                    let inside = ((abs - 1) % n) as usize;
                    expected = (abs - 1) / n * per_cycle + cycle[..=inside].iter().sum::<i32>();
                }
                if !reference {
                    expected += sps.offset_for_non_ref_pic;
                }
                let top = expected + s.delta_poc[0];
                (
                    top,
                    top + sps.offset_for_top_to_bottom_field + s.delta_poc[1],
                    0,
                )
            }
            _ => {
                let t = match (s.idr, reference) {
                    (true, _) => 0,
                    (false, true) => 2 * (offset + frame_num),
                    (false, false) => 2 * (offset + frame_num) - 1,
                };
                (t, t, 0)
            }
        };
        Order {
            top,
            bottom,
            msb,
            offset,
        }
    }

    /// `FrameNumWrap` of `r`, when the current picture's is `frame_num`.
    fn wrap(sps: &Sps, frame_num: u32, r: &Ref) -> i32 {
        let max = 1i32 << sps.log2_max_frame_num;
        match r.frame_num > frame_num {
            true => r.frame_num as i32 - max,
            false => r.frame_num as i32,
        }
    }

    /// Slice `s`'s two reference lists (8.2.4.2 and 8.2.4.3), each as
    /// long as its active references; `None` where a picture is missing.
    pub(crate) fn lists(&self, sps: &Sps, s: &Slice, poc: i32) -> [Vec<Option<Ref>>; 2] {
        let short = self.refs.iter().filter(|r| r.long.is_none());
        let mut long: Vec<Ref> = self
            .refs
            .iter()
            .filter(|r| r.long.is_some())
            .copied()
            .collect();
        long.sort_by_key(|r| r.long);
        let mut init: [Vec<Ref>; 2] = [Vec::new(), Vec::new()];
        if s.kind == B {
            let (mut before, mut after): (Vec<Ref>, Vec<Ref>) = short.partition(|r| r.poc() < poc);
            before.sort_by_key(|r| std::cmp::Reverse(r.poc()));
            after.sort_by_key(|r| r.poc());
            init[0] = [&before[..], &after[..], &long[..]].concat();
            init[1] = [&after[..], &before[..], &long[..]].concat();
            if init[1].len() > 1 && init[0] == init[1] {
                init[1].swap(0, 1);
            }
        } else {
            let mut shorts: Vec<Ref> = short.copied().collect();
            shorts.sort_by_key(|r| std::cmp::Reverse(Self::wrap(sps, s.frame_num, r)));
            init[0] = [&shorts[..], &long[..]].concat();
        }
        let mut out: [Vec<Option<Ref>>; 2] = [Vec::new(), Vec::new()];
        for (list, start) in init.into_iter().enumerate() {
            let active = s.active[list] as usize;
            let mut l: Vec<Option<Ref>> = start.into_iter().map(Some).take(active).collect();
            self.change(sps, s, &s.changes[list], &mut l, active);
            l.resize(active, None);
            out[list] = l;
        }
        out
    }

    /// Applies a list's changes (8.2.4.3) to `list`.
    fn change(
        &self,
        sps: &Sps,
        s: &Slice,
        ops: &[(u32, u32)],
        list: &mut Vec<Option<Ref>>,
        active: usize,
    ) {
        let max = 1i32 << sps.log2_max_frame_num;
        let current = s.frame_num as i32;
        let mut pred = current;
        for (at, &(idc, value)) in ops.iter().enumerate().take(active) {
            let found = if idc == 2 {
                self.refs.iter().find(|r| r.long == Some(value))
            } else {
                let step = value as i32 + 1;
                let mut no_wrap = if idc == 0 { pred - step } else { pred + step };
                no_wrap += if no_wrap < 0 {
                    max
                } else if no_wrap >= max {
                    -max
                } else {
                    0
                };
                pred = no_wrap;
                let num = if no_wrap > current {
                    no_wrap - max
                } else {
                    no_wrap
                };
                (self.refs.iter())
                    .find(|r| r.long.is_none() && Self::wrap(sps, s.frame_num, r) == num)
            };
            let Some(&pic) = found else { continue };
            list.insert(at.min(list.len()), Some(pic));
            if let Some(k) = (at + 1..list.len()).find(|&k| list[k] == Some(pic)) {
                list.remove(k);
            }
            list.truncate(active);
        }
    }

    /// Marks references after picture `s` is decoded into `surface`
    /// (8.2.5), and keeps what the next order count needs. Gives the
    /// picture's order count to show it by: after an operation 5, it
    /// starts again from 0.
    pub(crate) fn mark(&mut self, sps: &Sps, s: &Slice, o: Order, surface: u32) -> i32 {
        let mut cur = Ref {
            surface,
            frame_num: s.frame_num,
            long: None,
            top: o.top,
            bottom: o.bottom,
        };
        let mut reset = false;
        let max = 1i32 << sps.log2_max_frame_num;
        if s.nal_ref_idc != 0 && s.idr {
            self.refs.clear();
            self.long_limit = u32::from(s.long_term_reference);
            cur.long = s.long_term_reference.then_some(0);
        } else if let (true, Some(ops)) = (s.nal_ref_idc != 0, &s.marking) {
            for &(op, a, b) in ops {
                let num = (s.frame_num as i32 - (a as i32 + 1)).rem_euclid(max) as u32;
                match op {
                    1 => self.refs.retain(|r| r.long.is_some() || r.frame_num != num),
                    2 => self.refs.retain(|r| r.long != Some(a)),
                    3 => {
                        self.refs.retain(|r| r.long != Some(b));
                        if let Some(r) = self
                            .refs
                            .iter_mut()
                            .find(|r| r.long.is_none() && r.frame_num == num)
                        {
                            r.long = Some(b);
                        }
                    }
                    4 => {
                        self.long_limit = a;
                        self.refs.retain(|r| r.long.is_none_or(|i| i < a));
                    }
                    5 => {
                        self.refs.clear();
                        self.long_limit = 0;
                        reset = true;
                    }
                    _ => {
                        self.refs.retain(|r| r.long != Some(a));
                        cur.long = Some(a);
                    }
                }
            }
        } else if s.nal_ref_idc != 0 && self.refs.len() >= sps.max_num_ref_frames.max(1) as usize {
            self.drop_oldest(sps, s.frame_num);
        }
        if reset {
            let t = cur.poc();
            (cur.top, cur.bottom, cur.frame_num) = (cur.top - t, cur.bottom - t, 0);
        }
        if s.nal_ref_idc != 0 {
            while self.refs.len() >= sps.max_num_ref_frames.max(1) as usize {
                self.drop_oldest(sps, s.frame_num);
            }
            self.refs.push(cur);
            (self.prev_msb, self.prev_lsb) = match reset {
                true => (0, cur.top),
                false => (o.msb, s.poc_lsb as i32),
            };
        }
        self.prev_offset = if reset { 0 } else { o.offset };
        self.prev_frame_num = cur.frame_num;
        cur.poc()
    }

    /// Drops the short-term reference with the lowest `FrameNumWrap`, or
    /// else the first long-term one.
    fn drop_oldest(&mut self, sps: &Sps, frame_num: u32) {
        let oldest = (self.refs.iter().enumerate())
            .filter(|(_, r)| r.long.is_none())
            .min_by_key(|(_, r)| Self::wrap(sps, frame_num, r))
            .map_or(0, |(k, _)| k);
        if oldest < self.refs.len() {
            self.refs.remove(oldest);
        }
    }

    /// Whether a surface holds a reference.
    pub(crate) fn holds(&self, surface: u32) -> bool {
        self.refs.iter().any(|r| r.surface == surface)
    }
}
