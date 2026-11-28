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
use vis_core::value::{eq, Value};
use vis_hir::stdlib::StdId;

mod dispatch;
mod fs_net;
mod helper;
mod list;
mod path;
mod sqlite;
mod str;
pub(crate) use fs_net::fs::{
    fsbytes, fscanonicalize, fscurrentdir, fsissymlink, fsmkdirall, fsreadlink,
};
pub(crate) use helper::{bisect, chung, flatten, indexof};
pub(crate) use list::math::{listchunksexact, listcontains, listmath, listmean};
pub(crate) use list::stats::{listmedian, listminmaxfloat, listsumfloat, mapcontainskey};
pub(crate) use path::dispatch as path_d;
pub(crate) use sqlite::explain::{sqlite_explain, sqliteschemaver, sqlitetables, sqliteuserver};
pub(crate) use sqlite::index::sqliteidxcols;
pub(crate) use sqlite::introspect::{sqlitedblist, sqliteexists, sqliteidx};
pub(crate) use sqlite::pragma::{sqliteappid, sqlitecols, sqlitedataver};
pub(crate) use sqlite::schema::{sqliteidxexists, sqlitejournal, sqlitepk, sqliteschema};
pub(crate) use str::parse::{strlen, strmatches, strpad, strparse, strparsefloat};
pub(crate) use str::replace::{strreplace, strreplacelast, strreplacen, strrsplit, strrsplitonce};
pub(crate) use str::scan::{strascii, strasciipreds, strcharat, strfind, strisblank};
pub(crate) use str::split::{strsplitincl, strsplitn, strsplitonce};
pub(crate) use str::trim::{strsplitterm, strstrip, strtitle, strtrim};

pub(crate) use chung::DAU_QUYEN;
use chung::{ban_do, chuoi, danh_sach, hop_nhat_fs, khong_host, kiem, loi, rowset, so};
use vis_core::json::json;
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
    kiem(name, &args, span)?;
    // **ST-313b (VD-289)** — dispatch O(1): tên → `StdId` một lần, rồi match enum.
    let id = StdId::from_name(name).ok_or_else(|| {
        loi(
            format!("`std.{name}` không có trong bảng chữ ký `FUNCS`"),
            span,
        )
    })?;
    call_by_id(host, id, args, span)
}

