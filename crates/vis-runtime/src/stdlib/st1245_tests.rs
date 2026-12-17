// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1245** — test đường gọi thật `stdlib::call`/`call_std_slice` cho error model:
//! hàm `Result` trả `Err(Error)` dữ liệu khi container sai kiểu; hàm không `Result` vẫn trap.

use vis_core::trap::Abort;
use vis_core::value::Value;
use vis_hir::stdlib::StdId;
use vis_syntax::Span;

use super::st420a_tests::HostGia;
use super::{call, call_std_slice, helper::chung};

fn goi_lat(id: StdId, args: &[Value]) -> vis_core::trap::R<Value> {
    let mut h = HostGia::new();
    call_std_slice(&mut h, id, args, Span::default())
}

fn goi_call(id: StdId, args: Vec<Value>) -> vis_core::trap::R<Value> {
    let mut h = HostGia::new();
    call(&mut h, id.as_str(), args, Span::default())
}

fn loi_msg(e: Abort) -> String {
    match e {
        Abort::Trap(t) => t.msg,
        other => panic!("chờ Trap, được {other:?}"),
    }
}

/// **ST-1245** — hàm trả `Result` không trap `VS0501` khi container chứa phần tử sai kiểu;
/// phải đi qua đúng `stdlib::call`/`call_std_slice` (không chỉ gọi `goi` trực tiếp) và trả
/// `Err(Error)` dữ liệu; hàm không `Result` vẫn trap bất biến kiểu như cũ.
#[test]
fn st1245_result_khong_trap_phan_tu_sai_kieu_qua_call() {
    let la_err = |v: Value| matches!(v, Value::Enum(e) if e.variant == "Err");
    let cases: &[(StdId, Vec<Value>)] = &[
        (
            StdId::ArgsParse,
            vec![
                Value::list(vec![Value::Int(1)]),
                Value::list(vec![Value::Str("v:flag".into())]),
            ],
        ),
        (
            StdId::StrFromChars,
            vec![Value::list(vec![Value::Str("a".into()), Value::Int(7)])],
        ),
        (
            StdId::Base64Encode,
            vec![Value::list(vec![Value::Int(256)])],
        ),
        (
            StdId::ProcRun,
            vec![
                Value::Str("mock-ok".into()),
                Value::list(vec![Value::Int(1)]),
                Value::Str(String::new()),
            ],
        ),
        (
            StdId::ProcRunWith,
            vec![
                Value::Str("mock-with".into()),
                Value::list(vec![Value::Str("a".into())]),
                Value::Str(String::new()),
                Value::Str(String::new()),
                Value::map(vec![(Value::Str("A".into()), Value::Int(1))]),
            ],
        ),
        (
            StdId::ProcSpawnWith,
            vec![
                Value::Str("mock-ok".into()),
                Value::list(vec![Value::Int(1)]),
                Value::Str(String::new()),
                Value::Int(0),
                Value::Int(0),
                Value::Str("inherit".into()),
            ],
        ),
        (
            StdId::CsvColumn,
            vec![Value::list(vec![Value::Int(1)]), Value::Int(0)],
        ),
        (
            StdId::CsvEncodeWith,
            vec![
                Value::list(vec![Value::list(vec![Value::Int(1)])]),
                Value::Str(",".into()),
            ],
        ),
        (
            StdId::LogWithFields,
            vec![
                Value::Str("warn".into()),
                Value::Str("x".into()),
                Value::map(vec![(Value::Str("k".into()), Value::Int(1))]),
            ],
        ),
    ];
    for (id, args) in cases {
        for (duong, kq) in [
            ("slice", goi_lat(*id, args)),
            ("call", goi_call(*id, args.clone())),
        ] {
            let v = kq.unwrap_or_else(|e| {
                panic!(
                    "`{}`/{duong} phải trả Err dữ liệu, nhưng trap: {e:?}",
                    id.as_str()
                )
            });
            assert!(la_err(v), "`{}`/{duong} phải trả Err dữ liệu", id.as_str());
        }
    }
    // Hàm không Result vẫn trap bất biến kiểu phần tử (không nuốt thành Err).
    let e = goi_lat(
        StdId::StrJoin,
        &[Value::list(vec![Value::Int(1)]), Value::Str(",".into())],
    )
    .expect_err("str.join([1], \",\") phải trap");
    let m = loi_msg(e);
    assert!(m.contains("cần `list[str]`"), "{m}");
    let e = goi_lat(
        StdId::ArgsHelp,
        &[Value::Str("vis".into()), Value::list(vec![Value::Int(1)])],
    )
    .expect_err("args.help([1]) phải trap");
    let m = loi_msg(e);
    assert!(m.contains("cần `list[str]`"), "{m}");
    // `sqlite.*` (`Result`) cũng nhận list phần tử sai ở tầng kiểm, host sẽ báo Err.
    assert!(
        chung::kiem_by_id(
            StdId::SqliteExecute,
            &[
                Value::Str(":memory:".into()),
                Value::Str("SELECT 1".into()),
                Value::list(vec![Value::Int(1)]),
            ],
            Span::default(),
        )
        .is_ok(),
        "kiem_by_id không được trap phần tử list[SqlValue] của hàm Result"
    );
    // `list.repeat([], i64::MAX)` phải trả rỗng ngay, không treo.
    let v = goi_lat(
        StdId::ListRepeat,
        &[Value::list(vec![]), Value::Int(i64::MAX)],
    )
    .unwrap();
    assert!(matches!(v, Value::List(xs) if xs.is_empty()));
}

