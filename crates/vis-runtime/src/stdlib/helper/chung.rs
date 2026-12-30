// SPDX-License-Identifier: MIT OR Apache-2.0
//! Helper dùng chung cho `stdlib` (tách khỏi `stdlib.rs` để giữ R1).

use vis_diag::{COMMAND_CODES, RUNTIME_CODES};
use vis_hir::stdlib::{StdFn, StdId, Ty, FUNCS};
use vis_syntax::Span;

use vis_core::trap::{Abort, Trap};
use vis_core::value::Value;

/// `Err(String)` của host ⇒ `Result` của VS0 (`Err(msg)`), **không** phải trap.
/// **ST-310a**: dấu quyền dùng chung, nay ở `vis_core::host::DAU_QUYEN`.
pub(crate) use vis_core::host::DAU_QUYEN;

/// **ST-1419 (0.15-1C)** — `Err(Error)` dữ liệu từ host, gắn `kind`/`code` theo tên hàm std
/// (`fs.read` ⇒ `kind="io"`, `net.connect` ⇒ `"network"`, `sqlite.query` ⇒ `"database"`, …).
pub(crate) fn hop_nhat_fs_ten(
    ten: &str,
    r: Result<Value, String>,
    span: Span,
) -> Result<Value, Abort> {
    match r {
        Ok(v) => Ok(Value::ok(v)),
        Err(e) => match e.strip_prefix(DAU_QUYEN) {
            Some(msg) => Err(Abort::Trap(Trap::new(
                &COMMAND_CODES[3],
                msg.to_string(),
                span,
            ))),
            None => Ok(Value::err(Value::ban_ghi_error_kem(
                e,
                kind_loi_std(ten),
                ten,
                None,
            ))),
        },
    }
}

/// **ST-1417** — phân loại `kind` ổn định theo module của tên hàm std (`json.decode` ⇒
/// `"parse"`, `net.connect` ⇒ `"network"`, …); tên lạ ⇒ `"error"`.
pub(crate) fn kind_loi_std(ten: &str) -> &'static str {
    let m = ten.split('.').next().unwrap_or("");
    match m {
        "fs" | "io" | "env" | "log" => "io",
        "net" | "http" => "network",
        "json" | "csv" | "toml" | "ini" | "url" | "base64" | "regex" | "semver" | "shell" => {
            "parse"
        }
        "time" => "time",
        "proc" => "process",
        "sqlite" => "database",
        "testing" => "assertion",
        "crypto" => "crypto",
        "bytes" | "compress" | "text" | "coll" | "str" | "list" | "map" | "set" | "bit"
        | "math" | "hash" | "rand" | "args" | "decimal" => "data",
        _ => "error",
    }
}

/// **ST-1417** — `Err(Error{message, source: None, span: None, kind, code})` với `kind` suy
/// từ module và `code = ten` (định danh ASCII ổn định, không bản địa hoá).
pub(crate) fn err_std(ten: &str, msg: impl Into<String>) -> Value {
    Value::err(Value::ban_ghi_error_kem(msg, kind_loi_std(ten), ten, None))
}

/// **VD-266** — `(columns, rows)` từ host → `Ok(RowSet { columns, rows })` (dùng chung
/// `sqlite.query`/`query_one`).
pub(crate) fn rowset(columns: Vec<String>, rows: Vec<Vec<Value>>) -> Value {
    Value::ok(rowset_record(columns, rows))
}

/// **VD-270 (sqlite-database-list)** — dựng **một** bản ghi `RowSet` (không bọc `Ok`) để dùng
/// trong danh sách `list[RowSet]`; cùng hình dạng `columns` + `rows` với [`rowset`].
pub(crate) fn rowset_record(columns: Vec<String>, rows: Vec<Vec<Value>>) -> Value {
    let columns = Value::list(columns.into_iter().map(Value::Str).collect());
    let rows = Value::list(rows.into_iter().map(Value::list).collect());
    Value::record(
        "RowSet",
        vec![("columns".into(), columns), ("rows".into(), rows)],
    )
}

/// **ST-1387 (ADR-039 / 0.13-5c)** — `Err` kiểm quyền từ host (mang [`DAU_QUYEN`]) ⇒ trap
/// `VS0604` (không bắt được), đúng biên quyền như `hop_nhat_fs` cho `Result` của host.
pub(crate) fn kiem_quyen(r: Result<(), String>, span: Span) -> Result<(), Abort> {
    match r {
        Ok(()) => Ok(()),
        Err(e) => match e.strip_prefix(DAU_QUYEN) {
            Some(msg) => Err(Abort::Trap(Trap::new(
                &COMMAND_CODES[3],
                msg.to_string(),
                span,
            ))),
            None => Err(Abort::Trap(Trap::new(&COMMAND_CODES[3], e, span))),
        },
    }
}

