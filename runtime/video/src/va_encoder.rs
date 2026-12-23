// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! VA-API's H.264 encoders on Linux (decision 0331), with the same
//! calls as Media Foundation's on Windows (`media_foundation.rs`): I and
//! P pictures, each predicted from the one before, a key one every
//! `gop` pictures, one picture at a time. Kavach writes the parameter
//! sets where the driver takes them (packed headers); the driver writes
//! the slices. AV1 and AAC have no encoder here yet.

use super::Codec;
use super::h264_sets::{LOG2_MAX_FRAME_NUM, write_sets};
use super::va::{Display, zeroed};
use super::va_types::*;

/// A packet the encoder made: its bytes, time, and whether it is key.
pub(crate) struct Out {
    pub data: Vec<u8>,
    pub time: i64,
    pub key: bool,
}

/// One encoder on one GPU.
pub(crate) struct Encoder {
    /// The stream's parameter sets, after start codes; empty when the
    /// driver writes its own.
    pub(crate) header: Vec<u8>,
    d: Display,
    context: u32,
    input: u32,
    /// Two pictures as the decoder will see them, used in turn: the
    /// last one is the reference of the next.
    recon: [u32; 2],
    coded: u32,
    size: (u32, u32),
    mbs: (u32, u32),
    fps: u32,
    bitrate: u32,
    rc: u32,
    profile_idc: u8,
    level: u8,
    gop: u32,
    /// Pictures since the last key one, and key pictures so far.
    since: u32,
    idr_id: u32,
    made: u32,
    last: Option<PictureH264>,
}

/// The smallest level (the standard's table A-1) whose picture size and
/// macroblock rate take `mbs` macroblocks `fps` times a second.
pub(crate) fn level(mbs: u32, fps: u32) -> u8 {
    const LEVELS: [(u8, u32, u32); 17] = [
        (10, 99, 1_485),
        (11, 396, 3_000),
        (12, 396, 6_000),
        (13, 396, 11_880),
        (21, 792, 19_800),
        (22, 1_620, 20_250),
        (30, 1_620, 40_500),
        (31, 3_600, 108_000),
        (32, 5_120, 216_000),
        (40, 8_192, 245_760),
        (42, 8_704, 522_240),
        (50, 22_080, 589_824),
        (51, 36_864, 983_040),
        (52, 36_864, 2_073_600),
        (60, 139_264, 4_177_920),
        (61, 139_264, 8_355_840),
        (62, 139_264, 16_711_680),
    ];
    let rate = mbs.saturating_mul(fps);
    (LEVELS.iter())
        .find(|(_, size, mbps)| mbs <= *size && rate <= *mbps)
        .map_or(62, |l| l.0)
}

/// The profile (VA-API's and `profile_idc`) and entry point to use:
/// High, else Main; the full-power encoder, else the low-power one.
fn pick(d: &Display) -> Option<(i32, u8, i32)> {
    for (profile, idc) in [(H264_HIGH, 100), (H264_MAIN, 77)] {
        let entries = d.entrypoints(profile);
        for entry in [ENC_SLICE, ENC_SLICE_LP] {
            if entries.contains(&entry) {
                return Some((profile, idc, entry));
            }
        }
    }
    None
}

