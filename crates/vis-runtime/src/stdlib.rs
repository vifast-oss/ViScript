// SPDX-License-Identifier: MIT OR Apache-2.0
//! **`std.*` lõi** (ST-26): ngữ nghĩa dùng **chung** cho interp và VM (VD-55) — một hiện thực duy nhất.
//!
//! Tên đầy đủ có tiền tố module (`str.split`, `list.sort`, `time.now_ms`) — `tyck` kiểm chữ ký theo
//! [`vis_hir::stdlib`], tầng này kiểm **kiểu lúc chạy** (sai ⇒ `VS0501` nêu hàm + kiểu nhận được).
//!
//! Mọi hàm **thuần** trừ `std.time.*` (đọc đồng hồ trong Rust, **không** thêm method vào [`Host`]);
//! `std.fs` **không** ở đây (ST-27), `std.json.decode` **chưa** có (VS1b — `VS0301` ở tầng hạ).

use std::sync::OnceLock;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use vis_diag::COMMAND_CODES;
use vis_syntax::Span;

use crate::builtin::Host;
use crate::rt::ReactorOp;
use vis_core::trap::{Abort, Trap, R};
use vis_core::value::Value;
use vis_hir::stdlib::StdId;

pub(crate) mod blake3;
mod dispatch;
mod fs_net;
pub(crate) mod helper;
mod http_multipart;
mod http_server;
mod http_sse;
mod list;
mod path;
mod sqlite;
mod str;
pub(crate) use fs_net::fs::{
    fsbytes, fscanonicalize, fscurrentdir, fsissymlink, fsmkdirall, fsreadlink,
};
pub(crate) use helper::{
    bisect, chuan_hoa_chi_so, chung, flatten, indexof, MAX_BYTES, MAX_LIST_ELEMS, MAX_STR_BYTES,
};
pub(crate) use list::math::{listchunksexact, listcontains, listmath, listmean, liststdev};
pub(crate) use list::stats::{listmedian, listminmaxfloat, listsumfloat, mapcontainskey};
pub(crate) use path::dispatch as path_d;
pub(crate) use sqlite::explain::{sqlite_explain, sqliteschemaver, sqlitetables, sqliteuserver};
pub(crate) use sqlite::index::sqliteidxcols;
pub(crate) use sqlite::introspect::{sqlitedblist, sqliteexists, sqliteidx};
pub(crate) use sqlite::pragma::{sqliteappid, sqlitecols, sqlitedataver};
pub(crate) use sqlite::schema::{sqliteidxexists, sqlitejournal, sqlitepk, sqliteschema};
pub(crate) use str::chars::{ghep as strfromchars, tach as strchars};
pub(crate) use str::escape as stresc;
pub(crate) use str::parse::{
    parsebool as strparsebool, strlen, strmatches, strpad, strparse, strparsefloat,
    tofixed as strtofixed,
};
pub(crate) use str::replace::{strreplace, strreplacelast, strreplacen, strrsplit, strrsplitonce};
pub(crate) use str::scan::{strascii, strasciipreds, strcharat, strfind, strisblank};
pub(crate) use str::split::{strsplitincl, strsplitn, strsplitonce};
pub(crate) use str::trim::{strsplitterm, strstrip, strtitle, strtrim};

pub(crate) use chung::DAU_QUYEN;
use chung::{
    ban_do, chuoi, danh_sach, duong, err_std, hop_nhat_fs_ten, khong_host, kiem_by_id, kiem_quyen,
    loi, loi_dich, rowset, so, ten_kieu,
};
pub(crate) use vis_core::reactor::{
    frame_net_set_write, frame_net_take_write, frame_net_write_timeout, FRAME_NET_CONNECT,
    FRAME_NET_WRITE,
};
use vis_core::reactor::{frame_unit_result, gioi_han_net_read};

// ===========================================================================
// ST-277 / VD-256 — connect/write nonblocking trên ĐƯỜNG FRAME TEST (chỉ test).
//
// `rt.rs`/trait `FrameReactorBackend` KHÔNG đổi (zero-dep, cross-platform). Adapter
// thật nằm trong integration test Linux; core chỉ cần (a) ghi dữ liệu `net.write` vào
// một kênh chung và (b) đi qua `frame_reactor_poll_io(ReactorOp::Read, ...)` với handle
// được mã hoá `N:<addr>` / `W:<tay>`. Adapter đọc kênh này, tự làm nonblocking
// connect (kiểm tra SO_ERROR khi readiness) và partial write (lưu offset). Mọi cơ chế
// deadline/token/generation/cleanup đã có trong `frame_real_poll` được TÁI DÙNG nguyên
// văn — không helper mới trong `rt.rs`. Runtime mặc định (`frame.enabled == false`)
// và API ngôn ngữ (`net.connect`/`net.write`, chữ ký, giá trị trả) không đổi.
// ===========================================================================

