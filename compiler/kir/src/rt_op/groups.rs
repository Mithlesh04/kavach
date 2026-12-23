// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What each op is like: whether it changes its receiver or can fail,
//! and which runtime function carries it out.

use super::RtOp;

impl RtOp {
    /// Ops that change their first operand, a list, map, set or `Bytes`
    /// held in a variable, and give back the changed value.
    pub fn changes_receiver(self) -> bool {
        matches!(
            self,
            RtOp::ListPush
                | RtOp::ListSet
                | RtOp::ListSetPart
                | RtOp::ListTruncate
                | RtOp::ListSwap
                | RtOp::ListInsert
                | RtOp::ListRemove
                | RtOp::ListRemoveMany
                | RtOp::MapInsert
                | RtOp::MapRemove
                | RtOp::BytesWrite
                | RtOp::BytesPushVarint
                | RtOp::BytesPushSvarint
        )
    }

    /// A load or a store through a `Ptr` (spec 6.4), which the backends
    /// inline: `PtrRead(address)` or `PtrWrite(address, value)`.
    pub fn is_ptr_access(self) -> bool {
        matches!(
            self,
            RtOp::PtrRead | RtOp::PtrWrite | RtOp::PtrReadVolatile | RtOp::PtrWriteVolatile
        )
    }

    /// Ops that can fail (spec 14.3): only inside `LetResult`.
    pub fn can_fail(self) -> bool {
        matches!(
            self,
            RtOp::FsReadText
                | RtOp::EnvGet
                | RtOp::FileInfoStat
                | RtOp::FileInfoSetReadOnly
                | RtOp::FileInfoSetPermissions
                | RtOp::FileInfoRename
                | RtOp::FileInfoSymlink
                | RtOp::FileInfoCopy
                | RtOp::FileInfoRemoveAll
                | RtOp::FileInfoCopyAll
                | RtOp::FileInfoChown
                | RtOp::CryptoFails
                | RtOp::Base64Decode
                | RtOp::CompressDecode
                | RtOp::WindowOpen
                | RtOp::WindowPresent
                | RtOp::WindowMenu
                | RtOp::RunStart
                | RtOp::FsWriterOpen
                | RtOp::FsWriterWrite
                | RtOp::FsWriterFinish
                | RtOp::FsReaderOpen
                | RtOp::FsReaderRead
                | RtOp::FsReaderSize
                | RtOp::FsWatchOpen
                | RtOp::ImageDecode
                | RtOp::ImageFrames
                | RtOp::ImageDecodeFloat
                | RtOp::ImageDecode16
                | RtOp::ImageHeaderSize
                | RtOp::FontMetrics
                | RtOp::AudioStream
                | RtOp::AudioVoice
                | RtOp::CLibraryOpen
                | RtOp::CLibraryFind
                | RtOp::AppDir
                | RtOp::AppCrashReports
                | RtOp::RunOpen
                | RtOp::MachineNotify
                | RtOp::MachineTrayOpen
                | RtOp::AppSecretGet
                | RtOp::AppSecretSet
                | RtOp::AppSecretRemove
                | RtOp::DrawScreen
                | RtOp::DrawFrame
                | RtOp::DrawTexture
                | RtOp::DrawCompressed
                | RtOp::DrawCanvas
                | RtOp::DrawLimits
                | RtOp::AudioDecode
                | RtOp::AudioPlay
                | RtOp::AudioListen
                | RtOp::AudioRecord
                | RtOp::AudioUseOutput
                | RtOp::AudioOpusDecode
                | RtOp::AudioAacDecoder
                | RtOp::AudioAacDecode
                | RtOp::VideoEncoder
                | RtOp::VideoAacEncoder
                | RtOp::VideoEncode
                | RtOp::VideoAacEncode
                | RtOp::VideoFinish
                | RtOp::VideoDecoder
                | RtOp::VideoDecode
                | RtOp::VideoDecodeFinish
                | RtOp::VideoPicture
                | RtOp::ClipReadText
                | RtOp::ClipWriteText
                | RtOp::ClipReadImage
                | RtOp::ClipWriteImage
                | RtOp::ClipReadHtml
                | RtOp::ClipWriteHtml
                | RtOp::ClipReadFiles
                | RtOp::SerialOpen
                | RtOp::AgentAnswer
                | RtOp::AgentControl
                | RtOp::SerialRead
                | RtOp::SerialWrite
                | RtOp::FsWriteText
                | RtOp::FsAppendText
                | RtOp::FsList
                | RtOp::FsRemove
                | RtOp::FsCreateDir
                | RtOp::CliParse
                | RtOp::RegexNew
                | RtOp::RegexAdvanced
                | RtOp::JsonParse
                | RtOp::JsonDecode
                | RtOp::JsonDecodeValue
                | RtOp::JsonDecodeTexts
                | RtOp::JsonItems
                | RtOp::TaskWait
                | RtOp::TaskWaitFor
                | RtOp::FsReadBytes
                | RtOp::FsMap
                | RtOp::FsWriteBytes
                | RtOp::FsWriteDurable
                | RtOp::FsLines
                | RtOp::FsChunks
                | RtOp::ReaderTryNext
                | RtOp::NetListen
                | RtOp::NetConnect
                | RtOp::NetConnectTls
                | RtOp::NetStartTls
                | RtOp::NetAcceptTls
                | RtOp::NetListenTls
                | RtOp::NetBind
                | RtOp::NetSend
                | RtOp::NetReceive
                | RtOp::NetSendAll
                | RtOp::NetReceiveSome
                | RtOp::NetAccept
                | RtOp::NetRead
                | RtOp::NetWrite
                | RtOp::NetSendFile
                | RtOp::NetJoinMulticast
                | RtOp::NetLeaveMulticast
                | RtOp::NetKeepAlive
                | RtOp::NetConnectUnix
                | RtOp::NetListenUnix
                | RtOp::ChanTakeFor
                | RtOp::ChanPutFor
                | RtOp::AiAsk
                | RtOp::AiCount
                | RtOp::NetConnectQuic
                | RtOp::NetOpenStream
                | RtOp::NetWriteStream
                | RtOp::NetReadStream
                | RtOp::NetListenQuic
                | RtOp::NetAcceptStream
                | RtOp::ProcessRun
                | RtOp::AgentRun
                | RtOp::ListRoom
                | RtOp::StrRepeat
        )
    }