/// Không có host ⇒ `VS0604` (cùng câu với chương trình ngoài, VD-60 (2)).
pub(crate) fn khong_host(name: &str, span: Span) -> Abort {
    Abort::Trap(
        Trap::new(
            &COMMAND_CODES[3],
            format!("`std/{name}` chưa hỗ trợ ở môi trường này (không có host)"),
            span,
        )
        .dich(vis_diag::MsgId::NoHost, [name.to_string()]),
    )
}

pub(crate) fn loi(msg: impl Into<String>, span: Span) -> Abort {
    Abort::Trap(Trap::new(&RUNTIME_CODES[0], msg, span))
}

/// **ST-955** — như [`loi`] nhưng gắn `MsgId` + args cho bản địa hoá chẩn đoán.
pub(crate) fn loi_dich(
    msg: impl Into<String>,
    span: Span,
    id: vis_diag::MsgId,
    args: impl IntoIterator<Item = String>,
) -> Abort {
    Abort::Trap(Trap::new(&RUNTIME_CODES[0], msg, span).dich(id, args))
}

/// **Sóng 157 (VD-555)** — tên kiểu thô của giá trị cho chẩn đoán `list.reduce`.
/// Chỉ dùng thông điệp lỗi; không phải hệ kiểu đầy đủ (container không đi sâu phần tử).
pub(crate) fn ten_kieu(v: &Value) -> &'static str {
    match v {
        Value::Unit => "()",
        Value::Int(_) => "int",
        Value::Float(_) => "float",
        Value::Size(_) => "size",
        Value::Duration(_) => "duration",
        Value::Percent(_) => "percent",
        Value::Str(_) => "str",
        Value::Bool(_) => "bool",
        Value::Bytes(_) => "bytes",
        Value::Char(_) => "char",
        Value::Path(_) => "path",
        Value::List(_) => "list",
        Value::Set(_) => "set",
        Value::Map(_) => "map",
        Value::Record(_) => "record",
        Value::Enum(_) => "enum",
        Value::Range(..) => "range",
        Value::Builtin(_) | Value::Fn(_) | Value::Vm(_) => "fn",
        Value::Task(_) => "task",
        Value::Chan(_) => "channel",
        // **ST-1369**: tên kiểu lúc chạy cho chẩn đoán phương thức/kiểu.
        Value::Ref(_) => "ref",
        Value::Weak(_) => "weak",
        Value::Sync(h) => h.ten(),
        _ => "giá trị",
    }
}

/// **ST-420a (VD-503)** — kiểm số đối số + kiểu theo bảng chữ ký, tra **O(1)** qua
/// `FUNCS[id.index()]` (macro `registry` dựng `FUNCS` đúng thứ tự `StdId::index()`), thay
/// cho phép quét tuyến tính 177 hàm mỗi lời gọi `std.*`.
pub(crate) fn kiem_by_id(id: StdId, args: &[Value], span: Span) -> Result<(), Abort> {
    kiem_sig(id.as_str(), &FUNCS[id.index()], args, span)
}

