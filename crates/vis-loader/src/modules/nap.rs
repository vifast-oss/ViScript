// SPDX-License-Identifier: MIT OR Apache-2.0
//! Bộ nạp **đệ quy** (hậu duyệt DFS) và hạ HIR hợp nhất — phần lõi của [`super`].

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use vis_diag::{MODULE_CODES, NAME_CODES, SYNTAX_CODES};
use vis_hir::symbols::Visibility;
use vis_hir::{HExpr, HItem, HStmt, Hir, ModInfo, Symbols, Type, TypeTable};
use vis_syntax::{Diagnostic, Mode, Span};
use vis_types::{
    check, lower_into, FromImport, ImportTarget, LowerOptions, ModExports, NamePolicy, NsImport,
    TraitSig,
};

use crate::lock_meta::doc_khoa_cua;

use super::duong_dan::{
    chon_tep_pkg, chua_cai, chuan_hoa, co_khoa_hop_le, doc_tep_goi, rel_cua, span_cua, tach_pkg,
    tim_goc_du_an, tim_goc_khoa, ung_vien, vi_tri,
};
use super::kieu::{FileUnit, LoadError, Loaded};
use super::state::LoadState;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mau {
    DangTham,
    Xong,
}

enum DichUse {
    Std(String),
    Mod(PathBuf, String),
}

struct Nap<'a> {
    mode: Mode,
    main: PathBuf,
    main_dir: PathBuf,
    /// **ST-391b (VD-447 §2 / ADR-001)**: thư mục chứa `vis.lock` — có thể là cha của `main_dir`.
    /// Bằng `main_dir` khi lock nằm ngay tại gốc nạp (tương thích ngược v1.0).
    goc_khoa: PathBuf,
    /// **ST-868 (VD-894)**: gốc dự án cho biên `use ../` — chặn thoát gốc/symlink (`VS0701`).
    goc_du_an: PathBuf,
    symbols: Symbols,
    types: TypeTable,
    files: Vec<FileUnit>,
    items: Vec<HItem>,
    item_rel: Vec<String>,
    stmts: Vec<HStmt>,
    span: Span,
    mod_cua_rel: BTreeMap<String, u16>,
    diags: Vec<(String, Diagnostic)>,
    deps: Vec<(String, Vec<String>)>,
    mau: BTreeMap<String, Mau>,
    pub_types: BTreeMap<String, Vec<(String, Type)>>,
    /// **ST-872**: tên newtype xuất của từng tệp (kèm trong `ModExports`).
    pub_newtypes: BTreeMap<String, Vec<String>>,
    /// **ST-57 (VD-98 (1))**: `trait` `pub` của từng tệp — để tệp `use` nó kiểm `impl`/siêu trait.
    pub_traits: BTreeMap<String, Vec<TraitSig>>,
    /// **ST-872b (VD-896)**: tên item xuất → ký hiệu gốc (gồm re-export `pub from`).
    pub_items: BTreeMap<String, Vec<(String, u32)>>,
    /// **ST-872b (VD-896)**: sub-namespace `pub use` → đích.
    pub_ns: BTreeMap<String, Vec<(String, ImportTarget)>>,
    cho_ngoai: bool,
    /// **ST-80**: văn bản tệp chính từ buffer LSP (`None` ⇒ đọc đĩa).
    main_text: Option<String>,
    /// **ST-114a**: chỉ số tệp kế tiếp trong đơn vị nạp (chính = 0, module theo `use`).
    file_id: u16,
    /// **ST-114b**: bảng `file_id → rel` theo đúng thứ tự cấp ở [`Nap::tham`].
    file_rel: Vec<String>,
    /// **ST-317c**: trạng thái nạp (overlay + cache) **tiêm từ ngoài** — không dùng `thread_local`.
    trang_thai: &'a mut LoadState,
    /// **ST-869 (VD-894)**: đang nạp cho `vis test` — cho phép module cục bộ thấy `pub(test)`.
    cho_pub_test: bool,
}

