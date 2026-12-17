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
            Ok(self.in_tx)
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
    }

    impl Host for HostSqlite {
        fn out(&mut self) -> &mut String {
            &mut self.out
        }
        fn call(&mut self, _: &Value, _: Vec<Value>, _: Span) -> vis_core::trap::R<Value> {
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
            sqls: Vec::new(),
        },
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
}
