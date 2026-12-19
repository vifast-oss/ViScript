// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1338/ST-1339 (VD-977/VD-978)** — completion tên hàm sau `from <module> use <prefix>`:
//! module chuẩn `std/<module>` lấy từ `FUNCS`; module địa phương (`./util`, `../lib`, tên trần)
//! đọc tệp nguồn từ đĩa và liệt kê item cấp tệp không-private (`pub`/`pub(pkg)`).

use std::path::{Path, PathBuf};

use vis_core::limits::LSP_MAX_TEP_BYTES as TRAN_TEP;
use vis_diag::Lang;
use vis_hir::HItem;
use vis_syntax::use_spec::visibility_cua_node;
use vis_syntax::{lex, Kind, Mode, Node, NodeKind};

use super::phan_tich::{GoiY, KetQua};

/// Lấy tiền tố sau `pub`/`pub(pkg)` + `from` + `use` trên dòng hiện tại.
fn tach_ngu_canh(kq: &KetQua, byte: usize) -> Option<(String, String)> {
    let text = &kq.text;
    let b = byte.min(text.len());
    let line_start = text[..b].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let mut t = text[line_start..b].trim_start();
    if let Some(rest) = t.strip_prefix("pub") {
        let r = rest.trim_start();
        if let Some(r2) = r.strip_prefix("(pkg)") {
            t = r2.trim_start();
        } else if let Some(r2) = r.strip_prefix("( pkg )") {
            t = r2.trim_start();
        } else if rest.starts_with(char::is_whitespace) {
            t = r;
        }
    }
    let after = match t.strip_prefix("from") {
        Some(r) if r.starts_with(char::is_whitespace) => r.trim_start(),
        _ => return None,
    };
    let module_end = after.find(char::is_whitespace).unwrap_or(after.len());
    let module = after[..module_end].to_string();
    if module.is_empty() {
        return None;
    }
    let rest = after[module_end..].trim_start();
    let rest = match rest.strip_prefix("use") {
        Some(r) if r.is_empty() || r.starts_with(char::is_whitespace) => r.trim_start(),
        _ => return None,
    };
    let prefix = rest.rsplit(',').next().unwrap_or(rest).trim_start();
    if !prefix.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    Some((module, prefix.to_string()))
}