impl Nap<'_> {
    fn bao(&mut self, rel: &str, code: &'static vis_diag::Code, msg: String, span: Span) {
        let text = self
            .files
            .iter()
            .find(|f| f.rel == rel)
            .map(|f| f.text.clone())
            .or_else(|| {
                if rel == rel_cua(&self.main_dir, &self.goc_khoa, &self.main) {
                    std::fs::read_to_string(&self.main).ok()
                } else {
                    None
                }
            })
            .unwrap_or_default();
        // ST-240 (#178): span trỏ vào văn bản đã chuẩn hoá CRLF→LF.
        let norm = vis_syntax::lex::normalize_source(&text);
        let (line, col) = vi_tri(&norm, span);
        self.diags.push((
            rel.to_string(),
            Diagnostic {
                code,
                message: msg,
                span,
                line,
                col,
                suggestion: None,
                msg_id: None,
                args: Vec::new(),
            },
        ));
    }

    /// **ST-872b (VD-896)**: tra item xuất của module `mid` (ưu tiên bảng xuất, fallback ký hiệu).
    fn item_xuat_cua_mod(&self, mid: u16, item: &str) -> Option<(u32, Visibility)> {
        let rel = self
            .mod_cua_rel
            .iter()
            .find(|(_, id)| **id == mid)
            .map(|(r, _)| r.clone())?;
        let sym = self
            .pub_items
            .get(&rel)
            .and_then(|v| v.iter().find(|(n, _)| n == item).map(|(_, s)| *s))
            .or_else(|| self.symbols.find_in_mod(mid, item))?;
        Some((sym, self.symbols.visibility_of(sym as usize)))
    }

    /// **ST-71 (VD-101 (5))**: `use pkg.<tên>[.<module>]` — đọc `vis.lock` + chọn tệp trong gói.
    fn giai_pkg(&self, seg: &[String]) -> Result<PathBuf, (&'static vis_diag::Code, String)> {
        let Some(ten) = seg.get(1).filter(|s| !s.is_empty()) else {
            return Err((
                &MODULE_CODES[5],
                "`use pkg/<tên>` thiếu tên gói".to_string(),
            ));
        };
        // **ST-391b (VD-447 §2 / ADR-001)**: `goc_khoa` đã được `tim_goc_khoa` xác định —
        // bằng `main_dir` nếu lock nằm ngay đó (đồng nhất từng byte với v1.0).
        if !co_khoa_hop_le(&self.goc_khoa) {
            return Err((&MODULE_CODES[5], chua_cai(ten)));
        }
        let khoa = doc_khoa_cua(&self.goc_khoa).map_err(|e| (&MODULE_CODES[5], e))?;
        let Some(goi) = khoa.iter().find(|g| &g.name == ten) else {
            return Err((&MODULE_CODES[5], chua_cai(ten)));
        };
        let relpath = chon_tep_pkg(goi, &seg[2..]).map_err(|e| (&MODULE_CODES[5], e))?;
        Ok(self
            .goc_khoa
            .join(".vis")
            .join("pkg")
            .join(&goi.name)
            .join(&goi.version)
            .join(relpath))
    }

    /// **ST-868 (VD-894)** — đích của một `use`/`from` sau khi giải đường dẫn.
    fn giai_use_moi(
        &self,
        path: &[String],
        tu_dir: &Path,
    ) -> Result<DichUse, (&'static vis_diag::Code, String)> {
        let dau = path.first().map(String::as_str).unwrap_or("");
        if dau == "std" {
            let m2 = path.get(1).cloned().unwrap_or_default();
            return Ok(DichUse::Std(m2));
        }
        if dau == "pkg" {
            let p = self.giai_pkg(path)?;
            return Ok(DichUse::Mod(
                p.clone(),
                rel_cua(&self.main_dir, &self.goc_khoa, &p),
            ));
        }
        let mut ten_parts: Vec<&str> = Vec::new();
        for s in path {
            match s.as_str() {
                "." => {}
                ".." => ten_parts.push(".."),
                other => ten_parts.push(other),
            }
        }
        if ten_parts.is_empty() {
            return Err((&MODULE_CODES[0], "đường dẫn module rỗng".to_string()));
        }
        let ten = ten_parts.join("/");
        let base = chuan_hoa(tu_dir);
        // Kiểm biên **lexical** trước khi chạm đĩa (bắt `../../../../etc/passwd` kể cả khi
        // tệp không tồn tại ⇒ vẫn là VS07001 biên dự án).
        let root = chuan_hoa(&self.goc_du_an);
        let mut norm = base.clone();
        for comp in Path::new(&ten).components() {
            match comp {
                Component::CurDir => {}
                Component::ParentDir => {
                    norm.pop();
                }
                Component::Normal(x) => norm.push(x),
                _ => {}
            }
        }
        if !norm.starts_with(&root) {
            return Err((
                &MODULE_CODES[0],
                format!("đường dẫn module `{ten}` thoát khỏi gốc dự án — bị chặn (VS0701)"),
            ));
        }
        for c in ung_vien(&base, &ten, self.mode) {
            if c.is_file() {
                let can = chuan_hoa(&c);
                if !can.starts_with(&root) {
                    return Err((
                        &MODULE_CODES[0],
                        format!(
                            "module `{ten}` là symlink thoát khỏi gốc dự án — bị chặn (VS0701)"
                        ),
                    ));
                }
                let r = rel_cua(&self.main_dir, &self.goc_khoa, &c);
                return Ok(DichUse::Mod(c, r));
            }
        }
        Err((
            &MODULE_CODES[0],
            format!("không thấy tệp module `{ten}` (đã thử .vis/.vish)"),
        ))
    }

    fn tham(&mut self, path: &Path) {
        let path = chuan_hoa(path);
        let rel = rel_cua(&self.main_dir, &self.goc_khoa, &path);
        if self.mau.contains_key(&rel) {
            return;
        }
        let text = match tach_pkg(&self.goc_khoa, &path) {
            // **ST-71**: tệp gói — đọc **nội dung đã chuẩn hoá** rồi so `file_sha` với lock.
            Some((ten, ver, relpath)) => match doc_tep_goi(&self.goc_khoa, &ten, &ver, &relpath) {
                Ok(t) => t,
                Err((ma, msg)) => {
                    self.bao(&rel, ma, msg, Span::new(0, 0));
                    self.mau.insert(rel, Mau::Xong);
                    return;
                }
            },
            None => match match (&self.main_text, path == self.main) {
                (Some(t), true) => Ok(t.clone()),
                // **ST-100**: tệp phụ đọc qua cache (mtime+size); tệp chính luôn đọc theo buffer/đĩa.
                _ => self.trang_thai.doc_tep_phu(&path),
            } {
                Ok(t) => t,
                Err(e) => {
                    self.diags.push((
                        rel.clone(),
                        Diagnostic {
                            code: &MODULE_CODES[0],
                            message: format!("không đọc được tệp: {e}"),
                            span: Span::new(0, 0),
                            line: 1,
                            col: 1,
                            suggestion: None,
                            msg_id: None,
                            args: Vec::new(),
                        },
                    ));
                    return;
                }
            },
        };
        // **ST-868 (VD-894)**: chế độ parse theo **đuôi của chính tệp** — `.vish` là Command,
        // `.vis` là Script (trước đây module `.vis` nhập từ `.vish` bị parse nhầm Command);
        // tệp không đuôi (stdin ảo `-`) giữ chế độ tệp chính.
        let mode = match path.extension().and_then(|x| x.to_str()) {
            Some("vish") => Mode::Command,
            Some("vis") => Mode::Script,
            _ => self.mode,
        };
        // **ST-114a**: cấp chỉ số tệp theo **thứ tự nạp** (chính 0, module theo `use`).
        let file_id = self.file_id;
        self.file_id += 1;
        self.file_rel.push(rel.clone());
        let parsed = vis_syntax::parse_file(&text, mode, file_id);
        let lexed = vis_syntax::lex_file(&text, mode, file_id);
        if !parsed.diagnostics.is_empty() {
            for d in &parsed.diagnostics {
                self.diags.push((rel.clone(), d.clone()));
            }
            self.mau.insert(rel, Mau::Xong);
            return;
        }
        let mod_id = match self.mod_cua_rel.get(&rel) {
            Some(id) => *id,
            None => {
                let id = self.symbols.add_mod(ModInfo {
                    name: path
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default(),
                    path: rel.clone(),
                });
                self.mod_cua_rel.insert(rel.clone(), id);
                id
            }
        };
        self.mau.insert(rel.clone(), Mau::DangTham);
        // 1) Giải `use`/`from ... use` từ CST bằng bộ đọc Module v2 dùng chung.
        // **ST-868 (VD-894)**: `.vish` (Mode::Command) giữ CST lệnh thô; vùng khai báo đầu tệp
        // được parse lại bằng Mode::Script (như `ha_tien_to_khai`) để đọc đủ `use`/`from`.
        let norm_text = vis_syntax::lex::normalize_source(&text);
        let binds = if mode == Mode::Command {
            let mut end = 0usize;
            let mut da_gap = false;
            for n in parsed.cst.root.children() {
                match n.kind {
                    vis_syntax::NodeKind::CmdKhai => {
                        end = end.max(n.span.end);
                        da_gap = true;
                    }
                    _ if !da_gap => {}
                    _ => break,
                }
            }
            let prefix = norm_text.get(..end.min(norm_text.len())).unwrap_or("");
            let po = vis_syntax::parse_file(prefix, Mode::Script, file_id);
            vis_syntax::use_spec::doc_use(&po.cst.root, &po.cst.tokens, &po.text)
        } else {
            vis_syntax::use_spec::doc_use(&parsed.cst.root, &parsed.cst.tokens, &norm_text)
        };
        let tu_dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| self.main_dir.clone());
        let mut dichs: Vec<Option<DichUse>> = Vec::with_capacity(binds.len());
        let mut con: Vec<String> = Vec::new();
        for b in &binds {
            let dich = match self.giai_use_moi(&b.path, &tu_dir) {
                Ok(DichUse::Std(m2)) => {
                    if vis_hir::stdlib::module_ho_tro(&m2) {
                        Some(DichUse::Std(m2))
                    } else if vis_hir::stdlib::MODULES_HOAN.contains(&m2.as_str()) {
                        self.bao(
                            &rel,
                            &MODULE_CODES[4],
                            format!("`std.{m2}` chưa hỗ trợ (VS1b)"),
                            b.span,
                        );
                        None
                    } else {
                        self.bao(
                            &rel,
                            &MODULE_CODES[4],
                            format!(
                                "không có module `std.{m2}` (có: {})",
                                vis_hir::stdlib::MODULES.join("/")
                            ),
                            b.span,
                        );
                        None
                    }
                }
                Ok(d) => {
                    if let DichUse::Mod(p, d_rel) = &d {
                        if d_rel == &rel || self.mau.get(d_rel) == Some(&Mau::DangTham) {
                            self.bao(
                                &rel,
                                &MODULE_CODES[1],
                                format!("vòng phụ thuộc: `{rel}` → `{d_rel}`"),
                                b.span,
                            );
                            None
                        } else {
                            if !con.contains(d_rel) {
                                con.push(d_rel.clone());
                            }
                            if self.mau.get(d_rel) != Some(&Mau::Xong) {
                                self.tham(p);
                            }
                            Some(DichUse::Mod(p.clone(), d_rel.clone()))
                        }
                    } else {
                        Some(d)
                    }
                }
                Err((code, msg)) => {
                    self.bao(&rel, code, msg, b.span);
                    None
                }
            };
            dichs.push(dich);
        }
        self.deps.push((rel.clone(), con.clone()));
        // 2b) Dựng bảng namespace / from-use + kiểm visibility & trùng.
        let mut ns_imports: Vec<NsImport> = Vec::new();
        let mut from_imports: Vec<FromImport> = Vec::new();
        let mut std_mods: Vec<String> = Vec::new();
        let mut ns_ten: Vec<(String, Span)> = Vec::new();
        let mut ns_dich: Vec<(String, Span)> = Vec::new();
        // **ST-872b (VD-896)**: metadata re-export của tệp hiện tại (`pub use` / `pub from`).
        let mut them_types: Vec<(String, Type)> = Vec::new();
        let mut them_traits: Vec<TraitSig> = Vec::new();
        let mut them_newtypes: Vec<String> = Vec::new();
        let mut them_items: Vec<(String, u32)> = Vec::new();
        let mut them_ns: Vec<(String, ImportTarget)> = Vec::new();
        for (b, dich) in binds.iter().zip(dichs.iter()) {
            let Some(dich) = dich else { continue };
            let from_pkg = b.path.first().map(String::as_str) == Some("pkg");
            let target_rel = match dich {
                DichUse::Mod(_, r) => Some(r.clone()),
                _ => None,
            };
            let target = match dich {
                DichUse::Std(m) => ImportTarget::Std(m.clone()),
                DichUse::Mod(_, r) => match self.mod_cua_rel.get(r).copied() {
                    Some(id) => ImportTarget::Mod(id),
                    None => continue,
                },
            };
            match b.mode {
                vis_syntax::use_spec::UseMode::Namespace => {
                    let alias = b.local_name();
                    if let Some((_, prev)) = ns_ten.iter().find(|(n, _)| n == &alias) {
                        let _ = prev;
                        self.bao(
                            &rel,
                            &MODULE_CODES[2],
                            format!(
                                "trùng namespace `{alias}` — dùng `as`: `use ... as {alias}_2`"
                            ),
                            b.span,
                        );
                        continue;
                    }
                    let key = match dich {
                        DichUse::Std(m) => format!("std:{m}"),
                        DichUse::Mod(_, r) => r.clone(),
                    };
                    if ns_dich.iter().any(|(k, _)| k == &key) {
                        self.bao(
                            &rel,
                            &MODULE_CODES[2],
                            "module đã được ràng namespace ở câu `use` trước — dùng một lần hoặc `as`"
                                .to_string(),
                            b.span,
                        );
                        continue;
                    }
                    ns_ten.push((alias.clone(), b.span));
                    ns_dich.push((key, b.span));
                    if let ImportTarget::Std(m) = &target {
                        if !std_mods.contains(m) {
                            std_mods.push(m.clone());
                        }
                    }
                    if b.is_pub {
                        them_ns.push((alias.clone(), target.clone()));
                    }
                    ns_imports.push(NsImport {
                        alias,
                        target,
                        from_pkg,
                        is_pub: b.is_pub,
                    });
                }
                vis_syntax::use_spec::UseMode::From => {
                    let item = b.item.clone().unwrap_or_default();
                    let local = b.alias.clone().unwrap_or_else(|| item.clone());
                    match &target {
                        ImportTarget::Std(m) => {
                            let full = format!("{m}.{item}");
                            let hop_le = vis_hir::stdlib::la_std(&full)
                                || vis_hir::stdlib::hoan(&full)
                                || (m == "sqlite"
                                    && matches!(item.as_str(), "SqlValue" | "RowSet"));
                            if !hop_le {
                                self.bao(
                                    &rel,
                                    &NAME_CODES[0],
                                    format!("module `std.{m}` không có mục `{item}`"),
                                    b.span,
                                );
                            }
                        }
                        ImportTarget::Mod(mid) => {
                            let xuat = self.item_xuat_cua_mod(*mid, &item);
                            let sym = xuat.map(|(s, _)| s);
                            let vis = xuat.map(|(_, v)| v);
                            let file_co_test = parsed.cst.root.children().any(|n| {
                                matches!(
                                    n.kind,
                                    vis_syntax::NodeKind::TestDecl
                                        | vis_syntax::NodeKind::BenchDecl
                                )
                            });
                            let ok = if b.is_pub {
                                matches!(vis, Some(Visibility::Public))
                            } else {
                                match vis {
                                    Some(vis) if vis.is_pub() => true,
                                    Some(vis_hir::symbols::Visibility::TestOnly) => {
                                        !from_pkg && (self.cho_pub_test || file_co_test)
                                    }
                                    _ => false,
                                }
                            };
                            if !ok {
                                let msg = if b.is_pub {
                                    match vis {
                                        Some(vis_hir::symbols::Visibility::TestOnly) => format!(
                                            "`pub from` chỉ re-export mục `pub` — `{item}` là `pub(test)`, không lộ ra facade"
                                        ),
                                        Some(_) => format!(
                                            "`pub from` chỉ re-export mục `pub` — `{item}` không phải `pub` của module đích"
                                        ),
                                        None => format!(
                                            "`pub from` không tìm thấy mục `{item}` trong module đích"
                                        ),
                                    }
                                } else {
                                    match vis {
                                        Some(vis_hir::symbols::Visibility::TestOnly) => format!(
                                            "mục `{item}` là `pub(test)` — chỉ dùng trong `test fn`/`vis test` cục bộ, không thấy ở mã sản phẩm"
                                        ),
                                        Some(_) => format!(
                                            "mục `{item}` trong module đích không `pub` — không nhập được bằng `from`"
                                        ),
                                        None => format!("module đích không có mục `{item}`"),
                                    }
                                };
                                self.bao(&rel, &NAME_CODES[0], msg, b.span);
                            }
                            if b.is_pub && ok {
                                let local = b.alias.clone().unwrap_or_else(|| item.clone());
                                if let Some(sym) = sym {
                                    them_items.push((local.clone(), sym));
                                }
                                if let Some(dr) = &target_rel {
                                    if let Some((_, t)) = self
                                        .pub_types
                                        .get(dr)
                                        .and_then(|v| v.iter().find(|(n, _)| n == &item))
                                    {
                                        them_types.push((local.clone(), t.clone()));
                                        if self
                                            .pub_newtypes
                                            .get(dr)
                                            .is_some_and(|v| v.iter().any(|n| n == &item))
                                        {
                                            them_newtypes.push(local.clone());
                                        }
                                    }
                                    if let Some(tr) = self
                                        .pub_traits
                                        .get(dr)
                                        .and_then(|v| v.iter().find(|t| t.name == item))
                                    {
                                        let mut tr2 = tr.clone();
                                        tr2.name = local;
                                        tr2.test_only = false;
                                        tr2.from_pkg = false;
                                        them_traits.push(tr2);
                                    }
                                }
                            }
                        }
                    }
                    from_imports.push(FromImport {
                        local,
                        item,
                        target,
                        from_pkg,
                        is_pub: b.is_pub,
                        span: b.span,
                    });
                }
            }
        }
        // **ST-872b (VD-896)**: cấp bảng xuất của **mọi** module đã nạp để tầng hạ đi được
        // chuỗi sub-namespace `pub use` nhiều tầng (`a.b.c.Item`) không cần vòng lặp lại loader.
        let mut exports: Vec<ModExports> = Vec::new();
        for (r, id) in &self.mod_cua_rel {
            if r == &rel {
                continue;
            }
            exports.push(ModExports {
                mod_id: *id,
                types: self.pub_types.get(r).cloned().unwrap_or_default(),
                traits: self.pub_traits.get(r).cloned().unwrap_or_default(),
                newtypes: self.pub_newtypes.get(r).cloned().unwrap_or_default(),
                items: self.pub_items.get(r).cloned().unwrap_or_default(),
                namespaces: self.pub_ns.get(r).cloned().unwrap_or_default(),
            });
        }
        // Chính sách tên: **`Strict` đồng nhất** cho mọi tệp nguồn (tệp đơn lẫn module) —
        // `ADR-014` #143, khép ở `ST-409e`.
        let opts = LowerOptions {
            names: NamePolicy::Strict,
            mod_id,
            imports: Vec::new(),
            imported_types: Vec::new(),
            trait_ngoai: Vec::new(),
            std_mods,
            cho_ngoai: self.cho_ngoai,
            file: file_id,
            che_do_lenh: mode == vis_syntax::Mode::Command,
            kiem_tra_use_std: true,
            ns_imports,
            from_imports,
            exports,
            cho_pub_test: self.cho_pub_test,
        };
        let out = lower_into(
            &mut self.symbols,
            &mut self.types,
            &parsed.cst,
            &lexed,
            opts,
        );
        for d in &out.diagnostics {
            self.diags.push((rel.clone(), d.clone()));
        }
        // **ST-93b (VD-111)**: trong `.vish`, `fn main` **chỉ** để khai `cap`; thân có câu lệnh sẽ
        // **không** được chạy (trước đây im lặng: có pipeline thì bị bỏ, không pipeline thì chạy
        // main) ⇒ báo `VS0201` tại **câu lệnh đầu**, chặn cả `check` lẫn `run` (hai đường).
        if mode == Mode::Command {
            if let Some(HItem::Fn(f)) = out
                .hir
                .items
                .iter()
                .find(|it| matches!(it, HItem::Fn(f) if f.name == "main"))
            {
                // `pass` không phải câu lệnh thật; thân chỉ có `pass` (hoặc rỗng) ⇒ **hợp lệ**.
                let co_that = f.body.iter().find(
                    |st| !matches!(st, HStmt::Expr(HExpr::Var { name, .. }) if name == "pass"),
                );
                if let Some(st) = co_that {
                    let span = st.span();
                    // ST-240 (#178): cùng bản chuẩn hoá với span của CST/HIR.
                    let norm = vis_syntax::lex::normalize_source(&text);
                    let (line, col) = vi_tri(&norm, span);
                    self.diags.push((
                        rel.clone(),
                        Diagnostic {
                            code: &SYNTAX_CODES[0],
                            message: "trong `.vish`, `fn main` chỉ dùng để khai `cap`; thân `main` không được chạy — chuyển câu lệnh ra cấp tệp hoặc dùng `.vis`".to_string(),
                            span,
                            line,
                            col,
                            suggestion: None,
            msg_id: None,
            args: Vec::new(),
                        },
                    ));
                }
            }
        }
        let mut pubt: Vec<(String, Type)> = Vec::new();
        let mut pubt_newtype: Vec<String> = Vec::new();
        let mut pubt_trait: Vec<TraitSig> = Vec::new();
        for it in &out.hir.items {
            // **ST-869 (VD-894)**: giữ cả mục `pub(test)` trong bảng xuất để module cục bộ
            // phân giải trong `test fn`/`vis test`; phép kiểm visibility nằm ở tầng hạ.
            let la_xuat =
                |sym: u32, s: &Symbols| s.visibility_of(sym as usize) != Visibility::Private;
            if let HItem::Trait(t) = it {
                if la_xuat(t.sym, &self.symbols) {
                    let test_only =
                        self.symbols.visibility_of(t.sym as usize) == Visibility::TestOnly;
                    pubt_trait.push(TraitSig {
                        name: t.name.clone(),
                        supertraits: t.supertraits.clone(),
                        methods: t
                            .methods
                            .iter()
                            .map(|m| {
                                (
                                    m.name.clone(),
                                    m.params.len(),
                                    m.ret.clone(),
                                    m.params.iter().map(|p| p.ty.clone()).collect(),
                                    !m.body.is_empty(),
                                    m.is_async,
                                )
                            })
                            .collect(),
                        bodies: t
                            .methods
                            .iter()
                            .filter(|m| !m.body.is_empty())
                            .cloned()
                            .collect(),
                        test_only,
                        from_pkg: false,
                    });
                }
            }
            match it {
                HItem::Rec(r) if la_xuat(r.sym, &self.symbols) => {
                    pubt.push((r.name.clone(), Type::Record(r.id)));
                }
                HItem::Enum(e) if la_xuat(e.sym, &self.symbols) => {
                    pubt.push((e.name.clone(), Type::Enum(e.id)));
                }
                HItem::Alias(a) if la_xuat(a.sym, &self.symbols) => {
                    pubt.push((a.name.clone(), a.ty.clone()));
                    if a.is_newtype {
                        pubt_newtype.push(a.name.clone());
                    }
                }
                _ => {}
            }
        }
        // **ST-872b (VD-896)**: item xuất của tệp = item khai tại chỗ (không private) + re-export.
        let mut pubt_items: Vec<(String, u32)> = Vec::new();
        for it in &out.hir.items {
            let Some(sym) = it.sym() else { continue };
            if self.symbols.visibility_of(sym as usize) == Visibility::Private {
                continue;
            }
            if let Some(name) = it.name() {
                pubt_items.push((name.to_string(), sym));
            }
        }
        for (name, ty) in them_types {
            if !pubt.iter().any(|(n, _)| n == &name) {
                pubt.push((name, ty));
            }
        }
        for name in them_newtypes {
            if !pubt_newtype.contains(&name) {
                pubt_newtype.push(name);
            }
        }
        for tr in them_traits {
            if !pubt_trait.iter().any(|t| t.name == tr.name) {
                pubt_trait.push(tr);
            }
        }
        for (name, sym) in them_items {
            if let Some(slot) = pubt_items.iter_mut().find(|(n, _)| n == &name) {
                slot.1 = sym;
            } else {
                pubt_items.push((name, sym));
            }
        }
        // Trùng facade: hai `pub from`/item cùng tên (lowering cũng báo `VS0302` cho `from`,
        // nhưng kiểm ở đây bắt cả `pub use ./sub as x` trùng item công khai).
        if let Some((ten, _)) = pubt_items.iter().enumerate().find_map(|(i, (n, _))| {
            pubt_items
                .iter()
                .skip(i + 1)
                .find(|(m, _)| m == n)
                .map(|(m, _)| (m.clone(), ()))
        }) {
            self.bao(
                &rel,
                &NAME_CODES[1],
                format!("khai báo trùng `{ten}` trong facade — mỗi tên chỉ xuất hiện một lần"),
                Span::new(0, 0),
            );
        }
        self.pub_types.insert(rel.clone(), pubt);
        self.pub_newtypes.insert(rel.clone(), pubt_newtype);
        self.pub_traits.insert(rel.clone(), pubt_trait);
        self.pub_items.insert(rel.clone(), pubt_items);
        self.pub_ns.insert(rel.clone(), them_ns);
        for it in out.hir.items {
            self.item_rel.push(rel.clone());
            self.items.push(it);
        }
        if rel == rel_cua(&self.main_dir, &self.goc_khoa, &self.main) {
            self.stmts = out.hir.stmts;
            self.span = out.hir.span;
        }
        self.files.push(FileUnit {
            path: path.clone(),
            rel: rel.clone(),
            text,
        });
        self.mau.insert(rel, Mau::Xong);
    }
}

