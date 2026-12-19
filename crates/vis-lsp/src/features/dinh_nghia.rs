// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-269** — `textDocument/definition` (go-to-definition) cho LSP.
//!
//! Nguồn: HIR của tệp đang mở — item cấp tệp (fn/type/enum/alias/const/trait), tham số, trường,
//! biến thể enum, và binder của `let`/`var`/`for`/`if let`/`while let`/`match`. Trả **mảng**
//! `Location` (nhiều khai báo cùng tên ⇒ nhiều vị trí, sắp theo khoảng cách tới con trỏ, cap 20);
//! không tìm thấy ⇒ `result:null`.
//!
//! Vị trí dùng [`super::vi_tri::khoang`] (0-based UTF-16, tab = 1) trên văn bản **đã chuẩn hoá**
//! (`KetQua::text`), đúng quy ước completion/hover.

use vis_core::value::Value;
use vis_hir::hir::{HCond, HItem, HPat, HStmt, Hir};
use vis_syntax::{Kind, Mode, Span};

use super::bien_cap_hir::{spans_bien_cap_tep, sym_bien_cap_tep};
use super::jsonrpc::{m, phan_hoi, s};
use super::phan_tich::KetQua;
use super::vi_tri::khoang;

/// Một khai báo có thể nhảy tới.
#[derive(Clone)]
pub struct DinhNghia {
    pub ten: String,
    pub span: Span,
}

fn them(out: &mut Vec<DinhNghia>, ten: &str, span: Span) {
    if ten.is_empty() || span.start >= span.end {
        return;
    }
    out.push(DinhNghia {
        ten: ten.to_string(),
        span,
    });
}

/// Binder trong pattern (đệ quy tuple/list/record/ctor/or).
fn pat(p: &HPat, out: &mut Vec<DinhNghia>) {
    match p {
        HPat::Bind { name, span, .. } => them(out, name, *span),
        HPat::Tuple { items, .. } | HPat::List { items, .. } => {
            for x in items {
                pat(x, out);
            }
        }
        HPat::Ctor { args, .. } => {
            for x in args {
                pat(x, out);
            }
        }
        HPat::Record { fields, .. } => {
            for (_, x) in fields {
                if let Some(x) = x {
                    pat(x, out);
                }
            }
        }
        HPat::Or { alts, .. } => {
            for x in alts {
                pat(x, out);
            }
        }
        _ => {}
    }
}

fn cond(c: &HCond, out: &mut Vec<DinhNghia>) {
    if let HCond::Let { pat: p, .. } = c {
        pat(p, out);
    }
}

fn fn_decl(f: &vis_hir::HFn, out: &mut Vec<DinhNghia>) {
    them(out, &f.name, f.span);
    for p in &f.params {
        them(out, &p.name, p.span);
    }
    // Biến cục bộ nằm trong thân hàm, không ở `hir.stmts`.
    for st in &f.body {
        stmt(st, out);
    }
}

fn stmt(st: &HStmt, out: &mut Vec<DinhNghia>) {
    match st {
        HStmt::Let { pat: p, else_, .. } => {
            pat(p, out);
            if let Some(e) = else_ {
                for x in &e.body {
                    stmt(x, out);
                }
            }
        }
        HStmt::Var { name, span, .. } => them(out, name, *span),
        HStmt::If {
            cond: c,
            then,
            elifs,
            else_,
            ..
        } => {
            cond(c, out);
            for x in then {
                stmt(x, out);
            }
            for (c, b) in elifs {
                cond(c, out);
                for x in b {
                    stmt(x, out);
                }
            }
            if let Some(b) = else_ {
                for x in b {
                    stmt(x, out);
                }
            }
        }
        HStmt::For { pat: p, body, .. } => {
            pat(p, out);
            for x in body {
                stmt(x, out);
            }
        }
        HStmt::While { cond: c, body, .. } => {
            cond(c, out);
            for x in body {
                stmt(x, out);
            }
        }
        HStmt::Loop { body, .. } | HStmt::Scope { body, .. } | HStmt::Block { body, .. } => {
            for x in body {
                stmt(x, out);
            }
        }
        HStmt::Match { arms, .. } => {
            for a in arms {
                pat(&a.pat, out);
                for x in &a.body {
                    stmt(x, out);
                }
            }
        }
        _ => {}
    }
}

