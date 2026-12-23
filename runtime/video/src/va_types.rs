// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The numbers and C structures of VA-API's headers (`va.h`,
//! `va_enc_h264.h`) that Kavach uses on Linux (decision 0331), laid out
//! as C lays them out. Bit fields are whole `u32`s, filled by shifting.
//! `va.rs` hands them to `libva`; nothing here is `unsafe`.

use std::ffi::c_void;

pub(crate) const SUCCESS: i32 = 0;

// `VAProfile` and `VAEntrypoint`.
pub(crate) const H264_MAIN: i32 = 6;
pub(crate) const H264_HIGH: i32 = 7;
pub(crate) const H264_CONSTRAINED_BASELINE: i32 = 13;
pub(crate) const VLD: i32 = 1;
pub(crate) const ENC_SLICE: i32 = 6;
pub(crate) const ENC_SLICE_LP: i32 = 8;

// `VAConfigAttribType` and their values.
pub(crate) const ATTRIB_RT_FORMAT: i32 = 0;
pub(crate) const ATTRIB_RATE_CONTROL: i32 = 5;
pub(crate) const ATTRIB_PACKED_HEADERS: i32 = 10;
pub(crate) const NOT_SUPPORTED: u32 = 0x8000_0000;
pub(crate) const YUV420: u32 = 1;
pub(crate) const RC_CBR: u32 = 0x2;
pub(crate) const RC_VBR: u32 = 0x4;
pub(crate) const RC_CQP: u32 = 0x10;
pub(crate) const PACKED_SEQUENCE: u32 = 0x1;
pub(crate) const PACKED_PICTURE: u32 = 0x2;

// `VABufferType`.
pub(crate) const PICTURE_PARAMS: i32 = 0;
pub(crate) const IQ_MATRIX: i32 = 1;
pub(crate) const SLICE_PARAMS: i32 = 4;
pub(crate) const SLICE_DATA: i32 = 5;
pub(crate) const CODED: i32 = 21;
pub(crate) const ENC_SEQUENCE: i32 = 22;
pub(crate) const ENC_PICTURE: i32 = 23;
pub(crate) const ENC_SLICE_PARAMS: i32 = 24;
pub(crate) const PACKED_PARAMS: i32 = 25;
pub(crate) const PACKED_DATA: i32 = 26;
pub(crate) const MISC: i32 = 27;

// `VAEncPackedHeaderType` and `VAEncMiscParameterType`.
pub(crate) const PACKED_SEQUENCE_TYPE: u32 = 1;
pub(crate) const PACKED_PICTURE_TYPE: u32 = 2;
pub(crate) const MISC_FRAME_RATE: u32 = 0;
pub(crate) const MISC_RATE_CONTROL: u32 = 1;
pub(crate) const MISC_HRD: u32 = 5;

/// `VA_INVALID_ID`, and `VAPictureH264`'s flags.
pub(crate) const INVALID: u32 = 0xffff_ffff;
pub(crate) const PICTURE_INVALID: u32 = 0x1;
pub(crate) const SHORT_TERM: u32 = 0x8;
pub(crate) const LONG_TERM: u32 = 0x10;

pub(crate) const FOURCC_NV12: u32 = u32::from_le_bytes(*b"NV12");

/// A C structure of integers only, so all-zero bytes are one of its
/// values and `libva` may read it as bytes (`va::zeroed`, `va::Display::param`).
pub(crate) trait Plain: Copy {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct ConfigAttrib {
    pub kind: i32,
    pub value: u32,
}

/// `VAPictureH264`.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) struct PictureH264 {
    pub picture_id: u32,
    pub frame_idx: u32,
    pub flags: u32,
    pub top_field_order_cnt: i32,
    pub bottom_field_order_cnt: i32,
    pub reserved: [u32; 4],
}

impl PictureH264 {
    /// No picture: what fills the lists past their pictures.
    pub(crate) const NONE: PictureH264 = PictureH264 {
        picture_id: INVALID,
        frame_idx: 0,
        flags: PICTURE_INVALID,
        top_field_order_cnt: 0,
        bottom_field_order_cnt: 0,
        reserved: [0; 4],
    };
}