/// **ST-1245** — `sqlite.transaction` (`Result`) phải `ROLLBACK` và trả `Err(Error)` khi
/// callback trả giá trị không phải `Result` (không trap `VS0501`).
#[test]
fn st1245_sqlite_transaction_callback_khong_result_la_err_rollback() {
    use std::cell::RefCell;

    use crate::builtin::Host;
    use crate::rt::Scheduler;
    use vis_core::host::DbHost;

    struct DbGia {
        in_tx: bool,
        in_tx_loi: bool,
        sqls: Vec<String>,
    }

    impl DbHost for DbGia {
        fn db_open(&mut self, _: &str, _: bool, _: i64) -> Result<String, String> {
            Err("không dùng".into())
        }
        fn db_close(&mut self, _: &str) -> Result<(), String> {
            Err("không dùng".into())
        }
        fn db_execute(&mut self, _: &str, sql: &str, _: &[Value]) -> Result<i64, String> {
            self.sqls.push(sql.to_string());
            match sql.trim().to_ascii_uppercase().as_str() {
                "BEGIN" => self.in_tx = true,
                "ROLLBACK" => self.in_tx = false,
                "COMMIT" => self.in_tx = false,
                _ => {}
            }
            Ok(0)
        }
        fn db_query(
            &mut self,
            _: &str,
            _: &str,
            _: &[Value],
        ) -> Result<(Vec<String>, Vec<Vec<Value>>), String> {
            Err("không dùng".into())
        }
        fn db_in_transaction(&mut self, _: &str) -> Result<bool, String> {
            if self.in_tx_loi {
                Err("boom".into())
            } else {
                Ok(self.in_tx)
            }
        }
        fn db_cleanup(&mut self) -> Result<u64, String> {
            Ok(0)
        }
        fn db_path_of(&mut self, _: &str) -> Result<String, String> {
            Ok(":memory:".into())
        }
    }

    struct HostSqlite {
        out: String,
        sched: RefCell<Scheduler>,
        db: DbGia,
        calls: usize,
    }

    impl Host for HostSqlite {
        fn out(&mut self) -> &mut String {
            &mut self.out
        }
        fn call(&mut self, _: &Value, _: Vec<Value>, _: Span) -> vis_core::trap::R<Value> {
            self.calls += 1;
            // Callback giả trả giá trị không phải Result để chạm nhánh kiểm hợp đồng.
            Ok(Value::Int(1))
        }
        fn sched(&self) -> &RefCell<Scheduler> {
            &self.sched
        }
        fn db(&mut self) -> Option<&mut dyn DbHost> {
            Some(&mut self.db)
        }
        fn goi_than(&mut self, _: u32, _: Vec<Value>, _: Span) -> vis_core::trap::R<Value> {
            panic!("không dùng")
        }
        fn spawn_task(
            &mut self,
            _: u32,
            _: Vec<Value>,
            _: String,
            _: Span,
        ) -> vis_core::trap::R<Value> {
            panic!("không dùng")
        }
        fn await_task(
            &mut self,
            _: &std::rc::Rc<crate::rt::Task>,
            _: Span,
        ) -> vis_core::trap::R<Value> {
            panic!("không dùng")
        }
        fn join_tasks(&mut self) -> vis_core::trap::R<()> {
            Ok(())
        }
    }

    let mut h = HostSqlite {
        out: String::new(),
        sched: RefCell::new(Scheduler::default()),
        db: DbGia {
            in_tx: false,
            in_tx_loi: false,
            sqls: Vec::new(),
        },
        calls: 0,
    };
    let v = call(
        &mut h,
        "sqlite.transaction",
        vec![Value::Str("h".into()), Value::Builtin("print")],
        Span::default(),
    )
    .expect("không được trap callback sai Result");
    match v {
        Value::Enum(e) if e.variant == "Err" => {
            assert!(
                e.args[0].show().contains("callback phải trả"),
                "{}",
                e.args[0].show()
            );
        }
        other => panic!("phải trả Err(Error), được {other:?}"),
    }
    assert_eq!(
        h.db.sqls,
        ["BEGIN", "ROLLBACK"],
        "phải rollback, không commit"
    );
    assert!(!h.db.in_tx);
    assert_eq!(h.calls, 1, "callback phải được gọi đúng một lần");

    // **ST-1251** — host lỗi khi kiểm `db_in_transaction`: trả Err dữ liệu, không BEGIN/callback.
    let mut h2 = HostSqlite {
        out: String::new(),
        sched: RefCell::new(Scheduler::default()),
        db: DbGia {
            in_tx: false,
            in_tx_loi: true,
            sqls: Vec::new(),
        },
        calls: 0,
    };
    let v2 = call(
        &mut h2,
        "sqlite.transaction",
        vec![Value::Str("h".into()), Value::Builtin("print")],
        Span::default(),
    )
    .expect("lỗi db_in_transaction phải thành Err dữ liệu, không trap");
    match v2 {
        Value::Enum(e) if e.variant == "Err" => {
            assert!(e.args[0].show().contains("boom"), "{}", e.args[0].show());
        }
        other => panic!("phải trả Err(Error), được {other:?}"),
    }
    assert!(
        h2.db.sqls.is_empty(),
        "không được chạy BEGIN/ROLLBACK: {:?}",
        h2.db.sqls
    );
    assert_eq!(
        h2.calls, 0,
        "không được gọi callback khi kiểm trạng thái lỗi"
    );
}

