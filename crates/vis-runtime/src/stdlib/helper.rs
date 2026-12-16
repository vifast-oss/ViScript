// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-296c** — gom các module `stdlib` miền `helper` (giữ nguyên nội dung/đường dẫn).

pub(crate) use vis_core::limits::BYTES_MAX_LEN as MAX_BYTES;
pub(crate) use vis_core::limits::LIST_MAX_ELEMS as MAX_LIST_ELEMS;
/// **ST-897** — trần thống nhất kích thước chuỗi/bytes (10^7 byte) và danh sách (10^7 phần tử)
/// cho các phép ghép/thay/lặp để chặn DoS cấp phát khổng lồ (cùng ngưỡng `str.repeat`/`list.repeat`).
pub(crate) use vis_core::limits::STR_MAX_BYTES as MAX_STR_BYTES;

/// **ST-518a (VD-611)** — chuẩn hoá chỉ số `slice` kiểu Python: âm tính từ cuối,
/// clamp vào `0..=len`; `start >= end` ⇒ rỗng. Dùng chung cho `bytes.slice`,
/// `str.slice` (theo scalar Unicode) và `list.slice` (theo phần tử).
pub(crate) fn chuan_hoa_chi_so(i: i64, len: usize) -> usize {
    if i < 0 {
        let x = len as i64 + i;
        if x < 0 {
            0
        } else {
            x as usize
        }
    } else if i >= len as i64 {
        len
    } else {
        i as usize
    }
}

pub(crate) mod bisect {
    //! **VD-270 (binary-search)** — tìm kiếm nhị phân trong danh sách **đã sắp tăng**:
    //! `std.list.binary_search`.
    //!
    //! Hợp đồng (một hiện thực dùng chung interp + VM):
    //! - **Điều kiện tiên quyết**: `xs` đã sắp **tăng dần** theo **cùng** thứ tự `list.sort`/
    //!   `list.min`/`list.max` (so bằng [`Value::cmp_value`]). Hàm **không** kiểm lại thứ tự:
    //!   danh sách chưa sắp là **hành vi không xác định** — vẫn chạy, không trap, nhưng kết quả có
    //!   thể `None` dù phần tử có mặt hoặc trả một vị trí bất kỳ.
    //! - Trả **`Some(i)`** với `i` là **biên dưới** (lower-bound): vị trí **đầu tiên** trong dãy
    //!   phần tử bằng `value`. Có trùng lặp ⇒ luôn là vị trí **đầu** của cụm bằng nhau; không có
    //!   ⇒ `None`; danh sách rỗng ⇒ `None` (không trap).
    //! - **Thuật toán tất định**: vòng `while lo < hi`, `mid = lo + (hi - lo) / 2`; nếu
    //!   `xs[mid] < value` thì `lo = mid + 1`, ngược lại (bằng **hoặc** lớn hơn) `hi = mid`.
    //!   Kết thúc kiểm `xs[lo] == value` theo **thứ tự** (`cmp_value == Equal`), không dùng `eq`
    //!   cấu trúc — nhờ vậy `int` ↔ `float` so được như `list.sort` (`1` và `1.0` là cùng một giá
    //!   trị theo thứ tự).
    //! - Phần tử **không so được** (NaN hoặc kiểu chưa có thứ tự như list/bản ghi) tại một điểm
    //!   giữa ⇒ `None` ngay, **không** trap: điều kiện "sắp theo thứ tự" đã không thể đúng, nên
    //!   không có vị trí đáng tin để trả.
    //! - Chi phí `O(log n)` phép so, không cấp phát.

    use vis_core::value::Value;