fn kiem_sig(name: &str, sig: &StdFn, args: &[Value], span: Span) -> Result<(), Abort> {
    if args.len() != sig.so_doi() {
        return Err(loi_dich(
            format!("`{name}` cần {} đối số, được {}", sig.so_doi(), args.len()),
            span,
            vis_diag::MsgId::Arity,
            [
                name.to_string(),
                sig.so_doi().to_string(),
                args.len().to_string(),
            ],
        ));
    }
    // **ST-1245**: hàm trả `Result` kiểm phần tử container ở tầng dispatch để phát
    // `Err(Error)` dữ liệu; hàm không `Result` giữ trap `VS0501` (bất biến kiểu) như cũ.
    let tra_result = sig.ret.ten().starts_with("Result[");
    for (i, (a, t)) in args.iter().zip(sig.params.iter()).enumerate() {
        let ok = match t {
        // **ST-58 (VD-94/VD-99)**: biến kiểu / `list[T]` / `map[K,V]` — thân hàm tự kiểm như
        // trước với `Any` (tyck đã chặn **tĩnh** phần lớn; dữ liệu không kiểu vẫn tới đây).
        Ty::Var(_) | Ty::Map(..) | Ty::HttpReq => true,
        // **VD-241**: `list[SqlValue]` (params của `std.sqlite`) — kiểm **phần tử** là `SqlValue`.
        Ty::List(inner) if **inner == Ty::SqlValue => {
            if tra_result {
                matches!(a, Value::List(_))
            } else {
                matches!(a, Value::List(xs) if xs.iter().all(|v| matches!(v.as_enum(), Some((e, _, _)) if e == "SqlValue")))
            }
        }
        Ty::List(_) => true,
        Ty::Int => matches!(a, Value::Int(_)),
        Ty::Str => matches!(a, Value::Str(_)),
        // **ST-1393 (VD-1010)**: bảy kiểu thời gian hạng nhất — kiểm đúng loại trong `Value::Time`.
        Ty::Instant => matches!(a, Value::Time(t) if matches!(&**t, vis_core::value::TimeValue::Instant(_))),
        Ty::DateTime => matches!(a, Value::Time(t) if matches!(&**t, vis_core::value::TimeValue::DateTime(_))),
        Ty::TimeZone => matches!(a, Value::Time(t) if matches!(&**t, vis_core::value::TimeValue::TimeZone(_))),
        Ty::ZonedDateTime => matches!(a, Value::Time(t) if matches!(&**t, vis_core::value::TimeValue::ZonedDateTime(_))),
        Ty::PlainDate => matches!(a, Value::Time(t) if matches!(&**t, vis_core::value::TimeValue::PlainDate(_))),
        Ty::PlainTime => matches!(a, Value::Time(t) if matches!(&**t, vis_core::value::TimeValue::PlainTime(_))),
        Ty::PlainDateTime => matches!(a, Value::Time(t) if matches!(&**t, vis_core::value::TimeValue::PlainDateTime(_))),
        // **ST-1418**: handle đồng bộ — kiểm đúng loại trong `Value::Sync`.
        Ty::AtomicInt => matches!(a, Value::Sync(h) if h.atomic_int().is_some()),
        Ty::AtomicBool => matches!(a, Value::Sync(h) if h.atomic_bool().is_some()),
        Ty::Mutex => matches!(a, Value::Sync(h) if h.mutex().is_some()),
        Ty::RwLock => matches!(a, Value::Sync(h) if h.rwlock().is_some()),
        Ty::Once => matches!(a, Value::Sync(h) if h.once().is_some()),
        Ty::WaitGroup => matches!(a, Value::Sync(h) if h.waitgroup().is_some()),
        Ty::Semaphore => matches!(a, Value::Sync(h) if h.semaphore().is_some()),
        // **ST-1297 (VD-952)**: `PathLike = str | path` — nhận cả chuỗi lẫn `Value::Path`.
        Ty::PathLike => matches!(a, Value::Str(_) | Value::Path(_)),
        // **ST-1304 (VD-952)**: `list[str | path]` cho `path.join_all`.
        Ty::ListPathLike => matches!(
            a,
            Value::List(xs) if xs.iter().all(|v| matches!(v, Value::Str(_) | Value::Path(_)))
        ),
        Ty::Bool => matches!(a, Value::Bool(_)),
        // **Sóng 131 (VD-528)** — `std.bytes` nhận `Value::Bytes` thật.
        Ty::Bytes => matches!(a, Value::Bytes(_)),
        // **Sóng 132 (VD-529)** — `std.json` nhận enum dựng sẵn `Json`.
        Ty::Json => matches!(a.as_enum(), Some((e, _, _)) if e == "Json"),
        // **VD-270 (list-mean)**: phần tử `list[float]` — kiểm runtime khi dữ liệu không kiểu.
        Ty::Float => matches!(a, Value::Float(_)),
        // **Sóng 117 (VD-514)**: `list[int]` cho `std.base64.encode*`.
        Ty::ListInt => {
            if tra_result {
                matches!(a, Value::List(_))
            } else {
                matches!(a, Value::List(xs) if xs.iter().all(|v| matches!(v, Value::Int(_))))
            }
        }
        Ty::ListStr => {
            if tra_result {
                matches!(a, Value::List(_))
            } else {
                matches!(a, Value::List(xs) if xs.iter().all(|v| matches!(v, Value::Str(_))))
            }
        }
        Ty::FnKhoa | Ty::FnStr | Ty::FnBool | Ty::Fn2 | Ty::Fn2Bool | Ty::FnHttpReqResp | Ty::FnResult => {
            matches!(a, Value::Fn(_) | Value::Vm(_) | Value::Builtin(_))
        }
        // **ST-33: `std.fs` trả `Result[..]` — kiểu **trả**, không dùng để kiểm đối số.
        // **VD-222**: `Error`/`Result[Json, Error]` — kiểu **trả** của `std.*` (lỗi/JSON),
        // không dùng để kiểm đối số người dùng; runtime giữ nguyên **tín hiệu** như trước.
        // **Sóng 132 (VD-529)**: `Json` nay là kiểu **đối số** của `json.*` — đã kiểm ở nhánh riêng.
        Ty::ResultStrStr
        | Ty::ResultUnitStr
        | Ty::ResultListStrStr
        | Ty::ResultListStrErr
        | Ty::ResultHead
        | Ty::HttpResp
        | Ty::HttpRespBytes
        | Ty::HttpHeadResp
        | Ty::ResultHttpRespErr
        | Ty::ResultHttpRespBytesErr
        | Ty::ResultJsonErr
        | Ty::ResultListJsonErr
        | Ty::ResultBytesErr
        | Ty::Error
        // **VD-241 (Gate 1)**: `Result[RowSet, Error]` cũng là kiểu **trả** của `std.sqlite.query`.
        | Ty::ResultIntErr
        // **VD-270 (sqlite-journal-mode)**: `Result[str, Error]` là kiểu **trả** của
        // `sqlite.journal_mode` (biến thể riêng, không phải kiểu đối số).
        | Ty::ResultStrErr
        | Ty::ResultBoolErr
        | Ty::ResultRowSetErr
        // **VD-270 (sqlite-database-list)**: `list[RowSet]` / `Result[list[RowSet], Error]`
        // là kiểu **trả** của `sqlite.database_list`.
        | Ty::ListRowSet
        | Ty::ResultListRowSetErr
        | Ty::ResultProcOutErr
        | Ty::ResultDecimalErr
        | Ty::ResultListMultipartPartErr
        | Ty::ResultStreamStrErr
        | Ty::ResultStreamListStrErr
        | Ty::ResultStreamJsonErr
        // **VD-270 (fsbytes)**: `Result[list[int], Error]` là kiểu **trả** của `fs.read_bytes`.
        | Ty::ResultListIntErr
        // **Sóng 123 (VD-520)**: `Result[list[list[str]], Error]` là kiểu **trả** của `csv.parse`.
        | Ty::ResultListListStrErr
        // **ST-1449**: `Result[list[map[str, str]], Error]` là kiểu trả của `http.parse_multipart`.
        | Ty::ResultListMapStrStrErr
        // **Sóng 125 (VD-522)**: `Result[map[str, str], Error]` là kiểu **trả** của `url.parse`.
        | Ty::ResultMapStrErr
        | Ty::ResultMapStrIntErr
        | Ty::ResultVarErr
        // **ST-1376 (0.13-4d, ADR-039)**: `Result[list[T], Error]` của `std/coll` (kiểu trả).
        | Ty::ResultListVarErr
        // **Sóng 132 (VD-529)** — `bool?`/`Json?`/`list[Json]?`/`map[str,Json]?` là kiểu trả.
        | Ty::OptBool
        | Ty::OptJson
        | Ty::OptListJson
        | Ty::OptMapStrJson
        // **VD-270 (strfind)**: `int?` là kiểu **trả** của `str.find`/`str.rfind`.
        | Ty::OptInt
        // **VD-270 (strstrip)**: `str?` là kiểu **trả** của `str.strip_prefix`/`strip_suffix`.
        | Ty::OptStr
        // **VD-270 (parse-float)**: `float?` là kiểu **trả** của `str.parse_float`.
        | Ty::OptFloat
        // **VD-270 (split-once)**: `list[str]?` là kiểu **trả** của `str.split_once`.
        | Ty::OptListStr
        // **VD-270 (sqlite-schema-sql)**: `Result[str?, Error]` là kiểu **trả** của
        // `sqlite.schema_sql`.
        // **Sóng 139 (VD-537)**: captures trả `Result[list[str?]/list[list[str?]], Error]`.
        | Ty::ResultOptStrErr
        | Ty::ResultListOptStrErr
        | Ty::ResultListListOptStrErr
        | Ty::ResultInstantErr
        | Ty::ResultDateTimeErr
        | Ty::ResultTimeZoneErr
        | Ty::ResultZonedDateTimeErr
        | Ty::ResultPlainDateErr
        | Ty::ResultPlainTimeErr
        | Ty::ResultPlainDateTimeErr
        | Ty::ResultSemaphoreErr => true,
        // **VD-241**: `SqlValue` tham số (chưa dùng ở vị trí đối số)/`RowSet` — kiểm runtime nếu đi qua.
        Ty::SqlValue => matches!(a.as_enum(), Some((e, _, _)) if e == "SqlValue"),
        Ty::RowSet => matches!(a.as_record(), Some(r) if r.name == "RowSet"),
        Ty::ProcOut => matches!(a.as_record(), Some(r) if r.name == "ProcOut"),
        Ty::Decimal => matches!(a.as_record(), Some(r) if r.name == "Decimal"),
        Ty::MultipartPart => matches!(a.as_record(), Some(r) if r.name == "MultipartPart"),
        Ty::ListMultipartPart => matches!(
            a,
            Value::List(xs)
                if xs
                    .iter()
                    .all(|v| matches!(v.as_record(), Some(r) if r.name == "MultipartPart"))
        ),
        // **VD-267**: `never` chỉ là kiểu **trả** của builtin trần — không kiểm đối số.
        Ty::Never => true,
        // **ST-516 S2**: biến thể mới chỉ dùng ở bảng method lõi (chưa vào
        // registry `std.*`) — không kiểm đối số như `Var`/`Map` tự kiểm.
        Ty::Opt(_) | Ty::Set(_) | Ty::Stream(_) | Ty::Tuple(_) | Ty::Unit => true,
    };
        if !ok {
            return Err(loi_dich(
                format!(
                    "`{name}`: đối số {} cần `{}`, được `{}`",
                    i + 1,
                    t.ten(),
                    a.show()
                ),
                span,
                vis_diag::MsgId::ArgTypeMismatch,
                [
                    name.to_string(),
                    (i + 1).to_string(),
                    t.ten().to_string(),
                    a.show(),
                ],
            ));
        }
    }
    Ok(())
}

