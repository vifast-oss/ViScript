// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-69 (VD-102 (5))** — `textDocument/completion` + `textDocument/hover`.
//!
//! Nguồn gợi ý (khử trùng theo `label`, ưu tiên **item > biến > builtin > từ khoá**, sắp theo **byte**
//! của label, lọc theo **tiền tố** tại con trỏ, cap **200**):
//! item cấp tệp (`fn` 3 / record 22 / enum 13 / alias 25 / const 21 / trait 11), biến-tham số (6),
//! `vis_types::BUILTIN_VALUE_NAMES` (3), `vis_syntax::KEYWORDS` (14).
//!
//! Hover: tra item → biến → trường → ký hiệu → builtin → từ khoá → phương thức (`impl`/`trait`)
//! → phương thức lõi (`list`/`map`/`str`); không có ⇒ `result:null`. `range` là **đúng từ** tại
//! con trỏ (0-based **UTF-16**, tab = 1 — dùng lại `phan_tich::khoang`).

use std::collections::HashSet;

use vis_core::value::Value;
use vis_diag::Lang;
use vis_syntax::{Span, KEYWORDS};
use vis_types::BUILTIN_VALUE_NAMES;

use super::jsonrpc::{m, phan_hoi, s};
use super::phan_tich::{GoiY, KetQua, Phuong};
use super::thanh_vien::ThanhVien;
use super::vi_tri::khoang;

/// **ST-1261** — chọn nhãn giao diện 5 ngữ cho hover/codeLens; `Vi` giữ nguyên văn cũ.
pub(super) fn nhan(
    lang: Lang,
    vi: &'static str,
    en: &'static str,
    ja: &'static str,
    zh: &'static str,
    ko: &'static str,
) -> &'static str {
    match lang {
        Lang::Vi => vi,
        Lang::En => en,
        Lang::Ja => ja,
        Lang::Zh => zh,
        Lang::Ko => ko,
    }
}

fn la_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Vị trí bắt đầu từ + **tiền tố** kết thúc tại `byte` (dùng cho completion).
pub fn tien_to(text: &str, byte: usize) -> (usize, String) {
    let b = byte.min(text.len());
    let mut start = b;
    for (i, c) in text[..b].char_indices().rev() {
        if la_ident(c) {
            start = i;
        } else {
            break;
        }
    }
    (start, text[start..b].to_string())
}

/// Biên **byte** của từ tại `byte` (rỗng nếu con trỏ không nằm trong/trên từ).
pub(crate) fn tu_tai(text: &str, byte: usize) -> (usize, usize) {
    let b = byte.min(text.len());
    let mut start = b;
    for (i, c) in text[..b].char_indices().rev() {
        if la_ident(c) {
            start = i;
        } else {
            break;
        }
    }
    let mut end = b;
    for (i, c) in text[b..].char_indices() {
        if la_ident(c) {
            end = b + i + c.len_utf8();
        } else {
            break;
        }
    }
    (start, end)
}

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

