// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-68 (VD-102 (3)(4))** — phân tích **một tệp** cho LSP + **vị trí UTF-16**.
//!
//! Đường phân tích giống `vis check`: lex → parse → lower → tyck, gộp **lex + parse + lower + tyck**
//! rồi sắp theo `(span.start, mã)`. **Giả định**: `text` trả về là `lexed.text` (đã **NFC** +
//! **CRLF→LF**), mọi `span` trỏ vào chuỗi đó — nên vị trí phải tính trên `lexed.text`, **không** trên
//! văn bản gốc.
//!
//! LSP: **0-based**, đơn vị **UTF-16 code unit**, **tab = 1 cột**. Hàm `modules::vi_tri` của CLI là
//! 1-based/scalar/tab=4 nên **không dùng** ở đây.

use super::thanh_vien::CacheThanhVien;
use vis_diag::Severity;
use vis_hir::{HItem, HPat, HStmt, Symbols, TypeTable};
use vis_syntax::{Diagnostic, Mode, Span};
use vis_types::{check, lower_into, LowerOptions};

/// Một chẩn đoán đã chuẩn hoá cho LSP.
pub struct ChanDoan {
    pub span: Span,
    pub ma: &'static str,
    /// 1 = Error, 2 = Warning (LSP `DiagnosticSeverity`).
    pub severity: u8,
    pub message: String,
    /// **ST-825**: tham số mẫu câu (`MsgId`) — giữ để quick-fix không phải bóc chuỗi Việt.
    /// **ST-835**: quick-fix `VS0402` bản CST đọc `msg_id` + `msg_args` để biết danh sách
    /// nhánh thiếu mà không phân tích câu tiếng Việt.
    pub msg_id: Option<vis_diag::MsgId>,
    pub msg_args: Vec<String>,
    /// **B5c (VD-764)**: gợi ý sửa có cấu trúc (nếu tầng kiểm sinh ra).
    pub suggestion: Option<Box<vis_syntax::Suggestion>>,
}

/// Một gợi ý (completion) hoặc mục tra cứu (hover).
#[derive(Clone)]
pub struct GoiY {
    pub label: String,
    /// Mã `CompletionItemKind` của LSP (3 function, 6 variable, 11 interface, 13 enum, 14 keyword,
    /// 21 constant, 22 struct, 25 type parameter).
    pub kind: u8,
    pub detail: Option<String>,
}

/// **VD-270**: một phương thức `impl`/`trait` cho hover.
#[derive(Clone)]
pub struct Phuong {
    /// Chủ sở hữu: kiểu đã `show` của `impl`, hoặc tên `trait`.
    pub chu: String,
    pub ten: String,
    /// Chữ ký đầy đủ: `fn lay(self) -> int?`.
    pub chu_ky: String,
    /// Span khai báo `fn` — nhận ra hover đúng tên khai báo (không đoán theo tên khi trùng).
    pub span: Span,
    /// Span khối `impl` chứa phương thức (`None` với phương thức `trait`) — suy chủ cho `self.m`.
    pub impl_span: Option<Span>,
}

/// **ST-826** — khai báo cấp tệp trong **module khác** (goto xuyên gói): tên, URI đích và
/// khoảng 0-based UTF-16 đã tính sẵn trên văn bản tệp đích.
#[derive(Clone)]
pub struct DinhNghiaNgoai {
    pub ten: String,
    pub uri: String,
    pub range: (u32, u32, u32, u32),
}