    /// Vị trí **biên dưới** của `value` trong `xs` (đã sắp tăng theo `cmp_value`); `None` nếu
    /// không có hoặc gặp phần tử không so được.
    pub(crate) fn tim(xs: &[Value], value: &Value) -> Option<usize> {
        let mut lo = 0usize;
        let mut hi = xs.len();
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            match xs[mid].cmp_value(value)? {
                std::cmp::Ordering::Less => lo = mid + 1,
                // Bằng **hoặc** lớn hơn đều thu hẹp về nửa trái để tìm **biên dưới**.
                std::cmp::Ordering::Equal | std::cmp::Ordering::Greater => hi = mid,
            }
        }
        // `lo` là vị trí chèn đầu tiên; chỉ là khớp khi phần tử tại đó **bằng** `value`.
        (lo < xs.len() && xs[lo].cmp_value(value) == Some(std::cmp::Ordering::Equal)).then_some(lo)
    }

    /// Dispatch chung: `xs` đã sắp tăng, trả `Some(vị trí biên dưới)` hoặc `None`.
    pub(crate) fn goi(xs: &[Value], value: &Value) -> Value {
        Value::opt(tim(xs, value).map(|i| Value::Int(i as i64)))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn ds(xs: &[i64]) -> Vec<Value> {
            xs.iter().copied().map(Value::Int).collect()
        }

        #[test]
        fn dau_giua_cuoi() {
            let xs = ds(&[10, 20, 30, 40, 50]);
            assert_eq!(tim(&xs, &Value::Int(10)), Some(0));
            assert_eq!(tim(&xs, &Value::Int(30)), Some(2));
            assert_eq!(tim(&xs, &Value::Int(50)), Some(4));
        }

        #[test]
        fn khong_co_va_rong() {
            let xs = ds(&[10, 20, 30]);
            assert_eq!(tim(&xs, &Value::Int(5)), None);
            assert_eq!(tim(&xs, &Value::Int(35)), None);
            assert_eq!(tim(&xs, &Value::Int(25)), None);
            assert_eq!(tim(&[], &Value::Int(1)), None);
        }

        #[test]
        fn trung_lap_tra_bien_duoi() {
            let xs = ds(&[1, 2, 2, 2, 3]);
            assert_eq!(tim(&xs, &Value::Int(2)), Some(1));
            assert_eq!(tim(&ds(&[2, 2, 2]), &Value::Int(2)), Some(0));
            assert_eq!(tim(&ds(&[1, 2, 2]), &Value::Int(3)), None);
        }

        #[test]
        fn so_am_va_str() {
            let am = ds(&[-9, -5, -5, -1, 0]);
            assert_eq!(tim(&am, &Value::Int(-5)), Some(1));
            assert_eq!(tim(&am, &Value::Int(-6)), None);
            let chu = vec![
                Value::Str("a".into()),
                Value::Str("b".into()),
                Value::Str("b".into()),
            ];
            assert_eq!(tim(&chu, &Value::Str("b".into())), Some(1));
            assert_eq!(tim(&chu, &Value::Str("c".into())), None);
        }

        #[test]
        fn khong_so_duoc_tra_none_khong_trap() {
            // List lồng nhau không có thứ tự trong `cmp_value` ⇒ `None`, không panic.
            let xs = vec![Value::list(vec![Value::Int(1)])];
            assert_eq!(tim(&xs, &Value::list(vec![Value::Int(1)])), None);
        }

        #[test]
        fn ket_qua_la_option_that() {
            let v = goi(&ds(&[5]), &Value::Int(5));
            assert!(v.is_some());
            assert!(matches!(v.opt_payload(), Some(Value::Int(0))));
            let n = goi(&ds(&[5]), &Value::Int(6));
            assert!(n.is_none());
        }
    }
}

pub(crate) mod chung {
    //! Helper dùng chung cho `stdlib` (tách khỏi `stdlib.rs` để giữ R1).

    use vis_diag::{COMMAND_CODES, RUNTIME_CODES};
    use vis_hir::stdlib::{StdFn, StdId, Ty, FUNCS};
    use vis_syntax::Span;

    use vis_core::trap::{Abort, Trap};
    use vis_core::value::Value;

    /// `Err(String)` của host ⇒ `Result` của VS0 (`Err(msg)`), **không** phải trap.
    /// **ST-310a**: dấu quyền dùng chung, nay ở `vis_core::host::DAU_QUYEN`.
    pub(crate) use vis_core::host::DAU_QUYEN;

