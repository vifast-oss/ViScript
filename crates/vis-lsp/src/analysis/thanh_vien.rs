// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-91 (VD-110)** — thành viên theo **kiểu tĩnh** cho completion sau `.`: trường của `type` +
//! phương thức của `impl` cho kiểu đó, cùng **kiểu của biến** (tham số / `let` có nhãn / `let` suy
//! từ constructor hoặc biến có `sym.ty`). Chỉ đọc HIR + `Symbols` + `TypeTable` — **không** suy kiểu
//! tổng quát, không đoán khi không chắc.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use vis_hir::{HExpr, HItem, HPat, HStmt, Symbols, TypeTable};
use vis_syntax::Mode;
use vis_types::{lower_into, LowerOptions};

use super::phan_tich::{chu_ky_fn, GoiY};

/// Dữ liệu thành viên: kiểu biến + trường/phương thức theo tên kiểu.
#[derive(Default)]
pub struct ThanhVien {
    /// `(tên biến, kiểu)` — tham số, `let` có nhãn, `let` suy được rẻ.
    pub kieu_bien: Vec<(String, String)>,
    /// **ST-345b**: `(tên hàm, kiểu trả về)` — để completion sau `f().` mở thành viên của kết quả.
    /// Chỉ đọc `HFn::ret` qua `TypeTable::show`; **không** sửa HIR hay bảng phương thức.
    pub fn_kieu: Vec<(String, String)>,
    /// `(tên kiểu, gợi ý trường)` — kind 5.
    pub truong: Vec<(String, GoiY)>,
    /// `(tên kiểu, gợi ý phương thức)` — kind 2.
    pub phuong: Vec<(String, GoiY)>,
}

/// Cache `ThanhVien` của `AnalysisHost` (ST-364a / #66).
///
/// Khoá `(uri, text, byte)`: cùng một yêu cầu completion sau `.` lặp lại chỉ lookup thay vì
/// lex/parse/lower lại toàn bộ văn bản. `AnalysisHost::xoa_cache` xoá nội dung khi `didChange`/
/// `didClose` ⇒ không bao giờ trả gợi ý của văn bản cũ. Mỗi host một `Rc` riêng ⇒ cách ly phiên.
pub(crate) type CacheThanhVien = Rc<RefCell<HashMap<(String, String, usize), Rc<ThanhVien>>>>;

/// Lấy `ThanhVien` từ cache, hoặc tính rồi lưu. Dùng **interior mutability** để `ds_goi_y`/
/// `tra_loi_completion` giữ nguyên chữ ký `(&KetQua, usize, …)`.
pub(crate) fn tu_van_ban_sua_voi_cache(
    cache: &CacheThanhVien,
    uri: &str,
    text: &str,
    byte: usize,
) -> Rc<ThanhVien> {
    let khoa = (uri.to_string(), text.to_string(), byte);
    {
        let borrowed = cache.borrow();
        if let Some(tv) = borrowed.get(&khoa) {
            return Rc::clone(tv);
        }
    }
    let tv = Rc::new(tu_van_ban_sua(text, byte));
    cache.borrow_mut().insert(khoa, Rc::clone(&tv));
    tv
}

fn ten_pat(pat: &HPat, out: &mut Vec<String>) {
    match pat {
        HPat::Bind { name, .. } => out.push(name.clone()),
        HPat::Tuple { items, .. } | HPat::List { items, .. } => {
            for p in items {
                ten_pat(p, out);
            }
        }
        HPat::Ctor { args, .. } => {
            for p in args {
                ten_pat(p, out);
            }
        }
        HPat::Record { fields, .. } => {
            for (_, p) in fields {
                if let Some(p) = p {
                    ten_pat(p, out);
                }
            }
        }
        HPat::Or { alts, .. } => {
            for p in alts {
                ten_pat(p, out);
            }
        }
        _ => {}
    }
}