fn gom_cuc_bo_fn(f: &vis_hir::hir::HFn, out: &mut Vec<DinhNghia>) {
    for p in &f.params {
        them(out, &p.name, p.span);
    }
    for st in &f.body {
        stmt(st, out);
    }
}

/// **ST-399a (ADR-007)** — xác định phạm vi cục bộ của tên tại `byte`.
/// Nếu `ten` là tham số/binder cục bộ của hàm chứa `byte` (sau tên khai báo hàm),
/// trả `Some(fn_span)`.
pub(crate) fn pham_vi_cuc_bo(hir: &Hir, text: &str, ten: &str, byte: usize) -> Option<Span> {
    for it in &hir.items {
        let fs: Vec<&vis_hir::hir::HFn> = match it {
            HItem::Fn(f) => vec![f],
            HItem::Trait(t) => t.methods.iter().collect(),
            HItem::Impl(i) => i.methods.iter().collect(),
            _ => continue,
        };
        for f in fs {
            let sau_ten = thu_hep_ten(text, &f.name, f.span).end;
            if sau_ten <= byte && byte <= f.span.end {
                let mut ds = Vec::new();
                gom_cuc_bo_fn(f, &mut ds);
                if ds.iter().any(|d| d.ten == ten) {
                    return Some(Span::new(sau_ten, f.span.end));
                }
            }
        }
    }
    None
}

/// Tên có bị biến cục bộ cùng tên che khuất tại `span` trong bất kỳ hàm nào của `hir`?
pub(crate) fn bi_che_khuat_cuc_bo(hir: &Hir, text: &str, ten: &str, span: Span) -> bool {
    for it in &hir.items {
        let fs: Vec<&vis_hir::hir::HFn> = match it {
            HItem::Fn(f) => vec![f],
            HItem::Trait(t) => t.methods.iter().collect(),
            HItem::Impl(i) => i.methods.iter().collect(),
            _ => Vec::new(),
        };
        for f in fs {
            let sau_ten = thu_hep_ten(text, &f.name, f.span).end;
            if sau_ten <= span.start && span.end <= f.span.end {
                let mut ds = Vec::new();
                gom_cuc_bo_fn(f, &mut ds);
                if ds.iter().any(|d| d.ten == ten) {
                    return true;
                }
            }
        }
    }
    false
}

/// Gom mọi khai báo của một HIR (giữ thứ tự nguồn).
pub fn gom(hir: &Hir) -> Vec<DinhNghia> {
    let mut out = Vec::new();
    for it in &hir.items {
        match it {
            HItem::Fn(f) => fn_decl(f, &mut out),
            HItem::Rec(r) => {
                them(&mut out, &r.name, r.span);
                for f in &r.fields {
                    them(&mut out, &f.name, f.span);
                }
            }
            HItem::Enum(e) => {
                them(&mut out, &e.name, e.span);
                for v in &e.variants {
                    them(&mut out, &v.name, v.span);
                    for f in &v.fields {
                        them(&mut out, &f.name, f.span);
                    }
                }
            }
            HItem::Alias(a) => them(&mut out, &a.name, a.span),
            HItem::Const(c) => them(&mut out, &c.name, c.span),
            HItem::Trait(t) => {
                them(&mut out, &t.name, t.span);
                for me in &t.methods {
                    fn_decl(me, &mut out);
                }
            }
            HItem::Impl(i) => {
                for me in &i.methods {
                    fn_decl(me, &mut out);
                }
            }
            HItem::Extern(x) => {
                them(&mut out, &x.name, x.span);
                for p in &x.params {
                    them(&mut out, &p.name, p.span);
                }
            }
            HItem::Use(_) => {}
        }
    }
    for st in &hir.stmts {
        stmt(st, &mut out);
    }
    out
}

/// **ST-1257** — token tại `span` có phải truy cập thành viên sau `.`/`?.` (không phải biến
/// cục bộ trần)? Bỏ qua khoảng trắng ngay trước `.`; loại `..`/`..=` (range) vì có hai dấu chấm.
pub(crate) fn la_truy_cap_thanh_vien(text: &str, span: Span) -> bool {
    // **ST-1257 fix (review)**: chỉ xét phần cùng dòng; `trim_end()` toàn văn bản từng nuốt
    // cả newline khiến `# comment.` ở dòng trước làm biến trần dòng sau bị lọc nhầm.
    let dong = text[..span.start].rsplit('\n').next().unwrap_or("");
    let truoc = dong.trim_end_matches([' ', '\t', '\r']);
    match truoc.strip_suffix('.') {
        Some(s) => !s.ends_with('.'),
        None => false,
    }
}