fn goi_y_std(module: &str, prefix: &str) -> Option<Vec<GoiY>> {
    if !vis_hir::stdlib::MODULES.contains(&module) {
        return None;
    }
    let mut ds: Vec<GoiY> = vis_hir::stdlib::FUNCS
        .iter()
        .filter_map(|f| {
            let (m, ham) = f.name.split_once('.')?;
            if m != module || !ham.starts_with(prefix) {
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
    ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
    ds.dedup_by(|a, b| a.label == b.label);
    ds.truncate(200);
    Some(ds)
}

/// Đường dẫn tệp module địa phương từ URI tài liệu hiện tại + đường dẫn module tương đối.
fn tep_module_dia_phuong(kq: &KetQua, module: &str) -> Option<PathBuf> {
    // Dạng cũ `std.` chỉ giữ để tương thích client cũ; quy ước là `use std/<module>`.
    if module.starts_with("std/")
        || module.starts_with("std.")
        || module.starts_with("pkg/")
        || module.starts_with('/')
    {
        return None;
    }
    let duong = crate::uri_thanh_duong(&kq.uri)?;
    let doc = Path::new(&duong);
    let goc = doc
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut p = goc.to_path_buf();
    for seg in module.split('/') {
        match seg {
            "" | "." => {}
            ".." => p.push(".."),
            s => p.push(s),
        }
    }
    if p.extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| x == "vis" || x == "vish")
    {
        return p.is_file().then_some(p);
    }
    let uu_tien = if doc.extension().and_then(|x| x.to_str()) == Some("vish") {
        ["vish", "vis"]
    } else {
        ["vis", "vish"]
    };
    for ext in uu_tien {
        let mut q = p.clone();
        q.set_extension(ext);
        if q.is_file() {
            return Some(q);
        }
    }
    None
}

fn la_item_cap_tep(k: NodeKind) -> Option<u8> {
    match k {
        NodeKind::FnDecl | NodeKind::CmdDecl => Some(3),
        NodeKind::TypeDecl => Some(22),
        NodeKind::EnumDecl => Some(13),
        NodeKind::AliasDecl | NodeKind::NewtypeDecl => Some(25),
        NodeKind::ConstDecl => Some(21),
        NodeKind::TraitDecl => Some(11),
        _ => None,
    }
}

fn ten_node(n: &Node, toks: &[vis_syntax::Token]) -> Option<String> {
    let ds: Vec<&vis_syntax::Token> = n
        .tokens(toks)
        .filter(|t| !matches!(t.kind, Kind::Comment | Kind::DocComment))
        .collect();
    for (i, t) in ds.iter().enumerate() {
        if t.kind != Kind::Ident {
            continue;
        }
        if t.text == "pkg"
            && i >= 2
            && ds[i - 1].is_punct("(")
            && ds[i - 2].kind == Kind::Kw
            && ds[i - 2].text == "pub"
        {
            continue;
        }
        return Some(t.text.clone());
    }
    None
}

fn goi_y_dia_phuong(kq: &KetQua, module: &str, prefix: &str) -> Option<Vec<GoiY>> {
    let tep = tep_module_dia_phuong(kq, module)?;
    let text = vis_core::host::fsio::doc_chuoi_thuong_co_tran(&tep, TRAN_TEP, false).ok()?;
    let mode = if tep.extension().and_then(|x| x.to_str()) == Some("vish") {
        Mode::Command
    } else {
        Mode::Script
    };
    let parsed = vis_syntax::parse(&text, mode);
    let mut ds: Vec<GoiY> = Vec::new();
    for n in parsed.cst.root.children() {
        let Some(kind) = la_item_cap_tep(n.kind) else {
            continue;
        };
        if !visibility_cua_node(n, &parsed.cst.tokens).khong_private() {
            continue;
        }
        let Some(ten) = ten_node(n, &parsed.cst.tokens) else {
            continue;
        };
        if !ten.starts_with(prefix) {
            continue;
        }
        let dong_dau = parsed
            .text
            .get(n.span.start..n.span.end)
            .unwrap_or("")
            .lines()
            .next()
            .unwrap_or("")
            .trim_end_matches(':')
            .trim();
        let chu_ky = dong_dau
            .strip_prefix("pub(pkg) ")
            .or_else(|| dong_dau.strip_prefix("pub "))
            .unwrap_or(dong_dau);
        ds.push(GoiY {
            label: ten,
            kind,
            detail: Some(format!("{module}: {chu_ky}")),
        });
    }
    ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
    ds.dedup_by(|a, b| a.label == b.label);
    ds.truncate(200);
    Some(ds)
}

/// Gợi ý tên item/hàm sau `from <module> use <prefix>` (std hoặc module địa phương).
pub(crate) fn goi_y_use_item(kq: &KetQua, byte: usize) -> Option<Vec<GoiY>> {
    let (module, prefix) = tach_ngu_canh(kq, byte)?;
    if let Some(rest) = module
        .strip_prefix("std/")
        .or_else(|| module.strip_prefix("std."))
    // dạng cũ, tương thích
    {
        return goi_y_std(rest, &prefix);
    }
    goi_y_dia_phuong(kq, &module, &prefix)
}

/// **ST-1345 (VD-984)** — hover namespace alias (`use ./util as u`, `use std/str as s`):
/// item kind 9 có `detail` là module nguồn (`./util`, `std/str`, `pkg/...`) ⇒ markdown 5 ngôn ngữ.
pub(crate) fn hover_namespace_alias(kq: &KetQua, tu: &str, lang: Lang) -> Option<String> {
    let it = kq.items.iter().find(|g| g.label == tu && g.kind == 9)?;
    let detail = it.detail.as_deref()?;
    if detail.is_empty()
        || !(detail.starts_with("./")
            || detail.starts_with("../")
            || detail.starts_with("std/")
            || detail.starts_with("pkg/"))
    {
        return None;
    }
    let mo_ta = match lang {
        Lang::Vi => format!("namespace của module `{detail}`"),
        Lang::En => format!("namespace for module `{detail}`"),
        Lang::Ja => format!("モジュール `{detail}` の名前空間"),
        Lang::Zh => format!("模块 `{detail}` 的命名空间"),
        Lang::Ko => format!("모듈 `{detail}`의 네임스페이스"),
    };
    Some(format!("**`{tu}`** — {mo_ta}"))
}

/// **ST-1344 (VD-983)** — hover item nhập từ module (`from ./util use cong`, `from std/str use trim`):
/// `detail` dạng `nguồn: <chữ ký>` được tách tiền tố nguồn thành mô tả 5 ngôn ngữ, chữ ký sạch trong
/// khối `vis`; không đụng detail item người dùng (không có tiền tố nguồn).
pub(crate) fn hover_item_module(kq: &KetQua, tu: &str, lang: Lang) -> Option<String> {
    let it = kq.items.iter().find(|g| g.label == tu)?;
    let detail = it.detail.as_deref()?;
    let (nguon, chu_ky) = detail.split_once(": ")?;
    if nguon.is_empty() || nguon.chars().any(char::is_whitespace) {
        return None;
    }
    if !(chu_ky.starts_with("fn ")
        || chu_ky.starts_with("async fn ")
        || chu_ky.starts_with("cmd ")
        || chu_ky.starts_with("type ")
        || chu_ky.starts_with("enum ")
        || chu_ky.starts_with("trait ")
        || chu_ky.starts_with("const "))
    {
        return None;
    }
    let mo_ta = match lang {
        Lang::Vi => format!("thành viên của module `{nguon}`"),
        Lang::En => format!("member of module `{nguon}`"),
        Lang::Ja => format!("モジュール `{nguon}` のメンバー"),
        Lang::Zh => format!("模块 `{nguon}` 的成员"),
        Lang::Ko => format!("모듈 `{nguon}`의 멤버"),
    };
    Some(format!("```vis\n{chu_ky}\n```\n\n{mo_ta}"))
}

/// **ST-1348 (VD-987)** — completion biến thể enum sau `TenEnum.` (vd `Mau.` ⇒ `Do`, `Xanh`,
/// `Cap`). Nhận từ cây ký hiệu `documentSymbol` (kind 10 enum, con kind 22 EnumMember), nên chỉ
/// gợi ý khi receiver đúng là tên enum cấp tệp; trả `None` để nhường luồng thành viên thường.
pub(super) fn goi_y_bien_the_enum(kq: &KetQua, recv: &str, tien_to: &str) -> Option<Vec<GoiY>> {
    let ten = recv.trim();
    if ten.is_empty() || !ten.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    if kq.bien.iter().any(|(n, _)| n == ten) {
        return None; // biến trùng tên enum ⇒ ưu tiên thành viên của biến
    }
    let mut ds: Vec<GoiY> = Vec::new();
    for k in &kq.ky_hieu {
        if k.kind != 10 || k.ten != ten {
            continue;
        }
        for v in &k.con {
            if v.kind == 22 && v.ten.starts_with(tien_to) {
                ds.push(GoiY {
                    label: v.ten.clone(),
                    kind: 20, // CompletionItemKind::EnumMember
                    detail: Some(format!("{ten}.{}", v.ten)),
                });
            }
        }
        ds.truncate(200);
        return Some(ds);
    }
    None
}

/// **ST-1355 (VD-994)** — chủ bản ghi của literal đang mở tại `byte` khi con trỏ ở vị trí tên
/// trường (không phải sau `:` của giá trị); dùng chung cho completion và hover (`ST-1354`/`ST-1355`).
pub(super) fn chu_so_literal_ban_ghi(kq: &KetQua, byte: usize) -> Option<String> {
    let mode = if kq.uri.ends_with(".vish") {
        Mode::Command
    } else {
        Mode::Script
    };
    let lexed = lex(&kq.text, mode);
    let mut stack: Vec<usize> = Vec::new();
    for (i, t) in lexed.tokens.iter().enumerate() {
        if t.span.start >= byte {
            break;
        }
        if t.kind == Kind::Punct {
            if t.text == "{" {
                stack.push(i);
            } else if t.text == "}" {
                stack.pop();
            }
        }
    }
    let idx = *stack.last()?;
    let mut j = idx;
    let owner = loop {
        if j == 0 {
            return None;
        }
        j -= 1;
        let t = &lexed.tokens[j];
        if matches!(t.kind, Kind::Newline | Kind::Indent | Kind::Dedent) {
            continue;
        }
        if t.kind == Kind::Ident {
            break t.text.clone();
        }
        return None;
    };
    if !kq.truong.iter().any(|(k, _)| k == &owner) {
        return None;
    }
    // Vị trí giá trị trường (`x: ...`) ⇒ nhường luồng gợi ý thường; dấu phẩy mở lại tên trường.
    let mut in_value = false;
    let mut depth = 0i32;
    for t in lexed.tokens.iter().skip(idx + 1) {
        if t.span.start >= byte {
            break;
        }
        if t.kind == Kind::Punct {
            match t.text.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                "," if depth == 0 => in_value = false,
                ":" if depth == 0 => in_value = true,
                _ => {}
            }
        }
    }
    if in_value {
        return None;
    }
    Some(owner)
}

/// **ST-1354 (VD-993)** — completion trường bản ghi trong literal `Ten { ...` (vd `Diem { `
/// ⇒ `x`, `y` field kind 5). Nhận literal đang mở gần nhất và chỉ gợi ý khi con trỏ đang ở vị trí
/// tên trường (không sau dấu `:` của giá trị).
pub(super) fn goi_y_truong_lit(kq: &KetQua, byte: usize, tien_to: &str) -> Option<Vec<GoiY>> {
    let owner = chu_so_literal_ban_ghi(kq, byte)?;
    let mut ds: Vec<GoiY> = Vec::new();
    let mut da = std::collections::HashSet::new();
    for (k, g) in &kq.truong {
        if k == &owner && g.label.starts_with(tien_to) && da.insert(g.label.clone()) {
            ds.push(GoiY {
                label: g.label.clone(),
                kind: 5, // CompletionItemKind::Field
                detail: g.detail.clone(),
            });
        }
    }
    ds.truncate(200);
    (!ds.is_empty()).then_some(ds)
}

/// **ST-1355 (VD-994)** — hover trường bản ghi trong literal `Ten { ...` (vd `Diem { x: 1 }`
/// ⇒ `x: int` + `trường của Diem`) kể cả khi nhiều bản ghi cùng có trường `x`; chỉ tại vị trí tên
/// trường, theo 5 ngôn ngữ.
pub(super) fn hover_truong_literal(
    kq: &KetQua,
    start: usize,
    tu: &str,
    lang: Lang,
) -> Option<String> {
    let owner = chu_so_literal_ban_ghi(kq, start)?;
    let (_, g) = kq
        .truong
        .iter()
        .find(|(k, g)| k == &owner && g.label == tu)?;
    let than = g.detail.as_deref()?;
    let kieu = than.strip_prefix(&format!("{tu}: "))?;
    let mo_ta = match lang {
        Lang::Vi => format!("trường của `{owner}`"),
        Lang::En => format!("field of `{owner}`"),
        Lang::Ja => format!("`{owner}` のフィールド"),
        Lang::Zh => format!("`{owner}` 的字段"),
        Lang::Ko => format!("`{owner}`의 필드"),
    };
    Some(format!("**{tu}**: {kieu}\n\n{mo_ta}"))
}

/// **ST-1358 (VD-997)** — hover biến thể enum có trường trong lời gọi dựng `Mau.Cap(...)`:
/// code block `Mau.Cap(r: int, g: int, b: int)` + mô tả `biến thể của \`Mau\`` 5 ngôn ngữ.
pub(super) fn hover_bien_the_enum(
    kq: &KetQua,
    start: usize,
    tu: &str,
    lang: Lang,
) -> Option<String> {
    let truoc = kq.text[..start].trim_end().strip_suffix('.')?.trim_end();
    let i = truoc
        .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
        .map(|i| i + 1)
        .unwrap_or(0);
    let recv = &truoc[i..];
    if recv.is_empty() || kq.bien.iter().any(|(n, _)| n == recv) {
        return None;
    }
    let v = kq.hir.items.iter().find_map(|it| match it {
        HItem::Enum(e) if e.name == recv => e
            .variants
            .iter()
            .find(|v| v.name == tu && !v.fields.is_empty()),
        _ => None,
    })?;
    let fs: Vec<String> = v
        .fields
        .iter()
        .map(|f| format!("{}: {}", f.name, kq.types.show(&f.ty)))
        .collect();
    let mo_ta = match lang {
        Lang::Vi => format!("biến thể của `{recv}`"),
        Lang::En => format!("variant of `{recv}`"),
        Lang::Ja => format!("`{recv}` のバリアント"),
        Lang::Zh => format!("`{recv}` 的变体"),
        Lang::Ko => format!("`{recv}`의 변형"),
    };
    Some(format!(
        "```vis\n{}.{}({})\n```\n\n{mo_ta}",
        recv,
        v.name,
        fs.join(", ")
    ))
}
