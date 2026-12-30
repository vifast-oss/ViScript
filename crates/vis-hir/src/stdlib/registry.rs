// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-317c** — **một nguồn** cho `std.*`: `StdId` + tên + chữ ký + metadata (module).
//!
//! Bảng `STD_REGISTRY` (macro `std_registry!`) là nơi **duy nhất** khai báo hàm `std.*`.
//! Macro sinh tại compile-time: enum `StdId` (mỗi tên đúng một biến thể, thứ tự khai = `index()`),
//! `COUNT`, `ALL`, `as_str`/`from_name`, metadata `module`, và bảng chữ ký [`FUNCS`].
//!
//! **Thêm một hàm `std.*` = đúng 2 chỗ**:
//! 1. một hàng trong bảng dưới đây (biến thể + tên + chữ ký);
//! 2. một nhánh `StdId::<BiếnThể>` trong `vis_runtime::stdlib::call_by_id`.
//!
//! Không có `_ =>` ở dispatcher nên rustc bắt **thiếu nhánh** tại compile-time (exhaustive 100 %).
//! `MODULES` là metadata cấp module; test khoá `FUNCS` ↔ `MODULES` để không lệch.

use super::dinh_nghia::StdFn;
use super::ty::Ty;

/// Sinh `StdId` + `ALL` + `COUNT` + tra cứu tên + `FUNCS` từ **một** bảng khai báo.
///
/// Cú pháp một hàng: `<BiếnThể> => "<module.tên>": [<tham số>] -> <kiểu trả>,`
macro_rules! std_registry {
    ($( $id:ident => $ten:literal : [ $( $p:expr ),* $(,)? ] -> $ret:expr, )+) => {
        /// Mã định danh một hàm `std.*` — sinh từ bảng `STD_REGISTRY`.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(u16)]
        pub enum StdId {
            $( $id, )+
        }

        impl StdId {
            /// Tổng số hàm `std.*` — bằng `FUNCS.len()` (test khoá song ánh).
            pub const COUNT: usize = [$( stringify!($id) ),+].len();

            /// Toàn bộ id theo thứ tự khai (dùng cho test song ánh).
            pub const ALL: [StdId; Self::COUNT] = [ $( StdId::$id, )+ ];

            /// Tên đầy đủ `module.ham` tương ứng.
            pub fn as_str(self) -> &'static str {
                match self {
                    $( StdId::$id => $ten, )+
                }
            }

            /// Metadata: module `std` của hàm (`"fs"`, `"str"`, …).
            pub fn module(self) -> &'static str {
                match self.as_str().split_once('.') {
                    Some((m, _)) => m,
                    None => "",
                }
            }

            /// Tra id theo tên đầy đủ — `None` nếu không phải hàm `std.*`.
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $( $ten => Some(Self::$id), )+
                    _ => None,
                }
            }

            /// Chỉ số khai báo (`0..COUNT`) — dùng làm chỉ số mảng dispatch.
            pub fn index(self) -> usize {
                self as usize
            }
        }

        /// Toàn bộ hàm `std.*` (tên + chữ ký) — sinh từ **cùng** bảng registry, giữ thứ tự khai.
        pub const FUNCS: [StdFn; StdId::COUNT] = [
            $( StdFn {
                name: $ten,
                params: &[ $( $p ),* ],
                ret: $ret,
            }, )+
        ];
    };
}