/// Kết quả: văn bản **đã chuẩn hoá** (mốc của span) + chẩn đoán **đã sắp** + dữ liệu hover/completion.
pub struct KetQua {
    pub text: String,
    pub ds: Vec<ChanDoan>,
    /// Item cấp tệp (fn/record/enum/alias/const/trait) — thứ tự khai.
    pub items: Vec<GoiY>,
    /// **ST-868 (VD-894)**: namespace module đã `use` trong tệp chính — `(alias, thành viên)` cho
    /// completion sau `alias.` (`use ./util as u` ⇒ `u.`; `from` không nằm ở đây).
    pub ns_goi_y: Vec<(String, Vec<GoiY>)>,
    /// Biến/tham số có kiểu suy ra: `(tên, kiểu đã `show`)`.
    pub bien: Vec<(String, String)>,
    /// **ST-100**: trường của `type` — `(tên kiểu, gợi ý)` để hover `p.x` / khai báo `x: int`.
    pub truong: Vec<(String, GoiY)>,
    /// **VD-270**: phương thức từ `impl`/`trait` để hover `p.m` / `self.m` / tên khai báo;
    /// khử trùng theo `(chủ sở hữu, tên, chữ ký)`, giữ thứ tự khai.
    pub phuong: Vec<Phuong>,
    /// **ST-269**: khai báo để `textDocument/definition` nhảy tới.
    pub dinh_nghia: Vec<super::dinh_nghia::DinhNghia>,
    /// **ST-826**: khai báo cấp tệp của module đã nạp (goto xuyên gói, kể cả khi không `rootUri`).
    pub dinh_nghia_ngoai: Vec<DinhNghiaNgoai>,
    /// **ST-270**: cây ký hiệu cho `textDocument/documentSymbol`.
    pub ky_hieu: Vec<super::ky_hieu::KyHieu>,
    /// **VD-270**: `test fn` cấp tệp cho `textDocument/codeLens` (thứ tự khai).
    pub test_fn: Vec<super::codelens::TestFn>,
    /// **VD-270**: gợi ý kiểu (`textDocument/inlayHint`) cho `let`/`var` không nhãn — đã sắp
    /// theo nguồn, cap 200.
    pub inlay: Vec<super::inlay_hint::Inlay>,
    /// **VD-270**: từ tại điểm dùng → khai báo bản ghi/enum (`textDocument/typeDefinition`).
    pub kieu: Vec<super::type_definition::NutKieu>,
    /// **VD-270**: token ngữ nghĩa toàn tệp (`textDocument/semanticTokens/full`) — 0-based
    /// UTF-16, đã sắp theo nguồn, không chồng lấn.
    pub sem: Vec<super::semantic_tokens::SemTok>,
    /// **ST-399a (ADR-007)** — HIR để phân tích phạm vi references/rename.
    pub hir: vis_hir::hir::Hir,
    /// **ST-1357 (VD-996)** — bảng kiểu để hiển thị kiểu trường biến thể enum trong signatureHelp.
    pub types: TypeTable,
    /// **ST-835** — kết thúc dòng thật của buffer (`"\r\n"` hoặc `"\n"`). `text` của
    /// `KetQua` đã chuẩn hoá CRLF→LF; quick-fix chèn mã cần giữ đúng EOL của tài liệu.
    pub eol: &'static str,
    /// **ST-364a (#66)**: URI + tay cầm cache `ThanhVien` do `AnalysisHost` sở hữu. Cho phép
    /// `ds_goi_y` dùng lại kết quả parse/lower với sentinel mà **không đổi chữ ký** hàm.
    pub(crate) uri: String,
    pub(crate) tv_cache: CacheThanhVien,
}

/// Chữ ký `fn` cho `detail`/hover: `fn add(a: int, b: int) -> int`.
pub(crate) fn chu_ky_fn(f: &vis_hir::HFn, tbl: &TypeTable) -> String {
    let ps: Vec<String> = f
        .params
        .iter()
        .map(|p| {
            // `self` trong `impl` chưa có kiểu cụ thể (tyck để `{error}`) ⇒ in gọn `self`, không
            // để `self: {error}` trong chữ ký gợi ý.
            if p.name == "self" && p.ty.is_error() {
                "self".to_string()
            } else {
                // **ST-1352 (VD-991)**: giữ `--tên` và `...rest: T` như nguồn; variadic hạ thành
                // `list[T]` trong HIR nên bỏ lớp list khi hiển thị.
                let mut s = String::new();
                if p.named {
                    s.push_str("--");
                }
                if p.variadic {
                    s.push_str("...");
                }
                s.push_str(&p.name);
                s.push_str(": ");
                let ty = if p.variadic {
                    match &p.ty {
                        vis_hir::Type::List(inner) => inner.as_ref(),
                        other => other,
                    }
                } else {
                    &p.ty
                };
                s.push_str(&tbl.show(ty));
                s
            }
        })
        .collect();
    let gen = if f.generics.is_empty() {
        String::new()
    } else {
        format!("[{}]", f.generics.join(", "))
    };
    // **ST-1346 (VD-985)**: giữ đúng loại khai báo trong detail/hover/signatureHelp.
    let dau = match f.kind {
        vis_hir::FnKind::Cmd => "cmd",
        vis_hir::FnKind::Test => "test fn",
        vis_hir::FnKind::Bench => "bench fn",
        _ if f.is_async => "async fn",
        _ => "fn",
    };
    format!(
        "{dau} {}{}({}) -> {}",
        f.name,
        gen,
        ps.join(", "),
        tbl.show(&f.ret)
    )
}

