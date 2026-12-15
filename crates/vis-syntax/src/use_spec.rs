// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-868 (VD-894)** — đọc đặc tả `use` / `from ... use` từ CST dùng chung cho loader,
//! lowering, doc, LSP, check và các harness test.
//!
//! Một hàm duy nhất diễn giải hình dạng CST do parser Module v2 sinh ra, thay vì mỗi nơi tự
//! quét chuỗi văn bản. Mọi `UseBinding` giữ `span` của **đúng mục con** để chẩn đoán gạch đúng.

use crate::cst::{Node, NodeKind};
use crate::lex::token::{Kind, Span, Token};

/// **ST-880d (ADR-033/VD-909)** — ba mức tầm nhìn của ViScript: `private` (mặc định),
/// `pub(pkg)` (cùng gói) và `pub` (công khai). Định nghĩa tại `vis-syntax` để `use_spec`,
/// `vis-fmt`, `vis-hir`, `vis-types` và `vis-lsp` dùng chung một kiểu; `vis_hir::symbols`
/// tái xuất đúng tên này.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Visibility {
    #[default]
    Private,
    Package,
    Public,
}

impl Visibility {
    /// `true` chỉ với `Public` (không bao gồm `pub(pkg)`).
    pub fn is_pub(self) -> bool {
        matches!(self, Visibility::Public)
    }

    /// `true` với `Public` hoặc `Package` (khác `Private`).
    pub fn khong_private(self) -> bool {
        !matches!(self, Visibility::Private)
    }
}

/// Kiểu `use`: ràng namespace mặc định (`use ./math`) hay nhập chọn lọc (`from ./math use abc`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UseMode {
    Namespace,
    From,
}

/// Một ràng buộc do `use`/`from ... use` sinh ra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseBinding {
    pub mode: UseMode,
    /// Đường dẫn module đã chuẩn hoá: `["std","math"]`, `[".","lib","db"]`, `["..","lib","auth"]`,
    /// `["pkg","http","router"]`.
    pub path: Vec<String>,
    /// Với [`UseMode::From`]: tên mục trong module đích; `None` với namespace.
    pub item: Option<String>,
    /// Bí danh `as`; `None` nếu không ghi.
    pub alias: Option<String>,
    /// Span của chính mục (gồm cả `as` nếu có).
    pub span: Span,
    /// **ST-880d (ADR-033)**: tầm nhìn của khai báo nhập — `Private` (use/from thường),
    /// `Package` (`pub(pkg) use/from`) hay `Public` (`pub use/from`).
    pub vis: Visibility,
}

impl UseBinding {
    /// Tên cục bộ được ràng buộc: bí danh, hoặc đoạn cuối đường dẫn (namespace), hoặc tên mục.
    pub fn local_name(&self) -> String {
        if let Some(a) = &self.alias {
            return a.clone();
        }
        match self.mode {
            UseMode::Namespace => self.path.last().cloned().unwrap_or_default(),
            UseMode::From => self.item.clone().unwrap_or_default(),
        }
    }
}

/// Chuẩn hoá một chuỗi đường dẫn `use`/`from` thành các đoạn, giữ dấu `"."`/`".."` ở đầu.
///
/// - `std/fs` → `["std","fs"]`, `pkg/web/router` → `["pkg","web","router"]`
/// - `./lib/db` → `[".","lib","db"]`
/// - `../lib/auth` → `["..","lib","auth"]`, `../../shared/cfg` → `["..","..","shared","cfg"]`
/// - tên thư mục có dấu chấm (`./v1.2/util`) giữ nguyên `v1.2` khi có `/`.
pub fn tach_duong_dan(raw: &str) -> Vec<String> {
    let raw: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    let mut out: Vec<String> = Vec::new();
    if raw.is_empty() {
        return out;
    }
    // Tiền tố cha `../` lặp.
    let mut rest = raw.as_str();
    if rest == ".." {
        out.push("..".into());
        return out;
    }
    while let Some(r) = rest.strip_prefix("../") {
        out.push("..".into());
        rest = r;
    }
    if rest.starts_with("./") {
        out.push(".".into());
        rest = &rest[2..];
    } else if rest == "." {
        out.push(".".into());
        return out;
    } else if let Some(r) = rest.strip_prefix('.') {
        // Tương đối `.util` (tương đương `./util`) — giữ cho tương thích; phần còn lại không
        // bao giờ tách theo `.` nữa.
        if !r.starts_with('.') && !r.starts_with('/') && !r.is_empty() {
            out.push(".".into());
            rest = r;
        }
    }
    if rest.is_empty() {
        return out;
    }
    for s in rest.split('/').filter(|s| !s.is_empty()) {
        out.push(s.to_string());
    }
    out
}