/// **ST-1251** — `str.repeat("", n)` rỗng trả ngay kể cả `n` khổng lồ; chuỗi khác rỗng vẫn
/// trap quá trần (không treo/cấp phát khổng lồ).
#[test]
fn st1251_str_repeat_rong_khong_treo_va_qua_tran_van_trap() {
    let v = goi_lat(
        StdId::StrRepeat,
        &[Value::Str(String::new()), Value::Int(i64::MAX)],
    )
    .expect("str.repeat rỗng phải trả rỗng ngay");
    assert!(matches!(v, Value::Str(s) if s.is_empty()));
    let e = goi_lat(
        StdId::StrRepeat,
        &[Value::Str("a".into()), Value::Int(i64::MAX)],
    )
    .expect_err("str.repeat khác rỗng quá trần phải trap");
    let msg = loi_msg(e);
    assert!(
        msg.contains("quá lớn") && msg.contains("byte > 10^7"),
        "{msg}"
    );
}

/// **ST-1251** — `csv.encode_records` gặp giá trị cột sai kiểu trả `Err(Error)` dữ liệu,
/// không âm thầm biến thành ô rỗng.
#[test]
fn st1251_csv_encode_records_gia_tri_sai_kieu_la_err() {
    let args = vec![
        Value::list(vec![Value::map(vec![(
            Value::Str("a".into()),
            Value::Int(1),
        )])]),
        Value::list(vec![Value::Str("a".into())]),
    ];
    let v = goi_lat(StdId::CsvEncodeRecords, &args).expect("không được trap");
    match v {
        Value::Enum(e) if e.variant == "Err" => {
            let msg = e.args[0].show();
            assert!(msg.contains("giá trị cột `a` phải là `str`"), "{msg}");
        }
        other => panic!("phải trả Err(Error), được {other:?}"),
    }
}