pub(crate) fn goi_y_item(it: &HItem, tbl: &TypeTable) -> Option<GoiY> {
    match it {
        HItem::Fn(f) => Some(GoiY {
            label: f.name.clone(),
            kind: 3,
            detail: Some(chu_ky_fn(f, tbl)),
        }),
        HItem::Rec(r) => Some(GoiY {
            label: r.name.clone(),
            kind: 22,
            detail: Some(format!("type {}", r.name)),
        }),
        HItem::Enum(e) => Some(GoiY {
            label: e.name.clone(),
            kind: 13,
            detail: Some(format!("enum {}", e.name)),
        }),
        HItem::Alias(a) => Some(GoiY {
            label: a.name.clone(),
            kind: 25,
            detail: Some(format!("type {}", a.name)),
        }),
        HItem::Const(c) => Some(GoiY {
            label: c.name.clone(),
            kind: 21,
            detail: Some(format!("const {}: {}", c.name, tbl.show(&c.ty))),
        }),
        HItem::Trait(t) => Some(GoiY {
            label: t.name.clone(),
            kind: 11,
            detail: Some(format!("trait {}", t.name)),
        }),
        HItem::Extern(x) => Some(GoiY {
            label: x.name.clone(),
            kind: 3,
            detail: Some(chu_ky_extern(x, tbl)),
        }),
        HItem::Impl(_) | HItem::Use(_) => None,
    }
}

/// Chữ ký `extern cmd`: `extern cmd git(sub: str, --oneline: bool, ...rest: str)`.
fn chu_ky_extern(x: &vis_hir::HSig, tbl: &TypeTable) -> String {
    let ps: Vec<String> = x
        .params
        .iter()
        .map(|p| {
            let mut s = String::new();
            if p.named {
                s.push_str("--");
            }
            if p.variadic {
                s.push_str("...");
            }
            s.push_str(&p.name);
            s.push_str(": ");
            // Tham số variadic hạ thành `list[T]`; chữ ký nguồn giữ `T` sau `...`.
            let ty = if p.variadic {
                match &p.ty {
                    vis_hir::Type::List(inner) => inner.as_ref(),
                    other => other,
                }
            } else {
                &p.ty
            };
            s.push_str(&tbl.show(ty));
            s
        })
        .collect();
    format!("extern cmd {}({})", x.name, ps.join(", "))
}