impl Encoder {
    pub(crate) fn video(
        codec: Codec,
        width: u32,
        height: u32,
        fps: u32,
        bitrate: u32,
    ) -> Result<Self, String> {
        if codec != Codec::H264 {
            return Err("AV1 encoding isn't built for Linux yet".into());
        }
        let mut d = Display::open()?;
        let (profile, profile_idc, entry) =
            pick(&d).ok_or("the GPU's VA-API driver has no H.264 encoder")?;
        let formats = d.attribute(profile, entry, ATTRIB_RT_FORMAT).unwrap_or(0);
        if formats & YUV420 == 0 {
            return Err("the GPU's H.264 encoder takes no 4:2:0 pictures".into());
        }
        let have = d
            .attribute(profile, entry, ATTRIB_RATE_CONTROL)
            .unwrap_or(0);
        let rc = [RC_CBR, RC_VBR, RC_CQP]
            .into_iter()
            .find(|m| have & m != 0)
            .unwrap_or(0);
        let both = PACKED_SEQUENCE | PACKED_PICTURE;
        let packed = d
            .attribute(profile, entry, ATTRIB_PACKED_HEADERS)
            .unwrap_or(0)
            & both
            == both;
        let mut attribs = vec![ConfigAttrib {
            kind: ATTRIB_RT_FORMAT,
            value: YUV420,
        }];
        if rc != 0 {
            attribs.push(ConfigAttrib {
                kind: ATTRIB_RATE_CONTROL,
                value: rc,
            });
        }
        if packed {
            attribs.push(ConfigAttrib {
                kind: ATTRIB_PACKED_HEADERS,
                value: both,
            });
        }
        let config = d.config(profile, entry, &attribs)?;
        let mbs = (width.div_ceil(16), height.div_ceil(16));
        let (w, h) = (mbs.0 * 16, mbs.1 * 16);
        let surfaces = d.surfaces(w, h, 3)?;
        let context = d.context(config, w, h, &surfaces)?;
        let coded = d.coded_buffer(context, (w * h * 3 / 2) as usize + 65_536)?;
        let level = level(mbs.0 * mbs.1, fps);
        let header = match packed {
            true => write_sets(profile_idc, level, (width, height), fps),
            false => Vec::new(),
        };
        Ok(Encoder {
            header,
            d,
            context,
            input: surfaces[0],
            recon: [surfaces[1], surfaces[2]],
            coded,
            size: (width, height),
            mbs,
            fps,
            bitrate,
            rc,
            profile_idc,
            level,
            gop: 2 * fps,
            since: 0,
            idr_id: 0,
            made: 0,
            last: None,
        })
    }

    pub(crate) fn aac(_: u32, _: u32, _: u32) -> Result<Self, String> {
        Err("AAC encoding has no system encoder on Linux".into())
    }

    /// Encodes NV12 picture `nv12`, shown at `time`: its packet.
    pub(crate) fn push(&mut self, nv12: &[u8], time: i64, _: i64) -> Result<Vec<Out>, String> {
        if self.since == self.gop {
            self.since = 0;
        }
        let key = self.since == 0;
        let frame_num = self.since % (1 << LOG2_MAX_FRAME_NUM);
        let reference = if key { None } else { self.last };
        self.d.upload(self.input, nv12, self.size.0, self.size.1)?;
        let current = PictureH264 {
            picture_id: self.recon[(self.made % 2) as usize],
            frame_idx: frame_num,
            flags: 0,
            top_field_order_cnt: 2 * self.since as i32,
            bottom_field_order_cnt: 2 * self.since as i32,
            reserved: [0; 4],
        };
        if key {
            self.stream_params()?;
        }
        self.picture_params(current, reference, key, frame_num)?;
        self.d.picture(self.context, self.input)?;
        self.d.sync(self.input)?;
        let data = self.d.coded(self.coded)?;
        self.idr_id += u32::from(key);
        self.since += 1;
        self.made += 1;
        self.last = Some(PictureH264 {
            flags: SHORT_TERM,
            ..current
        });
        Ok(vec![Out { data, time, key }])
    }

    /// Nothing waits: each picture's packet comes from `push`.
    pub(crate) fn drain(&mut self) -> Result<Vec<Out>, String> {
        Ok(Vec::new())
    }

