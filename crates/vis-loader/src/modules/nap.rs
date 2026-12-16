// SPDX-License-Identifier: MIT OR Apache-2.0
//! Bộ nạp **đệ quy** (hậu duyệt DFS) và hạ HIR hợp nhất — phần lõi của [`super`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use vis_diag::{MODULE_CODES, NAME_CODES, SYNTAX_CODES};
use vis_hir::symbols::Visibility;
use vis_hir::{HExpr, HItem, HStmt, Hir, ModInfo, Symbols, Type, TypeTable};
use vis_syntax::{Diagnostic, Mode, Span};
use vis_types::{
    check, lower_into, FromImport, ImportTarget, LowerOptions, ModExports, NamePolicy, NsImport,
    TraitSig,
};

use crate::lock_meta::Khoa;

use super::duong_dan::{
    chuan_hoa, doc_khoa_v4, doc_tep_goi_moi, rel_cua, span_cua, tim_goc_du_an, tim_goc_khoa, vi_tri,
};
use super::kieu::{FileUnit, LoadError, Loaded};
use super::state::{doc_tep_co_tran_io, LoadState, TRAN_TEP_NGUON_BYTES};

mod goi;

/// **ST-886**: trần độ sâu chuỗi `use` module — quá trần ⇒ báo `VS0702` thay vì tràn stack.
const MAX_DO_SAU_NAP: u32 = 128;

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
    pub_types: BTreeMap<String, Vec<(String, Type, Visibility)>>,
    /// **ST-872**: tên newtype xuất của từng tệp (kèm trong `ModExports`).
    pub_newtypes: BTreeMap<String, Vec<String>>,
    /// **ST-57 (VD-98 (1))**: `trait` `pub` của từng tệp — để tệp `use` nó kiểm `impl`/siêu trait.
    pub_traits: BTreeMap<String, Vec<TraitSig>>,
    /// **ST-880d (ADR-033)**: tên item xuất (gồm re-export `pub from`/`pub(pkg) from`) →
    /// ký hiệu gốc + tầm nhìn hiệu lực tại tệp.
    pub_items: BTreeMap<String, Vec<(String, u32, Visibility)>>,
    /// **ST-880d**: sub-namespace `pub use`/`pub(pkg) use` → đích + tầm nhìn.
    pub_ns: BTreeMap<String, Vec<(String, ImportTarget, Visibility)>>,
    /// **ST-880d**: `rel` → khoá chủ sở hữu gói (`ChuSoHuu`) của module.
    mod_owner: BTreeMap<String, String>,
    cho_ngoai: bool,
    /// **ST-80**: văn bản tệp chính từ buffer LSP (`None` ⇒ đọc đĩa).
    main_text: Option<String>,
    /// **ST-114a**: chỉ số tệp kế tiếp trong đơn vị nạp (chính = 0, module theo `use`).
    file_id: u16,
    /// **ST-114b**: bảng `file_id → rel` theo đúng thứ tự cấp ở [`Nap::tham`].
    file_rel: Vec<String>,
    /// **ST-317c**: trạng thái nạp (overlay + cache) **tiêm từ ngoài** — không dùng `thread_local`.
    trang_thai: &'a mut LoadState,
    /// **ST-880d (ADR-033)**: đang nạp cho `vis test`/`vis bench` — cấp phép
    /// `[dev-dependencies]` (giữ nguyên hành vi cũ; mã sản phẩm vẫn chặn `VS0301`).
    cho_dev_deps: bool,
    /// **ST-880**: `vis.lock` v4 đã đọc (rỗng nếu chưa có lock).
    khoa: Result<Khoa, String>,
    /// Thư mục gốc gói đã giải (canonical) → `(name, version)`.
    goi_goc: BTreeMap<PathBuf, (String, String)>,
    /// Các gói đã kiểm toàn vẹn `tree_sha256`.
    goi_da_kiem: BTreeSet<(String, String)>,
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
                    doc_tep_co_tran_io(&self.main, TRAN_TEP_NGUON_BYTES).ok()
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

    /// **ST-880d (ADR-033)**: tra item xuất của module `mid` kèm **tầm nhìn hiệu lực** tại
    /// module đó (ưu tiên bảng xuất kể cả re-export; fallback bảng ký hiệu).
    fn item_xuat_cua_mod(&self, mid: u16, item: &str) -> Option<(u32, Visibility)> {
        let rel = self
            .mod_cua_rel
            .iter()
            .find(|(_, id)| **id == mid)
            .map(|(r, _)| r.clone())?;
        if let Some(v) = self.pub_items.get(&rel) {
            if let Some((_, sym, vis)) = v.iter().find(|(n, _, _)| n == item) {
                return Some((*sym, *vis));
            }
        }
        let sym = self.symbols.find_in_mod(mid, item)?;
        Some((sym, self.symbols.visibility_of(sym as usize)))
    }

    fn tham(&mut self, path: &Path, do_sau: u32) {
        if do_sau > MAX_DO_SAU_NAP {
            let path = chuan_hoa(path);
            let rel = self.rel_cho(&path);
            if !self.mau.contains_key(&rel) {
                self.bao(
                    &rel,
                    &SYNTAX_CODES[0],
                    format!("chuỗi `use` lồng quá sâu (giới hạn {MAX_DO_SAU_NAP} module)"),
                    Span::new(0, 0),
                );
                self.mau.insert(rel, Mau::Xong);
            }
            return;
        }
        let path = chuan_hoa(path);
        let rel = self.rel_cho(&path);
        if self.mau.contains_key(&rel) {
            return;
        }
        let goi_chua = {
            let mut found = None;
            for root in self.goi_goc.keys() {
                if let Ok(r) = path.strip_prefix(root) {
                    found = Some((root.clone(), r.to_string_lossy().replace('\\', "/")));
                    break;
                }
            }
            found
        };
        let text = if let Some((root, rp)) = goi_chua {
            match doc_tep_goi_moi(&root, &rp) {
                Ok(t) => t,
                Err((ma, msg)) => {
                    self.bao(&rel, ma, msg, Span::new(0, 0));
                    self.mau.insert(rel, Mau::Xong);
                    return;
                }
            }
        } else {
            match match (&self.main_text, path == self.main) {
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
            }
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
        let file_co_test = parsed.cst.root.children().any(|n| {
            matches!(
                n.kind,
                vis_syntax::NodeKind::TestDecl | vis_syntax::NodeKind::BenchDecl
            )
        });
        let owner_cu = self.chu_so_huu(&path);
        let owner_cu_key = owner_cu.khoa();
        self.mod_owner.insert(rel.clone(), owner_cu_key.clone());
        let cho_dev = self.cho_dev_deps || file_co_test;
        let mut dichs: Vec<Option<DichUse>> = Vec::with_capacity(binds.len());
        let mut con: Vec<String> = Vec::new();
        for b in &binds {
            let dich = match self.giai_use_moi(&b.path, &tu_dir, &owner_cu, cho_dev) {
                Ok(DichUse::Std(m2)) => {
                    if vis_hir::stdlib::module_ho_tro(&m2) {
                        Some(DichUse::Std(m2))
                    } else if vis_hir::stdlib::MODULES_HOAN.contains(&m2.as_str()) {
                        self.bao(
                            &rel,
                            &MODULE_CODES[4],
                            format!("`std/{m2}` chưa hỗ trợ (VS1b)"),
                            b.span,
                        );
                        None
                    } else {
                        self.bao(
                            &rel,
                            &MODULE_CODES[4],
                            format!(
                                "không có module `std/{m2}` (có: {})",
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
                                self.tham(p, do_sau + 1);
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
        // **ST-880d (ADR-033)**: metadata re-export của tệp hiện tại (`pub`/`pub(pkg)`).
        let mut them_types: Vec<(String, Type, Visibility)> = Vec::new();
        let mut them_traits: Vec<TraitSig> = Vec::new();
        let mut them_newtypes: Vec<String> = Vec::new();
        let mut them_items: Vec<(String, u32, Visibility)> = Vec::new();
        let mut them_ns: Vec<(String, ImportTarget, Visibility)> = Vec::new();
        let owner_dich: Vec<Option<String>> = dichs
            .iter()
            .map(|d| match d {
                Some(DichUse::Mod(p, _)) => Some(self.chu_so_huu(p).khoa()),
                _ => None,
            })
            .collect();
        for (idx, (b, dich)) in binds.iter().zip(dichs.iter()).enumerate() {
            let Some(dich) = dich else { continue };
            let from_pkg = b.path.first().map(String::as_str) == Some("pkg");
            let cung_goi = !from_pkg && owner_dich[idx].as_deref() == Some(owner_cu_key.as_str());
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
                    if b.vis.khong_private() {
                        them_ns.push((alias.clone(), target.clone(), b.vis));
                    }
                    ns_imports.push(NsImport {
                        alias,
                        target,
                        from_pkg,
                        vis: b.vis,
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
                                    format!("module `std/{m}` không có mục `{item}`"),
                                    b.span,
                                );
                            }
                        }
                        ImportTarget::Mod(mid) => {
                            let xuat = self.item_xuat_cua_mod(*mid, &item);
                            let sym = xuat.map(|(s, _)| s);
                            let vis = xuat.map(|(_, v)| v);
                            let ok = match b.vis {
                                Visibility::Private => match vis {
                                    Some(Visibility::Public) => true,
                                    Some(Visibility::Package) => cung_goi,
                                    _ => false,
                                },
                                Visibility::Public => matches!(vis, Some(Visibility::Public)),
                                Visibility::Package => match vis {
                                    Some(Visibility::Public) => true,
                                    Some(Visibility::Package) => cung_goi,
                                    _ => false,
                                },
                            };
                            if !ok {
                                let msg = match b.vis {
                                    Visibility::Public => match vis {
                                        Some(Visibility::Package) => format!(
                                            "`pub from` chỉ re-export mục `pub` — `{item}` là `pub(pkg)`, không lộ ra facade"
                                        ),
                                        Some(_) => format!(
                                            "`pub from` chỉ re-export mục `pub` — `{item}` không phải `pub` của module đích"
                                        ),
                                        None => format!(
                                            "`pub from` không tìm thấy mục `{item}` trong module đích"
                                        ),
                                    },
                                    Visibility::Package => match vis {
                                        Some(Visibility::Package) => format!(
                                            "`pub(pkg) from` không re-export được mục `{item}` là `pub(pkg)` của gói khác — chỉ dùng nội bộ trong cùng gói, không thấy từ ngoài gói"
                                        ),
                                        Some(Visibility::Public | Visibility::Private) | None => format!(
                                            "`pub(pkg) from` chỉ re-export mục `pub` hoặc `pub(pkg)` cùng gói — `{item}` không hợp lệ"
                                        ),
                                    },
                                    Visibility::Private => match vis {
                                        Some(Visibility::Package) => format!(
                                            "mục `{item}` là `pub(pkg)` — chỉ dùng nội bộ trong cùng gói, không thấy từ ngoài gói"
                                        ),
                                        Some(_) => format!(
                                            "mục `{item}` trong module đích không `pub` — không nhập được bằng `from`"
                                        ),
                                        None => format!("module đích không có mục `{item}`"),
                                    },
                                };
                                self.bao(&rel, &NAME_CODES[0], msg, b.span);
                            }
                            if b.vis.khong_private() && ok {
                                let local = b.alias.clone().unwrap_or_else(|| item.clone());
                                if let Some(sym) = sym {
                                    them_items.push((local.clone(), sym, b.vis));
                                }
                                if let Some(dr) = &target_rel {
                                    if let Some((_, t, _)) = self
                                        .pub_types
                                        .get(dr)
                                        .and_then(|v| v.iter().find(|(n, _, _)| n == &item))
                                    {
                                        them_types.push((local.clone(), t.clone(), b.vis));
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
                                        tr2.vis = b.vis;
                                        tr2.cung_goi = true;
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
                        vis: b.vis,
                        span: b.span,
                    });
                }
            }
        }
        // **ST-880d**: cấp bảng xuất của **mọi** module đã nạp để tầng hạ đi được chuỗi
        // sub-namespace `pub use` nhiều tầng (`a.b.c.Item`) không cần vòng lặp lại loader.
        let mut exports: Vec<ModExports> = Vec::new();
        for (r, id) in &self.mod_cua_rel {
            if r == &rel {
                continue;
            }
            exports.push(ModExports {
                mod_id: *id,
                owner: self.mod_owner.get(r).cloned().unwrap_or_default(),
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
            owner: owner_cu_key.clone(),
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
        let mut pubt: Vec<(String, Type, Visibility)> = Vec::new();
        let mut pubt_newtype: Vec<String> = Vec::new();
        let mut pubt_trait: Vec<TraitSig> = Vec::new();
        for it in &out.hir.items {
            // **ST-880d (ADR-033)**: giữ cả mục `pub(pkg)` trong bảng xuất kèm tầm nhìn hiệu
            // lực; phép kiểm cùng gói/khác gói nằm ở tầng hạ.
            let la_xuat =
                |sym: u32, s: &Symbols| s.visibility_of(sym as usize) != Visibility::Private;
            if let HItem::Trait(t) = it {
                if la_xuat(t.sym, &self.symbols) {
                    let vis = self.symbols.visibility_of(t.sym as usize);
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
                        vis,
                        cung_goi: true,
                    });
                }
            }
            match it {
                HItem::Rec(r) if la_xuat(r.sym, &self.symbols) => {
                    let vis = self.symbols.visibility_of(r.sym as usize);
                    pubt.push((r.name.clone(), Type::Record(r.id), vis));
                }
                HItem::Enum(e) if la_xuat(e.sym, &self.symbols) => {
                    let vis = self.symbols.visibility_of(e.sym as usize);
                    pubt.push((e.name.clone(), Type::Enum(e.id), vis));
                }
                HItem::Alias(a) if la_xuat(a.sym, &self.symbols) => {
                    let vis = self.symbols.visibility_of(a.sym as usize);
                    pubt.push((a.name.clone(), a.ty.clone(), vis));
                    if a.is_newtype {
                        pubt_newtype.push(a.name.clone());
                    }
                }
                _ => {}
            }
        }
        // **ST-880d**: item xuất của tệp = item khai tại chỗ (không private) + re-export.
        let mut pubt_items: Vec<(String, u32, Visibility)> = Vec::new();
        for it in &out.hir.items {
            let Some(sym) = it.sym() else { continue };
            let vis = self.symbols.visibility_of(sym as usize);
            if vis == Visibility::Private {
                continue;
            }
            if let Some(name) = it.name() {
                pubt_items.push((name.to_string(), sym, vis));
            }
        }
        for (name, ty, vis) in them_types {
            if !pubt.iter().any(|(n, _, _)| n == &name) {
                pubt.push((name, ty, vis));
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
        for (name, sym, vis) in them_items {
            if let Some(slot) = pubt_items.iter_mut().find(|(n, _, _)| n == &name) {
                slot.1 = sym;
                slot.2 = vis;
            } else {
                pubt_items.push((name, sym, vis));
            }
        }
        // Trùng facade: hai `pub from`/item cùng tên (lowering cũng báo `VS0302` cho `from`,
        // nhưng kiểm ở đây bắt cả `pub use ./sub as x` trùng item công khai).
        if let Some((ten, _)) = pubt_items.iter().enumerate().find_map(|(i, (n, _, _))| {
            pubt_items
                .iter()
                .skip(i + 1)
                .find(|(m, _, _)| m == n)
                .map(|(m, _, _)| (m.clone(), ()))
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
        if path == self.main {
            self.stmts = out.hir.stmts;
            self.span = out.hir.span;
        }
        self.files.push(FileUnit {
            path: path.clone(),
            rel: rel.clone(),
            text,
            owner: owner_cu_key.clone(),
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
    cho_dev_deps: bool,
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
    let khoa = doc_khoa_v4(&goc_khoa);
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
        mod_owner: BTreeMap::new(),
        cho_ngoai,
        main_text: text_chinh.map(str::to_string),
        file_id: 0,
        file_rel: Vec::new(),
        trang_thai,
        cho_dev_deps,
        khoa,
        goi_goc: BTreeMap::new(),
        goi_da_kiem: BTreeSet::new(),
    };
    n.tham(&main_path, 0);
    let rel_chinh = n.rel_cho(&n.main);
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