pub(crate) fn chuoi<'a>(name: &str, v: &'a Value, i: usize, span: Span) -> Result<&'a str, Abort> {
    match v {
        Value::Str(s) => Ok(s),
        other => Err(loi_dich(
            format!(
                "`{name}`: đối số {} cần `str`, được `{}`",
                i + 1,
                other.show()
            ),
            span,
            vis_diag::MsgId::ArgTypeMismatch,
            [
                name.to_string(),
                (i + 1).to_string(),
                "str".to_string(),
                other.show(),
            ],
        )),
    }
}

/// **ST-1297 (VD-952)** — lấy chuỗi đường dẫn từ `PathLike = str | path` (`Value::Str` hoặc
/// `Value::Path`); kiểu khác ⇒ trap `VS0501` (`ArgTypeMismatch`) nêu `str | path`. Dùng cho các
/// đối số đường dẫn của `std/fs`/`std/path`; tham số chuỗi thường vẫn dùng [`chuoi`].
pub(crate) fn duong<'a>(name: &str, v: &'a Value, i: usize, span: Span) -> Result<&'a str, Abort> {
    match v {
        Value::Str(s) | Value::Path(s) => Ok(s),
        other => Err(loi_dich(
            format!(
                "`{name}`: đối số {} cần `str | path`, được `{}`",
                i + 1,
                other.show()
            ),
            span,
            vis_diag::MsgId::ArgTypeMismatch,
            [
                name.to_string(),
                (i + 1).to_string(),
                "str | path".to_string(),
                other.show(),
            ],
        )),
    }
}