    /// The sequence's parameters, its rate control and its packed
    /// parameter sets, for a key picture.
    fn stream_params(&mut self) -> Result<(), String> {
        let ctx = self.context;
        let mut seq: EncSequence = zeroed();
        seq.level_idc = self.level;
        (seq.intra_period, seq.intra_idr_period, seq.ip_period) = (self.gop, self.gop, 1);
        seq.bits_per_second = self.bitrate;
        seq.max_num_ref_frames = 1;
        seq.picture_width_in_mbs = self.mbs.0 as u16;
        seq.picture_height_in_mbs = self.mbs.1 as u16;
        // chroma_format_idc 1, frame_mbs_only, direct_8x8_inference,
        // log2_max_frame_num_minus4, pic_order_cnt_type 2.
        seq.seq_fields = 1 | 1 << 2 | 1 << 5 | (LOG2_MAX_FRAME_NUM - 4) << 6 | 2 << 10;
        let (right, bottom) = (self.mbs.0 * 16 - self.size.0, self.mbs.1 * 16 - self.size.1);
        seq.frame_cropping_flag = u8::from(right + bottom > 0);
        (seq.frame_crop_right_offset, seq.frame_crop_bottom_offset) = (right / 2, bottom / 2);
        seq.vui_parameters_present_flag = 1;
        // Timing, bitstream restriction, motion vectors of 2^16 both
        // ways, a fixed frame rate, and over the picture's edges.
        seq.vui_fields = 1 << 1 | 1 << 2 | 16 << 3 | 16 << 8 | 1 << 13 | 1 << 15;
        (seq.num_units_in_tick, seq.time_scale) = (1, 2 * self.fps);
        self.d.param(ctx, ENC_SEQUENCE, &seq)?;
        if self.rc & (RC_CBR | RC_VBR) != 0 {
            let mut rate: MiscRateControl = zeroed();
            (rate.kind, rate.bits_per_second) = (MISC_RATE_CONTROL, self.bitrate);
            (rate.target_percentage, rate.window_size) = (100, 1000);
            self.d.param(ctx, MISC, &rate)?;
            let mut hrd: MiscPair = zeroed();
            (hrd.kind, hrd.first, hrd.second) = (MISC_HRD, self.bitrate / 4 * 3, self.bitrate);
            self.d.param(ctx, MISC, &hrd)?;
        }
        let mut frame_rate: MiscPair = zeroed();
        (frame_rate.kind, frame_rate.first) = (MISC_FRAME_RATE, self.fps);
        self.d.param(ctx, MISC, &frame_rate)?;
        if !self.header.is_empty() {
            let header = self.header.clone();
            let pps_at = (4..header.len().saturating_sub(4))
                .find(|&k| header[k..k + 5] == [0, 0, 0, 1, 0x68])
                .unwrap_or(header.len());
            let parts = [
                (PACKED_SEQUENCE_TYPE, &header[..pps_at]),
                (PACKED_PICTURE_TYPE, &header[pps_at..]),
            ];
            for (kind, bytes) in parts {
                let mut p: PackedHeader = zeroed();
                (p.kind, p.bit_length, p.has_emulation_bytes) = (kind, bytes.len() as u32 * 8, 1);
                self.d.param(ctx, PACKED_PARAMS, &p)?;
                self.d.data(ctx, PACKED_DATA, bytes)?;
            }
        }
        Ok(())
    }

    /// The picture's and its one slice's parameters.
    fn picture_params(
        &mut self,
        current: PictureH264,
        reference: Option<PictureH264>,
        key: bool,
        frame_num: u32,
    ) -> Result<(), String> {
        let ctx = self.context;
        let mut pic: EncPicture = zeroed();
        pic.curr_pic = current;
        pic.reference_frames = [PictureH264::NONE; 16];
        pic.reference_frames[0] = reference.unwrap_or(PictureH264::NONE);
        pic.coded_buf = self.coded;
        pic.frame_num = frame_num as u16;
        pic.pic_init_qp = 26;
        let (cabac, high) = (self.profile_idc != 66, self.profile_idc == 100);
        // idr_pic_flag, reference_pic_flag, entropy_coding_mode_flag,
        // transform_8x8_mode_flag, deblocking_filter_control_present_flag.
        pic.pic_fields =
            u32::from(key) | 1 << 1 | u32::from(cabac) << 3 | u32::from(high) << 8 | 1 << 9;
        self.d.param(ctx, ENC_PICTURE, &pic)?;
        let mut slice: EncSlice = zeroed();
        slice.num_macroblocks = self.mbs.0 * self.mbs.1;
        slice.macroblock_info = INVALID;
        slice.slice_type = if key { 2 } else { 0 };
        slice.idr_pic_id = self.idr_id as u16;
        slice.ref_pic_list0 = [PictureH264::NONE; 32];
        slice.ref_pic_list1 = [PictureH264::NONE; 32];
        slice.ref_pic_list0[0] = reference.unwrap_or(PictureH264::NONE);
        self.d.param(ctx, ENC_SLICE_PARAMS, &slice)
    }
}

#[cfg(test)]
mod tests {
    use super::level;

    #[test]
    fn levels_fit_the_picture_and_its_rate() {
        // 1,080 × 1,920 upright at 30: 68 × 120 macroblocks.
        assert_eq!(level(68 * 120, 30), 40);
        assert_eq!(level(68 * 120, 60), 42);
        assert_eq!(level(4 * 4, 30), 10);
        assert_eq!(level(40 * 23, 30), 30);
        assert_eq!(level(u32::MAX, 240), 62);
    }
}