// **VD-241 pre-merge §1 (2026-11-19)**: `DAU_LOI_GOI` (VS0501) **đã bị bỏ** — mọi lỗi host
// (handle giả/đã đóng/sai loại, SQL quá dài, params thiếu/thừa/quá, vượt rows/bytes/connections,
// timeout, authorizer/policy từ chối, lỗi SQLite…) đều là **lỗi dữ liệu/runtime** ⇒ `Result.Err`
// (`Err(Error)`), KHÔNG trap `VS0501`. Chỉ còn **hai** lớp ngoài `Result`: (a) lỗi tĩnh/checker-time
// (sai kiểu/sai arity — tầng `kiem`, không đổi phạm vi), (b) bất biến nội bộ bị phá (bug nội bộ —
// cơ chế chẩn đoán nội bộ hiện hành). Lỗi data **không** mang dấu prefix — cùng mẫu `DAU_QUYEN`
// (lọc bằng `strip_prefix`), khác ở chỗ **không** cần dấu: mọi `Err` host không có `DAU_QUYEN`
// ⇒ `Err(Error)` dữ liệu.

/// Gọi một hàm `std.*` theo tên đầy đủ.
pub fn call(host: &mut dyn Host, name: &str, args: Vec<Value>, span: Span) -> R<Value> {
    // **ST-313b (VD-289)** — dispatch O(1): tên → `StdId` một lần, rồi match enum.
    // **ST-420a (VD-503)**: giữ đúng thứ tự/thông điệp cũ, nhưng kiểm chữ ký qua
    // [`kiem_by_id`] (O(1)) thay vì quét tuyến tính `FUNCS` theo tên.
    let Some(id) = StdId::from_name(name) else {
        return Err(loi(
            format!("hàm `std/{name}` không có trong bảng chữ ký"),
            span,
        ));
    };
    kiem_by_id(id, &args, span)?;
    call_by_id(host, id, args, span)
}

/// Dispatch theo `StdId` — `match` vét cạn, O(1) (không so chuỗi trong từng nhánh).
///
/// **ST-316a F5**: `args` nhận **sở hữu** (đã là vậy từ trước) — `std.map.remove`/`merge`/`insert` dùng
/// quyền sở hữu đó để sửa map tại chỗ khi không chia sẻ (`Rc::make_mut`), không dựng lại map.
/// **ST-325a**: thân các nhánh `std.*` chuyển sang `dispatch/*.rs`;
/// router này vẫn **vét cạn compile-time** (không `_ =>`) — thêm `StdId` ⇒ rustc bắt sửa ở đây.
/// **ST-420a (VD-503)**: mọi hàm chỉ đọc đối số đi `call_by_id_slice` trên lát mượn
/// (0 `Vec` trung gian); chỉ `map.remove`/`merge`/`insert` cần quyền sở hữu.
pub fn call_by_id(host: &mut dyn Host, id: StdId, mut args: Vec<Value>, span: Span) -> R<Value> {
    match id {
        StdId::MapRemove | StdId::MapMerge | StdId::MapInsert => {
            dispatch::map::goi_so_huu(id, &mut args, span)
        }
        _ => call_by_id_slice(host, id, &args, span),
    }
}

/// **ST-420a (VD-503)** — `true` nếu hàm `std.*` chỉ **đọc** đối số, nên gọi được trên lát
/// `&[Value]` không cấp phát `Vec`. Chỉ `map.remove`/`map.merge` cần quyền sở hữu.
pub fn std_can_slice(id: StdId) -> bool {
    !matches!(id, StdId::MapRemove | StdId::MapMerge | StdId::MapInsert)
}

/// **ST-420a (VD-503)** — gọi hàm `std.*` chỉ-đọc trên lát đối số **mượn** (0 alloc `Vec`);
/// vẫn kiểm chữ ký O(1) như [`call_std_checked`]. `map.remove`/`merge`/`insert` **không** đi đường này.
pub fn call_std_slice(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    if !std_can_slice(id) {
        return Err(loi(
            format!(
                "`std/{}` cần quyền sở hữu đối số, không gọi qua lát mượn",
                id.as_str()
            ),
            span,
        ));
    }
    kiem_by_id(id, args, span)?;
    call_by_id_slice(host, id, args, span)
}