/// Gộp tiền tố nhóm (`use ./lib: db`) với đường dẫn mục con (`db`) thành đường đầy đủ.
pub fn ghep_duong_dan(prefix: &[String], suffix_raw: &str) -> Vec<String> {
    let mut out = prefix.to_vec();
    for s in tach_duong_dan(suffix_raw) {
        if s == "." || s == ".." {
            continue;
        }
        out.push(s);
    }
    out
}

/// **ST-880d (ADR-033)**: đọc tầm nhìn từ modifier đầu node `pub` / `pub(pkg)` / không có.
/// `pkg` và `test` giữ là định danh theo ngữ cảnh (không thêm từ khoá cứng).
pub fn visibility_cua_node(n: &Node, toks: &[Token]) -> Visibility {
    let ds: Vec<&Token> = n
        .tokens(toks)
        .filter(|t| !matches!(t.kind, Kind::Comment | Kind::DocComment))
        .collect();
    for (i, t) in ds.iter().enumerate() {
        if t.kind == Kind::Kw && t.text == "pub" {
            let co_ngoac = ds.get(i + 1).is_some_and(|x| x.is_punct("("));
            if co_ngoac {
                let la_pkg = ds
                    .get(i + 2)
                    .is_some_and(|x| x.kind == Kind::Ident && x.text == "pkg");
                if la_pkg {
                    return Visibility::Package;
                }
            }
            return Visibility::Public;
        }
    }
    Visibility::Private
}

fn alias_cua(item: &Node, toks: &[Token]) -> Option<String> {
    // Chỉ xét token **sau** `DottedPath` để tên đường dẫn chứa đoạn `as` không bị hiểu nhầm.
    let sau = item.child(NodeKind::DottedPath)?.span.end;
    let mut it = item.tokens(toks).skip_while(|t| t.span.start < sau);
    while let Some(t) = it.next() {
        if t.kind == Kind::Ident && t.text == "as" {
            return it.find(|x| x.kind == Kind::Ident).map(|x| x.text.clone());
        }
    }
    None
}

/// Trích toàn bộ ràng buộc `use` / `from ... use` trong cây CST `root`.
pub fn doc_use(root: &Node, toks: &[Token], text: &str) -> Vec<UseBinding> {
    let mut out = Vec::new();
    for n in root.children() {
        out.extend(doc_use_node(n, toks, text));
    }
    out
}

/// Trích ràng buộc từ **một** node `UseDecl`/`FromUseDecl` (hoặc bỏ qua node khác).
pub fn doc_use_node(n: &Node, toks: &[Token], text: &str) -> Vec<UseBinding> {
    let mut out = Vec::new();
    let vis = visibility_cua_node(n, toks);
    match n.kind {
        NodeKind::UseDecl => {
            let prefix_node = n.child(NodeKind::DottedPath);
            let prefix = prefix_node
                .map(|p| tach_duong_dan(text.get(p.span.start..p.span.end).unwrap_or("")))
                .unwrap_or_default();
            let nhom = prefix_node.is_some();
            for item in n.children().filter(|c| c.kind == NodeKind::UseItem) {
                let Some(dp) = item.child(NodeKind::DottedPath) else {
                    continue;
                };
                let raw = text.get(dp.span.start..dp.span.end).unwrap_or("");
                let path = if nhom {
                    ghep_duong_dan(&prefix, raw)
                } else {
                    tach_duong_dan(raw)
                };
                out.push(UseBinding {
                    mode: UseMode::Namespace,
                    path,
                    item: None,
                    alias: alias_cua(item, toks),
                    span: item.span,
                    vis,
                });
            }
        }
        NodeKind::FromUseDecl => {
            let Some(mp) = n.child(NodeKind::DottedPath) else {
                return out;
            };
            let path = tach_duong_dan(text.get(mp.span.start..mp.span.end).unwrap_or(""));
            for item in n.children().filter(|c| c.kind == NodeKind::UseItem) {
                let Some(dp) = item.child(NodeKind::DottedPath) else {
                    continue;
                };
                let ten = text
                    .get(dp.span.start..dp.span.end)
                    .unwrap_or("")
                    .trim()
                    .to_string();
                out.push(UseBinding {
                    mode: UseMode::From,
                    path: path.clone(),
                    item: Some(ten),
                    alias: alias_cua(item, toks),
                    span: item.span,
                    vis,
                });
            }
        }
        _ => {}
    }
    out
}

/// Danh sách module `std/<m>` đã ràng buộc qua `use` hoặc `from` trong tệp.
pub fn std_mods(root: &Node, toks: &[Token], text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for b in doc_use(root, toks, text) {
        if b.path.first().map(String::as_str) == Some("std") {
            if let Some(m) = b.path.get(1) {
                if !out.contains(m) {
                    out.push(m.clone());
                }
            }
        }
    }
    out
}