/// Kiểu **rẻ** của biểu thức khởi tạo: `P(...)` (constructor record), biến có `sym.ty`, literal.
fn kieu_bieu_thuc(
    e: &HExpr,
    syms: &Symbols,
    tbl: &TypeTable,
    rec: &HashSet<String>,
) -> Option<String> {
    match e {
        HExpr::Call { callee, .. } => match &**callee {
            HExpr::Var { name, .. } if rec.contains(name) => Some(name.clone()),
            _ => None,
        },
        HExpr::Var { sym: Some(id), .. } => syms
            .get(*id)
            .and_then(|s| s.ty.as_ref())
            .map(|t| tbl.show(t)),
        HExpr::Lit { ty, .. } => Some(tbl.show(ty)),
        HExpr::List { items, .. } => {
            let inner = items
                .first()
                .and_then(|x| kieu_bieu_thuc(x, syms, tbl, rec))
                .unwrap_or_else(|| "unknown".to_string());
            Some(format!("list[{inner}]"))
        }
        HExpr::Set { items, .. } => {
            let inner = items
                .first()
                .and_then(|x| kieu_bieu_thuc(x, syms, tbl, rec))
                .unwrap_or_else(|| "unknown".to_string());
            Some(format!("set[{inner}]"))
        }
        HExpr::Map { entries, .. } => {
            if let Some((k, v)) = entries.first() {
                let kk = kieu_bieu_thuc(k, syms, tbl, rec).unwrap_or_else(|| "unknown".to_string());
                let vv = kieu_bieu_thuc(v, syms, tbl, rec).unwrap_or_else(|| "unknown".to_string());
                Some(format!("map[{kk}, {vv}]"))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn gom_stmt(
    st: &HStmt,
    syms: &Symbols,
    tbl: &TypeTable,
    rec: &HashSet<String>,
    out: &mut Vec<(String, String)>,
) {
    match st {
        HStmt::Let { pat, ty, init, .. } => {
            let kieu = ty
                .as_ref()
                .map(|t| tbl.show(t))
                .or_else(|| kieu_bieu_thuc(init, syms, tbl, rec));
            if let Some(k) = kieu {
                let mut ten = Vec::new();
                ten_pat(pat, &mut ten);
                for t in ten {
                    out.push((t, k.clone()));
                }
            }
        }
        HStmt::Var {
            name, ty: Some(t), ..
        } => out.push((name.clone(), tbl.show(t))),
        HStmt::If {
            then, elifs, else_, ..
        } => {
            for s in then {
                gom_stmt(s, syms, tbl, rec, out);
            }
            for (_, b) in elifs {
                for s in b {
                    gom_stmt(s, syms, tbl, rec, out);
                }
            }
            if let Some(b) = else_ {
                for s in b {
                    gom_stmt(s, syms, tbl, rec, out);
                }
            }
        }
        HStmt::For { body, .. }
        | HStmt::While { body, .. }
        | HStmt::Loop { body, .. }
        | HStmt::Scope { body, .. }
        | HStmt::Block { body, .. } => {
            for s in body {
                gom_stmt(s, syms, tbl, rec, out);
            }
        }
        HStmt::Match { arms, .. } => {
            for a in arms {
                for s in &a.body {
                    gom_stmt(s, syms, tbl, rec, out);
                }
            }
        }
        _ => {}
    }
}

/// **ST-91**: phân tích lại văn bản với **sentinel** `__vis` chèn tại con trỏ — `p.` một mình là cú
/// pháp **dở** (parser báo “mong định danh”) nên HIR rỗng; chèn tên giả cho cây hợp lệ rồi lấy thành
/// viên. Chỉ dùng cho completion, **không** đổi chẩn đoán/dữ liệu `KetQua` gốc.
pub fn tu_van_ban_sua(text: &str, byte: usize) -> ThanhVien {
    let b = byte.min(text.len());
    let mut t = String::with_capacity(text.len() + 5);
    t.push_str(&text[..b]);
    t.push_str("__vis");
    t.push_str(&text[b..]);
    let lexed = vis_syntax::lex(&t, Mode::Script);
    let parsed = vis_syntax::parse_voi(&t, lexed.tokens.clone(), Mode::Script);
    let mut syms = Symbols::default();
    let mut tbl = TypeTable::new();
    let out = lower_into(
        &mut syms,
        &mut tbl,
        &parsed.cst,
        &lexed,
        LowerOptions::default(),
    );
    gom(&out.hir, &syms, &tbl)
}

/// Gom thành viên từ HIR; **tất định** theo thứ tự khai.
pub fn gom(hir: &vis_hir::Hir, syms: &Symbols, tbl: &TypeTable) -> ThanhVien {
    let mut tv = ThanhVien::default();
    let rec: HashSet<String> = hir
        .items
        .iter()
        .filter_map(|it| match it {
            HItem::Rec(r) => Some(r.name.clone()),
            _ => None,
        })
        .collect();
    for it in &hir.items {
        match it {
            HItem::Rec(r) => {
                for f in &r.fields {
                    tv.truong.push((
                        r.name.clone(),
                        GoiY {
                            label: f.name.clone(),
                            kind: 5,
                            detail: Some(format!("{}: {}", f.name, tbl.show(&f.ty))),
                        },
                    ));
                }
            }
            HItem::Impl(imp) => {
                let ten = tbl.show(&imp.ty);
                for f in &imp.methods {
                    tv.phuong.push((
                        ten.clone(),
                        GoiY {
                            label: f.name.clone(),
                            kind: 2,
                            detail: Some(chu_ky_fn(f, tbl)),
                        },
                    ));
                }
            }
            HItem::Trait(tr) => {
                for f in &tr.methods {
                    tv.phuong.push((
                        tr.name.clone(),
                        GoiY {
                            label: f.name.clone(),
                            kind: 2,
                            detail: Some(chu_ky_fn(f, tbl)),
                        },
                    ));
                }
            }
            HItem::Fn(f) => {
                tv.fn_kieu.push((f.name.clone(), tbl.show(&f.ret)));
                for pr in &f.params {
                    tv.kieu_bien.push((pr.name.clone(), tbl.show(&pr.ty)));
                }
                for st in &f.body {
                    gom_stmt(st, syms, tbl, &rec, &mut tv.kieu_bien);
                }
            }
            _ => {}
        }
    }
    for st in &hir.stmts {
        gom_stmt(st, syms, tbl, &rec, &mut tv.kieu_bien);
    }
    // Khử trùng `(kiểu, label)` giữ lần khai đầu (impl trùng không nhân đôi gợi ý).
    let mut da = HashSet::new();
    tv.truong
        .retain(|(k, g)| da.insert((k.clone(), g.label.clone())));
    let mut da = HashSet::new();
    tv.phuong
        .retain(|(k, g)| da.insert((k.clone(), g.label.clone())));
    tv
}
