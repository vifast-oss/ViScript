// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-420a (VD-503)** — test hồi quy cho đường gọi `std.*` mới: tra chữ ký O(1)
//! (`kiem_by_id`) và dispatch trên lát mượn (`call_std_slice`) phải cho **cùng kết quả**
//! với cửa sở hữu cũ (`call`), kể cả thông điệp lỗi.

use std::cell::RefCell;

use vis_core::trap::{Abort, R};
use vis_core::value::Value;
use vis_hir::stdlib::{StdId, FUNCS};
use vis_syntax::Span;

use super::*;
use crate::builtin::Host;
use crate::rt::Scheduler;

struct HostGia {
    out: String,
    sched: RefCell<Scheduler>,
}

impl HostGia {
    fn new() -> Self {
        Self {
            out: String::new(),
            sched: RefCell::new(Scheduler::default()),
        }
    }
}

impl Host for HostGia {
    fn out(&mut self) -> &mut String {
        &mut self.out
    }

    fn call(&mut self, _: &Value, _: Vec<Value>, _: Span) -> R<Value> {
        panic!("test không gọi hàm người dùng")
    }

    fn sched(&self) -> &RefCell<Scheduler> {
        &self.sched
    }

    fn goi_than(&mut self, _: u32, _: Vec<Value>, _: Span) -> R<Value> {
        panic!("test không gọi thân hàm")
    }

    fn spawn_task(&mut self, _: u32, _: Vec<Value>, _: String, _: Span) -> R<Value> {
        panic!("test không spawn")
    }

    fn await_task(&mut self, _: &std::rc::Rc<crate::rt::Task>, _: Span) -> R<Value> {
        panic!("test không await")
    }

    fn join_tasks(&mut self) -> R<()> {
        Ok(())
    }
}

fn goi_lat(id: StdId, args: &[Value]) -> R<Value> {
    let mut h = HostGia::new();
    call_std_slice(&mut h, id, args, Span::default())
}

fn goi_so_huu(id: StdId, args: Vec<Value>) -> R<Value> {
    let mut h = HostGia::new();
    call(&mut h, id.as_str(), args, Span::default())
}

fn loi_msg(e: Abort) -> String {
    match e {
        Abort::Trap(t) => t.msg,
        other => panic!("chờ Trap, được {other:?}"),
    }
}

/// Bảng `FUNCS` dựng đúng thứ tự `StdId::index()` ⇒ tra O(1) phải trỏ đúng chữ ký của tên.
/// Nếu macro registry đổi thứ tự, test này bắt ngay thay vì lỗi kiểu lúc chạy.
#[test]
fn funcs_dung_thu_tu_stdid_index() {
    for id in StdId::ALL {
        let f = &FUNCS[id.index()];
        assert_eq!(
            f.name,
            id.as_str(),
            "FUNCS[{}] phải là `{}`",
            id.index(),
            id.as_str()
        );
    }
}

/// Mọi id đều đi qua `kiem_by_id` không panic. Sai số đối số ⇒ thông điệp **giống hệt** cửa
/// `call` cũ (chỉ khác cách tra bảng).
#[test]
fn kiem_by_id_cung_thong_diep_voi_call() {
    for id in StdId::ALL {
        let so = FUNCS[id.index()].params.len();
        let thua = vec![Value::Unit; so + 1];
        let a = chung::kiem_by_id(id, &thua, Span::default()).expect_err("thừa đối số phải lỗi");
        let b = goi_so_huu(id, thua).expect_err("thừa đối số phải lỗi");
        assert_eq!(loi_msg(a), loi_msg(b), "`{}`", id.as_str());
    }
}

/// Hàm thuần chỉ-đọc: lát mượn và Vec sở hữu phải cho **cùng giá trị**.
#[test]
fn call_std_slice_khop_call_cho_ham_thuan() {
    let cases: &[(StdId, Vec<Value>)] = &[
        (StdId::StrCharCount, vec![Value::Str("đ😀x".into())]),
        (StdId::StrUpper, vec![Value::Str("Việt".into())]),
        (StdId::StrTrim, vec![Value::Str("  a b  ".into())]),
        (
            StdId::StrSplit,
            vec![Value::Str("a-b-c".into()), Value::Str("-".into())],
        ),
        (
            StdId::ListSum,
            vec![Value::list(vec![
                Value::Int(1),
                Value::Int(2),
                Value::Int(3),
            ])],
        ),
        (StdId::MapIsEmpty, vec![Value::map(vec![])]),
        (
            StdId::JsonEncode,
            vec![Value::map(vec![(
                Value::Str("k".into()),
                Value::Float(1.5),
            )])],
        ),
    ];
    for (id, args) in cases {
        let a = goi_lat(*id, args).unwrap_or_else(|e| panic!("`{}` lát lỗi: {e:?}", id.as_str()));
        let b = goi_so_huu(*id, args.clone())
            .unwrap_or_else(|e| panic!("`{}` sở hữu lỗi: {e:?}", id.as_str()));
        assert!(
            a.eq_value(&b),
            "`{}`: lát {:?} ≠ sở hữu {:?}",
            id.as_str(),
            a.show(),
            b.show()
        );
    }
}

/// `map.remove`/`map.merge` cần quyền sở hữu: `std_can_slice` phải loại đúng hai hàm và cửa
/// lát mượn phải trả lỗi rõ ràng thay vì panic.
#[test]
fn chi_map_remove_merge_khong_di_lat_muon() {
    for id in StdId::ALL {
        let mong = !matches!(id, StdId::MapRemove | StdId::MapMerge);
        assert_eq!(std_can_slice(id), mong, "`{}`", id.as_str());
    }
    let e = goi_lat(
        StdId::MapRemove,
        &[
            Value::map(vec![(Value::Str("a".into()), Value::Int(1))]),
            Value::Str("a".into()),
        ],
    )
    .expect_err("phải từ chối");
    assert!(
        loi_msg(e).contains("quyền sở hữu"),
        "thông điệp phải nêu lý do"
    );
}