/// `VAPictureParameterBufferH264`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct DecPicture {
    pub curr_pic: PictureH264,
    pub reference_frames: [PictureH264; 16],
    pub picture_width_in_mbs_minus1: u16,
    pub picture_height_in_mbs_minus1: u16,
    pub bit_depth_luma_minus8: u8,
    pub bit_depth_chroma_minus8: u8,
    pub num_ref_frames: u8,
    pub seq_fields: u32,
    pub num_slice_groups_minus1: u8,
    pub slice_group_map_type: u8,
    pub slice_group_change_rate_minus1: u16,
    pub pic_init_qp_minus26: i8,
    pub pic_init_qs_minus26: i8,
    pub chroma_qp_index_offset: i8,
    pub second_chroma_qp_index_offset: i8,
    pub pic_fields: u32,
    pub frame_num: u16,
    pub reserved: [u32; 8],
}

/// `VAIQMatrixBufferH264`, its lists in raster order.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct IqMatrix {
    pub scaling_list_4x4: [[u8; 16]; 6],
    pub scaling_list_8x8: [[u8; 64]; 2],
    pub reserved: [u32; 4],
}

/// One list's prediction weights, as `VASliceParameterBufferH264` and
/// `VAEncSliceParameterBufferH264` keep them.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Weights {
    pub luma_flag: u8,
    pub luma_weight: [i16; 32],
    pub luma_offset: [i16; 32],
    pub chroma_flag: u8,
    pub chroma_weight: [[i16; 2]; 32],
    pub chroma_offset: [[i16; 2]; 32],
}

/// `VASliceParameterBufferH264`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct DecSlice {
    pub slice_data_size: u32,
    pub slice_data_offset: u32,
    pub slice_data_flag: u32,
    pub slice_data_bit_offset: u16,
    pub first_mb_in_slice: u16,
    pub slice_type: u8,
    pub direct_spatial_mv_pred_flag: u8,
    pub num_ref_idx_l0_active_minus1: u8,
    pub num_ref_idx_l1_active_minus1: u8,
    pub cabac_init_idc: u8,
    pub slice_qp_delta: i8,
    pub disable_deblocking_filter_idc: u8,
    pub slice_alpha_c0_offset_div2: i8,
    pub slice_beta_offset_div2: i8,
    pub ref_pic_list0: [PictureH264; 32],
    pub ref_pic_list1: [PictureH264; 32],
    pub luma_log2_weight_denom: u8,
    pub chroma_log2_weight_denom: u8,
    pub weights: [Weights; 2],
    pub reserved: [u32; 4],
}

/// `VAEncSequenceParameterBufferH264`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct EncSequence {
    pub seq_parameter_set_id: u8,
    pub level_idc: u8,
    pub intra_period: u32,
    pub intra_idr_period: u32,
    pub ip_period: u32,
    pub bits_per_second: u32,
    pub max_num_ref_frames: u32,
    pub picture_width_in_mbs: u16,
    pub picture_height_in_mbs: u16,
    pub seq_fields: u32,
    pub bit_depth_luma_minus8: u8,
    pub bit_depth_chroma_minus8: u8,
    pub num_ref_frames_in_pic_order_cnt_cycle: u8,
    pub offset_for_non_ref_pic: i32,
    pub offset_for_top_to_bottom_field: i32,
    pub offset_for_ref_frame: [i32; 256],
    pub frame_cropping_flag: u8,
    pub frame_crop_left_offset: u32,
    pub frame_crop_right_offset: u32,
    pub frame_crop_top_offset: u32,
    pub frame_crop_bottom_offset: u32,
    pub vui_parameters_present_flag: u8,
    pub vui_fields: u32,
    pub aspect_ratio_idc: u8,
    pub sar_width: u32,
    pub sar_height: u32,
    pub num_units_in_tick: u32,
    pub time_scale: u32,
    pub reserved: [u32; 4],
}

/// `VAEncPictureParameterBufferH264`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct EncPicture {
    pub curr_pic: PictureH264,
    pub reference_frames: [PictureH264; 16],
    pub coded_buf: u32,
    pub pic_parameter_set_id: u8,
    pub seq_parameter_set_id: u8,
    pub last_picture: u8,
    pub frame_num: u16,
    pub pic_init_qp: u8,
    pub num_ref_idx_l0_active_minus1: u8,
    pub num_ref_idx_l1_active_minus1: u8,
    pub chroma_qp_index_offset: i8,
    pub second_chroma_qp_index_offset: i8,
    pub pic_fields: u32,
    pub reserved: [u32; 4],
}