/// Thu hẹp span khai báo về **đúng tên** (span HIR của `fn`/`type`/câu lệnh thường phủ cả khai
/// báo; LSP client sẽ chọn cả khối nếu trả span rộng). Tìm lần xuất hiện đầu tiên của tên như một
/// từ trọn vẹn trong span; không thấy ⇒ giữ span gốc.
pub(crate) fn thu_hep_ten(text: &str, ten: &str, span: Span) -> Span {
    let seg = &text[span.start..span.end];
    let mut start = 0;
    while let Some(i) = seg[start..].find(ten) {
        let a = start + i;
        let b = a + ten.len();
        let truoc = seg[..a].chars().next_back();
        let sau = seg[b..].chars().next();
        let ria = |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        if ria(truoc) && ria(sau) {
            return Span::new(span.start + a, span.start + b);
        }
        start = b;
    }
    span
}

/// Thu hẹp span khai báo về **đúng tên** (span HIR của `fn`/`type`/câu lệnh thường phủ cả khai
/// báo; LSP client sẽ chọn cả khối nếu trả span rộng). Tìm lần xuất hiện đầu tiên của tên như một
/// từ trọn vẹn trong span; không thấy ⇒ giữ span gốc.
fn thu_hep(text: &str, d: &DinhNghia) -> Span {
    thu_hep_ten(text, &d.ten, d.span)
}

fn vi_tri_trong_tep(
    text: &str,
    mode: Mode,
    ten: &str,
    fn_span: Option<Span>,
    hir: Option<&Hir>,
) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    let lexed = vis_syntax::lex(text, mode);
    for t in &lexed.tokens {
        if t.kind != Kind::Ident || t.text != ten {
            continue;
        }
        let sp = t.span;
        let ok = if let Some(fs) = fn_span {
            fs.start <= sp.start && sp.end <= fs.end && !la_truy_cap_thanh_vien(text, sp)
        } else if let Some(h) = hir {
            !bi_che_khuat_cuc_bo(h, text, ten, sp)
        } else {
            true
        };
        if ok {
            spans.push(sp);
            if spans.len() >= 200 {
                break;
            }
        }
    }
    spans
}

/// **ST-399a (ADR-007)** — references tôn trọng phạm vi cục bộ và tìm xuyên workspace.
pub fn tra_loi_references_ws(
    kq: &KetQua,
    uri: &str,
    byte: usize,
    mode: Mode,
    root: Option<&std::path::Path>,
    tai_lieu_mo: &[(String, String)],
    id: &Value,
) -> Vec<u8> {
    let (start, end) = super::goi_y::tu_tai(&kq.text, byte);
    if start == end {
        return phan_hoi(id, Value::list(Vec::new()));
    }
    let ten = &kq.text[start..end];
    let tok = Span::new(start, end);
    let sym_cap_tep = sym_bien_cap_tep(&kq.hir, &kq.text, ten, tok);
    let pham_vi = pham_vi_cuc_bo(&kq.hir, &kq.text, ten, byte);
    let mut locs: Vec<(String, usize, Value)> = Vec::new();
    let pos = |line: u32, character: u32| {
        m(vec![
            ("line", Value::Int(line as i64)),
            ("character", Value::Int(character as i64)),
        ])
    };
    let mut day = |u: &str, text: &str, spans: &[Span]| {
        for span in spans {
            let ((l0, c0), (l1, c1)) = khoang(text, *span);
            locs.push((
                u.to_string(),
                span.start,
                m(vec![
                    ("uri", s(u)),
                    (
                        "range",
                        m(vec![("start", pos(l0, c0)), ("end", pos(l1, c1))]),
                    ),
                ]),
            ));
        }
    };

    let spans_hien_tai = match sym_cap_tep {
        Some(sym) => spans_bien_cap_tep(&kq.hir, &kq.text, ten, sym),
        None => vi_tri_trong_tep(&kq.text, mode, ten, pham_vi, Some(&kq.hir)),
    };
    day(uri, &kq.text, &spans_hien_tai);

    if pham_vi.is_none() && sym_cap_tep.is_none() {
        let khac = super::workspace::thu_thap_van_ban_workspace(root, tai_lieu_mo, uri);
        for (u, text) in khac {
            let mode_khac = super::mode_cua(&u);
            let hir_khac = super::phan_tich::phan_tich(&text, mode_khac).hir;
            let spans = vi_tri_trong_tep(&text, mode_khac, ten, None, Some(&hir_khac));
            day(&u, &text, &spans);
        }
    }
    locs.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    locs.truncate(200);
    phan_hoi(
        id,
        Value::list(locs.into_iter().map(|(_, _, v)| v).collect()),
    )
}