/// **ST-1251** — `proc.spawn_with` sai kiểu phần tử `args` trả `Err` dữ liệu có tag
/// `[proc.spawn.bad-arg]` (như các bad-arg khác của cùng hàm).
#[test]
fn st1251_proc_spawn_with_bad_arg_co_tag() {
    let args = vec![
        Value::Str("mock-ok".into()),
        Value::list(vec![Value::Int(1)]),
        Value::Str(String::new()),
        Value::Int(0),
        Value::Int(0),
        Value::Str("inherit".into()),
    ];
    let v = goi_lat(StdId::ProcSpawnWith, &args).expect("không được trap");
    match v {
        Value::Enum(e) if e.variant == "Err" => {
            let msg = e.args[0].show();
            assert!(msg.contains("[proc.spawn.bad-arg]"), "{msg}");
            assert!(msg.contains("args[0]"), "{msg}");
        }
        other => panic!("phải trả Err(Error), được {other:?}"),
    }
}

/// **ST-1253** — các chuyển `i64 -> usize` của tham số người dùng không bị cắt trên 32-bit:
/// với `n = 2^32` hành vi phải tương đương 64-bit (không panic/wrap về 0).
#[test]
fn st1253_tron_i64_qua_usize_khong_wrap_tren_32bit() {
    let xs = Value::list(vec![Value::Int(1), Value::Int(2)]);
    let v = goi_lat(
        StdId::ListGetOr,
        &[xs.clone(), Value::Int(4_294_967_296), Value::Int(99)],
    )
    .unwrap();
    assert!(matches!(v, Value::Int(99)), "list.get_or: {v:?}");
    let v = goi_lat(StdId::ListChunk, &[xs.clone(), Value::Int(4_294_967_296)]).unwrap();
    assert!(
        matches!(v, Value::List(ref a) if a.len() == 1),
        "list.chunk phải một khối: {v:?}"
    );
    let v = goi_lat(
        StdId::ListChunksExact,
        &[xs.clone(), Value::Int(4_294_967_296)],
    )
    .unwrap();
    assert!(
        matches!(v, Value::List(ref a) if a.is_empty()),
        "list.chunks_exact phải rỗng: {v:?}"
    );
    let v = goi_lat(StdId::ListWindows, &[xs.clone(), Value::Int(4_294_967_296)]).unwrap();
    assert!(
        matches!(v, Value::List(ref a) if a.is_empty()),
        "list.windows phải rỗng: {v:?}"
    );
    let v = goi_lat(StdId::ListTake, &[xs.clone(), Value::Int(4_294_967_296)]).unwrap();
    assert!(
        matches!(v, Value::List(ref a) if a.len() == 2),
        "list.take phải lấy hết: {v:?}"
    );
    let v = goi_lat(StdId::ListDrop, &[xs.clone(), Value::Int(4_294_967_296)]).unwrap();
    assert!(
        matches!(v, Value::List(ref a) if a.is_empty()),
        "list.drop phải bỏ hết: {v:?}"
    );
    assert!(
        goi_lat(
            StdId::ListRemoveAt,
            &[xs.clone(), Value::Int(4_294_967_296)],
        )
        .is_err(),
        "list.remove_at chỉ số khổng lồ phải trap"
    );
    let v = goi_lat(
        StdId::CsvColumn,
        &[
            Value::list(vec![Value::list(vec![Value::Str("a".into())])]),
            Value::Int(4_294_967_296),
        ],
    )
    .unwrap();
    match v {
        Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
            Value::List(items) if items.len() == 1 => {
                assert!(matches!(&items[0], Value::Str(s) if s.is_empty()))
            }
            other => panic!("csv.column phải Ok([\"\"]), được {other:?}"),
        },
        other => panic!("csv.column phải Ok, được {other:?}"),
    }
}
