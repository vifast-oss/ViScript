// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-69 / VD-270 / ST-1326..ST-1358** — hover value/từ điển (tách từ `goi_y.rs`).

use vis_diag::Lang;
use vis_syntax::Span;
use vis_syntax::KEYWORDS;
use vis_types::BUILTIN_VALUE_NAMES;

use crate::phan_tich::{GoiY, KetQua, Phuong};

use super::nhan;
use super::tu_tai;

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
/// R5c của hàm `std/<module>` (`str`/`list`/`map`). Chỉ tra khi từ nằm sau dấu chấm và người nhận có **kiểu tĩnh** trong
/// `kq.bien`; không rõ kiểu/tên ⇒ `None` (không đoán). Bảng/format nằm ở [`crate::phuong_loi`].
fn hover_phuong_loi(kq: &KetQua, start: usize, tu: &str, lang: Lang) -> Option<String> {
    let kieu = kieu_truoc_cham(kq, &kq.text, start)?;
    crate::phuong_loi::hover(&kieu, tu, lang)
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
    let (sp, target) = crate::document_link::lien_ket(&kq.text, &kq.uri, mode)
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
    ds: &[crate::ky_hieu::KyHieu],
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
pub(super) fn gia_tri_hover(kq: &KetQua, byte: usize, lang: Lang) -> Option<(Span, String)> {
    let (start, end) = tu_tai(&kq.text, byte);
    if start == end {
        return None;
    }
    let tu = &kq.text[start..end];
    if let Some(v) = hover_module_dia_phuong(kq, byte, lang) {
        return Some((Span::new(start, end), v));
    }
    let value = if let Some(v) = crate::nhap_goi_y::hover_namespace_alias(kq, tu, lang) {
        // **ST-1345 (VD-984)** — namespace alias (`use ./util as u`).
        v
    } else if let Some(v) = crate::nhap_goi_y::hover_item_module(kq, tu, lang) {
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
    } else if let Some(v) = crate::nhap_goi_y::hover_bien_the_enum(kq, start, tu, lang) {
        // **ST-1358 (VD-997)** — `Mau.Cap(`: chữ ký đầy đủ biến thể có trường.
        v
    } else if let Some(v) = hover_truong(kq, &kq.text, start, tu, lang) {
        v
    } else if let Some(v) = crate::nhap_goi_y::hover_truong_literal(kq, start, tu, lang) {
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