pub fn tra_loi_definition(
    kq: &KetQua,
    uri: &str,
    byte: usize,
    root: Option<&std::path::Path>,
    mode: Mode,
    id: &Value,
) -> Vec<u8> {
    // **ST-1328 (VD-967)**: con trỏ trên đường dẫn module địa phương trong `use`/`from`
    // ⇒ nhảy tới tệp module (vị trí 0:0), dùng chung `document_link::lien_ket` (chỉ `file://`).
    for (sp, target) in super::document_link::lien_ket(&kq.text, uri, mode) {
        if target.starts_with("file://") && byte >= sp.start && byte <= sp.end {
            let pos = m(vec![("line", Value::Int(0)), ("character", Value::Int(0))]);
            return phan_hoi(
                id,
                Value::list(vec![m(vec![
                    ("uri", s(&target)),
                    ("range", m(vec![("start", pos.clone()), ("end", pos)])),
                ])]),
            );
        }
    }
    let (start, end) = super::goi_y::tu_tai(&kq.text, byte);
    if start == end {
        return phan_hoi(id, Value::none());
    }
    let ten = kq.text[start..end].to_string();
    // **ST-879**: con trỏ trên bí danh `from … use gốc as bí_danh` ⇒ nhảy tới khai báo gốc.
    let mut ten_tra = ten.clone();
    for it in &kq.hir.items {
        if let HItem::Use(u) = it {
            if u.mode == vis_hir::hir::UseMode::From && u.alias.as_deref() == Some(ten.as_str()) {
                if let Some(itm) = &u.item {
                    ten_tra = itm.clone();
                    break;
                }
            }
        }
    }
    // **ST-1356 (VD-995)**: nhãn trường trong literal `Ten { x: ... }` nhảy đúng trường của `Ten`
    // dù bản ghi khác cũng có trường cùng tên.
    if let Some(owner) = super::nhap_goi_y::chu_so_literal_ban_ghi(kq, start) {
        if let Some(span) = kq.hir.items.iter().find_map(|it| match it {
            HItem::Rec(r) if r.name == owner => {
                r.fields.iter().find(|f| f.name == ten).map(|f| f.span)
            }
            _ => None,
        }) {
            let sp = thu_hep_ten(&kq.text, &ten, span);
            let ((l0, c0), (l1, c1)) = khoang(&kq.text, sp);
            let pos = |line: u32, character: u32| {
                m(vec![
                    ("line", Value::Int(line as i64)),
                    ("character", Value::Int(character as i64)),
                ])
            };
            return phan_hoi(
                id,
                Value::list(vec![m(vec![
                    ("uri", s(uri)),
                    (
                        "range",
                        m(vec![("start", pos(l0, c0)), ("end", pos(l1, c1))]),
                    ),
                ])]),
            );
        }
    }
    // **ST-1359 (VD-998)**: `Mau.Cap(...)` nhảy đúng biến thể `Cap` của enum `Mau` dù enum khác
    // cũng có biến thể cùng tên.
    if let Some(truoc) = kq.text[..start].trim_end().strip_suffix('.') {
        let truoc = truoc.trim_end();
        let i = truoc
            .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
            .map(|i| i + 1)
            .unwrap_or(0);
        let recv = &truoc[i..];
        if !recv.is_empty() && !kq.bien.iter().any(|(n, _)| n == recv) {
            if let Some(span) = kq.hir.items.iter().find_map(|it| match it {
                HItem::Enum(e) if e.name == recv => {
                    e.variants.iter().find(|v| v.name == ten).map(|v| v.span)
                }
                _ => None,
            }) {
                let sp = thu_hep_ten(&kq.text, &ten, span);
                let ((l0, c0), (l1, c1)) = khoang(&kq.text, sp);
                let pos = |line: u32, character: u32| {
                    m(vec![
                        ("line", Value::Int(line as i64)),
                        ("character", Value::Int(character as i64)),
                    ])
                };
                return phan_hoi(
                    id,
                    Value::list(vec![m(vec![
                        ("uri", s(uri)),
                        (
                            "range",
                            m(vec![("start", pos(l0, c0)), ("end", pos(l1, c1))]),
                        ),
                    ])]),
                );
            }
        }
    }
    let mut ds: Vec<&DinhNghia> = kq.dinh_nghia.iter().filter(|d| d.ten == ten).collect();
    if ds.is_empty() {
        // **ST-826**: khai báo cấp tệp của module đã nạp — không cần quét cả workspace.
        let ngoai: Vec<_> = kq
            .dinh_nghia_ngoai
            .iter()
            .filter(|d| d.ten == ten_tra)
            .take(20)
            .collect();
        if !ngoai.is_empty() {
            let pos = |line: u32, character: u32| {
                m(vec![
                    ("line", Value::Int(line as i64)),
                    ("character", Value::Int(character as i64)),
                ])
            };
            let locs: Vec<Value> = ngoai
                .iter()
                .map(|d| {
                    let (l0, c0, l1, c1) = d.range;
                    m(vec![
                        ("uri", s(&d.uri)),
                        (
                            "range",
                            m(vec![("start", pos(l0, c0)), ("end", pos(l1, c1))]),
                        ),
                    ])
                })
                .collect();
            return phan_hoi(id, Value::list(locs));
        }
        return super::workspace::tra_loi_definition(root, &ten_tra, id);
    }
    // Gần con trỏ trước; cùng khoảng cách thì theo vị trí khai báo.
    ds.sort_by_key(|d| (d.span.start.abs_diff(start), d.span.start));
    ds.truncate(20);
    let pos = |line: u32, character: u32| {
        m(vec![
            ("line", Value::Int(line as i64)),
            ("character", Value::Int(character as i64)),
        ])
    };
    let locs: Vec<Value> = ds
        .iter()
        .map(|d| {
            let ((l0, c0), (l1, c1)) = khoang(&kq.text, thu_hep(&kq.text, d));
            m(vec![
                ("uri", s(uri)),
                (
                    "range",
                    m(vec![("start", pos(l0, c0)), ("end", pos(l1, c1))]),
                ),
            ])
        })
        .collect();
    phan_hoi(id, Value::list(locs))
}