/// Làm phẳng `\n\r\t` thành `\\n`, `\\r`, `\\t` (cùng quy ước `main.rs::dong_chan_doan`).
fn lam_phang(m: &str) -> String {
    m.replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn them(ds: &mut Vec<ChanDoan>, d: &Diagnostic) {
    ds.push(ChanDoan {
        span: d.span,
        ma: d.code.short,
        severity: match d.code.severity {
            Severity::Error => 1,
            Severity::Warning => 2,
        },
        message: lam_phang(&d.message),
        msg_id: d.msg_id,
        msg_args: d.args.clone(),
        suggestion: d.suggestion.clone(),
    });
}

/// Phân tích một tệp (không module) — gộp chẩn đoán 4 tầng, sắp theo `(span.start, mã)`.
pub fn phan_tich(text: &str, mode: Mode) -> KetQua {
    let lexed = vis_syntax::lex(text, mode);
    let parsed = vis_syntax::parse_voi(&lexed.text, lexed.tokens.clone(), mode);
    let mut ds: Vec<ChanDoan> = Vec::new();
    for d in &lexed.diagnostics {
        them(&mut ds, d);
    }
    for d in &parsed.diagnostics {
        them(&mut ds, d);
    }
    let mut syms = Symbols::default();
    let mut tbl = TypeTable::new();
    let out = lower_into(
        &mut syms,
        &mut tbl,
        &parsed.cst,
        &lexed,
        LowerOptions::default(),
    );
    for d in &out.diagnostics {
        them(&mut ds, d);
    }
    let co = check(&out.hir, &syms, &tbl);
    for d in &co.diags {
        them(&mut ds, d);
    }
    ds.sort_by(|a, b| a.span.start.cmp(&b.span.start).then(a.ma.cmp(b.ma)));
    let items: Vec<GoiY> = out
        .hir
        .items
        .iter()
        .filter_map(|it| goi_y_item(it, &tbl))
        .collect();
    let mut bien: Vec<(String, String)> = Vec::new();
    for it in &out.hir.items {
        if let HItem::Fn(f) = it {
            for pr in &f.params {
                bien.push((pr.name.clone(), tbl.show(&pr.ty)));
            }
        }
    }
    for st in &out.hir.stmts {
        gom_bien(st, &tbl, &mut bien);
    }
    let truong = super::thanh_vien::gom(&out.hir, &syms, &tbl).truong;
    let phuong = gom_phuong(&out.hir, &tbl);
    let dinh_nghia = super::dinh_nghia::gom(&out.hir);
    let ky_hieu = super::ky_hieu::gom(&out.hir);
    let test_fn = super::codelens::gom(&out.hir);
    let inlay = super::inlay_hint::gom(&out.hir, &syms, &tbl, &lexed.text);
    let kieu = super::type_definition::gom(&out.hir, &syms, &tbl, &lexed.text);
    let sem = super::semantic_tokens::gom(&parsed.cst, &lexed.text);
    KetQua {
        text: lexed.text.clone(),
        ds,
        items,
        ns_goi_y: Vec::new(),
        bien,
        truong,
        phuong,
        dinh_nghia,
        dinh_nghia_ngoai: Vec::new(),
        ky_hieu,
        test_fn,
        inlay,
        kieu,
        sem,
        hir: out.hir,
        types: tbl,
        // `AnalysisHost::phan_tich` gắn URI thật + tay cầm cache của host. Giá trị đặt ở đây chỉ
        // để mọi đường gọi `phan_tich` trực tiếp vẫn có cache rỗng hợp lệ.
        uri: String::new(),
        tv_cache: CacheThanhVien::default(),
        eol: "\n",
    }
}

/// **VD-270**: gom phương thức của `impl` + `trait` (chữ ký đầy đủ + span khai báo) cho hover;
/// khử trùng theo `(chủ sở hữu, tên, chữ ký)` — hai `impl` trùng không nhân đôi, khác chủ vẫn giữ.
fn gom_phuong(hir: &vis_hir::Hir, tbl: &TypeTable) -> Vec<Phuong> {
    let mut out: Vec<Phuong> = Vec::new();
    for it in &hir.items {
        let (chu, ds, impl_span) = match it {
            HItem::Impl(imp) => (tbl.show(&imp.ty), &imp.methods, Some(imp.span)),
            HItem::Trait(t) => (t.name.clone(), &t.methods, None),
            _ => continue,
        };
        for f in ds {
            out.push(Phuong {
                chu: chu.clone(),
                ten: f.name.clone(),
                chu_ky: chu_ky_fn(f, tbl),
                span: f.span,
                impl_span,
            });
        }
    }
    let mut da = std::collections::HashSet::new();
    out.retain(|p| da.insert((p.chu.clone(), p.ten.clone(), p.chu_ky.clone())));
    out
}

fn ten_pat(pat: &HPat, ten: &mut Vec<String>) {
    match pat {
        HPat::Bind { name, .. } => ten.push(name.clone()),
        HPat::Tuple { items, .. } | HPat::List { items, .. } => {
            for p in items {
                ten_pat(p, ten);
            }
        }
        HPat::Ctor { args, .. } => {
            for p in args {
                ten_pat(p, ten);
            }
        }
        HPat::Record { fields, .. } => {
            for (_, p) in fields {
                if let Some(p) = p {
                    ten_pat(p, ten);
                }
            }
        }
        HPat::Or { alts, .. } => {
            for p in alts {
                ten_pat(p, ten);
            }
        }
        _ => {}
    }
}

/// Gom biến/tham số **có kiểu** từ HIR (syms của `let` là `PatBind` và không mang kiểu).
fn gom_bien(st: &HStmt, tbl: &TypeTable, out: &mut Vec<(String, String)>) {
    match st {
        HStmt::Let {
            pat, ty: Some(ty), ..
        } => {
            let mut ten = Vec::new();
            ten_pat(pat, &mut ten);
            for t in ten {
                out.push((t, tbl.show(ty)));
            }
        }
        HStmt::Var {
            name, ty: Some(ty), ..
        } => out.push((name.clone(), tbl.show(ty))),
        HStmt::If {
            then, elifs, else_, ..
        } => {
            for s in then {
                gom_bien(s, tbl, out);
            }
            for (_, b) in elifs {
                for s in b {
                    gom_bien(s, tbl, out);
                }
            }
            if let Some(b) = else_ {
                for s in b {
                    gom_bien(s, tbl, out);
                }
            }
        }
        HStmt::For { body, .. }
        | HStmt::While { body, .. }
        | HStmt::Loop { body, .. }
        | HStmt::Scope { body, .. }
        | HStmt::Block { body, .. } => {
            for s in body {
                gom_bien(s, tbl, out);
            }
        }
        HStmt::Match { arms, .. } => {
            for a in arms {
                for s in &a.body {
                    gom_bien(s, tbl, out);
                }
            }
        }
        _ => {}
    }
}