/// `VAEncSliceParameterBufferH264`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct EncSlice {
    pub macroblock_address: u32,
    pub num_macroblocks: u32,
    pub macroblock_info: u32,
    pub slice_type: u8,
    pub pic_parameter_set_id: u8,
    pub idr_pic_id: u16,
    pub pic_order_cnt_lsb: u16,
    pub delta_pic_order_cnt_bottom: i32,
    pub delta_pic_order_cnt: [i32; 2],
    pub direct_spatial_mv_pred_flag: u8,
    pub num_ref_idx_active_override_flag: u8,
    pub num_ref_idx_l0_active_minus1: u8,
    pub num_ref_idx_l1_active_minus1: u8,
    pub ref_pic_list0: [PictureH264; 32],
    pub ref_pic_list1: [PictureH264; 32],
    pub luma_log2_weight_denom: u8,
    pub chroma_log2_weight_denom: u8,
    pub weights: [Weights; 2],
    pub cabac_init_idc: u8,
    pub slice_qp_delta: i8,
    pub disable_deblocking_filter_idc: u8,
    pub slice_alpha_c0_offset_div2: i8,
    pub slice_beta_offset_div2: i8,
    pub reserved: [u32; 4],
}

/// `VAEncPackedHeaderParameterBuffer`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct PackedHeader {
    pub kind: u32,
    pub bit_length: u32,
    pub has_emulation_bytes: u8,
    pub reserved: [u32; 4],
}

/// `VAEncMiscParameterBuffer` holding `VAEncMiscParameterRateControl`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct MiscRateControl {
    pub kind: u32,
    pub bits_per_second: u32,
    pub target_percentage: u32,
    pub window_size: u32,
    pub initial_qp: u32,
    pub min_qp: u32,
    pub basic_unit_size: u32,
    pub rc_flags: u32,
    pub icq_quality_factor: u32,
    pub max_qp: u32,
    pub quality_factor: u32,
    pub target_frame_size: u32,
    pub reserved: [u32; 4],
}

/// `VAEncMiscParameterBuffer` holding `VAEncMiscParameterFrameRate`, or
/// `VAEncMiscParameterHRD` (`first` the buffer's fullness, `second` its size).
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct MiscPair {
    pub kind: u32,
    pub first: u32,
    pub second: u32,
    pub reserved: [u32; 4],
}

/// `VAImageFormat`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct ImageFormat {
    pub fourcc: u32,
    pub byte_order: u32,
    pub bits_per_pixel: u32,
    pub depth: u32,
    pub red_mask: u32,
    pub green_mask: u32,
    pub blue_mask: u32,
    pub alpha_mask: u32,
    pub reserved: [u32; 4],
}

/// `VAImage`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Image {
    pub image_id: u32,
    pub format: ImageFormat,
    pub buf: u32,
    pub width: u16,
    pub height: u16,
    pub data_size: u32,
    pub num_planes: u32,
    pub pitches: [u32; 3],
    pub offsets: [u32; 3],
    pub num_palette_entries: i32,
    pub entry_bytes: i32,
    pub component_order: [i8; 4],
    pub reserved: [u32; 4],
}

/// `VACodedBufferSegment`: one piece of an encoded picture.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct CodedSegment {
    pub size: u32,
    pub bit_offset: u32,
    pub status: u32,
    pub reserved_word: u32,
    pub buf: *mut c_void,
    pub next: *mut c_void,
    pub reserved: [u32; 4],
}

impl Plain for ConfigAttrib {}
impl Plain for DecPicture {}
impl Plain for IqMatrix {}
impl Plain for DecSlice {}
impl Plain for EncSequence {}
impl Plain for EncPicture {}
impl Plain for EncSlice {}
impl Plain for PackedHeader {}
impl Plain for MiscRateControl {}
impl Plain for MiscPair {}
impl Plain for ImageFormat {}
impl Plain for Image {}