pub(crate) fn so(name: &str, v: &Value, i: usize, span: Span) -> Result<i64, Abort> {
    match v {
        Value::Int(n) => Ok(*n),
        other => Err(loi_dich(
            format!(
                "`{name}`: đối số {} cần `int`, được `{}`",
                i + 1,
                other.show()
            ),
            span,
            vis_diag::MsgId::ArgTypeMismatch,
            [
                name.to_string(),
                (i + 1).to_string(),
                "int".to_string(),
                other.show(),
            ],
        )),
    }
}

pub(crate) fn danh_sach<'a>(
    name: &str,
    v: &'a Value,
    i: usize,
    span: Span,
) -> Result<&'a [Value], Abort> {
    match v {
        Value::List(xs) => Ok(xs),
        other => Err(loi_dich(
            format!(
                "`{name}`: đối số {} cần `list`, được `{}`",
                i + 1,
                other.show()
            ),
            span,
            vis_diag::MsgId::ArgTypeMismatch,
            [
                name.to_string(),
                (i + 1).to_string(),
                "list".to_string(),
                other.show(),
            ],
        )),
    }
}

pub(crate) fn ban_do<'a>(
    name: &str,
    v: &'a Value,
    i: usize,
    span: Span,
) -> Result<&'a vis_core::value::VisMap, Abort> {
    match v {
        Value::Map(kv) => Ok(kv),
        other => Err(loi_dich(
            format!(
                "`{name}`: đối số {} cần `map`, được `{}`",
                i + 1,
                other.show()
            ),
            span,
            vis_diag::MsgId::ArgTypeMismatch,
            [
                name.to_string(),
                (i + 1).to_string(),
                "map".to_string(),
                other.show(),
            ],
        )),
    }
}