/// **ST-282**: `textDocument/documentHighlight` — mọi token định danh trùng từ tại con trỏ trong
/// tệp (cùng lexer với rename nên bỏ chuỗi/chú thích), tối đa 200, `kind: 1` (Text).
pub fn tra_loi_highlights(kq: &KetQua, byte: usize, mode: vis_syntax::Mode, id: &Value) -> Vec<u8> {
    let (start, end) = super::goi_y::tu_tai(&kq.text, byte);
    if start == end {
        return phan_hoi(id, Value::list(Vec::new()));
    }
    let ten = &kq.text[start..end];
    let tok = Span::new(start, end);
    let spans: Vec<Span> = match sym_bien_cap_tep(&kq.hir, &kq.text, ten, tok) {
        Some(sym) => spans_bien_cap_tep(&kq.hir, &kq.text, ten, sym),
        None => {
            let pham_vi = pham_vi_cuc_bo(&kq.hir, &kq.text, ten, byte);
            let lexed = vis_syntax::lex(&kq.text, mode);
            lexed
                .tokens
                .iter()
                .filter_map(|t| {
                    if t.kind != vis_syntax::Kind::Ident || t.text != ten {
                        return None;
                    }
                    let ok = if let Some(fs) = pham_vi {
                        fs.start <= t.span.start
                            && t.span.end <= fs.end
                            && !la_truy_cap_thanh_vien(&kq.text, t.span)
                    } else {
                        !bi_che_khuat_cuc_bo(&kq.hir, &kq.text, ten, t.span)
                    };
                    ok.then_some(t.span)
                })
                .take(200)
                .collect()
        }
    };
    let pos = |line: u32, character: u32| {
        m(vec![
            ("line", Value::Int(line as i64)),
            ("character", Value::Int(character as i64)),
        ])
    };
    let mut locs: Vec<Value> = Vec::new();
    for sp in spans {
        let ((l0, c0), (l1, c1)) = khoang(&kq.text, sp);
        locs.push(m(vec![
            (
                "range",
                m(vec![("start", pos(l0, c0)), ("end", pos(l1, c1))]),
            ),
            ("kind", Value::Int(1)),
        ]));
        if locs.len() >= 200 {
            break;
        }
    }
    phan_hoi(id, Value::list(locs))
}