#[rustfmt::skip]
fn call_by_id_slice(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    match id {
        StdId::StrSplit | StdId::StrSplitOnce | StdId::StrRsplitOnce
        | StdId::StrSplitInclusive | StdId::StrSplitTerminator
        | StdId::StrSplitn | StdId::StrRsplit | StdId::StrLines
        | StdId::StrSplitWhitespace | StdId::StrJoin | StdId::StrTrim
        | StdId::StrUpper | StdId::StrLower | StdId::StrTitle
        | StdId::StrStartsWith | StdId::StrEndsWith | StdId::StrContains
        | StdId::StrFind | StdId::StrRfind | StdId::StrCount
        | StdId::StrMatches | StdId::StrStripPrefix | StdId::StrStripSuffix
        | StdId::StrRepeat | StdId::StrReplace | StdId::StrReplaceFirst
        | StdId::StrReplaceLast | StdId::StrReplaceN | StdId::StrTrimStart
        | StdId::StrTrimEnd | StdId::StrTrimMatches
        | StdId::StrTrimStartMatches | StdId::StrTrimEndMatches
        | StdId::StrPadLeft | StdId::StrPadRight | StdId::StrCenter
        | StdId::StrParseInt | StdId::StrParseFloat | StdId::StrByteLen
        | StdId::StrCharCount | StdId::StrCharAt | StdId::StrSlice | StdId::StrIsEmpty
        | StdId::StrIsAscii | StdId::StrIsAsciiDigit
        | StdId::StrIsAsciiAlphabetic | StdId::StrIsAsciiAlphanumeric
        | StdId::StrIsAsciiWhitespace | StdId::StrIsBlank
        | StdId::StrIsAlphabetic
        | StdId::StrParseBool | StdId::StrToFixed
        | StdId::StrChars | StdId::StrFromChars | StdId::StrReverse
        | StdId::StrRemovePrefix | StdId::StrRemoveSuffix | StdId::StrParseIntOr
        | StdId::StrParseFloatOr | StdId::StrParseBoolOr | StdId::StrEscapeHtml => {
            dispatch::str::goi(id, args, span)
        }
        StdId::SemverIsValid | StdId::SemverCompare => dispatch::semver::goi(id, args, span),
        StdId::HashCrc32 => dispatch::hash::goi(id, args, span),
        StdId::ListIsEmpty | StdId::ListSort | StdId::ListSortBy
        | StdId::ListReverse | StdId::ListUnique | StdId::ListDedup | StdId::ListConcat
        | StdId::ListFlatten | StdId::ListChunk | StdId::ListChunksExact
        | StdId::ListWindows | StdId::ListIndexOf | StdId::ListLastIndexOf
        | StdId::ListContains | StdId::ListBinarySearch | StdId::ListTake
        | StdId::ListSlice | StdId::ListDrop | StdId::ListZip | StdId::ListMin | StdId::ListMax
        | StdId::ListSum | StdId::ListProduct | StdId::ListMean
        | StdId::ListMedian | StdId::ListSumFloat | StdId::ListMinFloat
        | StdId::ListMaxFloat | StdId::ListFrequency | StdId::ListGroupBy
        | StdId::ListPartition | StdId::ListSortDesc | StdId::ListSortByDesc
        | StdId::ListReduce | StdId::ListFirst | StdId::ListLast
        | StdId::ListFind | StdId::ListPosition | StdId::ListAny | StdId::ListAll
        | StdId::ListStdev | StdId::ListCount | StdId::ListTakeWhile
        | StdId::ListDropWhile | StdId::ListMinBy | StdId::ListMaxBy
        | StdId::ListRemoveAt | StdId::ListSumBy | StdId::ListInsert | StdId::ListTakeLast
        | StdId::ListDropLast | StdId::ListSplitAt | StdId::ListRepeat | StdId::ListMinMax
        | StdId::ListGetOr => {
            dispatch::list::goi(host, id, args, span)
        }
        StdId::MapIsEmpty | StdId::MapContainsKey | StdId::MapKeys
        | StdId::MapValues | StdId::MapGetOr | StdId::MapInvert | StdId::MapFilter
        | StdId::MapGet | StdId::MapKeysSorted | StdId::MapFromEntries | StdId::MapValuesSorted => {
            dispatch::map::goi(host, id, args, span)
        }
        // `map.remove`/`merge`/`insert` cần sở hữu — không bao giờ tới đây (xem [`call_by_id`]).
        StdId::MapRemove | StdId::MapMerge | StdId::MapInsert => {
            unreachable!("map.remove/map.merge/map.insert phải đi `dispatch::map::goi_so_huu`")
        }
        // **ST-314a (VD-290)**: `StdId` đi thẳng vào dispatch con — không còn `starts_with`
        // chuỗi; thêm biến thể mới mà quên route ⇒ **lỗi biên dịch** (match vét cạn).
        id @ (StdId::PathAncestors
        | StdId::PathBasename
        | StdId::PathComponents
        | StdId::PathDirname
        | StdId::PathExt
        | StdId::PathIsAbsolute
        | StdId::PathIsRelative
        | StdId::PathJoin
        | StdId::PathJoinAll
        | StdId::PathNormalize
        | StdId::PathRelative
        | StdId::PathStem
        | StdId::PathStripPrefix
        | StdId::PathWithExtension
        | StdId::PathWithFileName
        | StdId::PathWithStem) => path_d::goi(id, args, span),
        id @ (StdId::TimeInstantNow
        | StdId::TimeInstantFromMs
        | StdId::TimeInstantMs
        | StdId::TimeInstantAddMs
        | StdId::TimeInstantDiffMs
        | StdId::TimeInstantFormatUtc
        | StdId::TimeDateTimeNow
        | StdId::TimeDateTimeFromMs
        | StdId::TimeDateTimeParse
        | StdId::TimeDateTimeFormat
        | StdId::TimeDateTimeInstant
        | StdId::TimeDateTimeMs
        | StdId::TimeDateTimeOffset
        | StdId::TimeDateTimePlain
        | StdId::TimeDateTimeAddMs
        | StdId::TimeDateTimeWeekday
        | StdId::TimeZoneParse
        | StdId::TimeZoneUtc
        | StdId::TimeZoneFixed
        | StdId::TimeZoneName
        | StdId::TimeZoneIsFixed
        | StdId::TimeZoneOffsetAt
        | StdId::TimeInZone
        | StdId::TimeZonedFromMs
        | StdId::TimeZonedFromPlain
        | StdId::TimeZonedInstant
        | StdId::TimeZonedMs
        | StdId::TimeZonedZone
        | StdId::TimeZonedOffset
        | StdId::TimeZonedFormat
        | StdId::TimeZonedPlain
        | StdId::TimeZonedDateTime
        | StdId::TimeZonedWithZone
        | StdId::TimeZonedAddMs
        | StdId::TimeZonedStartOfDay
        | StdId::TimeDate
        | StdId::TimeDateParse
        | StdId::TimeDateYear
        | StdId::TimeDateMonth
        | StdId::TimeDateDay
        | StdId::TimeDateWeekday
        | StdId::TimeDateFormat
        | StdId::TimeDateAddDays
        | StdId::TimeDateDiffDays
        | StdId::TimePlainTime
        | StdId::TimePlainTimeParse
        | StdId::TimePlainTimeHour
        | StdId::TimePlainTimeMinute
        | StdId::TimePlainTimeSecond
        | StdId::TimePlainTimeMs
        | StdId::TimePlainTimeFormat
        | StdId::TimePlainTimeAddMs
        | StdId::TimePlainDateTime
        | StdId::TimePlainDateTimeParts
        | StdId::TimePlainDateTimeParse
        | StdId::TimePlainDateTimeDate
        | StdId::TimePlainDateTimeTime
        | StdId::TimePlainDateTimeWeekday
        | StdId::TimePlainDateTimeFormat
        | StdId::TimePlainDateTimeAddMs
        | StdId::TimePlainDateTimeAtOffset
        | StdId::TimePlainDateTimeMs
        | StdId::TimePlainDateTimeFromMs) => dispatch::time_types::goi(id, args, span),
        StdId::TimeNowMs | StdId::TimeMonotonicMs | StdId::TimeMonotonicNs | StdId::TimeFormatUtc | StdId::TimeFormat
        | StdId::TimeParseUtc | StdId::TimeFromUtc | StdId::TimeParseWith | StdId::TimeParseDuration
        | StdId::TimeFormatDuration | StdId::TimeWeekday | StdId::TimeAddDays
        | StdId::TimeParts | StdId::TimeParseRfc3339 | StdId::TimeFormatRfc3339
        | StdId::TimeFormatRfc3339Offset | StdId::TimeAddMs | StdId::TimeStartOfDay
        | StdId::TimeNowRfc3339 | StdId::TimeZoneOffset | StdId::TimeFormatRfc3339Zone
        | StdId::JsonEncode | StdId::JsonEncodePretty
        | StdId::JsonDecode | StdId::JsonDecodeLines | StdId::JsonEncodeLines => {
            dispatch::time_json::goi(id, args, span)
        }
        StdId::TimeSleepMs => dispatch::time_sleep::goi(host, id, args, span),
        StdId::HttpResp
        | StdId::HttpRespBytes
        | StdId::HttpJson
        | StdId::HttpServe
        | StdId::HttpServeOnce
        | StdId::HttpSse => {
            http_server::goi(host, id, args, span)
        }
        StdId::HttpParseMultipart
        | StdId::HttpParseMultipartBytes
        | StdId::HttpMultipartEncode => http_multipart::goi(host, id, args, span),
        StdId::UrlEncode
        | StdId::UrlDecode
        | StdId::UrlParse
        | StdId::UrlJoin
        | StdId::UrlParseQuery
        | StdId::UrlBuildQuery => {
            dispatch::url::goi(id, args, span)
        }
        StdId::CsvParse
        | StdId::CsvEncode
        | StdId::CsvParseWith
        | StdId::CsvEncodeWith
        | StdId::CsvColumnIndex
        | StdId::CsvRecords
        | StdId::CsvEncodeRecords
        | StdId::CsvColumn => {
            dispatch::csv::goi(id, args, span)
        }
        StdId::FsReadLinesStream | StdId::CsvStream | StdId::JsonDecodeLinesStream => {
            dispatch::stream_io::goi(host, id, args, span)
        }
        id @ (StdId::TermSupportsColor
        | StdId::TermPaint
        | StdId::TermTable
        | StdId::TermWidth) => dispatch::term::goi(host, id, args, span),
        id @ (StdId::ProcRun
        | StdId::ProcRunWith
        | StdId::ProcRunOut | StdId::ProcSpawn | StdId::ProcSpawnWith
        | StdId::ProcRunWithOut
        | StdId::ProcPid
        | StdId::ProcExit) => dispatch::proc::goi(host, id, args, span),
        StdId::RegexIsValid
        | StdId::RegexEscape
        | StdId::RegexIsMatch
        | StdId::RegexFind
        | StdId::RegexFindAll
        | StdId::RegexReplaceFirst
        | StdId::RegexReplaceAll
        | StdId::RegexSplit
        | StdId::RegexCaptures
        | StdId::RegexCapturesAll | StdId::RegexGroup => dispatch::regex::goi(id, args, span),
        StdId::FsRead | StdId::FsWrite | StdId::FsExists | StdId::FsList
        | StdId::FsReadLines | StdId::FsAppend | StdId::FsMkdir
        | StdId::FsMkdirAll | StdId::FsRemove | StdId::FsCopy
        | StdId::FsCurrentDir | StdId::FsRename | StdId::FsReplace | StdId::FsWalk
        | StdId::FsGlob | StdId::FsSize | StdId::FsModified | StdId::FsIsFile | StdId::FsIsDir
        | StdId::FsIsSymlink | StdId::FsReadLink | StdId::FsCanonicalize
        | StdId::FsReadBytes | StdId::FsWriteBytes | StdId::FsReadRaw | StdId::FsWriteRaw
        | StdId::FsTempDir | StdId::FsTempFile
        | StdId::FsRemoveDir
        | StdId::FsRemoveAll | StdId::FsReadJson
        | StdId::FsWriteJson | StdId::FsWriteLines | StdId::FsCopyAll | StdId::NetConnect
        | StdId::NetConnectTimeout | StdId::NetRead | StdId::NetWrite
        | StdId::NetClose | StdId::NetListen | StdId::NetLocalAddr
        | StdId::NetAccept | StdId::NetAcceptTimeout | StdId::NetCloseListen
        | StdId::NetUdpBind | StdId::NetUdpLocalAddr | StdId::NetUdpSendTo
        | StdId::NetUdpRecvFrom | StdId::NetUdpClose | StdId::NetResolve
        | StdId::HttpGet | StdId::HttpGetTimeout | StdId::HttpGetBytes | StdId::HttpGetBytesTimeout
        | StdId::HttpGetRespBytes | StdId::HttpGetRespBytesTimeout
        | StdId::HttpGetRespBytesRedirect | StdId::HttpGetRespBytesRedirectTimeout
        | StdId::HttpGetJson | StdId::HttpGetJsonTimeout | StdId::HttpHead
        | StdId::HttpHeadTimeout | StdId::HttpGetResp | StdId::HttpGetRespTimeout
        | StdId::HttpRequest | StdId::HttpRequestTimeout
        | StdId::HttpRequestBytes | StdId::HttpRequestBytesTimeout | StdId::HttpPost
        | StdId::HttpPostJson | StdId::HttpPut | StdId::HttpPatch
        | StdId::HttpDelete => dispatch::fsnet::goi(host, id, args, span),
        StdId::SqliteOpen | StdId::SqliteOpenWith | StdId::SqliteClose
        | StdId::SqliteExecute | StdId::SqliteExecuteBatch
        | StdId::SqliteQuery | StdId::SqliteQueryOne | StdId::SqliteExplain
        | StdId::SqliteLastInsertRowid | StdId::SqliteChanges
        | StdId::SqliteBegin | StdId::SqliteCommit | StdId::SqliteRollback
        | StdId::SqliteInTransaction | StdId::SqliteTables | StdId::SqliteAsInt
        | StdId::SqliteAsStr | StdId::SqliteAsFloat | StdId::SqliteRowMaps
        | StdId::SqliteTableExists | StdId::SqliteIndexExists
        | StdId::SqliteColumns | StdId::SqliteIndexes | StdId::SqliteSchemaSql
        | StdId::SqliteIndexColumns | StdId::SqlitePrimaryKeys
        | StdId::SqliteSchemaVersion | StdId::SqliteUserVersion
        | StdId::SqliteApplicationId | StdId::SqliteDataVersion
        | StdId::SqliteJournalMode | StdId::SqliteDatabaseList
        | StdId::SqliteTransaction | StdId::SqliteAsBool | StdId::SqliteRowMap => dispatch::sqlite::goi(host, id, args, span),
        StdId::CryptoSha256
        | StdId::CryptoSha256Bytes
        | StdId::CryptoHmacSha256
        | StdId::CryptoSha512
        | StdId::CryptoSha512Bytes
        | StdId::CryptoHmacSha512
        | StdId::CryptoCtEq
        | StdId::CryptoHexEncode
        | StdId::CryptoHexDecode
        | StdId::CryptoRandomBytes
        | StdId::CryptoRandomToken
        | StdId::CryptoUuidV4
        | StdId::CryptoBlake3
        | StdId::CryptoBlake3Bytes => dispatch::crypto::goi(id, args, span),
        id @ (StdId::TextNormalize
        | StdId::TextCasefold
        | StdId::TextGraphemes
        | StdId::TextWordCount) => dispatch::text::goi(id, args, span),
        id @ (StdId::DecimalParse
        | StdId::DecimalFromInt
        | StdId::DecimalFromParts
        | StdId::DecimalToStr
        | StdId::DecimalToFloat
        | StdId::DecimalAdd
        | StdId::DecimalSub
        | StdId::DecimalMul
        | StdId::DecimalDiv
        | StdId::DecimalRound
        | StdId::DecimalNeg
        | StdId::DecimalAbs
        | StdId::DecimalCmp
        | StdId::DecimalIsZero
        | StdId::DecimalScale
        | StdId::DecimalMantissa) => dispatch::decimal::goi(id, args, span),
        id @ (StdId::CompressGzipEncode
        | StdId::CompressGzipDecode
        | StdId::CompressZlibEncode
        | StdId::CompressZlibDecode
        | StdId::CompressDeflateEncode
        | StdId::CompressDeflateDecode
        | StdId::CompressGzipEncodeLevel
        | StdId::CompressZlibEncodeLevel
        | StdId::CompressDeflateEncodeLevel) => dispatch::compress::goi(id, args, span),
        id @ (StdId::ShellQuotePosix
        | StdId::ShellQuoteWindows
        | StdId::ShellJoinPosix
        | StdId::ShellJoinWindows
        | StdId::ShellSplitPosix
        | StdId::ShellSplitWindows) => dispatch::shell::goi(id, args, span),
        id @ (StdId::TomlDecode | StdId::TomlEncode) => dispatch::toml::goi(id, args, span),
        id @ (StdId::ArgsParse | StdId::ArgsHelp) => dispatch::args::goi(id, args, span),
        id @ (StdId::LogDebug | StdId::LogInfo | StdId::LogWarn | StdId::LogError | StdId::LogWithFields) => dispatch::log::goi(host, id, args, span),
        id @ (StdId::JsonPointer
        | StdId::JsonMergePatch
        | StdId::JsonSetPath
        | StdId::JsonRemovePath
        | StdId::JsonSetPointer
        | StdId::JsonRemovePointer
        | StdId::JsonGetPath
        | StdId::JsonGetPathStr
        | StdId::JsonGetPathList
        | StdId::JsonGetPathMap
        | StdId::JsonGetPathInt
        | StdId::JsonGetPathBool
        | StdId::JsonGetPathFloat
        | StdId::JsonPointerStr
        | StdId::JsonPointerInt
        | StdId::JsonPointerBool
        | StdId::JsonPointerFloat
        | StdId::JsonAsStr
        | StdId::JsonAsInt
        | StdId::JsonAsFloat
        | StdId::JsonAsBool
        | StdId::JsonAsList
        | StdId::JsonAsMap
        | StdId::JsonIsNull) => dispatch::json::goi(id, args, span),
        id @ (StdId::BytesLen
        | StdId::BytesGet
        | StdId::BytesSlice
        | StdId::BytesConcat
        | StdId::BytesFromStr
        | StdId::BytesToStr
        | StdId::BytesHex
        | StdId::BytesList
        | StdId::BytesFromList
        | StdId::BytesFromHex
        | StdId::BytesStartsWith
        | StdId::BytesEndsWith
        | StdId::BytesIndexOf
        | StdId::BytesSplit
        | StdId::BytesReplace
        | StdId::BytesJoin
        | StdId::BytesSplitOnce
        | StdId::BytesRsplitOnce
        | StdId::BytesRsplit
        | StdId::BytesReplaceFirst
        | StdId::BytesReplaceLast
        | StdId::BytesTrim
        | StdId::BytesTrimStart
        | StdId::BytesTrimEnd
        | StdId::BytesLastIndexOf
        | StdId::BytesContains
        | StdId::BytesCount
        | StdId::BytesTrimMatches
        | StdId::BytesTrimStartMatches
        | StdId::BytesTrimEndMatches
        | StdId::BytesTrimAscii
        | StdId::BytesTrimAsciiStart
        | StdId::BytesTrimAsciiEnd
        | StdId::BytesSplitn
        | StdId::BytesRsplitn
        | StdId::BytesSplitInclusive
        | StdId::BytesSplitTerminator
        | StdId::BytesIsAscii
        | StdId::BytesIsAsciiDigit
        | StdId::BytesIsAsciiAlphabetic
        | StdId::BytesIsAsciiAlphanumeric
        | StdId::BytesIsAsciiWhitespace
        | StdId::BytesIsAsciiHexdigit
        | StdId::BytesIsAsciiLowercase
        | StdId::BytesIsAsciiUppercase
        | StdId::BytesIsAsciiControl
        | StdId::BytesIsAsciiGraphic
        | StdId::BytesIsAsciiPunctuation
        | StdId::BytesIsEmpty
        | StdId::BytesRepeat
        | StdId::BytesReverse
        | StdId::BytesRemovePrefix
        | StdId::BytesRemoveSuffix
        | StdId::BytesStripPrefix
        | StdId::BytesStripSuffix
        | StdId::BytesChunks
        | StdId::BytesWindows
        | StdId::BytesChunksExact
        | StdId::BytesRchunks
        | StdId::BytesReplaceN
        | StdId::BytesEqIgnoreAsciiCase
        | StdId::BytesToAsciiLowercase
        | StdId::BytesToAsciiUppercase
        | StdId::BytesStartsWithIgnoreAsciiCase
        | StdId::BytesEndsWithIgnoreAsciiCase
        | StdId::BytesFindIgnoreAsciiCase
        | StdId::BytesContainsIgnoreAsciiCase
        | StdId::BytesCountIgnoreAsciiCase
        | StdId::BytesReadU16Le
        | StdId::BytesReadU16Be
        | StdId::BytesReadU32Le
        | StdId::BytesReadU32Be
        | StdId::BytesReadU64Le
        | StdId::BytesReadU64Be
        | StdId::BytesWriteU16Le
        | StdId::BytesWriteU16Be
        | StdId::BytesWriteU32Le
        | StdId::BytesWriteU32Be
        | StdId::BytesWriteU64Le
        | StdId::BytesWriteU64Be) => dispatch::bytes::goi(id, args, span),
        id @ (StdId::BitBand
        | StdId::BitBor
        | StdId::BitBxor
        | StdId::BitBnot
        | StdId::BitShl
        | StdId::BitShr
        | StdId::BitUshr) => dispatch::bit::goi(id, args, span),
        id @ (StdId::MathAbs
        | StdId::MathAbsInt
        | StdId::MathMin
        | StdId::MathMax
        | StdId::MathClamp
        | StdId::MathFloor
        | StdId::MathCeil
        | StdId::MathRound
        | StdId::MathTrunc
        | StdId::MathSqrt
        | StdId::MathPow
        | StdId::MathExp
        | StdId::MathLn
        | StdId::MathLog10
        | StdId::MathLog2
        | StdId::MathSin
        | StdId::MathCos
        | StdId::MathTan
        | StdId::MathAsin
        | StdId::MathAcos
        | StdId::MathAtan
        | StdId::MathAtan2
        | StdId::MathCbrt
        | StdId::MathTanh
        | StdId::MathSinh
        | StdId::MathCosh
        | StdId::MathAsinh
        | StdId::MathAcosh
        | StdId::MathAtanh
        | StdId::MathExp2
        | StdId::MathMinInt
        | StdId::MathMaxInt
        | StdId::MathClampInt
        | StdId::MathSignumInt
        | StdId::MathHypot
        | StdId::MathIsNan
        | StdId::MathIsInf
        | StdId::MathIsFinite
        | StdId::MathSignum
        | StdId::MathPi
        | StdId::MathE
        | StdId::MathGcd
        | StdId::MathLcm
        | StdId::MathIsPrime) => dispatch::math::goi(id, args, span),
        id @ (StdId::Base64Encode
        | StdId::Base64EncodeUrl
        | StdId::Base64Decode
        | StdId::Base64DecodeUrl
        | StdId::Base64EncodeStr
        | StdId::Base64DecodeStr
        | StdId::Base64EncodeBytes
        | StdId::Base64DecodeBytes
        | StdId::Base64EncodeUrlBytes
        | StdId::Base64DecodeUrlBytes
        | StdId::Base64EncodeUrlStr
        | StdId::Base64DecodeUrlStr) => dispatch::base64::goi(id, args, span),
        id @ (StdId::IniParse | StdId::IniEncode) => dispatch::ini::goi(id, args, span),
        id @ (StdId::EnvGet
        | StdId::EnvHas
        | StdId::EnvVars
        | StdId::EnvOs
        | StdId::EnvArch
        | StdId::EnvHomeDir
        | StdId::EnvTempDir
        | StdId::EnvGetOr
        | StdId::EnvRequire
        | StdId::EnvParse) => dispatch::env::goi(host, id, args, span),
        id @ (StdId::IoEprint | StdId::IoEprintln | StdId::IoIsTty | StdId::IoReadStdin | StdId::IoReadLine) => {
            dispatch::io::goi(host, id, args, span)
        }
        id @ (StdId::RandSeeded
        | StdId::RandInt
        | StdId::RandFloat
        | StdId::RandBool
        | StdId::RandBytes
        | StdId::RandUuid
        | StdId::RandChoice
        | StdId::RandShuffle) => dispatch::rand::goi(host, id, args, span),
        // **ST-1376 (0.13-4d/5d, ADR-039)**: `std/coll` + `std/testing`.
        id @ (StdId::CollSortedInsert
        | StdId::CollSortedRemove
        | StdId::CollMergeSorted
        | StdId::CollRotateLeft
        | StdId::CollRotateRight) => dispatch::coll::goi(id, args, span),
        id @ (StdId::TestingAssertEq
        | StdId::TestingAssertNe
        | StdId::TestingAssertTrue
        | StdId::TestingAssertFalse
        | StdId::TestingAssertOk
        | StdId::TestingAssertErr) => dispatch::testing::goi(id, args, span),
        id @ (StdId::SyncAtomicIntNew
        | StdId::SyncAtomicIntLoad
        | StdId::SyncAtomicIntStore
        | StdId::SyncAtomicIntAdd
        | StdId::SyncAtomicIntSub
        | StdId::SyncAtomicIntSwap
        | StdId::SyncAtomicIntCas
        | StdId::SyncAtomicBoolNew
        | StdId::SyncAtomicBoolLoad
        | StdId::SyncAtomicBoolStore
        | StdId::SyncAtomicBoolSwap
        | StdId::SyncAtomicBoolCas
        | StdId::SyncMutexNew
        | StdId::SyncMutexWith
        | StdId::SyncRwLockNew
        | StdId::SyncRwLockRead
        | StdId::SyncRwLockWrite
        | StdId::SyncOnceNew
        | StdId::SyncOnceWith
        | StdId::SyncWaitGroupNew
        | StdId::SyncWaitGroupAdd
        | StdId::SyncWaitGroupDone
        | StdId::SyncWaitGroupWait
        | StdId::SyncSemaphoreNew
        | StdId::SyncSemaphoreAvailable
        | StdId::SyncSemaphoreWith) => dispatch::sync::goi(host, id, args, span),
        id @ (StdId::CryptoBlake3Keyed | StdId::CryptoBlake3KeyedBytes) => {
            dispatch::crypto::goi(id, args, span)
        }
    }
}

/// **ST-379b (VD-419 §3)** — như [`call`] nhưng nhận `StdId` đã resolve: VM dựng bảng
/// `ResolvedBuiltin` một lần ở `Vm::new`, nên mỗi lượt gọi không còn `StdId::from_name` +
/// `sig_of(name)` (hai lần quét chuỗi). Gọi `kiem` với `id.as_str()` — **cùng tên** mà
/// [`call`] truyền sau `trim_start_matches("std/")` — nên thông điệp lỗi không đổi.
///
/// Hàm này **không** thêm/xoá hàm `std.*`: bảng chữ ký `FUNCS`/[`StdId`] và API-STD
/// không đổi. Chỉ là cổng vào đã resolve cho đường VM.
pub fn call_std_checked(host: &mut dyn Host, id: StdId, args: Vec<Value>, span: Span) -> R<Value> {
    kiem_by_id(id, &args, span)?;
    call_by_id(host, id, args, span)
}

#[cfg(test)]
mod st1245_tests;
#[cfg(test)]
mod st238_tests;
#[cfg(test)]
mod st420a_tests;
#[cfg(test)]
mod stdid_tests;