    pub(crate) fn hop_nhat_fs(r: Result<Value, String>, span: Span) -> Result<Value, Abort> {
        match r {
            Ok(v) => Ok(Value::ok(v)),
            Err(e) => match e.strip_prefix(DAU_QUYEN) {
                Some(msg) => Err(Abort::Trap(Trap::new(
                    &COMMAND_CODES[3],
                    msg.to_string(),
                    span,
                ))),
                // Mọi lỗi host khác ⇒ `Err(Error)` dữ liệu (VD-241 pre-merge §1).
                None => Ok(Value::err(Value::ban_ghi_error(e, None))),
            },
        }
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
        for (i, (a, t)) in args.iter().zip(sig.params.iter()).enumerate() {
            let ok = match t {
            // **ST-58 (VD-94/VD-99)**: biến kiểu / `list[T]` / `map[K,V]` — thân hàm tự kiểm như
            // trước với `Any` (tyck đã chặn **tĩnh** phần lớn; dữ liệu không kiểu vẫn tới đây).
            Ty::Var(_) | Ty::Map(..) | Ty::HttpReq => true,
            // **VD-241**: `list[SqlValue]` (params của `std.sqlite`) — kiểm **phần tử** là `SqlValue`.
            Ty::List(inner) if **inner == Ty::SqlValue => {
                matches!(a, Value::List(xs) if xs.iter().all(|v| matches!(v.as_enum(), Some((e, _, _)) if e == "SqlValue")))
            }
            Ty::List(_) => true,
            Ty::Int => matches!(a, Value::Int(_)),
            Ty::Str => matches!(a, Value::Str(_)),
            Ty::Bool => matches!(a, Value::Bool(_)),
            // **Sóng 131 (VD-528)** — `std.bytes` nhận `Value::Bytes` thật.
            Ty::Bytes => matches!(a, Value::Bytes(_)),
            // **Sóng 132 (VD-529)** — `std.json` nhận enum dựng sẵn `Json`.
            Ty::Json => matches!(a.as_enum(), Some((e, _, _)) if e == "Json"),
            // **VD-270 (list-mean)**: phần tử `list[float]` — kiểm runtime khi dữ liệu không kiểu.
            Ty::Float => matches!(a, Value::Float(_)),
            // **Sóng 117 (VD-514)**: `list[int]` cho `std.base64.encode*`.
            Ty::ListInt => {
                matches!(a, Value::List(xs) if xs.iter().all(|v| matches!(v, Value::Int(_))))
            }
            Ty::ListStr => {
                matches!(a, Value::List(xs) if xs.iter().all(|v| matches!(v, Value::Str(_))))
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
            | Ty::ResultHead
            | Ty::HttpResp
            | Ty::HttpHeadResp
            | Ty::ResultHttpRespErr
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
            | Ty::ResultStreamStrErr
            | Ty::ResultStreamListStrErr
            | Ty::ResultStreamJsonErr
            // **VD-270 (fsbytes)**: `Result[list[int], Error]` là kiểu **trả** của `fs.read_bytes`.
            | Ty::ResultListIntErr
            // **Sóng 123 (VD-520)**: `Result[list[list[str]], Error]` là kiểu **trả** của `csv.parse`.
            | Ty::ResultListListStrErr
            // **Sóng 125 (VD-522)**: `Result[map[str, str], Error]` là kiểu **trả** của `url.parse`.
            | Ty::ResultMapStrErr
            | Ty::ResultMapStrIntErr
            | Ty::ResultVarErr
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
            | Ty::ResultListListOptStrErr => true,
            // **VD-241**: `SqlValue` tham số (chưa dùng ở vị trí đối số)/`RowSet` — kiểm runtime nếu đi qua.
            Ty::SqlValue => matches!(a.as_enum(), Some((e, _, _)) if e == "SqlValue"),
            Ty::RowSet => matches!(a.as_record(), Some(r) if r.name == "RowSet"),
            Ty::ProcOut => matches!(a.as_record(), Some(r) if r.name == "ProcOut"),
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

    pub(crate) fn chuoi<'a>(
        name: &str,
        v: &'a Value,
        i: usize,
        span: Span,
    ) -> Result<&'a str, Abort> {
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
            let Abort::Trap(e) = map_merge("map.merge", &mut args, Span::default()).unwrap_err()
            else {
                panic!("phải là trap VS0501");
            };
            assert!(
                e.msg.contains("cần `map`, được `9`"),
                "thông điệp sai: {}",
                e.msg
            );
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
}

pub(crate) mod flatten {
    //! **VD-270 (flatten)** — nối các list con thành **một** list: `std.list.flatten`.
    //!
    //! Hợp đồng (một hiện thực dùng chung interp + VM):
    //! - `xs: list[list[T]]` ⇒ `list[T]`: nối các list con **theo thứ tự**, **một cấp** duy nhất.
    //! - `xs` rỗng ⇒ `[]`; list con rỗng không đóng góp phần tử nào (không sinh phần tử giả).
    //! - Phần tử của list con **vốn là list** được giữ **nguyên** làm phần tử — **không** làm phẳng
    //!   đệ quy: `[[[1], [2]], [[3]]]` ⇒ `[[1], [2], [3]]`.
    //! - Không có trần riêng: một lượt quét, cấp phát đúng `tổng độ dài các list con`.
    //!
    //! `xs` do checker buộc là `list[list[T]]`; tầng chạy vẫn kiểm **động** từng phần tử phải là
    //! `list` (dữ liệu không kiểu tới được đây) — sai ⇒ `Err(msg)` cho [`super::super::loi`] dựng trap
    //! `VS0501`, không panic Rust.

    use vis_core::limits::LIST_MAX_ELEMS as MAX_LIST_ELEMS;
    use vis_core::value::Value;

    /// Nối **một cấp** các list con của `xs`; `name` là tên đầy đủ `"list.flatten"`.
    ///
    /// `Err` là câu lỗi (chưa kèm span) khi một phần tử không phải `Value::List`; caller bọc thành
    /// trap `VS0501` với span lời gọi.
    pub(crate) fn goi(name: &str, xs: &[Value]) -> Result<Value, String> {
        let mut tong: usize = 0;
        for x in xs {
            tong = tong.saturating_add(do_dai(x));
            if tong > MAX_LIST_ELEMS {
                return Err(format!("`{name}`: kết quả quá lớn ({tong} phần tử > 10^7)"));
            }
        }
        let mut out: Vec<Value> = Vec::with_capacity(tong);
        for x in xs {
            match x {
                Value::List(inner) => out.extend_from_slice(inner),
                other => {
                    return Err(format!(
                        "`{name}`: mỗi phần tử cần `list`, được `{}`",
                        other.show()
                    ));
                }
            }
        }
        Ok(Value::list(out))
    }

    /// Độ dài dự phòng cho cấp phát: list con ⇒ số phần tử, còn lại ⇒ 0 (sẽ báo lỗi sau).
    fn do_dai(v: &Value) -> usize {
        match v {
            Value::List(inner) => inner.len(),
            _ => 0,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn ds(xs: &[i64]) -> Value {
            Value::list(xs.iter().copied().map(Value::Int).collect())
        }

        fn phang(xs: Vec<Value>) -> Vec<Value> {
            match goi("list.flatten", &xs).expect("flatten hợp lệ") {
                Value::List(out) => std::rc::Rc::unwrap_or_clone(out),
                other => panic!("phải trả list, được {other:?}"),
            }
        }

        /// `Value` không có `PartialEq` (so bằng [`vis_core::value::eq`] như `==` của ngôn ngữ).
        fn bang(out: &[Value], mong: &[Value]) {
            assert_eq!(out.len(), mong.len(), "độ dài lệch: {out:?} vs {mong:?}");
            for (i, (a, b)) in out.iter().zip(mong).enumerate() {
                assert!(
                    vis_core::value::eq(a, b),
                    "phần tử {i} lệch: {a:?} vs {b:?}"
                );
            }
        }

        #[test]
        fn noi_theo_thu_tu_va_bo_list_con_rong() {
            let out = phang(vec![ds(&[1, 2]), ds(&[]), ds(&[3]), ds(&[4, 5])]);
            bang(
                &out,
                &[
                    Value::Int(1),
                    Value::Int(2),
                    Value::Int(3),
                    Value::Int(4),
                    Value::Int(5),
                ],
            );
        }

        #[test]
        fn xs_rong_va_toan_list_con_rong() {
            bang(&phang(Vec::new()), &[]);
            bang(&phang(vec![ds(&[]), ds(&[])]), &[]);
        }

        #[test]
        fn chi_mot_cap_khong_de_quy() {
            // `[[[1], [2]], [[3]]]` ⇒ `[[1], [2], [3]]`: phần tử list được giữ nguyên.
            let out = phang(vec![
                Value::list(vec![ds(&[1]), ds(&[2])]),
                Value::list(vec![ds(&[3])]),
            ]);
            bang(&out, &[ds(&[1]), ds(&[2]), ds(&[3])]);
        }

        #[test]
        fn phan_tu_khong_phai_list_la_loi() {
            let e = goi("list.flatten", &[ds(&[1]), Value::Int(2)]).expect_err("phải báo lỗi");
            assert!(e.contains("list.flatten"), "câu lỗi thiếu tên hàm: {e}");
            assert!(e.contains("list"), "câu lỗi thiếu kiểu cần: {e}");
        }
    }
}

pub(crate) mod indexof {
    //! **VD-270 (indexof)** — vị trí phần tử trong danh sách: `std.list.index_of` /
    //! `std.list.last_index_of`.
    //!
    //! Hợp đồng (một hiện thực dùng chung interp + VM):
    //! - Chỉ số **0-based**; so bằng [`eq`] — **cùng** ngữ nghĩa `==` (cấu trúc: list/map/record/
    //!   enum lồng nhau, `int` ↔ `float` theo tỉ lệ như `==`).
    //! - `index_of` trả vị trí **đầu tiên**, `last_index_of` vị trí **cuối cùng**; không có phần
    //!   tử bằng `value` ⇒ `None`; danh sách rỗng ⇒ `None` (không trap).
    //! - Quét tuyến tính, không cấp phát danh sách kết quả; không có trần riêng.
    //!
    //! `value` **không** bị ép kiểu ở tầng chạy: checker đã buộc `T` từ `xs`; lời gọi thủ công vẫn
    //! so **cấu trúc** và trả `None` khi không bằng.

    use vis_core::value::{eq, Value};

    /// Vị trí **đầu tiên** (`cuoi == false`) hoặc **cuối cùng** (`cuoi == true`) có phần tử `==`
    /// `value`; `None` nếu không có (kể cả danh sách rỗng).
    pub(crate) fn tim(xs: &[Value], value: &Value, cuoi: bool) -> Option<usize> {
        if cuoi {
            xs.iter().rposition(|x| eq(x, value))
        } else {
            xs.iter().position(|x| eq(x, value))
        }
    }

    /// Dispatch chung; `name` là `"list.index_of"` hoặc `"list.last_index_of"`.
    pub(crate) fn goi(name: &str, xs: &[Value], value: &Value) -> Value {
        let i = tim(xs, value, name == "list.last_index_of");
        Value::opt(i.map(|i| Value::Int(i as i64)))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn ds(xs: &[i64]) -> Vec<Value> {
            xs.iter().copied().map(Value::Int).collect()
        }

        #[test]
        fn dau_cuoi_va_trung_lap() {
            let xs = ds(&[10, 20, 30, 20]);
            assert_eq!(tim(&xs, &Value::Int(20), false), Some(1));
            assert_eq!(tim(&xs, &Value::Int(20), true), Some(3));
            assert_eq!(tim(&xs, &Value::Int(10), true), Some(0));
            assert_eq!(tim(&xs, &Value::Int(30), false), Some(2));
        }

        #[test]
        fn khong_co_va_danh_sach_rong() {
            assert_eq!(tim(&ds(&[1, 2, 3]), &Value::Int(9), false), None);
            assert_eq!(tim(&ds(&[1, 2, 3]), &Value::Int(9), true), None);
            assert_eq!(tim(&[], &Value::Int(1), false), None);
            assert_eq!(tim(&[], &Value::Int(1), true), None);
        }

        #[test]
        fn so_cau_truc_long_nhau() {
            // Cùng `eq_value` với `==`: list lồng nhau và record so theo **trường**, không theo
            // thứ tự khai báo.
            let xs = vec![
                Value::list(vec![Value::Int(1), Value::Int(2)]),
                Value::list(vec![Value::Int(3), Value::Int(4)]),
                Value::list(vec![Value::Int(1), Value::Int(2)]),
            ];
            let can = Value::list(vec![Value::Int(1), Value::Int(2)]);
            assert_eq!(tim(&xs, &can, false), Some(0));
            assert_eq!(tim(&xs, &can, true), Some(2));

            let a = Value::record(
                "P",
                vec![("x".into(), Value::Int(1)), ("y".into(), Value::Int(2))],
            );
            let b = Value::record(
                "P",
                vec![("y".into(), Value::Int(2)), ("x".into(), Value::Int(1))],
            );
            assert_eq!(tim(&[a], &b, false), Some(0));
        }

        #[test]
        fn ket_qua_la_option_that() {
            let v = goi("list.index_of", &ds(&[5]), &Value::Int(5));
            assert!(v.is_some());
            assert!(matches!(v.opt_payload(), Some(Value::Int(0))));
            let n = goi("list.last_index_of", &ds(&[5]), &Value::Int(6));
            assert!(n.is_none());
        }
    }
}
