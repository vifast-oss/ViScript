// SPDX-License-Identifier: MIT OR Apache-2.0
use super::super::*;

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        // ----- std.sqlite (VD-241, Gate 1) — **chỉ qua `Host::db`**, không backend trong crate này.
        // Thiếu host ⇒ `VS0604`; mọi lỗi host (handle/SQL/params/giới hạn/authorizer/timeout/lỗi
        // SQLite) ⇒ `Err(Error)` dữ liệu (VD-241 pre-merge §1). -----
        StdId::SqliteOpen => {
            let p = duong(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            // Mặc định `create = true` (A0 I); busy mặc định 5 s (hữu hạn ≤ 60 s host kẹp).
            hop_nhat_fs_ten(name, host.db_open(p, true, 5_000).map(Value::Str), span)
        }
        StdId::SqliteOpenWith => {
            let p = duong(name, &args[0], 0, span)?;
            let Value::Bool(create) = &args[1] else {
                return Err(loi_dich(
                    format!("`{name}`: đối số 2 cần `bool`, được `{}`", args[1].show()),
                    span,
                    vis_diag::MsgId::ArgTypeMismatch,
                    [
                        name.to_string(),
                        "2".to_string(),
                        "bool".to_string(),
                        args[1].show(),
                    ],
                ));
            };
            let busy = so(name, &args[2], 2, span)?;
            let create = *create;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.db_open(p, create, busy).map(Value::Str), span)
        }
        StdId::SqliteClose => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.db_close(h).map(|()| Value::Unit), span)
        }
        StdId::SqliteExecute => {
            let h = chuoi(name, &args[0], 0, span)?;
            let sql = chuoi(name, &args[1], 1, span)?;
            let params = danh_sach(name, &args[2], 2, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.db_execute(h, sql, params).map(Value::Int), span)
        }
        // **VD-270 (db-batch)** — nhiều câu DDL/DML, **không** params; host tách an toàn rồi chạy
        // từng câu qua đúng đường `db_execute` (authorizer/limit/timeout/cap/map lỗi).
        StdId::SqliteExecuteBatch => {
            let h = chuoi(name, &args[0], 0, span)?;
            let sql = chuoi(name, &args[1], 1, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.db_execute_batch(h, sql).map(Value::Int), span)
        }
        StdId::SqliteQuery => {
            let h = chuoi(name, &args[0], 0, span)?;
            let sql = chuoi(name, &args[1], 1, span)?;
            let params = danh_sach(name, &args[2], 2, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            match host.db_query(h, sql, params) {
                Ok((columns, rows)) => Ok(rowset(columns, rows)),
                Err(e) => hop_nhat_fs_ten(name, Err(e), span),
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
                Err(e) => hop_nhat_fs_ten(name, Err(e), span),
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
                Err(e) => hop_nhat_fs_ten(name, Err(e), span),
            }
        }
        // **VD-270 (sqlite-tables)** — tên bảng/view schema chính, sắp byte, bỏ `sqlite_%`; qua
        // `db_query`; lỗi handle/host/kết quả ⇒ `Err(Error)` dữ liệu, DB rỗng ⇒ `Ok([])`.
        StdId::SqliteTables => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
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
            hop_nhat_fs_ten(
                name,
                sqliteexists::chay(host, h, ten).map(Value::Bool),
                span,
            )
        }
        // **VD-270 (sqlite-index-exists)** — index tên đúng trong schema chính; tên bind;
        // thiếu/rỗng ⇒ `Ok(false)`, lỗi handle/host/kết quả sai hình dạng ⇒ `Err(Error)` dữ liệu.
        StdId::SqliteIndexExists => {
            let h = chuoi(name, &args[0], 0, span)?;
            let ten = chuoi(name, &args[1], 1, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
                sqliteidxexists::chay(host, h, ten).map(Value::Bool),
                span,
            )
        }
        // **VD-270 (sqlite-columns)** — tên cột bảng/view schema chính theo **thứ tự khai báo**
        // (`cid`); tên đối tượng bind; bảng/view thiếu ⇒ `Ok([])`, lỗi ⇒ `Err(Error)` dữ liệu.
        StdId::SqliteColumns => {
            let h = chuoi(name, &args[0], 0, span)?;
            let table = chuoi(name, &args[1], 1, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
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
            hop_nhat_fs_ten(
                name,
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
            hop_nhat_fs_ten(
                name,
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
            hop_nhat_fs_ten(
                name,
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
            hop_nhat_fs_ten(
                name,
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
            hop_nhat_fs_ten(name, sqlitedataver::chay(host, h).map(Value::Int), span)
        }
        // **VD-270 (sqlite-schema-version)** — `schema_version` (schema cookie) của **schema
        // chính** (`main`), chỉ đọc qua `PRAGMA schema_version`; mỗi lời gọi đọc lại nên DDL trên
        // cùng connection làm **tăng** giá trị; lỗi handle/host/kết quả sai hình dạng ⇒
        // `Err(Error)` dữ liệu, không trap.
        StdId::SqliteSchemaVersion => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, sqliteschemaver::chay(host, h).map(Value::Int), span)
        }
        // **VD-270 (sqlite-user-version)** — `user_version` (số ứng dụng tự định nghĩa trong
        // header tệp DB), chỉ đọc qua `PRAGMA user_version`; DDL/ghi dữ liệu **không** đổi, giá
        // trị lưu theo tệp; ngoài `0..=i32::MAX`, lỗi handle/host/kết quả sai hình dạng ⇒
        // `Err(Error)` dữ liệu, không trap.
        StdId::SqliteUserVersion => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, sqliteuserver::chay(host, h).map(Value::Int), span)
        }
        // **VD-270 (sqlite-application-id)** — `application_id` (định danh ứng dụng trong header
        // tệp DB), chỉ đọc qua `PRAGMA application_id`; DDL/ghi dữ liệu **không** đổi, giá trị
        // lưu theo tệp; ngoài `0..=i32::MAX`, lỗi handle/host/kết quả sai hình dạng ⇒
        // `Err(Error)` dữ liệu, không trap.
        StdId::SqliteApplicationId => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, sqliteappid::chay(host, h).map(Value::Int), span)
        }
        // **VD-270 (sqlite-journal-mode)** — chế độ journal hiện tại của connection, chỉ đọc qua
        // `PRAGMA journal_mode` (không tham số); `:memory:` mới ⇒ `memory`, tệp mới ⇒ `delete`,
        // đọc lặp **không** đổi mode; ghi `PRAGMA journal_mode = …` bị authorizer chối; lỗi
        // handle/host/kết quả sai hình dạng ⇒ `Err(Error)` dữ liệu, không trap.
        StdId::SqliteJournalMode => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, sqlitejournal::chay(host, h).map(Value::Str), span)
        }
        // **VD-270 (sqlite-database-list)** — danh sách database gắn với connection, chỉ đọc qua
        // `PRAGMA database_list` (câu hằng, không bind); **mỗi hàng** thành một `RowSet`
        // `seq,name,file`, sắp theo `seq`; lỗi handle/host/kết quả sai hình dạng ⇒ `Err(Error)`
        // dữ liệu, không trap. ATTACH/DETACH vẫn bị authorizer chặn.
        StdId::SqliteDatabaseList => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, sqlitedblist::chay(host, h).map(Value::list), span)
        }
        // **VD-266** — metadata chỉ đọc của connection; lỗi host ⇒ `Err(Error)` dữ liệu.
        StdId::SqliteLastInsertRowid => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.db_last_insert_rowid(h).map(Value::Int), span)
        }
        StdId::SqliteChanges => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.db_changes(h).map(Value::Int), span)
        }
        StdId::SqliteBegin => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
                host.db_execute(h, "BEGIN", &[]).map(|_| Value::Unit),
                span,
            )
        }
        StdId::SqliteCommit => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
                host.db_execute(h, "COMMIT", &[]).map(|_| Value::Unit),
                span,
            )
        }
        StdId::SqliteRollback => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
                host.db_execute(h, "ROLLBACK", &[]).map(|_| Value::Unit),
                span,
            )
        }
        StdId::SqliteInTransaction => {
            let h = chuoi(name, &args[0], 0, span)?;
            let host = host.db().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.db_in_transaction(h).map(Value::Bool), span)
        }
        // **ST-583 (VD-654)**: chỉ nhận ô `Integer`; Real/Text/Blob/Null ⇒ `None` (không ép).
        StdId::SqliteAsInt => {
            let Some((e, variant, a)) = args[0].as_enum() else {
                return Err(loi(format!("`{name}`: đối số cần `SqlValue`"), span));
            };
            if e != "SqlValue" {
                return Err(loi(format!("`{name}`: đối số cần `SqlValue`"), span));
            }
            match (variant.as_str(), a.first()) {
                ("Integer", Some(Value::Int(n))) => Ok(Value::opt(Some(Value::Int(*n)))),
                _ => Ok(Value::none()),
            }
        }
        // **ST-585 (VD-656)**: `as_str` chỉ `Text`; `as_float` chỉ `Real` (không ép Integer).
        StdId::SqliteAsStr => {
            let Some((e, variant, a)) = args[0].as_enum() else {
                return Err(loi(format!("`{name}`: đối số cần `SqlValue`"), span));
            };
            if e != "SqlValue" {
                return Err(loi(format!("`{name}`: đối số cần `SqlValue`"), span));
            }
            match (variant.as_str(), a.first()) {
                ("Text", Some(Value::Str(s))) => Ok(Value::opt(Some(Value::Str(s.clone())))),
                _ => Ok(Value::none()),
            }
        }
        StdId::SqliteAsFloat => {
            let Some((e, variant, a)) = args[0].as_enum() else {
                return Err(loi(format!("`{name}`: đối số cần `SqlValue`"), span));
            };
            if e != "SqlValue" {
                return Err(loi(format!("`{name}`: đối số cần `SqlValue`"), span));
            }
            match (variant.as_str(), a.first()) {
                ("Real", Some(Value::Float(f))) if f.is_finite() => {
                    Ok(Value::opt(Some(Value::Float(*f))))
                }
                _ => Ok(Value::none()),
            }
        }
        // **ST-876 (VD-900)** — transaction tự COMMIT/ROLLBACK quanh callback; trả lại đúng
        // `Result[T, Error]` của callback (T bất kỳ, kể cả `()`).
        StdId::SqliteTransaction => {
            let h = chuoi(name, &args[0], 0, span)?.to_string();
            let cb = &args[1];
            if !matches!(cb, Value::Fn(_) | Value::Vm(_) | Value::Builtin(_)) {
                return Err(loi(
                    format!("`{name}`: đối số 2 phải là hàm `fn() -> Result[T, Error]`"),
                    span,
                ));
            }
            let trong = {
                let Some(db) = host.db() else {
                    return Err(khong_host(name, span));
                };
                db.db_in_transaction(&h)
            };
            match trong {
                Err(e) => return hop_nhat_fs_ten(name, Err(e), span),
                Ok(true) => {
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!("`{name}`: đã ở trong giao dịch, không hỗ trợ lồng"),
                        None,
                    )));
                }
                Ok(false) => {}
            }
            {
                let Some(db) = host.db() else {
                    return Err(khong_host(name, span));
                };
                if let Err(e) = db.db_execute(&h, "BEGIN", &[]) {
                    return hop_nhat_fs_ten(name, Err(e), span);
                }
            }
            let kq = host.call(cb, Vec::new(), span);
            let rollback = |host: &mut dyn Host| {
                if let Some(db) = host.db() {
                    let _ = db.db_execute(&h, "ROLLBACK", &[]);
                }
            };
            match kq {
                Err(abort) => {
                    rollback(host);
                    Err(abort)
                }
                Ok(v) => match v.as_enum() {
                    Some((e, variant, ag)) if e == "Result" && variant == "Ok" && ag.len() == 1 => {
                        let Some(db) = host.db() else {
                            return Err(khong_host(name, span));
                        };
                        match db.db_execute(&h, "COMMIT", &[]) {
                            Ok(_) => Ok(v.clone()),
                            Err(e) => {
                                rollback(host);
                                hop_nhat_fs_ten(name, Err(e), span)
                            }
                        }
                    }
                    Some((e, variant, ag))
                        if e == "Result" && variant == "Err" && ag.len() == 1 =>
                    {
                        let _ = ag;
                        rollback(host);
                        Ok(v.clone())
                    }
                    _ => {
                        rollback(host);
                        Ok(Value::err(Value::ban_ghi_error(
                            format!("`{name}`: callback phải trả `Result[T, Error]`"),
                            None,
                        )))
                    }
                },
            }
        }
        // **ST-876 (VD-900)** — `SqlValue.Integer(0|1)` → `bool?`; khác/null ⇒ `None`.
        StdId::SqliteAsBool => {
            let Some((e, variant, a)) = args[0].as_enum() else {
                return Err(loi(format!("`{name}`: đối số cần `SqlValue`"), span));
            };
            if e != "SqlValue" {
                return Err(loi(format!("`{name}`: đối số cần `SqlValue`"), span));
            }
            match (variant.as_str(), a.first()) {
                ("Integer", Some(Value::Int(0))) => Ok(Value::opt(Some(Value::Bool(false)))),
                ("Integer", Some(Value::Int(1))) => Ok(Value::opt(Some(Value::Bool(true)))),
                _ => Ok(Value::none()),
            }
        }
        // **ST-594 (VD-663)**: `RowSet` → `list[map[str, SqlValue]]`; hàng ngắn pad
        // `SqlValue.Null()`; cột trùng last-wins theo `VisMap::from_pairs`.
        StdId::SqliteRowMaps => {
            let Some(rec) = args[0].as_record() else {
                return Err(loi(format!("`{name}`: đối số cần `RowSet`"), span));
            };
            if rec.name != "RowSet" {
                return Err(loi(format!("`{name}`: đối số cần `RowSet`"), span));
            }
            let (cols, rows) = rowset_parts(rec, name, span)?;
            let null = || Value::enum_val("SqlValue", "Null", Vec::new());
            let mut out = Vec::with_capacity(rows.len());
            for r in rows {
                let mut pairs = Vec::with_capacity(cols.len());
                for (i, c) in cols.iter().enumerate() {
                    let v = r.get(i).cloned().unwrap_or_else(&null);
                    pairs.push((Value::Str(c.clone()), v));
                }
                out.push(Value::map(pairs));
            }
            Ok(Value::list(out))
        }
        // **ST-876 (VD-900)** — hàng `i` của `RowSet` dạng `map[str, SqlValue]?` (âm/vượt
        // biên ⇒ `None`; pad `SqlValue.Null()`, cột trùng last-wins như `row_maps`).
        StdId::SqliteRowMap => {
            let Some(rec) = args[0].as_record() else {
                return Err(loi(format!("`{name}`: đối số cần `RowSet`"), span));
            };
            if rec.name != "RowSet" {
                return Err(loi(format!("`{name}`: đối số cần `RowSet`"), span));
            }
            let Value::Int(idx) = &args[1] else {
                unreachable!("`{name}`: đối số 2 đã được kiểm là int")
            };
            let (cols, rows) = rowset_parts(rec, name, span)?;
            let Some(r) = usize::try_from(*idx).ok().and_then(|i| rows.get(i)) else {
                return Ok(Value::none());
            };
            let null = || Value::enum_val("SqlValue", "Null", Vec::new());
            let mut pairs = Vec::with_capacity(cols.len());
            for (i, c) in cols.iter().enumerate() {
                let v = r.get(i).cloned().unwrap_or_else(&null);
                pairs.push((Value::Str(c.clone()), v));
            }
            Ok(Value::opt(Some(Value::map(pairs))))
        }
        _ => unreachable!("dispatch::sqlite::goi chỉ nhận StdId::Sqlite*"),
    }
}

fn rowset_parts(
    rec: &vis_core::value::VisRecord,
    name: &str,
    span: Span,
) -> R<(Vec<String>, Vec<Vec<Value>>)> {
    let mut cols = Vec::new();
    let mut rows = Vec::new();
    for (k, v) in &rec.fields {
        match k.as_str() {
            "columns" => {
                let Value::List(xs) = v else {
                    return Err(loi(format!("`{name}`: `RowSet.columns` hỏng"), span));
                };
                for x in xs.iter() {
                    let Value::Str(s) = x else {
                        return Err(loi(format!("`{name}`: tên cột phải là `str`"), span));
                    };
                    cols.push(s.clone());
                }
            }
            "rows" => {
                let Value::List(xs) = v else {
                    return Err(loi(format!("`{name}`: `RowSet.rows` hỏng"), span));
                };
                for r in xs.iter() {
                    let Value::List(fs) = r else {
                        return Err(loi(format!("`{name}`: hàng phải là `list`"), span));
                    };
                    rows.push(fs.to_vec());
                }
            }
            _ => {}
        }
    }
    Ok((cols, rows))
}