/// **ST-316a F5** — bóc `Rc<VisMap>` **sở hữu** khỏi `v` (thay bằng [`Value::Unit`]).
///
/// `std.map.remove`/`std.map.merge` cần `&mut VisMap` để gọi **thẳng** `VisMap::remove`/
/// `VisMap::merge`; `args` của `stdlib::call_by_id` là **sở hữu** nên map không chia sẻ được
/// sửa **tại chỗ** qua `Rc::make_mut` (0 chép `Vec`, giữ chỉ mục băm), map đang chia sẻ ⇒
/// chép **một** lần rồi sửa. Sai kiểu ⇒ `VS0501` như [`ban_do`].
pub(crate) fn ban_do_so_huu(
    name: &str,
    v: &mut Value,
    i: usize,
    span: Span,
) -> Result<std::rc::Rc<vis_core::value::VisMap>, Abort> {
    match v {
        Value::Map(_) => match std::mem::replace(v, Value::Unit) {
            Value::Map(rc) => Ok(rc),
            _ => unreachable!("`v` vừa khớp `Value::Map`"),
        },
        other => Err(loi_dich(
            format!(
                "`{name}`: đối số {} cần `map`, được `{}`",
                i + 1,
                other.show()
            ),
            span,
            vis_diag::MsgId::ArgTypeMismatch,
            [
                name.to_string(),
                (i + 1).to_string(),
                "map".to_string(),
                other.show(),
            ],
        )),
    }
}

/// **ST-316a F5** — `std.map.remove`: gọi thẳng [`vis_core::value::VisMap::remove`] trên map
/// **sở hữu** (CoW tại chỗ khi không chia sẻ), giữ thứ tự chèn Q3 + chỉ mục băm đồng bộ.
pub(crate) fn map_remove(name: &str, args: &mut [Value], span: Span) -> Result<Value, Abort> {
    let mut a = ban_do_so_huu(name, &mut args[0], 0, span)?;
    // **ST-365a**: khoá là `Var(1)` như `map.contains_key` — nhận mọi `Value`,
    // không ép `Value::Str` (trước đây `chuoi()` chặn khoá `int`).
    let k = args[1].clone();
    std::rc::Rc::make_mut(&mut a).remove(&k);
    Ok(Value::Map(a))
}

/// **Sóng 158 (VD-556)** — `std.map.insert`: upsert trên map **sở hữu** (CoW tại chỗ khi
/// không chia sẻ); khoá cũ giữ vị trí + cập nhật giá trị, khoá mới nối cuối — đúng
/// [`vis_core::value::VisMap::insert`] Q1/Q2.
pub(crate) fn map_insert(name: &str, args: &mut [Value], span: Span) -> Result<Value, Abort> {
    let mut a = ban_do_so_huu(name, &mut args[0], 0, span)?;
    let k = args[1].clone();
    let v = args[2].clone();
    std::rc::Rc::make_mut(&mut a).insert(k, v);
    Ok(Value::Map(a))
}