/// Định danh cuối của receiver — giữ nguyên hành vi `std.`/`module.` (ST-276/ST-305) khi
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
fn goi_y_thanh_vien(kq: &KetQua, byte: usize, tien_to: &str) -> Option<Vec<GoiY>> {
    let expr = nhan_sau_cham(&kq.text, byte)?;
    // **ST-1348 (VD-987)**: `TenEnum.` gợi ý biến thể enum cấp tệp trước khi suy kiểu thành viên.
    if let Some(ds) = super::nhap_goi_y::goi_y_bien_the_enum(kq, &expr, tien_to) {
        return Some(ds);
    }
    // `p.` một mình là cú pháp dở ⇒ HIR gốc có thể rỗng; phân tích lại với sentinel.
    // **ST-364a (#66)**: cache theo `(uri, text, byte)` trong `AnalysisHost` — cùng một vị trí
    // lặp lại không lex/parse/lower lại toàn bộ tệp (interior mutability ⇒ giữ nguyên chữ ký).
    let tv = super::thanh_vien::tu_van_ban_sua_voi_cache(&kq.tv_cache, &kq.uri, &kq.text, byte);
    let kieu = kieu_receiver(&tv, &expr)?;
    let mut ds = thanh_vien_cua(&tv, &kieu);
    if ds.is_empty() {
        if let Some(con) = kieu_con(&kieu) {
            ds = thanh_vien_cua(&tv, con);
        }
    }
    // **ST-380c**: kiểu lõi không có bảng thành viên người dùng ⇒ phương thức từ `FUNCS`.
    if ds.is_empty() {
        if let Some(module) = super::phuong_loi::module_cua_kieu(&kieu) {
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

/// **ST-276**: gợi ý hàm `std.<module>` khi con trỏ sau `module.` (vd `fs.`, `sqlite.`).
/// Chỉ dùng tiền tố module từ bảng `FUNCS`; biến cùng tên có kiểu đã được `goi_y_thanh_vien`
/// xử lý trước nên không bị ghi đè.
fn goi_y_module(kq: &KetQua, byte: usize, tien_to: &str) -> Option<Vec<GoiY>> {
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
        return Some(ds);
    }
    // **ST-305**: `std.` ⇒ gợi ý **module** (`fs`, `str`, `list`, …), không chỉ hàm sau `fs.`.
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
        return (!ds.is_empty()).then_some(ds);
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
    Some(ds)
}

/// **ST-380c (#65 follow-up)** — phương thức `std.str`/`list`/`map` sau `.` trên biến có kiểu
/// tĩnh tương ứng. Nguồn **duy nhất**: `vis_hir::stdlib::FUNCS` (cùng bảng với hover), lọc bằng
/// chung luật `super::phuong_loi::khop_nhan` để không gợi ý sugar sai người nhận (vd `s.join`).
fn goi_y_phuong_loi(module: &str, tien_to: &str) -> Vec<GoiY> {
    let mut ds: Vec<GoiY> = vis_hir::stdlib::FUNCS
        .iter()
        .filter_map(|f| {
            let (m, ham) = f.name.split_once('.')?;
            if m != module || !ham.starts_with(tien_to) {
                return None;
            }
            if !super::phuong_loi::khop_nhan(module, f.params.first()?) {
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
    // ghép, nên `xs.` thiếu các phương thức lõi không có hàm `std.*` tương ứng. Khử trùng theo
    // label; giữ detail từ `FUNCS` (đường sugar `std.*`) khi cả hai nguồn đều có.
    if matches!(
        module,
        "str" | "list" | "map" | "set" | "stream" | "Option" | "Result"
    ) {
        for (label, detail) in super::phuong_loi::goi_y_loi(module, tien_to) {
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

/// Danh sách gợi ý tại `byte` — đã khử trùng, lọc tiền tố, sắp theo byte, cap 200.
/// **ST-1320 (VD-960)** — gợi ý đường dẫn module ngay sau `use`/`from` (kể cả `pub`/`pub(pkg)`):
/// `std/<module>` lấy từ `MODULES`; đường dẫn tương đối `./...`/`../...`/tên trần gợi ý mục con
/// (file `.vis`/`.vish` bỏ đuôi, thư mục có `/`) trong thư mục tệp hiện tại. Chỉ trả **đoạn cuối**
/// để client thay đúng phần đang gõ; không đụng completion ngoài ngữ cảnh `use`/`from`.
fn goi_y_use_path(kq: &KetQua, byte: usize) -> Option<Vec<GoiY>> {
    let text = &kq.text;
    let b = byte.min(text.len());
    let line_start = text[..b].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line = &text[line_start..b];
    let mut t = line.trim_start();
    if let Some(rest) = t.strip_prefix("pub") {
        let r = rest.trim_start();
        if let Some(r2) = r.strip_prefix("(pkg)") {
            t = r2.trim_start();
        } else if let Some(r2) = r.strip_prefix("( pkg )") {
            t = r2.trim_start();
        } else if let Some(r2) = rest.strip_prefix("(pkg)") {
            t = r2.trim_start();
        } else if rest.starts_with(char::is_whitespace) {
            t = r;
        }
    }
    let after = match t.strip_prefix("use").or_else(|| t.strip_prefix("from")) {
        Some(r) if r.starts_with(char::is_whitespace) => r.trim_start(),
        _ => return None,
    };
    if after.contains(char::is_whitespace) || after.contains(',') || after.contains(':') {
        return None;
    }
    if !after
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/'))
    {
        return None;
    }
    if let Some(pref) = after.strip_prefix("std/") {
        let mut ds: Vec<GoiY> = vis_hir::stdlib::MODULES
            .iter()
            .filter(|m| m.starts_with(pref))
            .map(|m| GoiY {
                label: (*m).to_string(),
                kind: 9,
                detail: Some(format!("std/{m}")),
            })
            .collect();
        ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
        ds.truncate(200);
        return Some(ds);
    }
    // Đường dẫn tương đối (hoặc tên module trần) — phân giải theo thư mục tệp đang mở.
    let duong = crate::uri_thanh_duong(&kq.uri)?;
    let goc = std::path::Path::new(&duong)
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    let cut = after.rfind('/');
    let (thu_muc_tg, doan) = match cut {
        Some(i) => (&after[..i], &after[i + 1..]),
        None => ("", after),
    };
    if after.starts_with('/') {
        return None;
    }
    let thu_muc = if thu_muc_tg.is_empty() {
        goc.to_path_buf()
    } else {
        goc.join(thu_muc_tg)
    };
    let Ok(rd) = std::fs::read_dir(&thu_muc) else {
        return None;
    };
    let mut ds: Vec<GoiY> = Vec::new();
    let mut da = std::collections::HashSet::new();
    for e in rd.flatten().take(4096) {
        let ten = e.file_name().to_string_lossy().to_string();
        if !ten.starts_with(doan) {
            continue;
        }
        let p = e.path();
        let (label, kind) = if p.is_dir() {
            (format!("{ten}/"), 19)
        } else {
            let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("");
            if ext != "vis" && ext != "vish" {
                continue;
            }
            let stem = p.file_stem().and_then(|x| x.to_str()).unwrap_or(&ten);
            (stem.to_string(), 17)
        };
        if da.insert(label.clone()) {
            ds.push(GoiY {
                label,
                kind,
                detail: None,
            });
        }
    }
    ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
    ds.truncate(200);
    Some(ds)
}

pub fn ds_goi_y(kq: &KetQua, byte: usize) -> Vec<GoiY> {
    let (_, tien_to) = tien_to(&kq.text, byte);
    if let Some(ds) = goi_y_use_path(kq, byte) {
        return ds;
    }
    if let Some(ds) = super::nhap_goi_y::goi_y_use_item(kq, byte) {
        return ds;
    }
    // **ST-1354 (VD-993)**: trường bản ghi trong literal `Ten { ...`.
    if let Some(ds) = super::nhap_goi_y::goi_y_truong_lit(kq, byte, &tien_to) {
        return ds;
    }
    if let Some(ds) = goi_y_thanh_vien(kq, byte, &tien_to) {
        return ds;
    }
    if let Some(ds) = goi_y_module(kq, byte, &tien_to) {
        return ds;
    }
    let mut ds: Vec<GoiY> = Vec::new();
    let mut da_co: HashSet<String> = HashSet::new();
    for it in &kq.items {
        if da_co.insert(it.label.clone()) {
            ds.push(GoiY {
                label: it.label.clone(),
                kind: it.kind,
                detail: it.detail.clone(),
            });
        }
    }
    for (ten, _ty) in &kq.bien {
        if da_co.insert(ten.clone()) {
            ds.push(GoiY {
                label: ten.clone(),
                kind: 6,
                detail: None,
            });
        }
    }
    for ten in BUILTIN_VALUE_NAMES {
        if da_co.insert(ten.to_string()) {
            ds.push(GoiY {
                label: ten.to_string(),
                kind: 3,
                detail: None,
            });
        }
    }
    for ten in KEYWORDS {
        if da_co.insert(ten.to_string()) {
            ds.push(GoiY {
                label: ten.to_string(),
                kind: 14,
                detail: None,
            });
        }
    }
    ds.retain(|g| g.label.starts_with(&tien_to));
    ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
    ds.truncate(200);
    ds
}

/// Tên **ngay trước dấu chấm** cuối cùng trước `start` (chỉ `a.` / `a.xy`, không biểu thức).
fn ten_truoc_cham(text: &str, start: usize) -> Option<&str> {
    let goc = text[..start].trim_end().strip_suffix('.')?.trim_end();
    let i = goc
        .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
        .map(|i| i + 1)
        .unwrap_or(0);
    let recv = &goc[i..];
    if recv.is_empty() {
        None
    } else {
        Some(recv)
    }
}

/// Kiểu tĩnh của tên **ngay trước dấu chấm** cuối cùng trước `start`. `None` ⇒ không xác định được
/// kiểu (không phải truy cập thành viên, hoặc tên không có trong `bien`).
fn kieu_truoc_cham(kq: &KetQua, text: &str, start: usize) -> Option<String> {
    let recv = ten_truoc_cham(text, start)?;
    kq.bien
        .iter()
        .find(|(n, _)| n == recv)
        .map(|(_, k)| k.clone())
}

/// **VD-270**: chủ sở hữu (kiểu tĩnh) của từ tại `start` khi từ nằm sau dấu chấm — `u.lay` ⇒ kiểu
/// của `u`, `self.lay` trong `impl` ⇒ kiểu của khối `impl` chứa con trỏ. `None` ⇒ không xác định.
pub(crate) fn chu_tinh(kq: &KetQua, start: usize) -> Option<String> {
    match ten_truoc_cham(&kq.text, start) {
        Some("self") => kq
            .phuong
            .iter()
            .find(|p| {
                p.impl_span
                    .is_some_and(|s| start >= s.start && start < s.end)
            })
            .map(|p| p.chu.clone()),
        _ => kieu_truoc_cham(kq, &kq.text, start),
    }
}

/// **ST-100**: hover **trường** — `p.x` (theo kiểu `p`) hoặc khai báo duy nhất `x: int` trong `type`.
fn hover_truong(kq: &KetQua, text: &str, start: usize, tu: &str, lang: Lang) -> Option<String> {
    let chu_p = kieu_truoc_cham(kq, text, start);
    let mut ung: Vec<(&str, &GoiY)> = kq
        .truong
        .iter()
        .filter(|(_, g)| g.label == tu)
        .map(|(k, g)| (k.as_str(), g))
        .collect();
    if let Some(p) = &chu_p {
        ung.retain(|(k, _)| k == p);
    }
    let (chu, g) = match ung.as_slice() {
        [(chu, g)] => (*chu, *g),
        _ => return None,
    };
    let than = g.detail.as_deref()?;
    let kieu = than.strip_prefix(&format!("{tu}: "))?;
    let mo_ta = match lang {
        Lang::Vi => format!("trường của `{chu}`"),
        Lang::En => format!("field of `{chu}`"),
        Lang::Ja => format!("`{chu}` のフィールド"),
        Lang::Zh => format!("`{chu}` 的字段"),
        Lang::Ko => format!("`{chu}`의 필드"),
    };
    Some(format!("**{tu}**: {kieu}\n\n{mo_ta}"))
}

/// **VD-270**: hover **phương thức** — `u.lay`, `self.lay`, hoặc đúng tên khai báo trong
/// `impl`/`trait`. Thứ tự chọn: (1) từ nằm trong **span khai báo** của chính phương thức; (2) lọc
/// theo kiểu tĩnh của tên trước dấu chấm; (3) không rõ chủ ⇒ chỉ trả khi tên **duy nhất** trên mọi
/// kiểu/trait (trùng tên ⇒ `None`, không đoán).
fn hover_phuong(kq: &KetQua, start: usize, tu: &str, lang: Lang) -> Option<String> {
    let ung: Vec<&Phuong> = kq.phuong.iter().filter(|p| p.ten == tu).collect();
    let tai_khai_bao: Vec<&Phuong> = ung
        .iter()
        .copied()
        .filter(|p| start >= p.span.start && start < p.span.end)
        .collect();
    let chon = match tai_khai_bao.as_slice() {
        [p] => *p,
        _ => {
            // `self.m` trong `impl` ⇒ chủ là kiểu của khối `impl` chứa con trỏ.
            let chu_p = chu_tinh(kq, start);
            let mut loc = ung;
            if let Some(chu) = &chu_p {
                loc.retain(|p| &p.chu == chu);
            }
            match loc.as_slice() {
                [p] => *p,
                _ => return None,
            }
        }
    };
    let mo_ta = match lang {
        Lang::Vi => format!("phương thức của `{}`", chon.chu),
        Lang::En => format!("method of `{}`", chon.chu),
        Lang::Ja => format!("`{}` のメソッド", chon.chu),
        Lang::Zh => format!("`{}` 的方法", chon.chu),
        Lang::Ko => format!("`{}`의 메서드", chon.chu),
    };
    Some(format!("```vis\n{}\n```\n\n{mo_ta}", chon.chu_ky))
}

/// **VD-270**: hover **phương thức lõi** dựng sẵn — `xs.get`, `s.upper`, `m.get`, và các sugar
/// `std.list/map/str.*` (R5c). Chỉ tra khi từ nằm sau dấu chấm và người nhận có **kiểu tĩnh** trong
/// `kq.bien`; không rõ kiểu/tên ⇒ `None` (không đoán). Bảng/format nằm ở [`super::phuong_loi`].
fn hover_phuong_loi(kq: &KetQua, start: usize, tu: &str, lang: Lang) -> Option<String> {
    let kieu = kieu_truoc_cham(kq, &kq.text, start)?;
    super::phuong_loi::hover(&kieu, tu, lang)
}

/// **ST-1341 (VD-980)** — hover tên module địa phương trong `use`/`from`: nếu token nằm trong
/// liên kết module `file://` của `document_link`, trả `**`<module>`** — module địa phương (<tệp>)`
/// theo locale phiên; chỉ `file://` (URL/std/pkg không nằm trong `lien_ket` file).
fn hover_module_dia_phuong(kq: &KetQua, byte: usize, lang: Lang) -> Option<String> {
    let mode = if kq.uri.ends_with(".vish") {
        vis_syntax::Mode::Command
    } else {
        vis_syntax::Mode::Script
    };
    let (sp, target) = super::document_link::lien_ket(&kq.text, &kq.uri, mode)
        .into_iter()
        .find(|(sp, target)| target.starts_with("file://") && byte >= sp.start && byte <= sp.end)?;
    let module = kq.text.get(sp.start..sp.end)?.trim();
    let target_path = crate::uri_thanh_duong(&target)?;
    let hien = crate::uri_thanh_duong(&kq.uri)
        .and_then(|doc| std::fs::canonicalize(&doc).ok())
        .and_then(|doc| {
            let goc = doc.parent()?.to_path_buf();
            let p = std::path::Path::new(&target_path);
            p.strip_prefix(&goc)
                .ok()
                .map(|x| x.to_string_lossy().to_string())
        })
        .unwrap_or(target_path);
    let mo_ta = match lang {
        Lang::Vi => "module địa phương",
        Lang::En => "local module",
        Lang::Ja => "ローカルモジュール",
        Lang::Zh => "本地模块",
        Lang::Ko => "로컬 모듈",
    };
    Some(format!("**`{module}`** — {mo_ta} (`{hien}`)"))
}

/// **ST-1334 (VD-973)** — hover thành viên namespace đã `use` (`use ./util as u` ⇒ `u.tinh`,
/// `from` không dùng nhánh này vì item đã nằm trong `kq.items`). Bỏ qua nếu `recv` là biến có
/// kiểu trong `kq.bien` (tránh đoán khi trùng tên biến).
fn hover_ns_thanh_vien(kq: &KetQua, start: usize, tu: &str, lang: Lang) -> Option<String> {
    let recv = ten_truoc_cham(&kq.text, start)?;
    if kq.bien.iter().any(|(n, _)| n == recv) {
        return None;
    }
    let (_, members) = kq.ns_goi_y.iter().find(|(a, _)| a == recv).or_else(|| {
        let duoi = format!(".{recv}");
        let mut ds = kq.ns_goi_y.iter().filter(|(a, _)| a.ends_with(&duoi));
        let first = ds.next()?;
        ds.next().is_none().then_some(first)
    })?;
    let g = members.iter().find(|g| g.label == tu)?;
    let detail = g.detail.as_deref().unwrap_or(&g.label);
    let (nguon, chu_ky) = match detail.split_once(": ") {
        Some((n, c)) => (Some(n), c),
        None => (None, detail),
    };
    let mo_ta = match lang {
        Lang::Vi => format!("thành viên của namespace `{recv}`"),
        Lang::En => format!("member of namespace `{recv}`"),
        Lang::Ja => format!("名前空間 `{recv}` のメンバー"),
        Lang::Zh => format!("命名空间 `{recv}` 的成员"),
        Lang::Ko => format!("네임스페이스 `{recv}`의 멤버"),
    };
    let nguon = match (nguon, lang) {
        (Some(n), Lang::Vi) => format!(" (nguồn `{n}`)"),
        (Some(n), Lang::En) => format!(" (source `{n}`)"),
        (Some(n), Lang::Ja) => format!("（ソース `{n}`）"),
        (Some(n), Lang::Zh) => format!("（来源 `{n}`）"),
        (Some(n), Lang::Ko) => format!(" (출처 `{n}`)"),
        (None, _) => String::new(),
    };
    Some(format!("```vis\n{chu_ky}\n```\n\n{mo_ta}{nguon}"))
}

/// **ST-1340 (VD-979)** — hover builtin trần có chữ ký (`panic`) thay cho `<builtin …>`.
fn hover_builtin_func(tu: &str, lang: Lang) -> Option<String> {
    let f = vis_hir::stdlib::sig_builtin(tu)?;
    let sig = vis_hir::stdlib::chu_ky(tu)?;
    let mo_ta = match lang {
        Lang::Vi => "hàm dựng sẵn",
        Lang::En => "built-in function",
        Lang::Ja => "組み込み関数",
        Lang::Zh => "内置函数",
        Lang::Ko => "내장 함수",
    };
    let _ = f;
    Some(format!("```vis\n{sig}\n```\n\n{mo_ta}"))
}

/// **ST-1333 (VD-972)** — hover tên module chuẩn `std/<module>`: trong `use std/<module>` hoặc khi
/// đứng trước `.hàm` có trong `FUNCS` (`fs.read`, `str.trim`). Hiển thị số hàm + gợi ý lệnh tra cứu
/// theo locale phiên; không nhận biến/tên khác.
fn hover_std_module_ten(
    kq: &KetQua,
    start: usize,
    end: usize,
    tu: &str,
    lang: Lang,
) -> Option<String> {
    if !vis_hir::stdlib::MODULES.contains(&tu) {
        return None;
    }
    let la_use = kq.text[..start].trim_end().ends_with("std/");
    let la_goi = {
        let sau = kq.text[end.min(kq.text.len())..].trim_start();
        match sau.strip_prefix('.') {
            Some(rest) => {
                let ident: String = rest
                    .trim_start()
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                !ident.is_empty() && vis_hir::stdlib::sig_of(&format!("{tu}.{ident}")).is_some()
            }
            None => false,
        }
    };
    if !la_use && !la_goi {
        return None;
    }
    let n = vis_hir::stdlib::FUNCS
        .iter()
        .filter(|f| f.name.starts_with(&format!("{tu}.")))
        .count();
    let mo_ta = match lang {
        Lang::Vi => format!("module chuẩn, {n} hàm (xem `vis doc --std --module {tu}`)"),
        Lang::En => format!("standard module, {n} functions (see `vis doc --std --module {tu}`)"),
        Lang::Ja => format!("標準モジュール、{n} 関数（`vis doc --std --module {tu}` を参照）"),
        Lang::Zh => format!("标准模块，{n} 个函数（见 `vis doc --std --module {tu}`）"),
        Lang::Ko => format!("표준 모듈, {n}개 함수 (`vis doc --std --module {tu}` 참고)"),
    };
    Some(format!("**`std/{tu}`** — {mo_ta}"))
}

/// **ST-1326 (VD-965)** — hover hàm `std/<module>` gọi qua module (`str.trim`, `fs.read`):
/// receiver trước dấu chấm là tên module trong `MODULES` và tên hàm có trong `FUNCS`.
fn hover_std_module(kq: &KetQua, start: usize, tu: &str, lang: Lang) -> Option<String> {
    let recv = ten_truoc_cham(&kq.text, start)?;
    if !vis_hir::stdlib::MODULES.contains(&recv) {
        return None;
    }
    let sig = vis_hir::stdlib::chu_ky(&format!("{recv}.{tu}"))?;
    let mo_ta = match lang {
        Lang::Vi => format!("hàm của module `std/{recv}`"),
        Lang::En => format!("function of module `std/{recv}`"),
        Lang::Ja => format!("モジュール `std/{recv}` の関数"),
        Lang::Zh => format!("模块 `std/{recv}` 的函数"),
        Lang::Ko => format!("`std/{recv}` 모듈의 함수"),
    };
    Some(format!("```vis\n{sig}\n```\n\n{mo_ta}"))
}

/// **ST-274**: hover biến thể enum / trường từ cây ký hiệu (bổ sung cho `hover_truong`).
fn hover_ky_hieu(
    ds: &[super::ky_hieu::KyHieu],
    tu: &str,
    parent: Option<&str>,
    lang: Lang,
) -> Option<String> {
    for k in ds {
        if k.ten == tu {
            match k.kind {
                22 => {
                    let p = parent.unwrap_or("?");
                    let mo_ta = match lang {
                        Lang::Vi => format!("biến thể của `{p}`"),
                        Lang::En => format!("variant of `{p}`"),
                        Lang::Ja => format!("`{p}` のバリアント"),
                        Lang::Zh => format!("`{p}` 的变体"),
                        Lang::Ko => format!("`{p}`의 변형"),
                    };
                    return Some(format!("**{tu}**: {mo_ta}"));
                }
                8 => {
                    let p = parent.unwrap_or("?");
                    let mo_ta = match lang {
                        Lang::Vi => format!("trường của `{p}`"),
                        Lang::En => format!("field of `{p}`"),
                        Lang::Ja => format!("`{p}` のフィールド"),
                        Lang::Zh => format!("`{p}` 的字段"),
                        Lang::Ko => format!("`{p}`의 필드"),
                    };
                    return Some(format!("**{tu}**: {mo_ta}"));
                }
                _ => {}
            }
        }
        if let Some(v) = hover_ky_hieu(&k.con, tu, Some(&k.ten), lang) {
            return Some(v);
        }
    }
    None
}

/// Giá trị hover (markdown) cho từ tại `byte` + **span** của từ; `None` ⇒ `result:null`.
fn gia_tri_hover(kq: &KetQua, byte: usize, lang: Lang) -> Option<(Span, String)> {
    let (start, end) = tu_tai(&kq.text, byte);
    if start == end {
        return None;
    }
    let tu = &kq.text[start..end];
    if let Some(v) = hover_module_dia_phuong(kq, byte, lang) {
        return Some((Span::new(start, end), v));
    }
    let value = if let Some(v) = super::nhap_goi_y::hover_namespace_alias(kq, tu, lang) {
        // **ST-1345 (VD-984)** — namespace alias (`use ./util as u`).
        v
    } else if let Some(v) = super::nhap_goi_y::hover_item_module(kq, tu, lang) {
        // **ST-1344 (VD-983)** — item nhập từ module: chữ ký sạch + nguồn module.
        v
    } else if let Some(it) = kq.items.iter().find(|g| g.label == tu) {
        let than = it.detail.clone().unwrap_or_else(|| it.label.clone());
        format!("```vis\n{than}\n```")
    } else if let Some((_ten, kieu)) = kq.bien.iter().find(|(ten, _)| ten == tu) {
        format!("```vis\n{tu}: {kieu}\n```")
    } else if let Some(v) = hover_ns_thanh_vien(kq, start, tu, lang) {
        // **ST-1334 (VD-973)** — thành viên namespace đã `use` (`u.tinh`).
        v
    } else if let Some(v) = super::nhap_goi_y::hover_bien_the_enum(kq, start, tu, lang) {
        // **ST-1358 (VD-997)** — `Mau.Cap(`: chữ ký đầy đủ biến thể có trường.
        v
    } else if let Some(v) = hover_truong(kq, &kq.text, start, tu, lang) {
        v
    } else if let Some(v) = super::nhap_goi_y::hover_truong_literal(kq, start, tu, lang) {
        // **ST-1355 (VD-994)** — trường trong literal `Ten { x: ... }` xác định đúng chủ bản ghi.
        v
    } else if let Some(v) = hover_ky_hieu(&kq.ky_hieu, tu, None, lang) {
        v
    } else if let Some(v) = hover_std_module_ten(kq, start, end, tu, lang) {
        // **ST-1333 (VD-972)** — hover tên module chuẩn (`use std/fs`, `fs.read`); đặt trước
        // `<builtin str>` để `use std/str`/`str.trim` hiện mô tả module.
        v
    } else if let Some(v) = hover_builtin_func(tu, lang) {
        // **ST-1340 (VD-979)** — `panic` có chữ ký thật từ `sig_builtin`.
        v
    } else if BUILTIN_VALUE_NAMES.contains(&tu) {
        format!("```vis\n<builtin {tu}>\n```")
    } else if KEYWORDS.binary_search(&tu).is_ok() {
        let nhan_tu = nhan(lang, "từ khoá", "keyword", "キーワード", "关键字", "키워드");
        if lang == Lang::Vi {
            format!("{nhan_tu}: {tu}")
        } else if lang == Lang::Zh {
            format!("{nhan_tu}：{tu}")
        } else {
            format!("{nhan_tu}: {tu}")
        }
    } else if let Some(v) = hover_phuong(kq, start, tu, lang) {
        // **VD-270** — phương thức người dùng thắng fallback lõi.
        v
    } else {
        // **VD-270** — cuối cùng: phương thức lõi (`list`/`map`/`str`) hoặc hàm `std/<module>`
        // gọi qua module (`ST-1326`/`VD-965`); không có ⇒ `null`.
        hover_phuong_loi(kq, start, tu, lang).or_else(|| hover_std_module(kq, start, tu, lang))?
    };
    Some((Span::new(start, end), value))
}

/// Phản hồi `textDocument/completion` (result = mảng `CompletionItem`).
pub fn tra_loi_completion(kq: &KetQua, byte: usize, id: &Value) -> Vec<u8> {
    let items: Vec<Value> = ds_goi_y(kq, byte)
        .into_iter()
        .map(|g| {
            let mut kv = vec![("label", s(&g.label)), ("kind", Value::Int(g.kind as i64))];
            if let Some(d) = g.detail {
                kv.push(("detail", s(&d)));
            }
            m(kv)
        })
        .collect();
    phan_hoi(id, Value::list(items))
}

/// Phản hồi `textDocument/hover` (`contents` markdown + `range`), hoặc `result:null`.
pub fn tra_loi_hover(kq: &KetQua, byte: usize, lang: Lang, id: &Value) -> Vec<u8> {
    let Some((span, value)) = gia_tri_hover(kq, byte, lang) else {
        return phan_hoi(id, Value::none());
    };
    let ((l0, c0), (l1, c1)) = khoang(&kq.text, span);
    let pos = |line: u32, character: u32| {
        m(vec![
            ("line", Value::Int(line as i64)),
            ("character", Value::Int(character as i64)),
        ])
    };
    phan_hoi(
        id,
        m(vec![
            (
                "contents",
                m(vec![("kind", s("markdown")), ("value", s(&value))]),
            ),
            (
                "range",
                m(vec![("start", pos(l0, c0)), ("end", pos(l1, c1))]),
            ),
        ]),
    )
}
