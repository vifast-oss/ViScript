// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-276/ST-345b/ST-380c** — gợi ý thành viên/module sau dấu chấm (tách từ `goi_y.rs`).

use std::collections::HashSet;

use crate::phan_tich::{GoiY, KetQua};
use crate::thanh_vien::ThanhVien;

use super::la_ident;

/// **ST-345b (VD-351)** — **biểu thức receiver** ngay trước dấu chấm cuối cùng trước con trỏ.
/// Nhận `a`, `(e)`, `f(e)`, `a.b` (và tổ hợp), không chỉ một định danh như trước. `None` ⇒ không
/// phải truy cập thành viên ⇒ fallback toàn bộ. Việc suy kiểu của biểu thức nằm ở
/// [`kieu_receiver`]; ở đây chỉ **tách văn bản**, không đoán kiểu.
fn nhan_sau_cham(text: &str, byte: usize) -> Option<String> {
    let b = byte.min(text.len());
    let before = &text[..b];
    let dot = before.rfind('.')?;
    let sau = &before[dot + 1..];
    if !sau.chars().all(la_ident) {
        return None;
    }
    if dot == 0 {
        return None;
    }
    let recv = &before[..dot];
    let mut i = recv.len();
    let mut depth: i32 = 0;
    let mut bat_dau = false;
    while i > 0 {
        let c = recv[..i].chars().next_back()?;
        if !bat_dau {
            // Bắt đầu từ cuối: chỉ định danh hoặc `)` mới thuộc receiver.
            if !(la_ident(c) || c == ')') {
                break;
            }
            bat_dau = true;
        }
        match c {
            ')' => {
                depth += 1;
                i -= c.len_utf8();
            }
            '(' => {
                if depth == 0 {
                    break; // `(` không khớp thuộc ngữ cảnh ngoài receiver.
                }
                depth -= 1;
                i -= c.len_utf8();
            }
            _ if depth > 0 => i -= c.len_utf8(), // mọi thứ trong ngoặc (dấu phẩy, khoảng trắng…)
            _ if la_ident(c) || c == '.' => i -= c.len_utf8(),
            _ => break,
        }
    }
    let expr = recv[i..].trim();
    if !bat_dau || expr.is_empty() {
        return None;
    }
    Some(expr.to_string())
}

/// Định danh cuối của receiver — giữ nguyên hành vi `module.` (ST-276/ST-305) khi
/// `nhan_sau_cham` đã trả về cả biểu thức.
fn ten_cuoi_sau_cham(text: &str, byte: usize) -> Option<String> {
    let e = nhan_sau_cham(text, byte)?;
    let ten = e.rsplit('.').next()?.trim();
    (!ten.is_empty()).then(|| ten.to_string())
}