pub(super) fn load_full_voi(
    main: &str,
    text_chinh: Option<&str>,
    cho_ngoai: bool,
    kiem_kieu: bool,
    main_ao: bool,
    trang_thai: &mut LoadState,
) -> Result<Loaded, LoadError> {
    load_full_voi_tuy_chon(
        main, text_chinh, cho_ngoai, kiem_kieu, main_ao, false, trang_thai,
    )
}

pub(super) fn load_full_voi_tuy_chon(
    main: &str,
    text_chinh: Option<&str>,
    cho_ngoai: bool,
    kiem_kieu: bool,
    main_ao: bool,
    cho_pub_test: bool,
    trang_thai: &mut LoadState,
) -> Result<Loaded, LoadError> {
    let main_path = PathBuf::from(main);
    if !main_ao && !main_path.is_file() {
        return Err(LoadError::NotFile(main.to_string()));
    }
    let mode = if main.ends_with(".vish") {
        Mode::Command
    } else {
        Mode::Script
    };
    let main_dir = main_path
        .parent()
        .map(|p| p.to_path_buf())
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| PathBuf::from("."));
    // **ST-391b (VD-447 §2 / ADR-001)**: đi ngược cha tìm `vis.lock` (có biên).
    let goc_khoa = tim_goc_khoa(&main_dir);
    let goc_du_an = tim_goc_du_an(&main_dir);
    let mut n = Nap {
        mode,
        main: chuan_hoa(&main_path),
        main_dir: main_dir.clone(),
        goc_khoa: goc_khoa.clone(),
        goc_du_an,
        symbols: Symbols::default(),
        types: TypeTable::new(),
        files: Vec::new(),
        items: Vec::new(),
        item_rel: Vec::new(),
        stmts: Vec::new(),
        span: Span::new(0, 0),
        mod_cua_rel: BTreeMap::new(),
        diags: Vec::new(),
        deps: Vec::new(),
        mau: BTreeMap::new(),
        pub_types: BTreeMap::new(),
        pub_newtypes: BTreeMap::new(),
        pub_traits: BTreeMap::new(),
        pub_items: BTreeMap::new(),
        pub_ns: BTreeMap::new(),
        cho_ngoai,
        main_text: text_chinh.map(str::to_string),
        file_id: 0,
        file_rel: Vec::new(),
        trang_thai,
        cho_pub_test,
    };
    n.tham(&main_path);
    let rel_chinh = rel_cua(&main_dir, &n.goc_khoa, &n.main);
    let hir = Hir {
        items: std::mem::take(&mut n.items),
        stmts: std::mem::take(&mut n.stmts),
        span: n.span,
    };
    // `check` **một** lần trên HIR hợp nhất; quy chẩn đoán về tệp có item chứa span.
    let kq = if kiem_kieu {
        check(&hir, &n.symbols, &n.types)
    } else {
        vis_types::tyck::CheckOutput {
            diags: Vec::new(),
            types_of_expr: Vec::new(),
            file_expr_types: Vec::new(),
            item_types: Vec::new(),
            rec_ghi: std::collections::HashMap::new(),
        }
    };
    let item_rel = n.item_rel.clone();
    for d in &kq.diags {
        // **ST-114b**: file-id do lex/parse gắn (ST-114a) quyết định tệp; chỉ fallback heuristic
        // span khi `file_id` ngoài bảng (không bao giờ xảy ra với mã hiện tại — có log cảnh báo).
        let rel = match n.file_rel.get(d.span.file as usize).cloned() {
            Some(r) => r,
            None => {
                eprintln!(
                    "vis: cảnh báo — chẩn đoán {} có file={} ngoài bảng {} tệp; dùng fallback span",
                    d.code.short,
                    d.span.file,
                    n.file_rel.len()
                );
                hir.items
                    .iter()
                    .enumerate()
                    .find(|(_, it)| {
                        let s = span_cua(it);
                        d.span.start >= s.start && d.span.start <= s.end
                    })
                    .map(|(i, _)| {
                        item_rel
                            .get(i)
                            .cloned()
                            .unwrap_or_else(|| rel_chinh.clone())
                    })
                    .unwrap_or_else(|| rel_chinh.clone())
            }
        };
        // **ST-409e (`ADR-014` #143)**: dưới `NamePolicy::Strict`, tầng **hạ** đã báo `VS0301` cho
        // đúng tên chưa phân giải; `tyck` (VD-260) báo lại cùng mã ở cùng `span` ⇒ bỏ bản trùng để
        // người dùng chỉ thấy **một** chẩn đoán cho một lỗi (không đổi mã/`span`/exit code).
        if n.diags
            .iter()
            .any(|(_, x)| x.code.short == d.code.short && x.span == d.span)
        {
            continue;
        }
        // Tyck không có văn bản ⇒ tự tính `dòng:cột` theo **tệp được gán** (ST-25 mục 3).
        let mut d2 = d.clone();
        if let Some(f) = n.files.iter().find(|f| f.rel == rel) {
            // **ST-240 / VD-242 §4 (nợ #178)**: `span` trỏ vào văn bản đã chuẩn hoá CRLF→LF
            // (`parse_file`/`lex_file`), nhưng `f.text` là nội dung thô trên đĩa ⇒ lệch dòng/cột
            // với tệp CRLF. Dùng cùng bản chuẩn hoá để tính vị trí (`check`, `--json`, `run`).
            let norm = vis_syntax::lex::normalize_source(&f.text);
            let (line, col) = vi_tri(&norm, d2.span);
            d2.line = line;
            d2.col = col;
        }
        n.diags.push((rel, d2));
    }
    Ok(Loaded {
        main: n.main,
        goc_khoa: n.goc_khoa,
        file_rel: n.file_rel,
        files: n.files,
        hir,
        symbols: n.symbols,
        types: n.types,
        diags: n.diags,
        deps: n.deps,
        item_rel,
        rec_ghi: kq.rec_ghi,
    })
}