/// **ST-316a F5** — `std.map.merge`: gọi thẳng [`vis_core::value::VisMap::merge`] trên map
/// `a` **sở hữu** — last-wins, giữ vị trí `a` cho khoá đã có, nối cuối cho khoá mới (Q3).
pub(crate) fn map_merge(name: &str, args: &mut [Value], span: Span) -> Result<Value, Abort> {
    let mut a = ban_do_so_huu(name, &mut args[0], 0, span)?;
    let b = ban_do(name, &args[1], 1, span)?;
    std::rc::Rc::make_mut(&mut a).merge(b);
    Ok(Value::Map(a))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    fn map(kv: Vec<(Value, Value)>) -> Value {
        Value::map(kv)
    }

    fn s(x: &str) -> Value {
        Value::Str(x.into())
    }

    /// 10 entry "thường": 6 khoá `str` + 4 khoá `int` phân biệt (đủ ngưỡng chỉ mục băm,
    /// kể cả sau khi xoá 1 entry vẫn còn ≥ 8 nên chỉ mục không bị bỏ).
    fn tam_khoa() -> Value {
        map(vec![
            (s("a"), Value::Int(1)),
            (s("b"), Value::Int(2)),
            (s("c"), Value::Int(3)),
            (s("d"), Value::Int(4)),
            (s("e"), Value::Int(5)),
            (s("f"), Value::Int(6)),
            (Value::Int(1), Value::Int(10)),
            (Value::Int(2), Value::Int(20)),
            (Value::Int(3), Value::Int(30)),
            (Value::Int(4), Value::Int(40)),
        ])
    }

    /// **Khoá không bắc cầu** (băm trùng, `==` khác): `Int(1)` và `Percent(1.0)` cùng băm
    /// miền số (`Float(1.0)` khớp cả hai) nhưng `eq_value(Int, Percent)` **sai**; 6 khoá đệm
    /// ⇒ 8 entry, đủ ngưỡng chỉ mục băm nên bucket thật sự chứa cả hai khoá.
    fn khong_bac_cau() -> Value {
        let mut kv = vec![
            (Value::Int(1), Value::Int(10)),
            (Value::Percent(1.0), Value::Int(20)),
        ];
        for i in 0..6 {
            kv.push((Value::Int(100 + i), Value::Int(i)));
        }
        map(kv)
    }

    /// Địa chỉ cấp phát `VisMap` (dùng `Rc::as_ptr` — **không** tạo `Weak`, vì `Weak` làm
    /// `Rc::make_mut` coi là "không duy nhất" và luôn chép, che mất đường sửa tại chỗ).
    fn dia_chi(v: &Value) -> usize {
        match v {
            Value::Map(rc) => Rc::as_ptr(rc) as usize,
            other => panic!("phải là map, được {other:?}"),
        }
    }

    fn la_map(v: &Value) -> &Rc<vis_core::value::VisMap> {
        match v {
            Value::Map(rc) => rc,
            other => panic!("phải là map, được {other:?}"),
        }
    }

    #[test]
    fn remove_goi_thang_vis_map_sua_tai_cho_va_giu_thu_tu() {
        let v = tam_khoa();
        let dia_chi_truoc = dia_chi(&v);
        let mut args = [v, s("c")];
        let out = map_remove("map.remove", &mut args, Span::default()).expect("hợp lệ");
        assert_eq!(
            dia_chi(&out),
            dia_chi_truoc,
            "map **không chia sẻ** phải sửa tại chỗ (gọi thẳng `VisMap::remove`)"
        );
        let rc = la_map(&out);
        assert_eq!(rc.len(), 9);
        assert_eq!(
            rc.keys().map(Value::show).collect::<Vec<_>>(),
            ["a", "b", "d", "e", "f", "1", "2", "3", "4"],
            "xoá giữ nguyên thứ tự chèn của các entry còn lại (Q3)"
        );
        assert!(rc.get(&s("c")).is_none());
        assert_eq!(rc.get(&s("d")).map(Value::show), Some("4".to_string()));
        assert!(rc.co_chi_muc(), "remove phải giữ chỉ mục băm đồng bộ");
    }

    #[test]
    fn merge_goi_thang_vis_map_sua_tai_cho_last_wins_va_noi_cuoi() {
        let v = tam_khoa();
        let dia_chi_truoc = dia_chi(&v);
        let mut args = [
            v,
            map(vec![
                (s("b"), Value::Int(200)),
                (s("g"), Value::Int(7)),
                (Value::Int(1), Value::Int(100)),
            ]),
        ];
        let out = map_merge("map.merge", &mut args, Span::default()).expect("hợp lệ");
        assert_eq!(
            dia_chi(&out),
            dia_chi_truoc,
            "map **không chia sẻ** phải sửa tại chỗ (gọi thẳng `VisMap::merge`)"
        );
        let rc = la_map(&out);
        assert_eq!(rc.len(), 11, "2 khoá cũ cập nhật + 1 khoá mới");
        assert_eq!(
            rc.keys().map(Value::show).collect::<Vec<_>>(),
            ["a", "b", "c", "d", "e", "f", "1", "2", "3", "4", "g"],
            "khoá đã có giữ vị trí, khoá mới nối cuối (Q3)"
        );
        assert_eq!(
            rc.get(&s("b")).map(Value::show),
            Some("200".to_string()),
            "last-wins"
        );
        assert_eq!(
            rc.get(&Value::Int(1)).map(Value::show),
            Some("100".to_string())
        );
    }

    #[test]
    fn merge_khoa_khong_bac_cau_khong_gop_nham_entry() {
        // `Float(1.0)` và `Percent(1.0)` **eq nhau** ⇒ không nằm chung một map `b` được
        // (`from_pairs` last-wins sẽ gộp) — tách **hai** lần merge để kiểm từng đường.
        let mut args = [
            khong_bac_cau(),
            map(vec![
                (Value::Float(1.0), Value::Int(99)),
                (Value::Int(200), Value::Int(7)),
            ]),
        ];
        let out = map_merge("map.merge", &mut args, Span::default()).expect("hợp lệ");
        let mut args = [out, map(vec![(Value::Percent(1.0), Value::Int(88))])];
        let out = map_merge("map.merge", &mut args, Span::default()).expect("hợp lệ");
        let rc = la_map(&out);
        assert_eq!(rc.len(), 9, "không thêm entry cho 2 khoá băm trùng");
        // `Float(1.0)` khớp **cả** `Int(1)` lẫn `Percent(1.0)` ⇒ cập nhật entry **chèn trước**
        // (`Int(1)`), đúng `find`/`tim` tuyến tính cũ; `Percent(1.0)` chỉ cập nhật chính nó.
        assert_eq!(
            rc.get(&Value::Int(1)).map(Value::show),
            Some("99".to_string())
        );
        assert_eq!(
            rc.get(&Value::Percent(1.0)).map(Value::show),
            Some("88".to_string())
        );
        assert_eq!(
            rc.get(&Value::Float(1.0)).map(Value::show),
            Some("99".to_string()),
            "`get(Float)` trả entry cũ nhất còn khớp"
        );
        assert_eq!(
            rc.keys().map(Value::show).collect::<Vec<_>>(),
            ["1", "100pct", "100", "101", "102", "103", "104", "105", "200"],
            "thứ tự chèn giữ nguyên, khoá mới nối cuối"
        );
    }

    #[test]
    fn sai_kieu_bao_vs0501_nhu_ban_do() {
        let mut args = [Value::Int(1), s("a")];
        let Abort::Trap(e) = map_remove("map.remove", &mut args, Span::default()).unwrap_err()
        else {
            panic!("phải là trap VS0501");
        };
        assert!(
            e.msg.contains("cần `map`, được `1`"),
            "thông điệp sai: {}",
            e.msg
        );
        let mut args = [tam_khoa(), Value::Int(9)];
        let Abort::Trap(e) = map_merge("map.merge", &mut args, Span::default()).unwrap_err() else {
            panic!("phải là trap VS0501");
        };
        assert!(
            e.msg.contains("cần `map`, được `9`"),
            "thông điệp sai: {}",
            e.msg
        );
    }

    /// **ST-1297 (VD-952)** — `Ty::PathLike` nhận `Value::Str`/`Value::Path`, chối kiểu khác
    /// (`VS0501` nêu `str | path`); tham số chuỗi thường vẫn chối `Value::Path`.
    #[test]
    fn pathlike_kiem_sig_va_duong_nhan_str_hoac_path() {
        let span = Span::default();
        assert!(kiem_by_id(StdId::FsRead, &[Value::Str("a".into())], span).is_ok());
        assert!(kiem_by_id(StdId::FsRead, &[Value::Path("a".into())], span).is_ok());
        assert!(kiem_by_id(
            StdId::PathJoin,
            &[Value::Path("a".into()), Value::Str("b".into())],
            span,
        )
        .is_ok());
        let Abort::Trap(e) =
            kiem_by_id(StdId::FsRead, &[Value::Int(1)], span).expect_err("int phải bị chối")
        else {
            panic!("phải là trap VS0501");
        };
        assert!(e.msg.contains("cần `str | path`, được `1`"), "{}", e.msg);
        let Abort::Trap(e) = kiem_by_id(StdId::StrUpper, &[Value::Path("a/b".into())], span)
            .expect_err("path không được lọt vào tham số str")
        else {
            panic!("phải là trap VS0501");
        };
        assert!(e.msg.contains("cần `str`, được `a/b`"), "{}", e.msg);

        assert_eq!(
            duong("fs.read", &Value::Str("a".into()), 0, span).expect("str"),
            "a"
        );
        assert_eq!(
            duong("fs.read", &Value::Path("a/b".into()), 0, span).expect("path"),
            "a/b"
        );
        let Abort::Trap(e) = duong("fs.read", &Value::Bool(true), 0, span).expect_err("bool")
        else {
            panic!("phải là trap VS0501");
        };
        assert!(e.msg.contains("cần `str | path`, được `true`"), "{}", e.msg);
    }

    /// **ST-365a**: `map.remove` nhận khoá `int` (Var(1)/K), không ép `Value::Str`;
    /// xoá đúng entry và giữ thứ tự chèn của các entry còn lại (Q3).
    #[test]
    fn remove_khoa_int_va_giu_thu_tu() {
        let mut args = [tam_khoa(), Value::Int(2)];
        let out = map_remove("map.remove", &mut args, Span::default()).expect("hợp lệ");
        let rc = la_map(&out);
        assert_eq!(rc.len(), 9);
        assert!(rc.get(&Value::Int(2)).is_none());
        assert_eq!(
            rc.get(&Value::Int(3)).map(Value::show),
            Some("30".to_string())
        );
        assert_eq!(
            rc.keys().map(Value::show).collect::<Vec<_>>(),
            ["a", "b", "c", "d", "e", "f", "1", "3", "4"],
            "xoá khoá int giữ nguyên thứ tự chèn (Q3)"
        );
        assert!(rc.co_chi_muc(), "remove phải giữ chỉ mục băm đồng bộ");
    }
}