    /// The runtime function that carries out the op. Each feature group
    /// has its own, so a program that never uses one (regular
    /// expressions, JSON, the network, …) doesn't link its code
    /// (decision 0024).
    pub fn entry(self) -> &'static str {
        let name = format!("{self:?}");
        let group = |prefix: &str| name.starts_with(prefix);
        if group("Regex") {
            "kv_rt_regex"
        } else if group("Json") {
            "kv_rt_json"
        } else if group("Net") {
            "kv_rt_net"
        } else if group("Task") || group("Chan") {
            "kv_rt_tasks"
        } else if self == RtOp::AgentStart {
            // Its audit log needs the network crate; tasks need the rest.
            "kv_rt_agent_start"
        } else if group("Agent") {
            "kv_rt_agents"
        } else if group("Otlp") {
            "kv_rt_otlp"
        } else if group("Gpu") {
            "kv_rt_gpu"
        } else if group("Drop") {
            "kv_rt_drops"
        } else if group("Const") {
            "kv_rt_consts"
        } else if group("Random") {
            "kv_rt_random"
        } else if group("Log") {
            "kv_rt_log"
        } else if group("Journal") {
            "kv_rt_journal"
        } else if group("Zone") {
            "kv_rt_zone"
        } else if group("Crypto") {
            "kv_rt_crypto"
        } else if group("Base64") {
            "kv_rt_base64"
        } else if group("Input") {
            "kv_rt_input"
        } else if group("Audio") {
            "kv_rt_audio"
        } else if group("Video") {
            "kv_rt_video"
        } else if group("Text") {
            "kv_rt_text_methods"
        } else if group("Window") {
            "kv_rt_window"
        } else if group("Run") {
            "kv_rt_run"
        } else if group("Machine") {
            "kv_rt_machine"
        } else if group("Matrix") {
            "kv_rt_matrix"
        } else if group("AppDialog") {
            "kv_rt_dialog"
        } else if group("App") {
            "kv_rt_app"
        } else if group("Image") {
            "kv_rt_image"
        } else if group("Font") {
            "kv_rt_font"
        } else if group("CLibrary") {
            "kv_rt_clib"
        } else if group("FsWatch") {
            "kv_rt_watch"
        } else if group("FsWriter") || group("FsReader") {
            // Open files, written or read, by number (spec 14.3).
            "kv_rt_writers"
        } else if group("Exact") {
            "kv_rt_exact"
        } else if matches!(
            self,
            RtOp::ScopeSpan
                | RtOp::ScopeSeeded
                | RtOp::ScopeMark
                | RtOp::ScopeTraceId
                | RtOp::ScopeTraceparent
                | RtOp::ScopeRename
                | RtOp::ScopePlace
                | RtOp::ScopeProvide
                | RtOp::ScopeProvided
        ) {
            // Spans and seeds (spec 4.8): only programs with them link it.
            "kv_rt_scopes"
        } else if group("Draw") {
            "kv_rt_draw"
        } else if group("Compress") {
            "kv_rt_compress"
        } else if group("Normalize") {
            "kv_rt_normalize"
        } else if group("Clip") {
            "kv_rt_clipboard"
        } else if group("FileInfo") {
            "kv_rt_file_info"
        } else if group("Serial") {
            "kv_rt_serial"
        } else if group("Weak") {
            "kv_rt_weak"
        } else if group("View") || group("Builder") {
            // Text views and builders (spec 2.18).
            "kv_rt_views"
        } else if group("Process") {
            "kv_rt_process"
        } else if self == RtOp::CliVersion {
            "kv_rt_version"
        } else if self == RtOp::NanWatch {
            // Only a program built with the NaN watch links it (5.9).
            "kv_rt_nan"
        } else if self == RtOp::IntWhole {
            // Numbers with bits or a range (spec 2.1): only programs
            // with them link their checks.
            "kv_rt_whole"
        } else if matches!(self, RtOp::AiAsk | RtOp::AiSpent | RtOp::AiCount) {
            "kv_rt_ai"
        // The core's families (lists, maps, text, numbers), each apart: a
        // `push` that may grow its list links only the list's own ops, not
        // sorting and joining, and not the rest of the core.
        } else if matches!(
            self,
            RtOp::ListJoin
                | RtOp::ListSort
                | RtOp::ListSortBy
                | RtOp::ListSkip
                | RtOp::ListIndexOf
                | RtOp::ListMin
                | RtOp::ListMax
                | RtOp::ListMinBy
                | RtOp::ListMaxBy
        ) {
            "kv_rt_list_methods"
        } else if self == RtOp::ListRoom {
            "kv_rt_room"
        } else if group("List") || group("Ring") {
            "kv_rt_lists"
        } else if group("Map") || group("Set") || group("Shared") {
            "kv_rt_maps"
        } else if group("Str") && self != RtOp::StrBytes {
            "kv_rt_text"
        } else if ["Int", "Float", "Math", "Checked", "Wrapping", "Dec"]
            .iter()
            .any(|p| group(p))
        {
            "kv_rt_numbers"
        } else {
            "kv_rt"
        }
    }
}