/// Bỏ các lớp ngoặc bao quanh `(expr)` (chỉ khi ngoặc đầu khớp ngoặc cuối).
fn boc_ngoac(mut e: &str) -> &str {
    loop {
        let t = e.trim();
        if t.len() >= 2 && t.starts_with('(') && t.ends_with(')') {
            let mut depth = 0i32;
            let mut khop = true;
            for (idx, c) in t.char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 && idx + c.len_utf8() != t.len() {
                            khop = false;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if khop && depth == 0 {
                e = &t[1..t.len() - 1];
                continue;
            }
        }
        return t;
    }
}

/// Kiểu tĩnh của receiver, gom từ `ThanhVien` (HIR đã phân tích lại với sentinel `__vis`):
/// biến ⇒ `kieu_bien`; gọi hàm ⇒ `fn_kieu`; chain `.truong` ⇒ kiểu trường; generic ⇒ phần trong.
/// `None` ⇒ không suy được ⇒ fallback.
fn kieu_receiver(tv: &ThanhVien, expr: &str) -> Option<String> {
    let mut phan = boc_ngoac(expr).split('.');
    let goc = boc_ngoac(phan.next()?);
    let mut kieu = if let Some((_, k)) = tv.kieu_bien.iter().rev().find(|(n, _)| n == goc) {
        k.clone()
    } else {
        let o = goc.find('(')?;
        if !goc.ends_with(')') {
            return None;
        }
        let ten = goc[..o].trim();
        let (_, k) = tv.fn_kieu.iter().rev().find(|(n, _)| n == ten)?;
        k.clone()
    };
    for truong in phan {
        let (_, g) = tv
            .truong
            .iter()
            .rev()
            .find(|(k, g)| k == &kieu && g.label == truong)?;
        let detail = g.detail.as_deref()?;
        let (_, k) = detail.split_once(": ")?;
        kieu = k.trim().to_string();
    }
    Some(kieu)
}

/// Mở một lớp generic/Option: `list[P]` ⇒ `P`, `P?` ⇒ `P`. Chỉ dùng khi kiểu ngoài **không có**
/// bảng thành viên, nên không làm đổi hành vi kiểu đã biết (`str`, bản ghi, enum…).
fn kieu_con(kieu: &str) -> Option<&str> {
    let k = kieu.trim();
    if let Some(inner) = k.strip_suffix('?') {
        return Some(inner.trim());
    }
    let i = k.find('[')?;
    if !k.ends_with(']') {
        return None;
    }
    Some(k[i + 1..k.len() - 1].split(',').next()?.trim())
}

/// Thành viên thô theo tên kiểu (chưa lọc tiền tố) — để biết kiểu ngoài có bảng hay không.
fn thanh_vien_cua(tv: &ThanhVien, kieu: &str) -> Vec<GoiY> {
    let mut ds: Vec<GoiY> = tv
        .truong
        .iter()
        .filter(|(k, _)| k == kieu)
        .map(|(_, g)| GoiY {
            label: g.label.clone(),
            kind: g.kind,
            detail: g.detail.clone(),
        })
        .chain(
            tv.phuong
                .iter()
                .filter(|(k, _)| k == kieu)
                .map(|(_, g)| GoiY {
                    label: g.label.clone(),
                    kind: g.kind,
                    detail: g.detail.clone(),
                }),
        )
        .collect();
    ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
    ds
}

/// **ST-91 / ST-345b / ST-380c**: gợi ý **thành viên** theo kiểu tĩnh của receiver trước dấu
/// chấm; `None` = không xác định kiểu ⇒ fallback. Ưu tiên trường/phương thức người dùng
/// (`impl` alias/enum) qua `ThanhVien`; generic (`list[P]`/`P?`) mở một lớp lấy thành viên kiểu con.
/// **ST-380c**: khi vẫn rỗng và kiểu là `str`/`list`/`map`, lấy phương thức sugar từ `FUNCS`
/// (nguồn duy nhất) — không đụng receiver/HIR/bảng phương thức.
pub(super) fn goi_y_thanh_vien(kq: &KetQua, byte: usize, tien_to: &str) -> Option<Vec<GoiY>> {
    let expr = nhan_sau_cham(&kq.text, byte)?;
    // **ST-1348 (VD-987)**: `TenEnum.` gợi ý biến thể enum cấp tệp trước khi suy kiểu thành viên.
    if let Some(ds) = crate::nhap_goi_y::goi_y_bien_the_enum(kq, &expr, tien_to) {
        return Some(ds);
    }
    // `p.` một mình là cú pháp dở ⇒ HIR gốc có thể rỗng; phân tích lại với sentinel.
    // **ST-364a (#66)**: cache theo `(uri, text, byte)` trong `AnalysisHost` — cùng một vị trí
    // lặp lại không lex/parse/lower lại toàn bộ tệp (interior mutability ⇒ giữ nguyên chữ ký).
    let tv = crate::thanh_vien::tu_van_ban_sua_voi_cache(&kq.tv_cache, &kq.uri, &kq.text, byte);
    let kieu = kieu_receiver(&tv, &expr)?;
    let mut ds = thanh_vien_cua(&tv, &kieu);
    if ds.is_empty() {
        if let Some(con) = kieu_con(&kieu) {
            ds = thanh_vien_cua(&tv, con);
        }
    }
    // **ST-380c**: kiểu lõi không có bảng thành viên người dùng ⇒ phương thức từ `FUNCS`.
    if ds.is_empty() {
        if let Some(module) = crate::phuong_loi::module_cua_kieu(&kieu) {
            ds = goi_y_phuong_loi(module, tien_to);
        }
    }
    // ST-414a (VD-488): `dyn Trait` — gợi ý phương thức trait.
    if ds.is_empty() {
        let k = kieu.trim();
        if let Some(tr) = k.strip_prefix("dyn ") {
            let tr = tr.trim();
            // phương thức impl/trait đã thu thập theo tên trait
            ds = thanh_vien_cua(&tv, tr);
            if tr == "Show" && !ds.iter().any(|g| g.label == "show") {
                ds.push(GoiY {
                    label: "show".to_string(),
                    kind: 2,
                    detail: Some("show(self) -> str".to_string()),
                });
            }
        }
    }
    ds.retain(|g| g.label.starts_with(tien_to));
    ds.truncate(200);
    Some(ds)
}

/// **ST-276**: gợi ý hàm `std/<module>` khi con trỏ sau `module.` (vd `fs.`, `sqlite.`).
/// Chỉ dùng tiền tố module từ bảng `FUNCS`; biến cùng tên có kiểu đã được `goi_y_thanh_vien`
/// xử lý trước nên không bị ghi đè. Trả kèm tên module `std/<module>` khi là danh sách hàm
/// module (để completion gắn auto-import `use std/<module>`), `None` cho namespace đã `use`.
pub(super) fn goi_y_module(
    kq: &KetQua,
    byte: usize,
    tien_to: &str,
) -> Option<(Vec<GoiY>, Option<String>)> {
    let text = &kq.text;
    let recv = nhan_sau_cham(text, byte)?;
    let recv_trim = recv.trim();
    // **ST-872b (VD-896)**: ưu tiên khóa đường dẫn đầy đủ `web.router` cho sub-namespace.
    let tim_ns = |ds: &[(String, Vec<GoiY>)], khoa: &str| -> Option<Vec<GoiY>> {
        ds.iter()
            .find(|(a, _)| a == khoa)
            .or_else(|| {
                let ten = khoa.rsplit('.').next()?.trim();
                ds.iter().find(|(a, _)| a == ten)
            })
            .map(|(_, m)| m.clone())
    };
    let nhom = tim_ns(&kq.ns_goi_y, recv_trim);
    let ten = ten_cuoi_sau_cham(text, byte)?;
    // **ST-868 (VD-894)**: namespace đã `use` (kể cả `as` / `../` / thư mục con) ⇒ gợi ý thành
    // viên của đúng module đích (`use ./util as u` ⇒ `u.`; `use std/fs as f` ⇒ `f.`).
    if let Some(members) = nhom {
        let mut ds: Vec<GoiY> = members
            .iter()
            .filter(|g| g.label.starts_with(tien_to))
            .cloned()
            .collect();
        ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
        ds.dedup_by(|a, b| a.label == b.label);
        ds.truncate(200);
        return Some((ds, None));
    }
    // **ST-305**: dạng cũ `std.` ⇒ gợi ý **module** (`fs`, `str`, `list`, …); quy ước hiện
    // hành là `use std/<module>` + `<module>.<fn>` (giữ nhánh này để không phá client cũ).
    if ten == "std" {
        let mut ds: Vec<GoiY> = Vec::new();
        let mut da = HashSet::new();
        for f in vis_hir::stdlib::FUNCS {
            let Some((module, _)) = f.name.split_once('.') else {
                continue;
            };
            if !module.starts_with(tien_to) || !da.insert(module.to_string()) {
                continue;
            }
            ds.push(GoiY {
                label: module.to_string(),
                kind: 9, // CompletionItemKind::Module
                detail: Some(format!("std/{module}")),
            });
        }
        ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
        ds.truncate(200);
        return (!ds.is_empty()).then_some((ds, None));
    }
    let mut ds: Vec<GoiY> = vis_hir::stdlib::FUNCS
        .iter()
        .filter_map(|f| {
            let (module, ham) = f.name.split_once('.')?;
            if module != ten || !ham.starts_with(tien_to) {
                return None;
            }
            let ps: Vec<&str> = f.params.iter().map(|t| t.ten()).collect();
            Some(GoiY {
                label: ham.to_string(),
                kind: 3,
                detail: Some(format!("{}({}) -> {}", f.name, ps.join(", "), f.ret.ten())),
            })
        })
        .collect();
    if ds.is_empty() {
        return None;
    }
    ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
    ds.truncate(200);
    Some((ds, Some(ten)))
}

/// **ST-380c (#65 follow-up)** — phương thức của các hàm `std/<module>` (`str`/`list`/`map`)
/// sau `.` trên biến có kiểu tĩnh tương ứng. Nguồn **duy nhất**: `vis_hir::stdlib::FUNCS` (cùng
/// bảng với hover), lọc bằng chung luật `crate::phuong_loi::khop_nhan` để không gợi ý sugar sai
/// người nhận (vd `s.join`).
fn goi_y_phuong_loi(module: &str, tien_to: &str) -> Vec<GoiY> {
    let mut ds: Vec<GoiY> = vis_hir::stdlib::FUNCS
        .iter()
        .filter_map(|f| {
            let (m, ham) = f.name.split_once('.')?;
            if m != module || !ham.starts_with(tien_to) {
                return None;
            }
            if !crate::phuong_loi::khop_nhan(module, f.params.first()?) {
                return None;
            }
            let ps: Vec<&str> = f.params.iter().map(|t| t.ten()).collect();
            Some(GoiY {
                label: ham.to_string(),
                kind: 3,
                detail: Some(format!("{}({}) -> {}", f.name, ps.join(", "), f.ret.ten())),
            })
        })
        .collect();
    // **B5 (VD-764)** — bổ sung **phương thức lõi chỉ có trong bảng** `builtin_method::METHODS`
    // (vd `list.get`, `list.push`, `map.entries`, `str.len`): trước đây chỉ set/stream được
    // ghép, nên `xs.` thiếu các phương thức lõi không có hàm `std/<module>` tương ứng. Khử trùng
    // theo label; giữ detail từ `FUNCS` (đường sugar `std/<module>`) khi cả hai nguồn đều có.
    if matches!(
        module,
        "str" | "list" | "map" | "set" | "stream" | "Option" | "Result"
    ) {
        for (label, detail) in crate::phuong_loi::goi_y_loi(module, tien_to) {
            if !ds.iter().any(|x| x.label == label) {
                ds.push(GoiY {
                    label,
                    kind: 3,
                    detail: Some(detail),
                });
            }
        }
    }
    ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
    ds.truncate(200);
    ds
}