// Bảng khai báo **duy nhất** cho hàm `std.*` — thứ tự hàng = thứ tự `FUNCS` (giữ nguyên từ
// ST-296c) và = thứ tự biến thể `StdId`.
//
// `STD_REGISTRY` là tên tài liệu cho khối macro dưới; dữ liệu sống trong lời gọi
// `std_registry!` ngay bên dưới.
std_registry! {
    // ----- std.path (**ST-1297/VD-952**: PathLike = `str | path` cho đối số đường dẫn) -----
    PathJoin => "path.join": [Ty::PathLike, Ty::PathLike] -> Ty::Str,
    PathJoinAll => "path.join_all": [Ty::ListPathLike] -> Ty::Str,
    PathAncestors => "path.ancestors": [Ty::PathLike] -> Ty::ListStr,
    PathComponents => "path.components": [Ty::PathLike] -> Ty::ListStr,
    PathBasename => "path.basename": [Ty::PathLike] -> Ty::Str,
    PathDirname => "path.dirname": [Ty::PathLike] -> Ty::Str,
    PathExt => "path.ext": [Ty::PathLike] -> Ty::Str,
    PathStem => "path.stem": [Ty::PathLike] -> Ty::Str,
    PathIsAbsolute => "path.is_absolute": [Ty::PathLike] -> Ty::Bool,
    PathIsRelative => "path.is_relative": [Ty::PathLike] -> Ty::Bool,
    PathNormalize => "path.normalize": [Ty::PathLike] -> Ty::Str,
    PathRelative => "path.relative": [Ty::PathLike, Ty::PathLike] -> Ty::Str,
    PathStripPrefix => "path.strip_prefix": [Ty::PathLike, Ty::PathLike] -> Ty::OptStr,
    PathWithExtension => "path.with_extension": [Ty::PathLike, Ty::Str] -> Ty::Str,
    PathWithFileName => "path.with_file_name": [Ty::PathLike, Ty::Str] -> Ty::Str,
    PathWithStem => "path.with_stem": [Ty::PathLike, Ty::Str] -> Ty::Str,
    // ----- std.fs -----
    FsRead => "fs.read": [Ty::PathLike] -> Ty::ResultStrStr,
    FsWrite => "fs.write": [Ty::PathLike, Ty::Str] -> Ty::ResultUnitStr,
    FsExists => "fs.exists": [Ty::PathLike] -> Ty::Bool,
    FsList => "fs.list": [Ty::PathLike] -> Ty::ResultListStrStr,
    FsReadLines => "fs.read_lines": [Ty::PathLike] -> Ty::ResultListStrStr,
    FsAppend => "fs.append": [Ty::PathLike, Ty::Str] -> Ty::ResultUnitStr,
    FsMkdir => "fs.mkdir": [Ty::PathLike] -> Ty::ResultUnitStr,
    FsMkdirAll => "fs.mkdir_all": [Ty::PathLike] -> Ty::ResultUnitStr,
    FsRemove => "fs.remove": [Ty::PathLike] -> Ty::ResultUnitStr,
    FsCopy => "fs.copy": [Ty::PathLike, Ty::PathLike] -> Ty::ResultUnitStr,
    FsCurrentDir => "fs.current_dir": [] -> Ty::ResultStrErr,
    FsRename => "fs.rename": [Ty::PathLike, Ty::PathLike] -> Ty::ResultUnitStr,
    // **ST-762a (VD-796)**: đổi tên **ghi đè** đích (khác `fs.rename`).
    FsReplace => "fs.replace": [Ty::PathLike, Ty::PathLike] -> Ty::ResultUnitStr,
    FsWalk => "fs.walk": [Ty::PathLike] -> Ty::ResultListStrStr,
    FsGlob => "fs.glob": [Ty::PathLike, Ty::Str] -> Ty::ResultListStrStr,
    FsSize => "fs.size": [Ty::PathLike] -> Ty::ResultIntErr,
    FsIsFile => "fs.is_file": [Ty::PathLike] -> Ty::ResultBoolErr,
    FsIsDir => "fs.is_dir": [Ty::PathLike] -> Ty::ResultBoolErr,
    FsIsSymlink => "fs.is_symlink": [Ty::PathLike] -> Ty::ResultBoolErr,
    FsReadLink => "fs.read_link": [Ty::PathLike] -> Ty::ResultStrStr,
    FsCanonicalize => "fs.canonicalize": [Ty::PathLike] -> Ty::ResultStrStr,
    FsReadBytes => "fs.read_bytes": [Ty::PathLike] -> Ty::ResultListIntErr,
    FsWriteBytes => "fs.write_bytes": [Ty::PathLike, Ty::List(&Ty::Int)] -> Ty::ResultUnitStr,
    // ----- ST-873 (VD-896): API byte thô dùng `bytes` thật -----
    FsReadRaw => "fs.read_raw": [Ty::PathLike] -> Ty::ResultBytesErr,
    FsWriteRaw => "fs.write_raw": [Ty::PathLike, Ty::Bytes] -> Ty::ResultUnitStr,
    // ----- std.list -----
    ListIsEmpty => "list.is_empty": [Ty::List(&Ty::Var(0))] -> Ty::Bool,
    ListSort => "list.sort": [Ty::List(&Ty::Var(0))] -> Ty::List(&Ty::Var(0)),
    ListSortBy => "list.sort_by": [Ty::List(&Ty::Var(0)), Ty::FnKhoa] -> Ty::List(&Ty::Var(0)),
    ListReverse => "list.reverse": [Ty::List(&Ty::Var(0))] -> Ty::List(&Ty::Var(0)),
    ListUnique => "list.unique": [Ty::List(&Ty::Var(0))] -> Ty::List(&Ty::Var(0)),
    // **ST-774 (VD-808)**: bỏ trùng **liền kề** (khác `unique` bỏ mọi bản trùng).
    ListDedup => "list.dedup": [Ty::List(&Ty::Var(0))] -> Ty::List(&Ty::Var(0)),
    ListConcat => "list.concat": [Ty::List(&Ty::Var(0)), Ty::List(&Ty::Var(0))] -> Ty::List(&Ty::Var(0)),
    ListFlatten => "list.flatten": [Ty::List(&Ty::List(&Ty::Var(0)))] -> Ty::List(&Ty::Var(0)),
    ListChunk => "list.chunk": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::List(&Ty::Var(0))),
    ListChunksExact => "list.chunks_exact": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::List(&Ty::Var(0))),
    ListWindows => "list.windows": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::List(&Ty::Var(0))),
    ListIndexOf => "list.index_of": [Ty::List(&Ty::Var(0)), Ty::Var(0)] -> Ty::OptInt,
    ListLastIndexOf => "list.last_index_of": [Ty::List(&Ty::Var(0)), Ty::Var(0)] -> Ty::OptInt,
    ListContains => "list.contains": [Ty::List(&Ty::Var(0)), Ty::Var(0)] -> Ty::Bool,
    ListBinarySearch => "list.binary_search": [Ty::List(&Ty::Var(0)), Ty::Var(0)] -> Ty::OptInt,
    ListTake => "list.take": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::Var(0)),
    ListSlice => "list.slice": [Ty::List(&Ty::Var(0)), Ty::Int, Ty::Int] -> Ty::List(&Ty::Var(0)),
    ListDrop => "list.drop": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::Var(0)),
    ListZip => "list.zip": [Ty::List(&Ty::Var(0)), Ty::List(&Ty::Var(0))] -> Ty::List(&Ty::List(&Ty::Var(0))),
    ListMin => "list.min": [Ty::List(&Ty::Var(0))] -> Ty::Opt(&Ty::Var(0)),
    ListMax => "list.max": [Ty::List(&Ty::Var(0))] -> Ty::Opt(&Ty::Var(0)),
    ListSum => "list.sum": [Ty::List(&Ty::Int)] -> Ty::Int,
    ListProduct => "list.product": [Ty::List(&Ty::Int)] -> Ty::Int,
    ListMean => "list.mean": [Ty::List(&Ty::Float)] -> Ty::OptFloat,
    ListMedian => "list.median": [Ty::List(&Ty::Float)] -> Ty::OptFloat,
    ListSumFloat => "list.sum_float": [Ty::List(&Ty::Float)] -> Ty::Float,
    ListMinFloat => "list.min_float": [Ty::List(&Ty::Float)] -> Ty::OptFloat,
    ListMaxFloat => "list.max_float": [Ty::List(&Ty::Float)] -> Ty::OptFloat,
    // ----- std.map -----
    MapIsEmpty => "map.is_empty": [Ty::Map(&Ty::Var(1), &Ty::Var(2))] -> Ty::Bool,
    MapContainsKey => "map.contains_key": [Ty::Map(&Ty::Var(1), &Ty::Var(2)), Ty::Var(1)] -> Ty::Bool,
    MapKeys => "map.keys": [Ty::Map(&Ty::Var(1), &Ty::Var(2))] -> Ty::List(&Ty::Var(1)),
    MapValues => "map.values": [Ty::Map(&Ty::Var(1), &Ty::Var(2))] -> Ty::List(&Ty::Var(2)),
    // **ST-706 (VD-757)**: nghịch đảo của `m.entries()`; `VisMap::from_pairs` lo last-wins
    // (giữ vị trí chèn đầu) nên dựng map O(n), không COW lặp như `m = m.insert(...)`.
    MapFromEntries => "map.from_entries": [Ty::List(&Ty::Tuple(&[Ty::Var(1), Ty::Var(2)]))] -> Ty::Map(&Ty::Var(1), &Ty::Var(2)),
    MapMerge => "map.merge": [Ty::Map(&Ty::Var(1), &Ty::Var(2)), Ty::Map(&Ty::Var(1), &Ty::Var(2)),] -> Ty::Map(&Ty::Var(1), &Ty::Var(2)),
    MapGetOr => "map.get_or": [Ty::Map(&Ty::Var(1), &Ty::Var(2)), Ty::Var(1), Ty::Var(2)] -> Ty::Var(2),
    MapRemove => "map.remove": [Ty::Map(&Ty::Var(1), &Ty::Var(2)), Ty::Var(1)] -> Ty::Map(&Ty::Var(1), &Ty::Var(2)),
    // ----- std.time -----
    TimeNowMs => "time.now_ms": [] -> Ty::Int,
    TimeMonotonicMs => "time.monotonic_ms": [] -> Ty::Int,
    TimeMonotonicNs => "time.monotonic_ns": [] -> Ty::Int,
    TimeFormatUtc => "time.format_utc": [Ty::Int] -> Ty::ResultStrErr,
    TimeParseUtc => "time.parse_utc": [Ty::Str] -> Ty::ResultIntErr,
    TimeFromUtc => "time.from_utc": [Ty::Int, Ty::Int, Ty::Int, Ty::Int, Ty::Int, Ty::Int, Ty::Int] -> Ty::ResultIntErr,
    TimeSleepMs => "time.sleep_ms": [Ty::Int] -> Ty::ResultUnitStr,
    TimeParseWith => "time.parse_with": [Ty::Str, Ty::Str] -> Ty::ResultIntErr,
    TimeParseDuration => "time.parse_duration": [Ty::Str] -> Ty::ResultIntErr,
    TimeFormatDuration => "time.format_duration": [Ty::Int] -> Ty::ResultStrErr,
    TimeWeekday => "time.weekday": [Ty::Int] -> Ty::Int,
    TimeAddDays => "time.add_days": [Ty::Int, Ty::Int] -> Ty::ResultIntErr,
    TimeParts => "time.parts": [Ty::Int] -> Ty::ResultMapStrIntErr,
    // ----- std.crypto -----
    CryptoSha256 => "crypto.sha256": [Ty::Str] -> Ty::Str,
    CryptoSha256Bytes => "crypto.sha256_bytes": [Ty::List(&Ty::Int)] -> Ty::ResultStrErr,
    CryptoHmacSha256 => "crypto.hmac_sha256": [Ty::Str, Ty::Str] -> Ty::Str,
    CryptoSha512 => "crypto.sha512": [Ty::Str] -> Ty::Str,
    CryptoSha512Bytes => "crypto.sha512_bytes": [Ty::List(&Ty::Int)] -> Ty::ResultStrErr,
    CryptoHmacSha512 => "crypto.hmac_sha512": [Ty::Str, Ty::Str] -> Ty::Str,
    CryptoCtEq => "crypto.ct_eq": [Ty::Str, Ty::Str] -> Ty::Bool,
    CryptoHexEncode => "crypto.hex_encode": [Ty::List(&Ty::Int)] -> Ty::ResultStrErr,
    CryptoHexDecode => "crypto.hex_decode": [Ty::Str] -> Ty::ResultListIntErr,
    CryptoRandomBytes => "crypto.random_bytes": [Ty::Int] -> Ty::ResultBytesErr,
    CryptoRandomToken => "crypto.random_token": [Ty::Int] -> Ty::ResultStrErr,
    CryptoUuidV4 => "crypto.uuid_v4": [] -> Ty::ResultStrErr,
    // ----- std.json -----
    JsonEncode => "json.encode": [Ty::Var(0)] -> Ty::ResultStrErr,
    JsonEncodePretty => "json.encode_pretty": [Ty::Var(0)] -> Ty::ResultStrErr,
    JsonDecode => "json.decode": [Ty::Str] -> Ty::ResultJsonErr,
    JsonDecodeLines => "json.decode_lines": [Ty::Str] -> Ty::ResultListJsonErr,
    // ----- std.net -----
    NetConnect => "net.connect": [Ty::Str] -> Ty::ResultStrStr,
    NetConnectTimeout => "net.connect_timeout": [Ty::Str, Ty::Int] -> Ty::ResultStrStr,
    NetRead => "net.read": [Ty::Str, Ty::Int, Ty::Int] -> Ty::ResultStrStr,
    NetWrite => "net.write": [Ty::Str, Ty::Str] -> Ty::ResultUnitStr,
    NetClose => "net.close": [Ty::Str] -> Ty::ResultUnitStr,
    NetListen => "net.listen": [Ty::Str] -> Ty::ResultStrStr,
    NetLocalAddr => "net.local_addr": [Ty::Str] -> Ty::ResultStrStr,
    NetAccept => "net.accept": [Ty::Str] -> Ty::ResultStrStr,
    NetAcceptTimeout => "net.accept_timeout": [Ty::Str, Ty::Int] -> Ty::ResultStrStr,
    NetCloseListen => "net.close_listen": [Ty::Str] -> Ty::ResultUnitStr,
    // ----- std.net UDP + DNS (ST-1379, ADR-039 0.13-5b) -----
    NetUdpBind => "net.udp_bind": [Ty::Str] -> Ty::ResultStrErr,
    NetUdpLocalAddr => "net.udp_local_addr": [Ty::Str] -> Ty::ResultStrErr,
    NetUdpSendTo => "net.udp_send_to": [Ty::Str, Ty::Str, Ty::Str] -> Ty::ResultIntErr,
    NetUdpRecvFrom => "net.udp_recv_from": [Ty::Str, Ty::Int, Ty::Int] -> Ty::ResultMapStrErr,
    NetUdpClose => "net.udp_close": [Ty::Str] -> Ty::ResultUnitStr,
    NetResolve => "net.resolve": [Ty::Str] -> Ty::ResultListStrStr,
    // ----- std.http -----
    HttpGet => "http.get": [Ty::Str] -> Ty::ResultStrStr,
    HttpGetTimeout => "http.get_timeout": [Ty::Str, Ty::Int] -> Ty::ResultStrStr,
    // **ST-1452 (0.16-2/VD-1045)**: GET nhị phân (`bytes`, không lossy) + timeout.
    HttpGetBytes => "http.get_bytes": [Ty::Str] -> Ty::ResultBytesErr,
    HttpGetBytesTimeout => "http.get_bytes_timeout": [Ty::Str, Ty::Int] -> Ty::ResultBytesErr,
    // **ST-1485 (0.18-1/VD-1060/ADR-049)**: GET nhị phân trả map `{status, headers, body: bytes}`
    // cho mọi mã HTTP, không tự theo redirect (đối xứng `http.get_resp` + `http.get_bytes`).
    HttpGetRespBytes => "http.get_resp_bytes": [Ty::Str] -> Ty::ResultHttpRespBytesErr,
    HttpGetRespBytesTimeout => "http.get_resp_bytes_timeout": [Ty::Str, Ty::Int] -> Ty::ResultHttpRespBytesErr,
    HttpHead => "http.head": [Ty::Str] -> Ty::ResultHead,
    HttpHeadTimeout => "http.head_timeout": [Ty::Str, Ty::Int] -> Ty::ResultHead,
    // ----- std.http v2 (Sóng 119, VD-516) -----
    HttpGetResp => "http.get_resp": [Ty::Str] -> Ty::ResultHttpRespErr,
    HttpGetRespTimeout => "http.get_resp_timeout": [Ty::Str, Ty::Int] -> Ty::ResultHttpRespErr,
    HttpRequest => "http.request": [Ty::Str, Ty::Str, Ty::Str, Ty::Map(&Ty::Str, &Ty::Str)] -> Ty::ResultHttpRespErr,
    HttpRequestTimeout => "http.request_timeout": [Ty::Str, Ty::Str, Ty::Str, Ty::Map(&Ty::Str, &Ty::Str), Ty::Int] -> Ty::ResultHttpRespErr,
    // **ST-1482 (0.17-1/VD-1058)**: request thân nhị phân `bytes` + map `{status, headers, body: bytes}`.
    HttpRequestBytes => "http.request_bytes": [Ty::Str, Ty::Str, Ty::Bytes, Ty::Map(&Ty::Str, &Ty::Str)] -> Ty::ResultHttpRespBytesErr,
    HttpRequestBytesTimeout => "http.request_bytes_timeout": [Ty::Str, Ty::Str, Ty::Bytes, Ty::Map(&Ty::Str, &Ty::Str), Ty::Int] -> Ty::ResultHttpRespBytesErr,
    HttpPost => "http.post": [Ty::Str, Ty::Str] -> Ty::ResultHttpRespErr,
    HttpPostJson => "http.post_json": [Ty::Str, Ty::Str] -> Ty::ResultHttpRespErr,
    HttpPut => "http.put": [Ty::Str, Ty::Str] -> Ty::ResultHttpRespErr,
    HttpPatch => "http.patch": [Ty::Str, Ty::Str] -> Ty::ResultHttpRespErr,
    HttpDelete => "http.delete": [Ty::Str] -> Ty::ResultHttpRespErr,
    // ----- std.http server (ST-732a, ADR-018/VD-765) -----
    HttpServe => "http.serve": [Ty::Str, Ty::FnHttpReqResp] -> Ty::ResultUnitStr,
    HttpServeOnce => "http.serve_once": [Ty::Str, Ty::FnHttpReqResp] -> Ty::ResultUnitStr,
    // **ST-1433 (0.15-3A/VD-1029)**: đáp SSE streaming từ `stream[str]` (chunked, đóng sau khi hết stream).
    HttpSse => "http.sse": [Ty::Stream(&Ty::Str)] -> Ty::HttpResp,
    HttpResp => "http.resp": [Ty::Int, Ty::Map(&Ty::Str, &Ty::Str), Ty::Str] -> Ty::HttpResp,
    HttpRespBytes => "http.resp_bytes": [Ty::Int, Ty::Map(&Ty::Str, &Ty::Str), Ty::Bytes] -> Ty::HttpResp,
    // **ST-745a (VD-779)**: đáp JSON gọn cho handler — `json_strict` compact + Content-Type.
    HttpJson => "http.json": [Ty::Int, Ty::Var(0)] -> Ty::HttpResp,
    // **ST-1449 (VD-1043)**: parse `multipart/form-data` (Content-Type + body) → list phần.
    HttpParseMultipart => "http.parse_multipart": [Ty::Str, Ty::Str] -> Ty::ResultListMapStrStrErr,
    // ----- std.sqlite -----
    SqliteOpen => "sqlite.open": [Ty::PathLike] -> Ty::ResultStrStr,
    SqliteOpenWith => "sqlite.open_with": [Ty::PathLike, Ty::Bool, Ty::Int] -> Ty::ResultStrStr,
    SqliteClose => "sqlite.close": [Ty::Str] -> Ty::ResultUnitStr,
    SqliteExecute => "sqlite.execute": [Ty::Str, Ty::Str, Ty::List(&Ty::SqlValue)] -> Ty::ResultIntErr,
    SqliteExecuteBatch => "sqlite.execute_batch": [Ty::Str, Ty::Str] -> Ty::ResultIntErr,
    SqliteQuery => "sqlite.query": [Ty::Str, Ty::Str, Ty::List(&Ty::SqlValue)] -> Ty::ResultRowSetErr,
    SqliteQueryOne => "sqlite.query_one": [Ty::Str, Ty::Str, Ty::List(&Ty::SqlValue)] -> Ty::ResultRowSetErr,
    SqliteExplain => "sqlite.explain": [Ty::Str, Ty::Str, Ty::List(&Ty::SqlValue)] -> Ty::ResultRowSetErr,
    SqliteLastInsertRowid => "sqlite.last_insert_rowid": [Ty::Str] -> Ty::ResultIntErr,
    SqliteChanges => "sqlite.changes": [Ty::Str] -> Ty::ResultIntErr,
    SqliteBegin => "sqlite.begin": [Ty::Str] -> Ty::ResultUnitStr,
    SqliteCommit => "sqlite.commit": [Ty::Str] -> Ty::ResultUnitStr,
    SqliteRollback => "sqlite.rollback": [Ty::Str] -> Ty::ResultUnitStr,
    SqliteInTransaction => "sqlite.in_transaction": [Ty::Str] -> Ty::ResultBoolErr,
    SqliteTables => "sqlite.tables": [Ty::Str] -> Ty::ResultListStrStr,
    SqliteTableExists => "sqlite.table_exists": [Ty::Str, Ty::Str] -> Ty::ResultBoolErr,
    SqliteIndexExists => "sqlite.index_exists": [Ty::Str, Ty::Str] -> Ty::ResultBoolErr,
    SqliteColumns => "sqlite.columns": [Ty::Str, Ty::Str] -> Ty::ResultListStrStr,
    SqliteIndexes => "sqlite.indexes": [Ty::Str, Ty::Str] -> Ty::ResultListStrStr,
    SqliteSchemaSql => "sqlite.schema_sql": [Ty::Str, Ty::Str] -> Ty::ResultOptStrErr,
    SqliteIndexColumns => "sqlite.index_columns": [Ty::Str, Ty::Str] -> Ty::ResultListStrStr,
    SqlitePrimaryKeys => "sqlite.primary_keys": [Ty::Str, Ty::Str] -> Ty::ResultListStrStr,
    SqliteSchemaVersion => "sqlite.schema_version": [Ty::Str] -> Ty::ResultIntErr,
    SqliteUserVersion => "sqlite.user_version": [Ty::Str] -> Ty::ResultIntErr,
    SqliteApplicationId => "sqlite.application_id": [Ty::Str] -> Ty::ResultIntErr,
    SqliteDataVersion => "sqlite.data_version": [Ty::Str] -> Ty::ResultIntErr,
    SqliteJournalMode => "sqlite.journal_mode": [Ty::Str] -> Ty::ResultStrErr,
    SqliteDatabaseList => "sqlite.database_list": [Ty::Str] -> Ty::ResultListRowSetErr,
    // ----- std.str -----
    StrSplit => "str.split": [Ty::Str, Ty::Str] -> Ty::ListStr,
    StrSplitOnce => "str.split_once": [Ty::Str, Ty::Str] -> Ty::OptListStr,
    StrRsplitOnce => "str.rsplit_once": [Ty::Str, Ty::Str] -> Ty::OptListStr,
    StrSplitInclusive => "str.split_inclusive": [Ty::Str, Ty::Str] -> Ty::ListStr,
    StrSplitTerminator => "str.split_terminator": [Ty::Str, Ty::Str] -> Ty::ListStr,
    StrSplitn => "str.splitn": [Ty::Str, Ty::Str, Ty::Int] -> Ty::ListStr,
    StrRsplit => "str.rsplit": [Ty::Str, Ty::Str] -> Ty::ListStr,
    StrLines => "str.lines": [Ty::Str] -> Ty::ListStr,
    StrSplitWhitespace => "str.split_whitespace": [Ty::Str] -> Ty::ListStr,
    StrJoin => "str.join": [Ty::ListStr, Ty::Str] -> Ty::Str,
    StrTrim => "str.trim": [Ty::Str] -> Ty::Str,
    StrUpper => "str.upper": [Ty::Str] -> Ty::Str,
    StrLower => "str.lower": [Ty::Str] -> Ty::Str,
    StrTitle => "str.title": [Ty::Str] -> Ty::Str,
    StrStartsWith => "str.starts_with": [Ty::Str, Ty::Str] -> Ty::Bool,
    StrEndsWith => "str.ends_with": [Ty::Str, Ty::Str] -> Ty::Bool,
    StrContains => "str.contains": [Ty::Str, Ty::Str] -> Ty::Bool,
    StrFind => "str.find": [Ty::Str, Ty::Str] -> Ty::OptInt,
    StrRfind => "str.rfind": [Ty::Str, Ty::Str] -> Ty::OptInt,
    StrCount => "str.count": [Ty::Str, Ty::Str] -> Ty::Int,
    StrMatches => "str.matches": [Ty::Str, Ty::Str] -> Ty::ListStr,
    StrStripPrefix => "str.strip_prefix": [Ty::Str, Ty::Str] -> Ty::OptStr,
    StrStripSuffix => "str.strip_suffix": [Ty::Str, Ty::Str] -> Ty::OptStr,
    StrRepeat => "str.repeat": [Ty::Str, Ty::Int] -> Ty::Str,
    StrReplace => "str.replace": [Ty::Str, Ty::Str, Ty::Str] -> Ty::Str,
    StrReplaceFirst => "str.replace_first": [Ty::Str, Ty::Str, Ty::Str] -> Ty::Str,
    StrReplaceLast => "str.replace_last": [Ty::Str, Ty::Str, Ty::Str] -> Ty::Str,
    StrReplaceN => "str.replace_n": [Ty::Str, Ty::Str, Ty::Str, Ty::Int] -> Ty::Str,
    StrTrimStart => "str.trim_start": [Ty::Str] -> Ty::Str,
    StrTrimEnd => "str.trim_end": [Ty::Str] -> Ty::Str,
    StrTrimMatches => "str.trim_matches": [Ty::Str, Ty::Str] -> Ty::Str,
    StrTrimStartMatches => "str.trim_start_matches": [Ty::Str, Ty::Str] -> Ty::Str,
    StrTrimEndMatches => "str.trim_end_matches": [Ty::Str, Ty::Str] -> Ty::Str,
    StrPadLeft => "str.pad_left": [Ty::Str, Ty::Int, Ty::Str] -> Ty::Str,
    StrPadRight => "str.pad_right": [Ty::Str, Ty::Int, Ty::Str] -> Ty::Str,
    StrCenter => "str.center": [Ty::Str, Ty::Int, Ty::Str] -> Ty::Str,
    // **ST-759a (VD-793)**: thoát HTML/XML (`& < > " '`) — ghép trang an toàn.
    StrEscapeHtml => "str.escape_html": [Ty::Str] -> Ty::Str,
    StrParseInt => "str.parse_int": [Ty::Str] -> Ty::OptInt,
    StrParseFloat => "str.parse_float": [Ty::Str] -> Ty::OptFloat,
    StrByteLen => "str.byte_len": [Ty::Str] -> Ty::Int,
    StrCharCount => "str.char_count": [Ty::Str] -> Ty::Int,
    StrCharAt => "str.char_at": [Ty::Str, Ty::Int] -> Ty::OptStr,
    StrSlice => "str.slice": [Ty::Str, Ty::Int, Ty::Int] -> Ty::Str,
    StrIsEmpty => "str.is_empty": [Ty::Str] -> Ty::Bool,
    StrIsAscii => "str.is_ascii": [Ty::Str] -> Ty::Bool,
    StrIsAsciiDigit => "str.is_ascii_digit": [Ty::Str] -> Ty::Bool,
    StrIsAsciiAlphabetic => "str.is_ascii_alphabetic": [Ty::Str] -> Ty::Bool,
    StrIsAsciiAlphanumeric => "str.is_ascii_alphanumeric": [Ty::Str] -> Ty::Bool,
    StrIsAsciiWhitespace => "str.is_ascii_whitespace": [Ty::Str] -> Ty::Bool,
    StrIsBlank => "str.is_blank": [Ty::Str] -> Ty::Bool,
    // ----- std.math (Sóng 117, VD-514) -----
    MathAbs => "math.abs": [Ty::Float] -> Ty::Float,
    MathAbsInt => "math.abs_int": [Ty::Int] -> Ty::Int,
    MathMin => "math.min": [Ty::Float, Ty::Float] -> Ty::Float,
    MathMax => "math.max": [Ty::Float, Ty::Float] -> Ty::Float,
    MathClamp => "math.clamp": [Ty::Float, Ty::Float, Ty::Float] -> Ty::Float,
    MathFloor => "math.floor": [Ty::Float] -> Ty::Float,
    MathCeil => "math.ceil": [Ty::Float] -> Ty::Float,
    MathRound => "math.round": [Ty::Float] -> Ty::Float,
    MathSignum => "math.signum": [Ty::Float] -> Ty::Float,
    MathTrunc => "math.trunc": [Ty::Float] -> Ty::Float,
    MathSqrt => "math.sqrt": [Ty::Float] -> Ty::Float,
    MathPow => "math.pow": [Ty::Float, Ty::Float] -> Ty::Float,
    MathExp => "math.exp": [Ty::Float] -> Ty::Float,
    MathLn => "math.ln": [Ty::Float] -> Ty::Float,
    MathLog10 => "math.log10": [Ty::Float] -> Ty::Float,
    MathLog2 => "math.log2": [Ty::Float] -> Ty::Float,
    MathSin => "math.sin": [Ty::Float] -> Ty::Float,
    MathCos => "math.cos": [Ty::Float] -> Ty::Float,
    MathTan => "math.tan": [Ty::Float] -> Ty::Float,
    MathAsin => "math.asin": [Ty::Float] -> Ty::Float,
    MathAcos => "math.acos": [Ty::Float] -> Ty::Float,
    MathAtan2 => "math.atan2": [Ty::Float, Ty::Float] -> Ty::Float,
    MathHypot => "math.hypot": [Ty::Float, Ty::Float] -> Ty::Float,
    MathIsNan => "math.is_nan": [Ty::Float] -> Ty::Bool,
    MathIsInf => "math.is_inf": [Ty::Float] -> Ty::Bool,
    MathIsFinite => "math.is_finite": [Ty::Float] -> Ty::Bool,
    MathPi => "math.pi": [] -> Ty::Float,
    MathE => "math.e": [] -> Ty::Float,
    // ----- std.base64 (Sóng 117, VD-514) -----
    Base64Encode => "base64.encode": [Ty::ListInt] -> Ty::ResultStrErr,
    Base64EncodeUrl => "base64.encode_url": [Ty::ListInt] -> Ty::ResultStrErr,
    Base64Decode => "base64.decode": [Ty::Str] -> Ty::ResultListIntErr,
    Base64DecodeUrl => "base64.decode_url": [Ty::Str] -> Ty::ResultListIntErr,
    Base64EncodeStr => "base64.encode_str": [Ty::Str] -> Ty::Str,
    Base64DecodeStr => "base64.decode_str": [Ty::Str] -> Ty::ResultStrErr,
    // ----- std.env (Sóng 118, VD-515) -----
    EnvGet => "env.get": [Ty::Str] -> Ty::OptStr,
    EnvHas => "env.has": [Ty::Str] -> Ty::Bool,
    EnvVars => "env.vars": [] -> Ty::Map(&Ty::Str, &Ty::Str),
    EnvOs => "env.os": [] -> Ty::Str,
    EnvArch => "env.arch": [] -> Ty::Str,
    EnvHomeDir => "env.home_dir": [] -> Ty::OptStr,
    EnvTempDir => "env.temp_dir": [] -> Ty::ResultStrErr,
    // ----- std.env tiện ích (Sóng 140, VD-538) -----
    EnvGetOr => "env.get_or": [Ty::Str, Ty::Str] -> Ty::Str,
    EnvRequire => "env.require": [Ty::Str] -> Ty::ResultStrErr,
    EnvParse => "env.parse": [Ty::Str] -> Ty::ResultMapStrErr,
    // ----- std.ini (Sóng 141, VD-539) -----
    IniParse => "ini.parse": [Ty::Str] -> Ty::ResultMapStrErr,
    IniEncode => "ini.encode": [Ty::Map(&Ty::Str, &Ty::Str)] -> Ty::ResultStrErr,
    // ----- std.io (Sóng 118, VD-515) -----
    IoEprint => "io.eprint": [Ty::Str] -> Ty::ResultUnitStr,
    IoEprintln => "io.eprintln": [Ty::Str] -> Ty::ResultUnitStr,
    IoIsTty => "io.is_tty": [] -> Ty::Bool,
    IoReadStdin => "io.read_stdin": [] -> Ty::ResultStrErr,
    // ----- std.rand (Sóng 120, VD-517) -----
    RandSeeded => "rand.seeded": [Ty::Int] -> Ty::ResultUnitStr,
    RandInt => "rand.int": [Ty::Int, Ty::Int] -> Ty::Int,
    RandFloat => "rand.float": [] -> Ty::Float,
    RandBool => "rand.bool": [] -> Ty::Bool,
    RandBytes => "rand.bytes": [Ty::Int] -> Ty::ListInt,
    RandUuid => "rand.uuid": [] -> Ty::Str,
    RandChoice => "rand.choice": [Ty::List(&Ty::Var(0))] -> Ty::Opt(&Ty::Var(0)),
    RandShuffle => "rand.shuffle": [Ty::List(&Ty::Var(0))] -> Ty::List(&Ty::Var(0)),
    // ----- std.url (Sóng 122, VD-519) -----
    UrlEncode => "url.encode": [Ty::Str] -> Ty::Str,
    UrlDecode => "url.decode": [Ty::Str] -> Ty::ResultStrErr,
    UrlParseQuery => "url.parse_query": [Ty::Str] -> Ty::Map(&Ty::Str, &Ty::Str),
    UrlBuildQuery => "url.build_query": [Ty::Map(&Ty::Str, &Ty::Str)] -> Ty::Str,
    UrlParse => "url.parse": [Ty::Str] -> Ty::ResultMapStrErr,
    UrlJoin => "url.join": [Ty::Str, Ty::Str] -> Ty::ResultStrErr,
    // ----- std.csv (Sóng 123, VD-520) -----
    CsvParse => "csv.parse": [Ty::Str] -> Ty::ResultListListStrErr,
    CsvEncode => "csv.encode": [Ty::List(&Ty::ListStr)] -> Ty::Str,
    // ----- std.csv delimiter tuỳ chỉnh (Sóng 137, VD-535) -----
    CsvParseWith => "csv.parse_with": [Ty::Str, Ty::Str] -> Ty::ResultListListStrErr,
    CsvEncodeWith => "csv.encode_with": [Ty::List(&Ty::ListStr), Ty::Str] -> Ty::ResultStrErr,
    // ----- std.regex (Sóng 124, VD-521) -----
    RegexIsValid => "regex.is_valid": [Ty::Str] -> Ty::Bool,
    RegexEscape => "regex.escape": [Ty::Str] -> Ty::Str,
    RegexIsMatch => "regex.is_match": [Ty::Str, Ty::Str] -> Ty::ResultBoolErr,
    RegexFind => "regex.find": [Ty::Str, Ty::Str] -> Ty::ResultOptStrErr,
    RegexFindAll => "regex.find_all": [Ty::Str, Ty::Str] -> Ty::ResultListStrStr,
    RegexReplaceFirst => "regex.replace_first": [Ty::Str, Ty::Str, Ty::Str] -> Ty::ResultStrErr,
    RegexReplaceAll => "regex.replace_all": [Ty::Str, Ty::Str, Ty::Str] -> Ty::ResultStrErr,
    RegexSplit => "regex.split": [Ty::Str, Ty::Str] -> Ty::ResultListStrStr,
    // ----- std.regex captures (Sóng 139, VD-537) -----
    RegexCaptures => "regex.captures": [Ty::Str, Ty::Str] -> Ty::ResultListOptStrErr,
    RegexCapturesAll => "regex.captures_all": [Ty::Str, Ty::Str] -> Ty::ResultListListOptStrErr,
    // ----- std.proc (Sóng 126, VD-523) -----
    ProcRun => "proc.run": [Ty::PathLike, Ty::ListStr, Ty::Str] -> Ty::ResultMapStrErr,
    ProcRunWith => "proc.run_with": [Ty::PathLike, Ty::ListStr, Ty::Str, Ty::PathLike, Ty::Map(&Ty::Str, &Ty::Str)] -> Ty::ResultMapStrErr,
    ProcRunOut => "proc.run_out": [Ty::PathLike, Ty::ListStr, Ty::Str] -> Ty::ResultProcOutErr,
    ProcRunWithOut => "proc.run_with_out": [Ty::PathLike, Ty::ListStr, Ty::Str, Ty::PathLike, Ty::Map(&Ty::Str, &Ty::Str)] -> Ty::ResultProcOutErr,
    ProcPid => "proc.pid": [] -> Ty::Int,
    ProcExit => "proc.exit": [Ty::Int] -> Ty::Never,
    // ----- std.bytes (Sóng 131, VD-528) -----
    BytesLen => "bytes.len": [Ty::Bytes] -> Ty::Int,
    BytesSlice => "bytes.slice": [Ty::Bytes, Ty::Int, Ty::Int] -> Ty::Bytes,
    BytesConcat => "bytes.concat": [Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    BytesFromStr => "bytes.from_str": [Ty::Str] -> Ty::Bytes,
    BytesToStr => "bytes.to_str": [Ty::Bytes] -> Ty::ResultStrErr,
    BytesHex => "bytes.hex": [Ty::Bytes] -> Ty::Str,
    BytesList => "bytes.list": [Ty::Bytes] -> Ty::ListInt,
    BytesFromList => "bytes.from_list": [Ty::List(&Ty::Int)] -> Ty::ResultBytesErr,
    BytesFromHex => "bytes.from_hex": [Ty::Str] -> Ty::ResultBytesErr,
    BytesStartsWith => "bytes.starts_with": [Ty::Bytes, Ty::Bytes] -> Ty::Bool,
    BytesEndsWith => "bytes.ends_with": [Ty::Bytes, Ty::Bytes] -> Ty::Bool,
    BytesIndexOf => "bytes.index_of": [Ty::Bytes, Ty::Bytes] -> Ty::OptInt,
    // ----- std.json helpers (Sóng 132, VD-529) -----
    JsonGetPath => "json.get_path": [Ty::Json, Ty::Str] -> Ty::OptJson,
    JsonAsStr => "json.as_str": [Ty::Json] -> Ty::OptStr,
    JsonAsInt => "json.as_int": [Ty::Json] -> Ty::OptInt,
    JsonAsFloat => "json.as_float": [Ty::Json] -> Ty::OptFloat,
    JsonAsBool => "json.as_bool": [Ty::Json] -> Ty::OptBool,
    JsonAsList => "json.as_list": [Ty::Json] -> Ty::OptListJson,
    JsonAsMap => "json.as_map": [Ty::Json] -> Ty::OptMapStrJson,
    JsonIsNull => "json.is_null": [Ty::Json] -> Ty::Bool,
    // ----- std.json pointer/merge_patch (Sóng 136, VD-534) -----
    JsonPointer => "json.pointer": [Ty::Json, Ty::Str] -> Ty::OptJson,
    JsonMergePatch => "json.merge_patch": [Ty::Json, Ty::Json] -> Ty::Json,
    // ----- std.toml (Sóng 133, VD-530) -----
    TomlDecode => "toml.decode": [Ty::Str] -> Ty::ResultJsonErr,
    TomlEncode => "toml.encode": [Ty::Json] -> Ty::ResultStrErr,
    // ----- std.args (Sóng 134, VD-532) -----
    ArgsParse => "args.parse": [Ty::ListStr, Ty::ListStr] -> Ty::ResultJsonErr,
    ArgsHelp => "args.help": [Ty::Str, Ty::ListStr] -> Ty::Str,
    // ----- std.log (Sóng 135, VD-533) -----
    LogDebug => "log.debug": [Ty::Str] -> Ty::ResultUnitStr,
    LogInfo => "log.info": [Ty::Str] -> Ty::ResultUnitStr,
    LogWarn => "log.warn": [Ty::Str] -> Ty::ResultUnitStr,
    LogError => "log.error": [Ty::Str] -> Ty::ResultUnitStr,
    LogWithFields => "log.with_fields": [Ty::Str, Ty::Str, Ty::Map(&Ty::Str, &Ty::Str)] -> Ty::ResultUnitStr,
    // ----- std.list analytics (Sóng 144, VD-542) -----
    ListFrequency => "list.frequency": [Ty::List(&Ty::Var(0))] -> Ty::Map(&Ty::Var(0), &Ty::Int),
    ListGroupBy => "list.group_by": [Ty::List(&Ty::Var(0)), Ty::FnStr] -> Ty::Map(&Ty::Str, &Ty::List(&Ty::Var(0))),
    ListPartition => "list.partition": [Ty::List(&Ty::Var(0)), Ty::FnBool] -> Ty::List(&Ty::List(&Ty::Var(0))),
    // ----- std.str parse/format (Sóng 145, VD-543) -----
    StrParseBool => "str.parse_bool": [Ty::Str] -> Ty::OptBool,
    StrToFixed => "str.to_fixed": [Ty::Float, Ty::Int] -> Ty::ResultStrErr,
    // ----- std.semver (Sóng 146, VD-544) -----
    SemverIsValid => "semver.is_valid": [Ty::Str] -> Ty::Bool,
    SemverCompare => "semver.compare": [Ty::Str, Ty::Str] -> Ty::ResultIntErr,
    // ----- std.math int (Sóng 147, VD-545) -----
    MathGcd => "math.gcd": [Ty::Int, Ty::Int] -> Ty::Int,
    MathLcm => "math.lcm": [Ty::Int, Ty::Int] -> Ty::Int,
    MathIsPrime => "math.is_prime": [Ty::Int] -> Ty::Bool,
    // ----- std.list sort desc (Sóng 149, VD-547) -----
    ListSortDesc => "list.sort_desc": [Ty::List(&Ty::Var(0))] -> Ty::List(&Ty::Var(0)),
    ListSortByDesc => "list.sort_by_desc": [Ty::List(&Ty::Var(0)), Ty::FnKhoa] -> Ty::List(&Ty::Var(0)),
    // ----- std.fs JSON (Sóng 150, VD-548) -----
    FsReadJson => "fs.read_json": [Ty::PathLike] -> Ty::ResultJsonErr,
    FsWriteJson => "fs.write_json": [Ty::PathLike, Ty::Var(0)] -> Ty::ResultUnitStr,
    // ----- std.str chars (Sóng 151, VD-549) -----
    StrChars => "str.chars": [Ty::Str] -> Ty::ListStr,
    StrFromChars => "str.from_chars": [Ty::ListStr] -> Ty::ResultStrErr,
    // ----- std.map invert (Sóng 153, VD-551) -----
    MapInvert => "map.invert": [Ty::Map(&Ty::Var(0), &Ty::Var(1))] -> Ty::Map(&Ty::Var(1), &Ty::Var(0)),
    // ----- std.list reduce (Sóng 154, VD-552) -----
    ListReduce => "list.reduce": [Ty::List(&Ty::Var(0)), Ty::Var(1), Ty::Fn2] -> Ty::Var(1),
    // ----- std.map filter (Sóng 156, VD-554) -----
    MapFilter => "map.filter": [Ty::Map(&Ty::Var(0), &Ty::Var(1)), Ty::Fn2Bool] -> Ty::Map(&Ty::Var(0), &Ty::Var(1)),
    // ----- std.map insert (Sóng 158, VD-556) -----
    MapInsert => "map.insert": [Ty::Map(&Ty::Var(1), &Ty::Var(2)), Ty::Var(1), Ty::Var(2)] -> Ty::Map(&Ty::Var(1), &Ty::Var(2)),
    // ----- std.io read_line (VD-595): thêm cuối bảng để giữ nguyên index các hàm cũ -----
    IoReadLine => "io.read_line": [] -> Ty::ResultStrErr,
    // ----- ST-528 (VD-622): 5 hàm thêm cuối bảng, giữ nguyên index cũ -----
    MathAtan => "math.atan": [Ty::Float] -> Ty::Float,
    MathCbrt => "math.cbrt": [Ty::Float] -> Ty::Float,
    MathTanh => "math.tanh": [Ty::Float] -> Ty::Float,
    JsonEncodeLines => "json.encode_lines": [Ty::List(&Ty::Json)] -> Ty::ResultStrErr,
    StrIsAlphabetic => "str.is_alphabetic": [Ty::Str] -> Ty::Bool,
    // ----- ST-536 (VD-627): 6 hàm hyperbolic/exp2, append cuối để giữ index cũ -----
    MathSinh => "math.sinh": [Ty::Float] -> Ty::Float,
    MathCosh => "math.cosh": [Ty::Float] -> Ty::Float,
    MathAsinh => "math.asinh": [Ty::Float] -> Ty::Float,
    MathAcosh => "math.acosh": [Ty::Float] -> Ty::Float,
    MathAtanh => "math.atanh": [Ty::Float] -> Ty::Float,
    MathExp2 => "math.exp2": [Ty::Float] -> Ty::Float,
    // ----- ST-553 (VD-632): list.first/last + map.get, append cuối giữ nguyên index cũ -----
    ListFirst => "list.first": [Ty::List(&Ty::Var(0))] -> Ty::Opt(&Ty::Var(0)),
    ListLast => "list.last": [Ty::List(&Ty::Var(0))] -> Ty::Opt(&Ty::Var(0)),
    MapGet => "map.get": [Ty::Map(&Ty::Var(1), &Ty::Var(2)), Ty::Var(1)] -> Ty::Opt(&Ty::Var(2)),
    // ----- ST-557 (VD-637): xoá thư mục, append cuối giữ nguyên index cũ -----
    FsRemoveDir => "fs.remove_dir": [Ty::PathLike] -> Ty::ResultUnitStr,
    FsRemoveAll => "fs.remove_all": [Ty::PathLike] -> Ty::ResultUnitStr,
    // ----- ST-560 (VD-641): 6 hàm tra cứu/tiện dụng thường gặp, append cuối giữ index cũ -----
    ListFind => "list.find": [Ty::List(&Ty::Var(0)), Ty::FnBool] -> Ty::Opt(&Ty::Var(0)),
    ListPosition => "list.position": [Ty::List(&Ty::Var(0)), Ty::FnBool] -> Ty::OptInt,
    ListAny => "list.any": [Ty::List(&Ty::Var(0)), Ty::FnBool] -> Ty::Bool,
    ListAll => "list.all": [Ty::List(&Ty::Var(0)), Ty::FnBool] -> Ty::Bool,
    MapKeysSorted => "map.keys_sorted": [Ty::Map(&Ty::Var(1), &Ty::Var(2))] -> Ty::List(&Ty::Var(1)),
    StrReverse => "str.reverse": [Ty::Str] -> Ty::Str,
    // ----- ST-564 (VD-642): độ lệch chuẩn dân số -----
    ListStdev => "list.stdev": [Ty::List(&Ty::Float)] -> Ty::OptFloat,
    // ----- ST-565 (VD-643): định dạng UTC tuỳ biến -----
    TimeFormat => "time.format": [Ty::Int, Ty::Str] -> Ty::ResultStrErr,
    // ----- ST-566 (VD-644): mốc sửa cuối -----
    FsModified => "fs.modified": [Ty::PathLike] -> Ty::ResultIntErr,
    // ----- ST-567 (VD-646): predicate tiện dụng list + xoá tiền tố/đuôi str -----
    ListCount => "list.count": [Ty::List(&Ty::Var(0)), Ty::FnBool] -> Ty::Int,
    ListTakeWhile => "list.take_while": [Ty::List(&Ty::Var(0)), Ty::FnBool] -> Ty::List(&Ty::Var(0)),
    ListDropWhile => "list.drop_while": [Ty::List(&Ty::Var(0)), Ty::FnBool] -> Ty::List(&Ty::Var(0)),
    StrRemovePrefix => "str.remove_prefix": [Ty::Str, Ty::Str] -> Ty::Str,
    StrRemoveSuffix => "str.remove_suffix": [Ty::Str, Ty::Str] -> Ty::Str,
    // ----- ST-569 (VD-647): min/max theo khoá + xoá theo chỉ số -----
    ListMinBy => "list.min_by": [Ty::List(&Ty::Var(0)), Ty::FnKhoa] -> Ty::Opt(&Ty::Var(0)),
    ListMaxBy => "list.max_by": [Ty::List(&Ty::Var(0)), Ty::FnKhoa] -> Ty::Opt(&Ty::Var(0)),
    ListRemoveAt => "list.remove_at": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::Var(0)),
    // ----- ST-575 (VD-650): vòng 3 — parse có mặc định + tổng theo khoá -----
    StrParseIntOr => "str.parse_int_or": [Ty::Str, Ty::Int] -> Ty::Int,
    ListSumBy => "list.sum_by": [Ty::List(&Ty::Var(0)), Ty::FnKhoa] -> Ty::Int,
    // ----- ST-575 (VD-650): tiện ích int scalar + chèn danh sách (Iceman) -----
    MathMinInt => "math.min_int": [Ty::Int, Ty::Int] -> Ty::Int,
    MathMaxInt => "math.max_int": [Ty::Int, Ty::Int] -> Ty::Int,
    MathClampInt => "math.clamp_int": [Ty::Int, Ty::Int, Ty::Int] -> Ty::Int,
    MathSignumInt => "math.signum_int": [Ty::Int] -> Ty::Int,
    ListInsert => "list.insert": [Ty::List(&Ty::Var(0)), Ty::Int, Ty::Var(0)] -> Ty::List(&Ty::Var(0)),
    // ----- ST-579 (VD-651): get_path có kiểu + parse float mặc định -----
    JsonGetPathStr => "json.get_path_str": [Ty::Json, Ty::Str] -> Ty::OptStr,
    JsonGetPathInt => "json.get_path_int": [Ty::Json, Ty::Str] -> Ty::OptInt,
    JsonGetPathBool => "json.get_path_bool": [Ty::Json, Ty::Str] -> Ty::OptBool,
    JsonGetPathFloat => "json.get_path_float": [Ty::Json, Ty::Str] -> Ty::OptFloat,
    StrParseFloatOr => "str.parse_float_or": [Ty::Str, Ty::Float] -> Ty::Float,
    // ----- ST-580 (VD-652): pointer có kiểu + parse bool mặc định -----
    JsonPointerStr => "json.pointer_str": [Ty::Json, Ty::Str] -> Ty::OptStr,
    JsonPointerInt => "json.pointer_int": [Ty::Json, Ty::Str] -> Ty::OptInt,
    JsonPointerBool => "json.pointer_bool": [Ty::Json, Ty::Str] -> Ty::OptBool,
    JsonPointerFloat => "json.pointer_float": [Ty::Json, Ty::Str] -> Ty::OptFloat,
    StrParseBoolOr => "str.parse_bool_or": [Ty::Str, Ty::Bool] -> Ty::Bool,
    // ----- ST-583 (VD-654): tiện ích fs/csv/regex/sqlite/list -----
    FsWriteLines => "fs.write_lines": [Ty::PathLike, Ty::List(&Ty::Str)] -> Ty::ResultUnitStr,
    CsvColumnIndex => "csv.column_index": [Ty::List(&Ty::Str), Ty::Str] -> Ty::OptInt,
    RegexGroup => "regex.group": [Ty::Str, Ty::Str, Ty::Int] -> Ty::ResultOptStrErr,
    SqliteAsInt => "sqlite.as_int": [Ty::SqlValue] -> Ty::OptInt,
    ListTakeLast => "list.take_last": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::Var(0)),
    // ----- ST-585 (VD-656): tiện ích list đối xứng + SqlValue có kiểu -----
    ListDropLast => "list.drop_last": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::Var(0)),
    ListSplitAt => "list.split_at": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::List(&Ty::Var(0))),
    ListRepeat => "list.repeat": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::Var(0)),
    SqliteAsStr => "sqlite.as_str": [Ty::SqlValue] -> Ty::OptStr,
    SqliteAsFloat => "sqlite.as_float": [Ty::SqlValue] -> Ty::OptFloat,
    // ----- ST-594 (VD-663): API vòng 8 — json typed getter + csv/fs/sqlite -----
    JsonGetPathList => "json.get_path_list": [Ty::Json, Ty::Str] -> Ty::OptListJson,
    JsonGetPathMap => "json.get_path_map": [Ty::Json, Ty::Str] -> Ty::OptMapStrJson,
    CsvColumn => "csv.column": [Ty::List(&Ty::List(&Ty::Str)), Ty::Int] -> Ty::ResultListStrStr,
    FsCopyAll => "fs.copy_all": [Ty::PathLike, Ty::PathLike] -> Ty::ResultUnitStr,
    SqliteRowMaps => "sqlite.row_maps": [Ty::RowSet] -> Ty::List(&Ty::Map(&Ty::Str, &Ty::SqlValue)),
    // ----- ST-597 (VD-664): đặt giá trị tại dot-path -----
    JsonSetPath => "json.set_path": [Ty::Json, Ty::Str, Ty::Json] -> Ty::ResultJsonErr,
    JsonRemovePath => "json.remove_path": [Ty::Json, Ty::Str] -> Ty::ResultJsonErr,
    // ----- ST-601 (VD-668): HTTP lấy JSON — composition trên `http.get`, không đụng async_http -----
    HttpGetJson => "http.get_json": [Ty::Str] -> Ty::ResultJsonErr,
    // ----- ST-603 (VD-671): sửa/xoá theo JSON Pointer (khoá chứa `.`/`/`/`~`) -----
    JsonSetPointer => "json.set_pointer": [Ty::Json, Ty::Str, Ty::Json] -> Ty::ResultJsonErr,
    JsonRemovePointer => "json.remove_pointer": [Ty::Json, Ty::Str] -> Ty::ResultJsonErr,
    // ----- ST-607 (VD-674): CSV có header → list[map[str, str]] -----
    CsvRecords => "csv.records": [Ty::List(&Ty::List(&Ty::Str))] -> Ty::List(&Ty::Map(&Ty::Str, &Ty::Str)),
    // ----- ST-609 (VD-676): chiều ngược `records` — map → CSV (có schema `cols`) -----
    CsvEncodeRecords => "csv.encode_records": [Ty::List(&Ty::Map(&Ty::Str, &Ty::Str)), Ty::List(&Ty::Str)] -> Ty::ResultStrErr,
    // ----- ST-608 (VD-675): bản timeout của http.get_json -----
    HttpGetJsonTimeout => "http.get_json_timeout": [Ty::Str, Ty::Int] -> Ty::ResultJsonErr,
    // ----- ST-702 (VD-753): checksum CRC-32 (IEEE) -----
    HashCrc32 => "hash.crc32": [Ty::Bytes] -> Ty::Int,
    // ----- ST-793: 2 hàm tiện dụng thường gặp (append cuối giữ nguyên index cũ) -----
    ListMinMax => "list.min_max": [Ty::List(&Ty::Var(0))] -> Ty::Opt(&Ty::Tuple(&[Ty::Var(0), Ty::Var(0)])),
    MapValuesSorted => "map.values_sorted": [Ty::Map(&Ty::Var(1), &Ty::Var(2))] -> Ty::List(&Ty::Var(2)),
    // ----- ST-874 (VD-898): streaming O(1) RAM, append cuối giữ nguyên index cũ -----
    FsReadLinesStream => "fs.read_lines_stream": [Ty::PathLike] -> Ty::ResultStreamStrErr,
    CsvStream => "csv.stream": [Ty::PathLike] -> Ty::ResultStreamListStrErr,
    JsonDecodeLinesStream => "json.decode_lines_stream": [Ty::PathLike] -> Ty::ResultStreamJsonErr,
    // ----- ST-875 (VD-899): bit & binary endian, append cuối giữ nguyên index cũ -----
    BitBand => "bit.band": [Ty::Int, Ty::Int] -> Ty::Int,
    BitBor => "bit.bor": [Ty::Int, Ty::Int] -> Ty::Int,
    BitBxor => "bit.bxor": [Ty::Int, Ty::Int] -> Ty::Int,
    BitBnot => "bit.bnot": [Ty::Int] -> Ty::Int,
    BitShl => "bit.shl": [Ty::Int, Ty::Int] -> Ty::ResultIntErr,
    BitShr => "bit.shr": [Ty::Int, Ty::Int] -> Ty::ResultIntErr,
    BitUshr => "bit.ushr": [Ty::Int, Ty::Int] -> Ty::ResultIntErr,
    BytesReadU16Le => "bytes.read_u16_le": [Ty::Bytes, Ty::Int] -> Ty::OptInt,
    BytesReadU16Be => "bytes.read_u16_be": [Ty::Bytes, Ty::Int] -> Ty::OptInt,
    BytesReadU32Le => "bytes.read_u32_le": [Ty::Bytes, Ty::Int] -> Ty::OptInt,
    BytesReadU32Be => "bytes.read_u32_be": [Ty::Bytes, Ty::Int] -> Ty::OptInt,
    BytesReadU64Le => "bytes.read_u64_le": [Ty::Bytes, Ty::Int] -> Ty::OptInt,
    BytesReadU64Be => "bytes.read_u64_be": [Ty::Bytes, Ty::Int] -> Ty::OptInt,
    BytesWriteU16Le => "bytes.write_u16_le": [Ty::Bytes, Ty::Int, Ty::Int] -> Ty::ResultBytesErr,
    BytesWriteU16Be => "bytes.write_u16_be": [Ty::Bytes, Ty::Int, Ty::Int] -> Ty::ResultBytesErr,
    BytesWriteU32Le => "bytes.write_u32_le": [Ty::Bytes, Ty::Int, Ty::Int] -> Ty::ResultBytesErr,
    BytesWriteU32Be => "bytes.write_u32_be": [Ty::Bytes, Ty::Int, Ty::Int] -> Ty::ResultBytesErr,
    BytesWriteU64Le => "bytes.write_u64_le": [Ty::Bytes, Ty::Int, Ty::Int] -> Ty::ResultBytesErr,
    BytesWriteU64Be => "bytes.write_u64_be": [Ty::Bytes, Ty::Int, Ty::Int] -> Ty::ResultBytesErr,
    // ----- ST-876 (VD-900): SQLite transaction + as_bool + row_map -----
    SqliteTransaction => "sqlite.transaction": [Ty::Str, Ty::FnResult] -> Ty::ResultVarErr,
    SqliteAsBool => "sqlite.as_bool": [Ty::SqlValue] -> Ty::OptBool,
    SqliteRowMap => "sqlite.row_map": [Ty::RowSet, Ty::Int] -> Ty::Opt(&Ty::Map(&Ty::Str, &Ty::SqlValue)),
    // ----- ST-877 (VD-901): fs temp, proc.spawn streaming, std/term -----
    FsTempDir => "fs.temp_dir": [Ty::Str] -> Ty::ResultStrErr,
    FsTempFile => "fs.temp_file": [Ty::Str] -> Ty::ResultStrErr,
    ProcSpawn => "proc.spawn": [Ty::PathLike, Ty::List(&Ty::Str), Ty::Str] -> Ty::ResultStreamStrErr,
    TermSupportsColor => "term.supports_color": [] -> Ty::Bool,
    TermPaint => "term.paint": [Ty::Str, Ty::Str] -> Ty::ResultStrErr,
    TermTable => "term.table": [Ty::List(&Ty::Str), Ty::List(&Ty::List(&Ty::Str))] -> Ty::Str,
    TermWidth => "term.width": [Ty::Str] -> Ty::Int,
    // ----- ST-975: bù API gap (append cuối bảng, index cũ giữ nguyên) -----
    BytesGet => "bytes.get": [Ty::Bytes, Ty::Int] -> Ty::OptInt,
    ListGetOr => "list.get_or": [Ty::List(&Ty::Var(0)), Ty::Int, Ty::Var(0)] -> Ty::Var(0),
    Base64EncodeBytes => "base64.encode_bytes": [Ty::Bytes] -> Ty::Str,
    Base64DecodeBytes => "base64.decode_bytes": [Ty::Str] -> Ty::ResultBytesErr,
    // **ST-1489 (0.19-1/VD-1062/ADR-050)**: biến thể URL-safe RFC 4648 §5 (không padding) cho `bytes`.
    Base64EncodeUrlBytes => "base64.encode_url_bytes": [Ty::Bytes] -> Ty::Str,
    Base64DecodeUrlBytes => "base64.decode_url_bytes": [Ty::Str] -> Ty::ResultBytesErr,
    // ----- ST-950b (VD-927): proc.spawn_with (append cuối bảng, index cũ giữ nguyên) -----
    ProcSpawnWith => "proc.spawn_with": [Ty::PathLike, Ty::List(&Ty::Str), Ty::Str, Ty::Int, Ty::Int, Ty::Str] -> Ty::ResultStreamStrErr,
    // ----- ST-1373 (VD-1007/ADR-039): std/text + std/compress (append cuối, index cũ giữ nguyên) -----
    TextNormalize => "text.normalize": [Ty::Str, Ty::Str] -> Ty::ResultStrErr,
    TextCasefold => "text.casefold": [Ty::Str] -> Ty::Str,
    TextGraphemes => "text.graphemes": [Ty::Str] -> Ty::ListStr,
    TextWordCount => "text.word_count": [Ty::Str] -> Ty::Int,
    CompressGzipEncode => "compress.gzip_encode": [Ty::Bytes] -> Ty::ResultBytesErr,
    CompressGzipDecode => "compress.gzip_decode": [Ty::Bytes] -> Ty::ResultBytesErr,
    CompressZlibEncode => "compress.zlib_encode": [Ty::Bytes] -> Ty::ResultBytesErr,
    CompressZlibDecode => "compress.zlib_decode": [Ty::Bytes] -> Ty::ResultBytesErr,
    // ----- ST-1376 (0.13-4d/5d, ADR-039): std/coll + std/testing (append cuối, giữ index cũ) -----
    CollSortedInsert => "coll.sorted_insert": [Ty::List(&Ty::Var(0)), Ty::Var(0)] -> Ty::ResultListVarErr,
    CollSortedRemove => "coll.sorted_remove": [Ty::List(&Ty::Var(0)), Ty::Var(0)] -> Ty::ResultListVarErr,
    CollMergeSorted => "coll.merge_sorted": [Ty::List(&Ty::Var(0)), Ty::List(&Ty::Var(0))] -> Ty::ResultListVarErr,
    CollRotateLeft => "coll.rotate_left": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::Var(0)),
    CollRotateRight => "coll.rotate_right": [Ty::List(&Ty::Var(0)), Ty::Int] -> Ty::List(&Ty::Var(0)),
    TestingAssertEq => "testing.assert_eq": [Ty::Var(0), Ty::Var(0)] -> Ty::ResultUnitStr,
    TestingAssertNe => "testing.assert_ne": [Ty::Var(0), Ty::Var(0)] -> Ty::ResultUnitStr,
    TestingAssertTrue => "testing.assert_true": [Ty::Bool] -> Ty::ResultUnitStr,
    TestingAssertFalse => "testing.assert_false": [Ty::Bool] -> Ty::ResultUnitStr,
    TestingAssertOk => "testing.assert_ok": [Ty::ResultVarErr] -> Ty::ResultUnitStr,
    TestingAssertErr => "testing.assert_err": [Ty::ResultVarErr] -> Ty::ResultUnitStr,
    // ----- ST-1375 (0.13-4): thời gian RFC 3339 + số học ms (append cuối bảng, index cũ giữ nguyên) -----
    TimeParseRfc3339 => "time.parse_rfc3339": [Ty::Str] -> Ty::ResultIntErr,
    TimeFormatRfc3339 => "time.format_rfc3339": [Ty::Int] -> Ty::ResultStrErr,
    TimeFormatRfc3339Offset => "time.format_rfc3339_offset": [Ty::Int, Ty::Int] -> Ty::ResultStrErr,
    TimeAddMs => "time.add_ms": [Ty::Int, Ty::Int] -> Ty::ResultIntErr,
    TimeStartOfDay => "time.start_of_day": [Ty::Int] -> Ty::ResultIntErr,
    TimeNowRfc3339 => "time.now_rfc3339": [] -> Ty::ResultStrErr,
    // ----- ST-1382 (VD-1007/ADR-039): crypto.blake3 + blake3_bytes (append cuối, index cũ giữ nguyên) -----
    CryptoBlake3 => "crypto.blake3": [Ty::Str] -> Ty::Str,
    CryptoBlake3Bytes => "crypto.blake3_bytes": [Ty::List(&Ty::Int)] -> Ty::ResultStrErr,
    // ----- ST-1380 (ADR-039/ADR-041): std/shell — quoting/join/split POSIX + Windows thuần Rust -----
    ShellQuotePosix => "shell.quote_posix": [Ty::Str] -> Ty::ResultStrErr,
    ShellQuoteWindows => "shell.quote_windows": [Ty::Str] -> Ty::ResultStrErr,
    ShellJoinPosix => "shell.join_posix": [Ty::ListStr] -> Ty::ResultStrErr,
    ShellJoinWindows => "shell.join_windows": [Ty::ListStr] -> Ty::ResultStrErr,
    ShellSplitPosix => "shell.split_posix": [Ty::Str] -> Ty::ResultListStrErr,
    ShellSplitWindows => "shell.split_windows": [Ty::Str] -> Ty::ResultListStrErr,
    // ----- ST-1385 (0.13-4a/ADR-037): múi giờ IANA + DST từ TZif (append cuối, index cũ giữ nguyên) -----
    TimeZoneOffset => "time.zone_offset": [Ty::Int, Ty::Str] -> Ty::ResultIntErr,
    TimeFormatRfc3339Zone => "time.format_rfc3339_zone": [Ty::Int, Ty::Str] -> Ty::ResultStrErr,
    // ----- ST-1393 (0.14-1, VD-1010): kiểu thời gian hạng nhất + múi giờ/DST -----
    TimeInstantNow => "time.instant_now": [] -> Ty::Instant,
    TimeInstantFromMs => "time.instant_from_ms": [Ty::Int] -> Ty::ResultInstantErr,
    TimeInstantMs => "time.instant_ms": [Ty::Instant] -> Ty::Int,
    TimeInstantAddMs => "time.instant_add_ms": [Ty::Instant, Ty::Int] -> Ty::ResultInstantErr,
    TimeInstantDiffMs => "time.instant_diff_ms": [Ty::Instant, Ty::Instant] -> Ty::Int,
    TimeInstantFormatUtc => "time.instant_format_utc": [Ty::Instant] -> Ty::ResultStrErr,
    TimeDateTimeNow => "time.datetime_now": [] -> Ty::DateTime,
    TimeDateTimeFromMs => "time.datetime_from_ms": [Ty::Int, Ty::Int] -> Ty::ResultDateTimeErr,
    TimeDateTimeParse => "time.datetime_parse": [Ty::Str] -> Ty::ResultDateTimeErr,
    TimeDateTimeFormat => "time.datetime_format": [Ty::DateTime] -> Ty::ResultStrErr,
    TimeDateTimeInstant => "time.datetime_instant": [Ty::DateTime] -> Ty::Instant,
    TimeDateTimeMs => "time.datetime_ms": [Ty::DateTime] -> Ty::Int,
    TimeDateTimeOffset => "time.datetime_offset": [Ty::DateTime] -> Ty::Int,
    TimeDateTimePlain => "time.datetime_plain": [Ty::DateTime] -> Ty::ResultPlainDateTimeErr,
    TimeDateTimeAddMs => "time.datetime_add_ms": [Ty::DateTime, Ty::Int] -> Ty::ResultDateTimeErr,
    TimeDateTimeWeekday => "time.datetime_weekday": [Ty::DateTime] -> Ty::ResultIntErr,
    TimeZoneParse => "time.zone": [Ty::Str] -> Ty::ResultTimeZoneErr,
    TimeZoneUtc => "time.zone_utc": [] -> Ty::TimeZone,
    TimeZoneFixed => "time.zone_fixed": [Ty::Int] -> Ty::ResultTimeZoneErr,
    TimeZoneName => "time.zone_name": [Ty::TimeZone] -> Ty::Str,
    TimeZoneIsFixed => "time.zone_is_fixed": [Ty::TimeZone] -> Ty::Bool,
    TimeZoneOffsetAt => "time.zone_offset_at": [Ty::TimeZone, Ty::Instant] -> Ty::ResultIntErr,
    TimeInZone => "time.in_zone": [Ty::Instant, Ty::TimeZone] -> Ty::ResultZonedDateTimeErr,
    TimeZonedFromMs => "time.zoned_from_ms": [Ty::Int, Ty::TimeZone] -> Ty::ResultZonedDateTimeErr,
    TimeZonedFromPlain => "time.zoned_from_plain": [Ty::PlainDateTime, Ty::TimeZone, Ty::Str] -> Ty::ResultZonedDateTimeErr,
    TimeZonedInstant => "time.zoned_instant": [Ty::ZonedDateTime] -> Ty::Instant,
    TimeZonedMs => "time.zoned_ms": [Ty::ZonedDateTime] -> Ty::Int,
    TimeZonedZone => "time.zoned_zone": [Ty::ZonedDateTime] -> Ty::TimeZone,
    TimeZonedOffset => "time.zoned_offset": [Ty::ZonedDateTime] -> Ty::Int,
    TimeZonedFormat => "time.zoned_format": [Ty::ZonedDateTime] -> Ty::ResultStrErr,
    TimeZonedPlain => "time.zoned_plain": [Ty::ZonedDateTime] -> Ty::ResultPlainDateTimeErr,
    TimeZonedDateTime => "time.zoned_datetime": [Ty::ZonedDateTime] -> Ty::DateTime,
    TimeZonedWithZone => "time.zoned_with_zone": [Ty::ZonedDateTime, Ty::TimeZone] -> Ty::ResultZonedDateTimeErr,
    TimeZonedAddMs => "time.zoned_add_ms": [Ty::ZonedDateTime, Ty::Int] -> Ty::ResultZonedDateTimeErr,
    TimeZonedStartOfDay => "time.zoned_start_of_day": [Ty::ZonedDateTime] -> Ty::ResultZonedDateTimeErr,
    TimeDate => "time.date": [Ty::Int, Ty::Int, Ty::Int] -> Ty::ResultPlainDateErr,
    TimeDateParse => "time.date_parse": [Ty::Str] -> Ty::ResultPlainDateErr,
    TimeDateYear => "time.date_year": [Ty::PlainDate] -> Ty::Int,
    TimeDateMonth => "time.date_month": [Ty::PlainDate] -> Ty::Int,
    TimeDateDay => "time.date_day": [Ty::PlainDate] -> Ty::Int,
    TimeDateWeekday => "time.date_weekday": [Ty::PlainDate] -> Ty::Int,
    TimeDateFormat => "time.date_format": [Ty::PlainDate] -> Ty::Str,
    TimeDateAddDays => "time.date_add_days": [Ty::PlainDate, Ty::Int] -> Ty::ResultPlainDateErr,
    TimeDateDiffDays => "time.date_diff_days": [Ty::PlainDate, Ty::PlainDate] -> Ty::Int,
    TimePlainTime => "time.plain_time": [Ty::Int, Ty::Int, Ty::Int, Ty::Int] -> Ty::ResultPlainTimeErr,
    TimePlainTimeParse => "time.plain_time_parse": [Ty::Str] -> Ty::ResultPlainTimeErr,
    TimePlainTimeHour => "time.plain_time_hour": [Ty::PlainTime] -> Ty::Int,
    TimePlainTimeMinute => "time.plain_time_minute": [Ty::PlainTime] -> Ty::Int,
    TimePlainTimeSecond => "time.plain_time_second": [Ty::PlainTime] -> Ty::Int,
    TimePlainTimeMs => "time.plain_time_ms": [Ty::PlainTime] -> Ty::Int,
    TimePlainTimeFormat => "time.plain_time_format": [Ty::PlainTime] -> Ty::Str,
    TimePlainTimeAddMs => "time.plain_time_add_ms": [Ty::PlainTime, Ty::Int] -> Ty::ResultPlainTimeErr,
    TimePlainDateTime => "time.plain_datetime": [Ty::PlainDate, Ty::PlainTime] -> Ty::PlainDateTime,
    TimePlainDateTimeParts => "time.plain_datetime_parts": [Ty::Int, Ty::Int, Ty::Int, Ty::Int, Ty::Int, Ty::Int, Ty::Int] -> Ty::ResultPlainDateTimeErr,
    TimePlainDateTimeParse => "time.plain_datetime_parse": [Ty::Str] -> Ty::ResultPlainDateTimeErr,
    TimePlainDateTimeDate => "time.plain_datetime_date": [Ty::PlainDateTime] -> Ty::PlainDate,
    TimePlainDateTimeTime => "time.plain_datetime_time": [Ty::PlainDateTime] -> Ty::PlainTime,
    TimePlainDateTimeWeekday => "time.plain_datetime_weekday": [Ty::PlainDateTime] -> Ty::Int,
    TimePlainDateTimeFormat => "time.plain_datetime_format": [Ty::PlainDateTime] -> Ty::Str,
    TimePlainDateTimeAddMs => "time.plain_datetime_add_ms": [Ty::PlainDateTime, Ty::Int] -> Ty::ResultPlainDateTimeErr,
    TimePlainDateTimeAtOffset => "time.plain_datetime_at_offset": [Ty::PlainDateTime, Ty::Int] -> Ty::ResultDateTimeErr,
    TimePlainDateTimeMs => "time.plain_datetime_ms": [Ty::PlainDateTime] -> Ty::ResultIntErr,
    TimePlainDateTimeFromMs => "time.plain_datetime_from_ms": [Ty::Int] -> Ty::ResultPlainDateTimeErr,
    // ----- std.sync (**ST-1418/0.15-2B**, closure-scoped non-poisoning) -----
    SyncAtomicIntNew => "sync.atomic_int_new": [Ty::Int] -> Ty::AtomicInt,
    SyncAtomicIntLoad => "sync.atomic_int_load": [Ty::AtomicInt] -> Ty::Int,
    SyncAtomicIntStore => "sync.atomic_int_store": [Ty::AtomicInt, Ty::Int] -> Ty::Int,
    SyncAtomicIntAdd => "sync.atomic_int_add": [Ty::AtomicInt, Ty::Int] -> Ty::Int,
    SyncAtomicIntSub => "sync.atomic_int_sub": [Ty::AtomicInt, Ty::Int] -> Ty::Int,
    SyncAtomicIntSwap => "sync.atomic_int_swap": [Ty::AtomicInt, Ty::Int] -> Ty::Int,
    SyncAtomicIntCas => "sync.atomic_int_cas": [Ty::AtomicInt, Ty::Int, Ty::Int] -> Ty::Bool,
    SyncAtomicBoolNew => "sync.atomic_bool_new": [Ty::Bool] -> Ty::AtomicBool,
    SyncAtomicBoolLoad => "sync.atomic_bool_load": [Ty::AtomicBool] -> Ty::Bool,
    SyncAtomicBoolStore => "sync.atomic_bool_store": [Ty::AtomicBool, Ty::Bool] -> Ty::Bool,
    SyncAtomicBoolSwap => "sync.atomic_bool_swap": [Ty::AtomicBool, Ty::Bool] -> Ty::Bool,
    SyncAtomicBoolCas => "sync.atomic_bool_cas": [Ty::AtomicBool, Ty::Bool, Ty::Bool] -> Ty::Bool,
    SyncMutexNew => "sync.mutex_new": [] -> Ty::Mutex,
    SyncMutexWith => "sync.mutex_with": [Ty::Mutex, Ty::FnResult] -> Ty::ResultVarErr,
    SyncRwLockNew => "sync.rwlock_new": [] -> Ty::RwLock,
    SyncRwLockRead => "sync.rwlock_read": [Ty::RwLock, Ty::FnResult] -> Ty::ResultVarErr,
    SyncRwLockWrite => "sync.rwlock_write": [Ty::RwLock, Ty::FnResult] -> Ty::ResultVarErr,
    SyncOnceNew => "sync.once_new": [] -> Ty::Once,
    SyncOnceWith => "sync.once_with": [Ty::Once, Ty::FnResult] -> Ty::ResultBoolErr,
    SyncWaitGroupNew => "sync.waitgroup_new": [] -> Ty::WaitGroup,
    SyncWaitGroupAdd => "sync.waitgroup_add": [Ty::WaitGroup, Ty::Int] -> Ty::ResultIntErr,
    SyncWaitGroupDone => "sync.waitgroup_done": [Ty::WaitGroup] -> Ty::ResultIntErr,
    SyncWaitGroupWait => "sync.waitgroup_wait": [Ty::WaitGroup, Ty::Int] -> Ty::ResultBoolErr,
    SyncSemaphoreNew => "sync.semaphore_new": [Ty::Int] -> Ty::ResultSemaphoreErr,
    SyncSemaphoreAvailable => "sync.semaphore_available": [Ty::Semaphore] -> Ty::Int,
    SyncSemaphoreWith => "sync.semaphore_with": [Ty::Semaphore, Ty::Int, Ty::FnResult] -> Ty::ResultVarErr,
    // ----- ST-1429 (0.15-3C/VD-1026): BLAKE3 keyed_hash (khóa 32 byte) -----
    CryptoBlake3Keyed => "crypto.blake3_keyed": [Ty::Str, Ty::Str] -> Ty::ResultStrErr,
    CryptoBlake3KeyedBytes => "crypto.blake3_keyed_bytes": [Ty::Str, Ty::List(&Ty::Int)] -> Ty::ResultStrErr,
    // ----- ST-1493 (0.20-1/VD-1064/ADR-051): std/compress deflate thô RFC 1951 (append cuối bảng, giữ index cũ) -----
    CompressDeflateEncode => "compress.deflate_encode": [Ty::Bytes] -> Ty::ResultBytesErr,
    CompressDeflateDecode => "compress.deflate_decode": [Ty::Bytes] -> Ty::ResultBytesErr,
    // ----- ST-1496 (0.21-1/VD-1066/ADR-052): std/compress encode_level 0..=9 (append cuối, giữ index cũ) -----
    CompressGzipEncodeLevel => "compress.gzip_encode_level": [Ty::Bytes, Ty::Int] -> Ty::ResultBytesErr,
    CompressZlibEncodeLevel => "compress.zlib_encode_level": [Ty::Bytes, Ty::Int] -> Ty::ResultBytesErr,
    CompressDeflateEncodeLevel => "compress.deflate_encode_level": [Ty::Bytes, Ty::Int] -> Ty::ResultBytesErr,
    // ----- ST-1499 (0.22-1/VD-1068/ADR-053): base64 URL-safe cho str (append cuối, giữ index cũ) -----
    Base64EncodeUrlStr => "base64.encode_url_str": [Ty::Str] -> Ty::Str,
    Base64DecodeUrlStr => "base64.decode_url_str": [Ty::Str] -> Ty::ResultStrErr,
    // ----- ST-1502 (0.23-1/VD-1070/ADR-054): bytes.split/replace (append cuối, giữ index cũ) -----
    BytesSplit => "bytes.split": [Ty::Bytes, Ty::Bytes] -> Ty::List(&Ty::Bytes),
    BytesReplace => "bytes.replace": [Ty::Bytes, Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    // ----- ST-1505 (0.24-1/VD-1072/ADR-055): bytes.join/split_once/rsplit_once (append cuối, giữ index cũ) -----
    BytesJoin => "bytes.join": [Ty::List(&Ty::Bytes), Ty::Bytes] -> Ty::Bytes,
    BytesSplitOnce => "bytes.split_once": [Ty::Bytes, Ty::Bytes] -> Ty::Opt(&Ty::List(&Ty::Bytes)),
    BytesRsplitOnce => "bytes.rsplit_once": [Ty::Bytes, Ty::Bytes] -> Ty::Opt(&Ty::List(&Ty::Bytes)),
    // ----- ST-1508 (0.25-1/VD-1074/ADR-056): bytes.rsplit/replace_first/replace_last (append cuối, giữ index cũ) -----
    BytesRsplit => "bytes.rsplit": [Ty::Bytes, Ty::Bytes] -> Ty::List(&Ty::Bytes),
    BytesReplaceFirst => "bytes.replace_first": [Ty::Bytes, Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    BytesReplaceLast => "bytes.replace_last": [Ty::Bytes, Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    // ----- ST-1511 (0.26-1/VD-1076/ADR-057): bytes.trim/trim_start/trim_end (append cuối, giữ index cũ) -----
    BytesTrim => "bytes.trim": [Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    BytesTrimStart => "bytes.trim_start": [Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    BytesTrimEnd => "bytes.trim_end": [Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    // ----- ST-1514 (0.27-1/VD-1078/ADR-058): bytes.last_index_of/contains/count (append cuối, giữ index cũ) -----
    BytesLastIndexOf => "bytes.last_index_of": [Ty::Bytes, Ty::Bytes] -> Ty::OptInt,
    BytesContains => "bytes.contains": [Ty::Bytes, Ty::Bytes] -> Ty::Bool,
    BytesCount => "bytes.count": [Ty::Bytes, Ty::Bytes] -> Ty::Int,
    // ----- ST-1517 (0.28-1/VD-1080/ADR-059): bytes.trim_matches/trim_start_matches/trim_end_matches (append cuối, giữ index cũ) -----
    BytesTrimMatches => "bytes.trim_matches": [Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    BytesTrimStartMatches => "bytes.trim_start_matches": [Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    BytesTrimEndMatches => "bytes.trim_end_matches": [Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    // ----- ST-1520 (0.29-1/VD-1082/ADR-060): bytes.trim_ascii/trim_ascii_start/trim_ascii_end (append cuối, giữ index cũ) -----
    BytesTrimAscii => "bytes.trim_ascii": [Ty::Bytes] -> Ty::Bytes,
    BytesTrimAsciiStart => "bytes.trim_ascii_start": [Ty::Bytes] -> Ty::Bytes,
    BytesTrimAsciiEnd => "bytes.trim_ascii_end": [Ty::Bytes] -> Ty::Bytes,
    // ----- ST-1523 (0.30-1/VD-1084/ADR-061): bytes.splitn/replace_n (append cuối, giữ index cũ) -----
    BytesSplitn => "bytes.splitn": [Ty::Bytes, Ty::Bytes, Ty::Int] -> Ty::List(&Ty::Bytes),
    BytesReplaceN => "bytes.replace_n": [Ty::Bytes, Ty::Bytes, Ty::Bytes, Ty::Int] -> Ty::Bytes,
    // ----- ST-1526 (0.31-1/VD-1086/ADR-062): bytes.eq_ignore_ascii_case/to_ascii_lowercase/to_ascii_uppercase (append cuối, giữ index cũ) -----
    BytesEqIgnoreAsciiCase => "bytes.eq_ignore_ascii_case": [Ty::Bytes, Ty::Bytes] -> Ty::Bool,
    BytesToAsciiLowercase => "bytes.to_ascii_lowercase": [Ty::Bytes] -> Ty::Bytes,
    BytesToAsciiUppercase => "bytes.to_ascii_uppercase": [Ty::Bytes] -> Ty::Bytes,
    // ----- ST-1529 (0.32-1/VD-1088/ADR-063): bytes.starts_with_ignore_ascii_case/ends_with_ignore_ascii_case (append cuối, giữ index cũ) -----
    BytesStartsWithIgnoreAsciiCase => "bytes.starts_with_ignore_ascii_case": [Ty::Bytes, Ty::Bytes] -> Ty::Bool,
    BytesEndsWithIgnoreAsciiCase => "bytes.ends_with_ignore_ascii_case": [Ty::Bytes, Ty::Bytes] -> Ty::Bool,
    // ----- ST-1532 (0.33-1/VD-1090/ADR-064): bytes.find_ignore_ascii_case/contains_ignore_ascii_case (append cuối, giữ index cũ) -----
    BytesFindIgnoreAsciiCase => "bytes.find_ignore_ascii_case": [Ty::Bytes, Ty::Bytes] -> Ty::OptInt,
    BytesContainsIgnoreAsciiCase => "bytes.contains_ignore_ascii_case": [Ty::Bytes, Ty::Bytes] -> Ty::Bool,
    // ----- ST-1535 (0.34-1/VD-1092/ADR-065): bytes.count_ignore_ascii_case (append cuối, giữ index cũ) -----
    BytesCountIgnoreAsciiCase => "bytes.count_ignore_ascii_case": [Ty::Bytes, Ty::Bytes] -> Ty::Int,
    // ----- ST-1538 (0.35-1/VD-1094/ADR-066): bytes.rsplitn (append cuối, giữ index cũ) -----
    BytesRsplitn => "bytes.rsplitn": [Ty::Bytes, Ty::Bytes, Ty::Int] -> Ty::List(&Ty::Bytes),
    // ----- ST-1541 (0.36-1/VD-1096/ADR-067): bytes.split_inclusive (append cuối, giữ index cũ) -----
    BytesSplitInclusive => "bytes.split_inclusive": [Ty::Bytes, Ty::Bytes] -> Ty::List(&Ty::Bytes),
    // ----- ST-1544 (0.37-1/VD-1098/ADR-068): bytes.split_terminator (append cuối, giữ index cũ) -----
    BytesSplitTerminator => "bytes.split_terminator": [Ty::Bytes, Ty::Bytes] -> Ty::List(&Ty::Bytes),
    // ----- ST-1547 (0.38-1/VD-1100/ADR-069): bytes.is_ascii* 5 vị từ (append cuối, giữ index cũ) -----
    BytesIsAscii => "bytes.is_ascii": [Ty::Bytes] -> Ty::Bool,
    BytesIsAsciiDigit => "bytes.is_ascii_digit": [Ty::Bytes] -> Ty::Bool,
    BytesIsAsciiAlphabetic => "bytes.is_ascii_alphabetic": [Ty::Bytes] -> Ty::Bool,
    BytesIsAsciiAlphanumeric => "bytes.is_ascii_alphanumeric": [Ty::Bytes] -> Ty::Bool,
    BytesIsAsciiWhitespace => "bytes.is_ascii_whitespace": [Ty::Bytes] -> Ty::Bool,
    // ----- ST-1550 (0.39-1/VD-1102/ADR-070): bytes.is_ascii_* lớp phân loại 6 vị từ (append cuối) -----
    BytesIsAsciiHexdigit => "bytes.is_ascii_hexdigit": [Ty::Bytes] -> Ty::Bool,
    BytesIsAsciiLowercase => "bytes.is_ascii_lowercase": [Ty::Bytes] -> Ty::Bool,
    BytesIsAsciiUppercase => "bytes.is_ascii_uppercase": [Ty::Bytes] -> Ty::Bool,
    BytesIsAsciiControl => "bytes.is_ascii_control": [Ty::Bytes] -> Ty::Bool,
    BytesIsAsciiGraphic => "bytes.is_ascii_graphic": [Ty::Bytes] -> Ty::Bool,
    BytesIsAsciiPunctuation => "bytes.is_ascii_punctuation": [Ty::Bytes] -> Ty::Bool,
    // ----- ST-1553 (0.40-1/VD-1104/ADR-071): bytes.is_empty/repeat/reverse (append cuối) -----
    BytesIsEmpty => "bytes.is_empty": [Ty::Bytes] -> Ty::Bool,
    BytesRepeat => "bytes.repeat": [Ty::Bytes, Ty::Int] -> Ty::Bytes,
    BytesReverse => "bytes.reverse": [Ty::Bytes] -> Ty::Bytes,
    // ----- ST-1556 (0.41-1/VD-1106/ADR-072): bytes.remove_prefix/remove_suffix/strip_prefix/strip_suffix (append cuối) -----
    BytesRemovePrefix => "bytes.remove_prefix": [Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    BytesRemoveSuffix => "bytes.remove_suffix": [Ty::Bytes, Ty::Bytes] -> Ty::Bytes,
    BytesStripPrefix => "bytes.strip_prefix": [Ty::Bytes, Ty::Bytes] -> Ty::Opt(&Ty::Bytes),
    BytesStripSuffix => "bytes.strip_suffix": [Ty::Bytes, Ty::Bytes] -> Ty::Opt(&Ty::Bytes),
    // ----- ST-1559 (0.42-1/VD-1108/ADR-073): bytes.chunks/windows (append cuối) -----
    BytesChunks => "bytes.chunks": [Ty::Bytes, Ty::Int] -> Ty::List(&Ty::Bytes),
    BytesWindows => "bytes.windows": [Ty::Bytes, Ty::Int] -> Ty::List(&Ty::Bytes),
    // ----- ST-1562 (0.43-1/VD-1110/ADR-074): bytes.chunks_exact/rchunks (append cuối) -----
    BytesChunksExact => "bytes.chunks_exact": [Ty::Bytes, Ty::Int] -> Ty::List(&Ty::Bytes),
    BytesRchunks => "bytes.rchunks": [Ty::Bytes, Ty::Int] -> Ty::List(&Ty::Bytes),
    // ----- ST-1706 (v0.91.0/VD-1207): std/decimal — số thập phân chính xác -----
    DecimalParse => "decimal.parse": [Ty::Str] -> Ty::ResultDecimalErr,
    DecimalFromInt => "decimal.from_int": [Ty::Int] -> Ty::Decimal,
    DecimalFromParts => "decimal.from_parts": [Ty::Int, Ty::Int] -> Ty::ResultDecimalErr,
    DecimalToStr => "decimal.to_str": [Ty::Decimal] -> Ty::Str,
    DecimalToFloat => "decimal.to_float": [Ty::Decimal] -> Ty::Float,
    DecimalAdd => "decimal.add": [Ty::Decimal, Ty::Decimal] -> Ty::ResultDecimalErr,
    DecimalSub => "decimal.sub": [Ty::Decimal, Ty::Decimal] -> Ty::ResultDecimalErr,
    DecimalMul => "decimal.mul": [Ty::Decimal, Ty::Decimal] -> Ty::ResultDecimalErr,
    DecimalDiv => "decimal.div": [Ty::Decimal, Ty::Decimal, Ty::Int] -> Ty::ResultDecimalErr,
    DecimalRound => "decimal.round": [Ty::Decimal, Ty::Int] -> Ty::ResultDecimalErr,
    DecimalNeg => "decimal.neg": [Ty::Decimal] -> Ty::ResultDecimalErr,
    DecimalAbs => "decimal.abs": [Ty::Decimal] -> Ty::ResultDecimalErr,
    DecimalCmp => "decimal.cmp": [Ty::Decimal, Ty::Decimal] -> Ty::Int,
    DecimalIsZero => "decimal.is_zero": [Ty::Decimal] -> Ty::Bool,
    DecimalScale => "decimal.scale": [Ty::Decimal] -> Ty::Int,
    DecimalMantissa => "decimal.mantissa": [Ty::Decimal] -> Ty::Int,
    // ----- ST-1707/ST-1708 (v0.91.0/VD-1208): HTTP multipart nhị phân + redirect bytes -----
    HttpParseMultipartBytes => "http.parse_multipart_bytes": [Ty::Str, Ty::Bytes] -> Ty::ResultListMultipartPartErr,
    HttpMultipartEncode => "http.multipart_encode": [Ty::ListMultipartPart, Ty::Str] -> Ty::ResultBytesErr,
    HttpGetRespBytesRedirect => "http.get_resp_bytes_redirect": [Ty::Str] -> Ty::ResultHttpRespBytesErr,
    HttpGetRespBytesRedirectTimeout => "http.get_resp_bytes_redirect_timeout": [Ty::Str, Ty::Int] -> Ty::ResultHttpRespBytesErr,
}

/// Module `std` được hỗ trợ (metadata cấp module, mỗi phần tử là tên ngắn).
///
/// **VD-241 Gate 1** — `std.sqlite` MVP (prototype nội bộ, chưa freeze API).
pub const MODULES: [&str; 36] = [
    "str", "list", "map", "path", "time", "json", "fs", "net", "http", "sqlite", "crypto", "math",
    "base64", "env", "io", "rand", "url", "csv", "regex", "proc", "bytes", "toml", "args", "log",
    "ini", "semver", "hash", "bit", "term", "text", "compress", "coll", "testing", "shell", "sync",
    "decimal",
];

/// Không còn module `std.*` nào bị hoãn: `std.io` đã có từ Sóng 118 (VD-515).
pub const MODULES_HOAN: [&str; 0] = [];

#[cfg(test)]
mod tests {
    use super::{StdId, FUNCS, MODULES};
    use std::collections::BTreeSet;

    /// Bảng là **một nguồn**: `StdId` ↔ `FUNCS` phủ khít, tên duy nhất, metadata module khớp.
    #[test]
    fn registry_mot_nguon_va_metadata_khop() {
        assert_eq!(StdId::COUNT, FUNCS.len(), "COUNT phải bằng FUNCS.len()");
        assert_eq!(StdId::ALL.len(), StdId::COUNT);
        let mut ten = BTreeSet::new();
        let mut mo_dun = BTreeSet::new();
        for (i, id) in StdId::ALL.iter().enumerate() {
            assert_eq!(id.index(), i, "ALL[{i}] phải có index {i}");
            assert!(ten.insert(id.as_str()), "tên trùng: {}", id.as_str());
            assert_eq!(StdId::from_name(id.as_str()), Some(*id));
            assert_eq!(FUNCS[i].name, id.as_str(), "FUNCS lệch thứ tự registry");
            assert!(MODULES.contains(&id.module()), "module lạ: {}", id.module());
            mo_dun.insert(id.module());
        }
        // Mọi module khai trong `MODULES` phải có ít nhất một hàm — không metadata chết.
        let tu_funcs: BTreeSet<&str> = FUNCS
            .iter()
            .filter_map(|f| f.name.split_once('.').map(|(m, _)| m))
            .collect();
        let tu_bang: BTreeSet<&str> = MODULES.iter().copied().collect();
        assert_eq!(
            tu_funcs, tu_bang,
            "MODULES lệch module xuất hiện trong FUNCS"
        );
        assert_eq!(mo_dun, tu_bang);
    }
}