/// Dispatch theo `StdId` — `match` vét cạn, O(1) (không so chuỗi trong từng nhánh).
///
/// **ST-316a F5**: `args` nhận **sở hữu** (đã là vậy từ trước) — `std.map.remove`/`merge` dùng
/// quyền sở hữu đó để sửa map tại chỗ khi không chia sẻ (`Rc::make_mut`), không dựng lại map.
/// **ST-325a**: thân 167 nhánh chuyển sang `dispatch/{str,list,map,time_json,fsnet,sqlite}.rs`;
/// router này vẫn **vét cạn compile-time** (không `_ =>`) — thêm `StdId` ⇒ rustc bắt sửa ở đây.
/// Format dày được giữ bằng `#[rustfmt::skip]` để tệp còn ~90 dòng.
#[rustfmt::skip]
pub fn call_by_id(host: &mut dyn Host, id: StdId, mut args: Vec<Value>, span: Span) -> R<Value> {
    let name = id.as_str();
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
        | StdId::StrCharCount | StdId::StrCharAt | StdId::StrIsEmpty
        | StdId::StrIsAscii | StdId::StrIsAsciiDigit
        | StdId::StrIsAsciiAlphabetic | StdId::StrIsAsciiAlphanumeric
        | StdId::StrIsAsciiWhitespace | StdId::StrIsBlank => dispatch::str::goi(id, &args, span),
        StdId::ListIsEmpty | StdId::ListSort | StdId::ListSortBy
        | StdId::ListReverse | StdId::ListUnique | StdId::ListConcat
        | StdId::ListFlatten | StdId::ListChunk | StdId::ListChunksExact
        | StdId::ListWindows | StdId::ListIndexOf | StdId::ListLastIndexOf
        | StdId::ListContains | StdId::ListBinarySearch | StdId::ListTake
        | StdId::ListDrop | StdId::ListZip | StdId::ListMin | StdId::ListMax
        | StdId::ListSum | StdId::ListProduct | StdId::ListMean
        | StdId::ListMedian | StdId::ListSumFloat | StdId::ListMinFloat
        | StdId::ListMaxFloat => dispatch::list::goi(host, id, &args, span),
        // ----- std.map -----
        // **VD-270 (strlen)**: map rỗng (0 cặp) ⇒ `bool`.
        StdId::MapIsEmpty => {
            let kv = ban_do(name, &args[0], 0, span)?;
            Ok(Value::Bool(kv.is_empty()))
        }
        // **VD-270 (map-contains-key)**: khoá có mặt theo `eq` cấu trúc như `map.has`.
        StdId::MapContainsKey => mapcontainskey::goi(name, &args, span),
        StdId::MapKeys | StdId::MapValues => {
            let kv = ban_do(name, &args[0], 0, span)?;
            let out: Vec<Value> = if name == "map.keys" {
                kv.iter().map(|(k, _)| k.clone()).collect()
            } else {
                kv.iter().map(|(_, v)| v.clone()).collect()
            };
            Ok(Value::list(out))
        }
        StdId::MapMerge => {
            // **ST-316a F5**: gọi thẳng `VisMap::merge` trên map `a` **sở hữu** — last-wins,
            // giữ vị trí `a` cho khoá đã có, nối cuối cho khoá mới; không dựng lại `Vec`.
            chung::map_merge(name, &mut args, span)
        }
        StdId::MapGetOr => {
            let kv = ban_do(name, &args[0], 0, span)?;
            let k = chuoi(name, &args[1], 1, span)?;
            let mac_dinh = args[2].clone();
            let kvk = Value::Str(k.to_string());
            // **ST-315b**: tra qua `VisMap::get` — dùng chỉ mục băm khi map đủ lớn.
            Ok(kv.get(&kvk).cloned().unwrap_or(mac_dinh))
        }
        StdId::MapRemove => {
            // **ST-316a F5**: gọi thẳng `VisMap::remove` (xoá tại chỗ khi không chia sẻ, giữ
            // thứ tự Q3 + chỉ mục băm đồng bộ) thay vì lọc rồi dựng lại `Vec`/`Value::map`.
            chung::map_remove(name, &mut args, span)
        }
        // **ST-314a (VD-290)**: `StdId` đi thẳng vào dispatch con — không còn `starts_with`
        // chuỗi; thêm biến thể mới mà quên route ⇒ **lỗi biên dịch** (match vét cạn).
        id @ (StdId::PathAncestors
        | StdId::PathBasename
        | StdId::PathComponents
        | StdId::PathDirname
        | StdId::PathExt
        | StdId::PathIsAbs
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
        | StdId::PathWithStem) => path_d::goi(id, &args, span),
        // ----- std.time (đọc đồng hồ trong Rust; **không** qua Host) -----
        StdId::TimeNowMs => {
            let ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            Ok(Value::Int(ms))
        }
        StdId::TimeMonotonicMs => {
            static GOC: OnceLock<Instant> = OnceLock::new();
            let goc = GOC.get_or_init(Instant::now);
            Ok(Value::Int(goc.elapsed().as_millis() as i64))
        }
        // ----- std.json (encode + decode — ST-33) -----
        StdId::JsonDecode => {
            let s = chuoi(name, &args[0], 0, span)?;
            // **ST-240 / VD-242 §3.5 (nợ #175)**: `01` phải bị từ chối. Lỗi là **dữ liệu**
            // (`Result.Err` của chương trình), không phải trap — cùng mẫu với lỗi cú pháp JSON
            // của `vis_core::json::decode`.
            if let Some(off) = vis_core::json::zero_dau(s) {
                let e = format!("JSON không hợp lệ ở byte {off}: số có số 0 đầu");
                return Ok(Value::err(Value::ban_ghi_error(e, None)));
            }
            match vis_core::json::decode(s) {
                // **VD-222 (điểm 4)**: trả `Result[Json, Error]` — bọc cây JSON vào enum `Json`.
                Ok(v) => Ok(Value::ok(vis_core::json::boc(v))),
                Err(e) => Ok(Value::err(Value::ban_ghi_error(e, None))),
            }
        }
        StdId::JsonEncode | StdId::JsonEncodePretty => {
            // **ST-238 / VD-242 (nợ #169, Q4b, §3.5)**: NaN/vô cực (kể cả `Percent`) ⇒ **lỗi**,
            // không xuất token `inf`/`NaN` và không tự đổi `null`. Kiểm đệ thuỳ trước khi mã hoá.
            if vis_core::json::co_so_phi_huu_han(&args[0]) {
                return Err(loi(
                    "json.encode: giá trị số không hữu hạn (NaN/inf) không được mã hoá",
                    span,
                ));
            }
            let mut s = String::new();
            json(&args[0], name.ends_with("_pretty"), &mut s);
            Ok(Value::Str(s))
        }
        // **ST-314a (VD-290)**: như `path.*` — `StdId` đi thẳng xuống `fs_net`, match vét cạn.
        id @ (StdId::FsAppend
        | StdId::FsCanonicalize
        | StdId::FsCopy
        | StdId::FsCurrentDir
        | StdId::FsExists
        | StdId::FsGlob
        | StdId::FsIsDir
        | StdId::FsIsFile
        | StdId::FsIsSymlink
        | StdId::FsList
        | StdId::FsMkdir
        | StdId::FsMkdirAll
        | StdId::FsRead
        | StdId::FsReadBytes
        | StdId::FsReadLines
        | StdId::FsReadLink
        | StdId::FsRemove
        | StdId::FsRename
        | StdId::FsSize
        | StdId::FsWalk
        | StdId::FsWrite
        | StdId::FsWriteBytes
        | StdId::HttpGet
        | StdId::HttpGetTimeout
        | StdId::HttpHead
        | StdId::HttpHeadTimeout
        | StdId::NetAccept
        | StdId::NetAcceptTimeout
        | StdId::NetClose
        | StdId::NetCloseListen
        | StdId::NetConnect
        | StdId::NetConnectTimeout
        | StdId::NetListen
        | StdId::NetLocalAddr
        | StdId::NetRead
        | StdId::NetWrite) => fs_net::dispatch::goi(host, id, &args, span),
        // ----- std.sqlite (VD-241, Gate 1) — **chỉ qua `Host::db`**, không backend trong crate này.
        // Thiếu host ⇒ `VS0604`; mọi lỗi host (handle/SQL/params/giới hạn/authorizer/timeout/lỗi
        // SQLite) ⇒ `Err(Error)` dữ liệu (VD-241 pre-merge §1). -----
        StdId::SqliteOpen => {
            let p = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            // Mặc định `create = true` (A0 I); busy mặc định 5 s (hữu hạn ≤ 60 s host kẹp).
            hop_nhat_fs(host.db_open(p, true, 5_000).map(Value::Str), span)
        }
        StdId::SqliteOpenWith => {
            let p = chuoi(name, &args[0], 0, span)?;
            let Value::Bool(create) = &args[1] else {
                return Err(loi(
                    format!("`{name}`: đối số 2 cần `bool`, được `{}`", args[1].show()),
                    span,
                ));
            };
            let busy = so(name, &args[2], 2, span)?;
            let create = *create;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(host.db_open(p, create, busy).map(Value::Str), span)
        }
        StdId::SqliteClose => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(host.db_close(h).map(|()| Value::Unit), span)
        }
        StdId::SqliteExecute => {
            let h = chuoi(name, &args[0], 0, span)?;
            let sql = chuoi(name, &args[1], 1, span)?;
            let params = danh_sach(name, &args[2], 2, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(host.db_execute(h, sql, params).map(Value::Int), span)
        }
        // **VD-270 (db-batch)** — nhiều câu DDL/DML, **không** params; host tách an toàn rồi chạy
        // từng câu qua đúng đường `db_execute` (authorizer/limit/timeout/cap/map lỗi).
        StdId::SqliteExecuteBatch => {
            let h = chuoi(name, &args[0], 0, span)?;
            let sql = chuoi(name, &args[1], 1, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(host.db_execute_batch(h, sql).map(Value::Int), span)
        }
        StdId::SqliteQuery => {
            let h = chuoi(name, &args[0], 0, span)?;
            let sql = chuoi(name, &args[1], 1, span)?;
            let params = danh_sach(name, &args[2], 2, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            match host.db_query(h, sql, params) {
                Ok((columns, rows)) => Ok(rowset(columns, rows)),
                Err(e) => hop_nhat_fs(Err(e), span),
            }
        }
        // **VD-266** — cùng chính sách `query` nhưng tối đa **một** hàng (host dừng sau hàng đầu).
        StdId::SqliteQueryOne => {
            let h = chuoi(name, &args[0], 0, span)?;
            let sql = chuoi(name, &args[1], 1, span)?;
            let params = danh_sach(name, &args[2], 2, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            match host.db_query_one(h, sql, params) {
                Ok((columns, rows)) => Ok(rowset(columns, rows)),
                Err(e) => hop_nhat_fs(Err(e), span),
            }
        }
        // **VD-270 (db-explain)** — chỉ nhận `SELECT`/`WITH` sau khoảng trắng/comment đầu; chạy
        // `EXPLAIN QUERY PLAN <sql>` qua **đúng** đường `db_query` (cùng authorizer/chỉ đọc/
        // trần/timeout/cache/bind params) rồi trả `RowSet` kế hoạch.
        StdId::SqliteExplain => {
            let h = chuoi(name, &args[0], 0, span)?;
            let sql = chuoi(name, &args[1], 1, span)?;
            let params = danh_sach(name, &args[2], 2, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            match sqlite_explain::chay(host, h, sql, params) {
                Ok((columns, rows)) => Ok(rowset(columns, rows)),
                Err(e) => hop_nhat_fs(Err(e), span),
            }
        }
        // **VD-270 (sqlite-tables)** — tên bảng/view schema chính, sắp byte, bỏ `sqlite_%`; qua
        // `db_query`; lỗi handle/host/kết quả ⇒ `Err(Error)` dữ liệu, DB rỗng ⇒ `Ok([])`.
        StdId::SqliteTables => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(
                sqlitetables::chay(host, h)
                    .map(|xs| Value::list(xs.into_iter().map(Value::Str).collect())),
                span,
            )
        }
        // **VD-270 (sqlite-table-exists)** — bảng/view tên đúng trong schema chính; tên bind;
        // thiếu ⇒ `Ok(false)`, lỗi handle/host/kết quả sai hình dạng ⇒ `Err(Error)` dữ liệu.
        StdId::SqliteTableExists => {
            let h = chuoi(name, &args[0], 0, span)?;
            let ten = chuoi(name, &args[1], 1, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(sqliteexists::chay(host, h, ten).map(Value::Bool), span)
        }
        // **VD-270 (sqlite-index-exists)** — index tên đúng trong schema chính; tên bind;
        // thiếu/rỗng ⇒ `Ok(false)`, lỗi handle/host/kết quả sai hình dạng ⇒ `Err(Error)` dữ liệu.
        StdId::SqliteIndexExists => {
            let h = chuoi(name, &args[0], 0, span)?;
            let ten = chuoi(name, &args[1], 1, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(sqliteidxexists::chay(host, h, ten).map(Value::Bool), span)
        }
        // **VD-270 (sqlite-columns)** — tên cột bảng/view schema chính theo **thứ tự khai báo**
        // (`cid`); tên đối tượng bind; bảng/view thiếu ⇒ `Ok([])`, lỗi ⇒ `Err(Error)` dữ liệu.
        StdId::SqliteColumns => {
            let h = chuoi(name, &args[0], 0, span)?;
            let table = chuoi(name, &args[1], 1, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(
                sqlitecols::chay(host, h, table)
                    .map(|xs| Value::list(xs.into_iter().map(Value::Str).collect())),
                span,
            )
        }
        // **VD-270 (sqlite-indexes)** — tên index người dùng tạo của bảng schema chính, sắp byte,
        // bỏ autoindex; tên bảng bind; bảng/view thiếu ⇒ `Ok([])`, lỗi ⇒ `Err(Error)` dữ liệu.
        StdId::SqliteIndexes => {
            let h = chuoi(name, &args[0], 0, span)?;
            let table = chuoi(name, &args[1], 1, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(
                sqliteidx::chay(host, h, table)
                    .map(|xs| Value::list(xs.into_iter().map(Value::Str).collect())),
                span,
            )
        }
        // **VD-270 (sqlite-schema-sql)** — văn bản SQL khai báo của đối tượng schema chính tra
        // theo tên bind, phân biệt hoa/thường; thiếu/`sql` NULL ⇒ `Ok(None)`, lỗi ⇒ `Err`.
        StdId::SqliteSchemaSql => {
            let h = chuoi(name, &args[0], 0, span)?;
            let ten = chuoi(name, &args[1], 1, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(
                sqliteschema::chay(host, h, ten).map(|x| Value::opt(x.map(Value::Str))),
                span,
            )
        }
        // **VD-270 (sqlite-index-columns)** — tên cột index schema chính theo thứ tự index
        // (`seqno`), tra theo tên bind qua `sqlite_master.sql`; thiếu/autoindex ⇒ `Ok([])`,
        // mục biểu thức bị bỏ qua; handle/host/kết quả lỗi ⇒ `Err(Error)` dữ liệu.
        StdId::SqliteIndexColumns => {
            let h = chuoi(name, &args[0], 0, span)?;
            let index = chuoi(name, &args[1], 1, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(
                sqliteidxcols::chay(host, h, index)
                    .map(|xs| Value::list(xs.into_iter().map(Value::Str).collect())),
                span,
            )
        }
        // **VD-270 (sqlite-primary-keys)** — tên cột khoá chính của bảng schema chính theo **thứ
        // tự khoá** (`pk` 1..N); tên bảng bind; không PK/view/thiếu ⇒ `Ok([])`, lỗi ⇒ `Err`.
        StdId::SqlitePrimaryKeys => {
            let h = chuoi(name, &args[0], 0, span)?;
            let table = chuoi(name, &args[1], 1, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(
                sqlitepk::chay(host, h, table)
                    .map(|xs| Value::list(xs.into_iter().map(Value::Str).collect())),
                span,
            )
        }
        // **VD-270 (sqlite-data-version)** — `data_version` (bộ đếm theo connection), chỉ đọc qua
        // `PRAGMA data_version`; tăng khi connection **khác** commit vào **cùng** DB, không đổi
        // vì ghi/DDL của chính connection; `:memory:` mỗi connection một DB riêng; ngoài
        // `0..=i32::MAX`, lỗi handle/host/kết quả sai hình dạng ⇒ `Err(Error)` dữ liệu, không trap.
        StdId::SqliteDataVersion => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(sqlitedataver::chay(host, h).map(Value::Int), span)
        }
        // **VD-270 (sqlite-schema-version)** — `schema_version` (schema cookie) của **schema
        // chính** (`main`), chỉ đọc qua `PRAGMA schema_version`; mỗi lời gọi đọc lại nên DDL trên
        // cùng connection làm **tăng** giá trị; lỗi handle/host/kết quả sai hình dạng ⇒
        // `Err(Error)` dữ liệu, không trap.
        StdId::SqliteSchemaVersion => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(sqliteschemaver::chay(host, h).map(Value::Int), span)
        }
        // **VD-270 (sqlite-user-version)** — `user_version` (số ứng dụng tự định nghĩa trong
        // header tệp DB), chỉ đọc qua `PRAGMA user_version`; DDL/ghi dữ liệu **không** đổi, giá
        // trị lưu theo tệp; ngoài `0..=i32::MAX`, lỗi handle/host/kết quả sai hình dạng ⇒
        // `Err(Error)` dữ liệu, không trap.
        StdId::SqliteUserVersion => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(sqliteuserver::chay(host, h).map(Value::Int), span)
        }
        // **VD-270 (sqlite-application-id)** — `application_id` (định danh ứng dụng trong header
        // tệp DB), chỉ đọc qua `PRAGMA application_id`; DDL/ghi dữ liệu **không** đổi, giá trị
        // lưu theo tệp; ngoài `0..=i32::MAX`, lỗi handle/host/kết quả sai hình dạng ⇒
        // `Err(Error)` dữ liệu, không trap.
        StdId::SqliteApplicationId => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(sqliteappid::chay(host, h).map(Value::Int), span)
        }
        // **VD-270 (sqlite-journal-mode)** — chế độ journal hiện tại của connection, chỉ đọc qua
        // `PRAGMA journal_mode` (không tham số); `:memory:` mới ⇒ `memory`, tệp mới ⇒ `delete`,
        // đọc lặp **không** đổi mode; ghi `PRAGMA journal_mode = …` bị authorizer chối; lỗi
        // handle/host/kết quả sai hình dạng ⇒ `Err(Error)` dữ liệu, không trap.
        StdId::SqliteJournalMode => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(sqlitejournal::chay(host, h).map(Value::Str), span)
        }
        // **VD-270 (sqlite-database-list)** — danh sách database gắn với connection, chỉ đọc qua
        // `PRAGMA database_list` (câu hằng, không bind); **mỗi hàng** thành một `RowSet`
        // `seq,name,file`, sắp theo `seq`; lỗi handle/host/kết quả sai hình dạng ⇒ `Err(Error)`
        // dữ liệu, không trap. ATTACH/DETACH vẫn bị authorizer chặn.
        StdId::SqliteDatabaseList => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(sqlitedblist::chay(host, h).map(Value::list), span)
        }
        // **VD-266** — metadata chỉ đọc của connection; lỗi host ⇒ `Err(Error)` dữ liệu.
        StdId::SqliteLastInsertRowid => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(host.db_last_insert_rowid(h).map(Value::Int), span)
        }
        StdId::SqliteChanges => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(host.db_changes(h).map(Value::Int), span)
        }
        StdId::SqliteBegin => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(host.db_execute(h, "BEGIN", &[]).map(|_| Value::Unit), span)
        }
        StdId::SqliteCommit => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(host.db_execute(h, "COMMIT", &[]).map(|_| Value::Unit), span)
        }
        StdId::SqliteRollback => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(
                host.db_execute(h, "ROLLBACK", &[]).map(|_| Value::Unit),
                span,
            )
        }
        StdId::SqliteInTransaction => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs(host.db_in_transaction(h).map(Value::Bool), span)
        }
    }
}

#[cfg(test)]
mod st238_tests;
#[cfg(test)]
mod stdid_tests;
