// SPDX-License-Identifier: Apache-2.0
//! **ST-880d (ADR-033)** — phần phụ trợ phân tích module cho LSP: facade/module theo biên
//! gói (`ChuSoHuu`), giải `pkg/<alias>` theo khoá cổng `entry` (Phương án A) và lọc
//! `pub(pkg)`.

use super::*;
use vis_hir::symbols::Visibility;
use vis_hir::{HItem, Symbols, TypeTable};

/// **ST-880d (ADR-033)**: một mục thành viên module kèm tầm nhìn để LSP lọc theo cùng gói
/// (`Visibility::Package` chỉ hiện khi ngữ cảnh nhập cùng chủ sở hữu `ChuSoHuu`).
#[derive(Clone)]
pub(super) struct MucCay {
    pub(super) goi: GoiY,
    pub(super) vis: Visibility,
}

pub(super) fn vis_duoc_thay(vis: Visibility, cho_pkg: bool) -> bool {
    match vis {
        Visibility::Public => true,
        Visibility::Package => cho_pkg,
        Visibility::Private => false,
    }
}

pub(super) fn loc_muc(items: &[MucCay], cho_pkg: bool) -> Vec<GoiY> {
    items
        .iter()
        .filter(|m| vis_duoc_thay(m.vis, cho_pkg))
        .map(|m| m.goi.clone())
        .collect()
}

/// Thành viên không-private (`Public`/`Package`) của một tệp module phụ (từ HIR hợp nhất +
/// `item_rel`). Người gọi lọc `Visibility::Package` theo ngữ cảnh cùng gói.
pub(super) fn thanh_vien_module(l: &vis_loader::modules::Loaded, rel: &str) -> Vec<MucCay> {
    let nguon = ten_nguon(rel);
    let mut out = Vec::new();
    for (i, it) in l.hir.items.iter().enumerate() {
        if l.item_rel.get(i).map(String::as_str) != Some(rel) {
            continue;
        }
        if let Some(vis) = la_vis(it, &l.symbols) {
            if let Some(g) = goi_y_module(it, &l.types, &nguon) {
                out.push(MucCay { goi: g, vis });
            }
        }
    }
    out
}

/// **ST-872b (VD-896) + ST-880d**: cây thành viên + sub-namespace của facade (dùng cho LSP
/// completion). `cho_pkg` = ngữ cảnh nhập cùng gói (`Visibility::Package` được phép lộ).
pub(super) struct CayNs {
    pub(super) items: Vec<MucCay>,
    subs: Vec<(String, CayNs)>,
}

/// **ST-880d (ADR-033)**: lấy `(gốc gói, entry, GoiKhoa)` theo alias từ `vis.lock` theo đúng
/// phạm vi chủ sở hữu (root hoặc thành viên workspace của tệp chính).
fn thong_tin_goi_lsp(
    l: &vis_loader::modules::Loaded,
    alias: &str,
) -> Option<(PathBuf, vis_loader::lock_meta::GoiKhoa)> {
    let khoa = vis_loader::lock_meta::doc_lock_cua(&l.goc_khoa).ok()?;
    let main_abs = std::fs::canonicalize(&l.main).unwrap_or_else(|_| l.main.clone());
    let mut deps = khoa.root_deps.clone();
    let mut devs = khoa.root_dev_deps.clone();
    for tv in khoa.workspace_members.values() {
        let root = std::fs::canonicalize(l.goc_khoa.join(&tv.path))
            .unwrap_or_else(|_| l.goc_khoa.join(&tv.path));
        if main_abs.starts_with(&root) {
            deps = tv.deps.clone();
            devs = tv.dev_deps.clone();
            break;
        }
    }
    let tim = |ds: &std::collections::BTreeMap<String, String>| {
        ds.get(alias)
            .or_else(|| ds.get(&alias.replace('_', "-")))
            .or_else(|| ds.get(&alias.replace('-', "_")))
            .cloned()
    };
    let cap = tim(&deps).or_else(|| tim(&devs))?;
    let g = khoa.tim_theo_cap(&cap)?.clone();
    let vendor = l
        .goc_khoa
        .join("vendor")
        .join(format!("{}@{}", g.name, g.version));
    let root = if let Some(p) = g.source.strip_prefix("path+") {
        let dir = l.goc_khoa.join(p);
        if dir.is_dir() {
            dir
        } else if vendor.is_dir() {
            vendor
        } else {
            return None;
        }
    } else if vendor.is_dir() {
        vendor
    } else {
        let tree = g.tree_sha256.as_deref()?;
        let kho = vis_loader::home::store_pkg()
            .join(vis_loader::home::ten_kho(&g.name, &g.version, tree));
        if !kho.is_dir() {
            return None;
        }
        kho
    };
    let root = std::fs::canonicalize(&root).unwrap_or(root);
    Some((root, g))
}

/// Giải một đường `use` tính từ tệp `cur_file` (đường tương đối hoặc `pkg/...`) khi LSP phải
/// đọc thẳng đĩa lúc buffer chính đang gõ dở (loader chưa có danh sách tệp).
fn duong_tu_dia(
    l: &vis_loader::modules::Loaded,
    cur_file: &Path,
    path: &[String],
    depth: usize,
) -> Option<PathBuf> {
    if depth > 16 || path.is_empty() {
        return None;
    }
    let dau = path.first().map(String::as_str).unwrap_or("");
    if dau == "std" {
        return None;
    }
    if dau == "pkg" {
        return giai_pkg_disk(l, path, depth + 1);
    }
    let mut p = cur_file.parent()?.to_path_buf();
    for s in path {
        match s.as_str() {
            "" | "." => {}
            ".." => {
                p.pop();
            }
            other => p.push(other),
        }
    }
    let mut cands = Vec::new();
    if p.extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| x == "vis" || x == "vish")
    {
        cands.push(p.clone());
    } else {
        let mut a = p.clone();
        a.set_extension("vis");
        let mut b = p.clone();
        b.set_extension("vish");
        cands.extend([a, b, p]);
    }
    cands
        .into_iter()
        .find(|c| c.is_file())
        .map(|c| std::fs::canonicalize(&c).unwrap_or(c))
}

/// **ST-1067** — trần đọc tệp cho facade đĩa (16 MiB, khớp loader ST-1059 và workspace ST-913).
const TRAN_TEP_CAY: u64 = 16 * 1024 * 1024;

/// **ST-1067** — đọc tệp facade có trần: từ chối không phải tệp thường/quá trần trước khi mở,
/// đọc `take(MAX+1)` chống phình giữa metadata và đọc; UTF-8 hỏng ⇒ `None`.
fn doc_tep_cay(p: &Path) -> Option<String> {
    use std::io::Read;
    let md = std::fs::metadata(p).ok()?;
    if !md.is_file() || md.len() > TRAN_TEP_CAY {
        return None;
    }
    // **ST-1123**: mở O_NONBLOCK (dùng chung workspace::mo_doc) + kiểm lại handle.
    let f = crate::workspace::mo_doc(p).ok()?;
    let md2 = f.metadata().ok()?;
    if !md2.is_file() || md2.len() > TRAN_TEP_CAY {
        return None;
    }
    let mut raw = Vec::new();
    f.take(TRAN_TEP_CAY + 1).read_to_end(&mut raw).ok()?;
    if raw.len() as u64 > TRAN_TEP_CAY {
        return None;
    }
    String::from_utf8(raw).ok()
}

/// Đọc tệp + `use_spec` từ đĩa cho cổng `entry` của LSP khi loader chưa nạp được buffer chính.
fn bindings_disk(path: &Path) -> Option<Vec<vis_syntax::use_spec::UseBinding>> {
    let text = doc_tep_cay(path)?;
    let mode = if path.extension().and_then(|x| x.to_str()) == Some("vish") {
        Mode::Command
    } else {
        Mode::Script
    };
    Some(use_trong_tep(&text, mode))
}

fn giai_pkg_disk(
    l: &vis_loader::modules::Loaded,
    path: &[String],
    depth: usize,
) -> Option<PathBuf> {
    if depth > 16 {
        return None;
    }
    let alias = path.get(1)?;
    let (root, g) = thong_tin_goi_lsp(l, alias)?;
    let cur = root.join(&g.entry);
    if !cur.is_file() {
        return None;
    }
    let mut cur = std::fs::canonicalize(&cur).unwrap_or(cur);
    for s in &path[2..] {
        let binds = bindings_disk(&cur)?;
        let b = binds.iter().find(|b| {
            b.mode == vis_syntax::use_spec::UseMode::Namespace
                && b.vis == Visibility::Public
                && b.local_name() == *s
        })?;
        let target = duong_tu_dia(l, &cur, &b.path, depth + 1)?;
        if !target.starts_with(&root) {
            return None;
        }
        cur = target;
    }
    Some(cur)
}

/// **ST-880d (ADR-033)**: giải `use pkg/<alias>[/<s1>...]` cho LSP theo khoá cổng `entry`
/// (cùng quy tắc Phương án A của loader: chỉ theo `pub use` mức `Public` từ `entry`, tối đa 16
/// bậc), dùng `vis.lock` + danh sách tệp đã nạp; buffer lỗi cú pháp ⇒ đọc thẳng đĩa.
fn giai_pkg_lsp(l: &vis_loader::modules::Loaded, path: &[String], depth: usize) -> Option<PathBuf> {
    if depth > 16 {
        return None;
    }
    if l.files.is_empty() {
        return giai_pkg_disk(l, path, depth);
    }
    let alias = path.get(1)?;
    let (root, g) = thong_tin_goi_lsp(l, alias)?;
    let prefix = format!("pkg/{}@{}/", g.name, g.version);
    let entry_rel = format!("{prefix}{}", g.entry);
    let mut cur = l
        .files
        .iter()
        .find(|f| f.rel == entry_rel)
        .map(|f| f.path.clone())?;
    let segs = &path[2..];
    for s in segs {
        let f = l.files.iter().find(|f| f.path == cur)?;
        let binds = use_trong_tep(
            &f.text,
            if f.path.extension().and_then(|x| x.to_str()) == Some("vish") {
                Mode::Command
            } else {
                Mode::Script
            },
        );
        let b = binds.iter().find(|b| {
            b.mode == vis_syntax::use_spec::UseMode::Namespace
                && b.vis == Visibility::Public
                && b.local_name() == *s
        })?;
        let target = if b.path.first().map(String::as_str) == Some("pkg") {
            giai_pkg_lsp(l, &b.path, depth + 1)?
        } else {
            duong_dich_tu(&cur, &b.path, l)?
        };
        if !l.files.iter().any(|f| f.path == target) || !target.starts_with(&root) {
            return None;
        }
        cur = target;
    }
    Some(cur)
}

/// Đường dẫn tệp đích của `use` tính từ **tệp chứa** `base_file` (kể cả `pkg/...` đã nạp).
pub(super) fn duong_dich_tu(
    base_file: &Path,
    path: &[String],
    l: &vis_loader::modules::Loaded,
) -> Option<PathBuf> {
    let root = path.first().map(String::as_str).unwrap_or("");
    if root == "std" || path.is_empty() {
        return None;
    }
    if root == "pkg" {
        return giai_pkg_lsp(l, path, 0);
    }
    let dir = base_file
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut p = dir.to_path_buf();
    for seg in path {
        match seg.as_str() {
            "" | "." => {}
            s => p.push(s),
        }
    }
    let mut cands = Vec::new();
    let co_duoi = p
        .extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| x == "vis" || x == "vish");
    if co_duoi {
        cands.push(p.clone());
    } else {
        let mut a = p.clone();
        a.set_extension("vis");
        let mut b = p.clone();
        b.set_extension("vish");
        cands.extend([a, b, p]);
    }
    // **ST-888**: biên dự án — tệp đích của `use` tương đối không được thoát gốc khoá
    // (`l.goc_khoa`, khớp loader `VS0701`). Gốc canonicalize hỏng ⇒ fail-open (giữ hành vi cũ).
    let goc = std::fs::canonicalize(&l.goc_khoa).ok();
    for c in cands {
        if c.is_file() {
            let cc = std::fs::canonicalize(&c).unwrap_or(c);
            match &goc {
                Some(r) if !cc.starts_with(r) => continue,
                _ => return Some(cc),
            }
        }
    }
    None
}

/// **ST-880d (ADR-033)**: tệp đích có cùng chủ sở hữu gói (`ChuSoHuu`) với tệp chính không.
pub(super) fn cung_goi_chinh(l: &vis_loader::modules::Loaded, p: &Path, main_owner: &str) -> bool {
    // Buffer chính đang gõ dở có thể khiến loader dừng trước khi ghi `files` (LSP vẫn cần
    // completion theo module tương đối): khi chưa có danh sách tệp, mặc định coi `./`/`../` là
    // cùng gói (như trước ST-880d); xuyên `pkg/` không resolve được nên không lọt.
    if l.files.is_empty() {
        return true;
    }
    l.files
        .iter()
        .find(|f| f.path == p)
        .map(|f| f.owner == main_owner)
        .unwrap_or(false)
}

/// Thu thành viên công khai + `pub use`/`pub from` facade của một tệp module.
/// **ST-880d**: `Visibility::Package` chỉ lộ khi tệp đích cùng gói `main_owner`.
pub(super) fn cay_facade_tep(
    p: &Path,
    l: &vis_loader::modules::Loaded,
    depth: usize,
    main_owner: &str,
    hint_same: bool,
) -> CayNs {
    if depth > 8 {
        return CayNs {
            items: Vec::new(),
            subs: Vec::new(),
        };
    }
    let Some(f) = l.files.iter().find(|f| f.path == p) else {
        return cay_facade_chua_nap(p, l, depth, main_owner, hint_same);
    };
    let cho_pkg = f.owner == main_owner;
    let rel = f.rel.clone();
    let mut items: Vec<MucCay> = thanh_vien_module(l, &rel)
        .into_iter()
        .filter(|m| vis_duoc_thay(m.vis, cho_pkg))
        .collect();
    let mut subs: Vec<(String, CayNs)> = Vec::new();
    for (it, r) in l.hir.items.iter().zip(l.item_rel.iter()) {
        if r != &rel {
            continue;
        }
        let HItem::Use(u) = it else { continue };
        if !vis_duoc_thay(u.vis, cho_pkg) {
            continue;
        }
        match u.mode {
            vis_hir::hir::UseMode::Namespace => {
                let Some(target) = duong_dich_tu(p, &u.path, l) else {
                    continue;
                };
                let alias = u
                    .alias
                    .clone()
                    .or_else(|| u.path.last().cloned())
                    .unwrap_or_default();
                if alias.is_empty() || subs.iter().any(|(a, _)| a == &alias) {
                    continue;
                }
                let cay = cay_facade_tep(&target, l, depth + 1, main_owner, cho_pkg);
                let nguon = target
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                if vis_duoc_thay(u.vis, cho_pkg) {
                    items.push(MucCay {
                        goi: GoiY {
                            label: alias.clone(),
                            kind: 9,
                            detail: Some(format!("ns ./{nguon}")),
                        },
                        vis: u.vis,
                    });
                }
                subs.push((alias, cay));
            }
            vis_hir::hir::UseMode::From => {
                let Some(target) = duong_dich_tu(p, &u.path, l) else {
                    continue;
                };
                let Some(item) = u.item.as_deref() else {
                    continue;
                };
                let cay = cay_facade_tep(&target, l, depth + 1, main_owner, cho_pkg);
                if let Some(mut m) = cay.items.into_iter().find(|m| m.goi.label == item) {
                    let local = u.alias.clone().unwrap_or_else(|| item.to_string());
                    m.goi.label = local;
                    m.vis = u.vis;
                    if !items.iter().any(|x| x.goi.label == m.goi.label) {
                        items.push(m);
                    }
                }
            }
        }
    }
    CayNs { items, subs }
}

/// Facade của tệp **chưa được loader nạp** (vd tệp chính đang gõ dở khiến loader dừng sớm):
/// đọc trực tiếp `use_spec` trên đĩa.
fn cay_facade_chua_nap(
    p: &Path,
    l: &vis_loader::modules::Loaded,
    depth: usize,
    main_owner: &str,
    cho_pkg: bool,
) -> CayNs {
    let Some(text) = doc_tep_cay(p) else {
        return CayNs {
            items: Vec::new(),
            subs: Vec::new(),
        };
    };
    let mode = if p.extension().and_then(|x| x.to_str()) == Some("vish") {
        Mode::Command
    } else {
        Mode::Script
    };
    let mut items: Vec<MucCay> = thanh_vien_tep_goc(p, l, cho_pkg)
        .into_iter()
        .filter(|m| vis_duoc_thay(m.vis, cho_pkg))
        .collect();
    let mut subs: Vec<(String, CayNs)> = Vec::new();
    for b in use_trong_tep(&text, mode) {
        if !vis_duoc_thay(b.vis, cho_pkg) {
            continue;
        }
        let Some(target) = duong_dich_tu(p, &b.path, l) else {
            continue;
        };
        match b.mode {
            vis_syntax::use_spec::UseMode::Namespace => {
                let alias = b.local_name();
                if alias.is_empty() || subs.iter().any(|(a, _)| a == &alias) {
                    continue;
                }
                let cay = cay_facade_tep(&target, l, depth + 1, main_owner, cho_pkg);
                let nguon = target
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                if vis_duoc_thay(b.vis, cho_pkg) {
                    items.push(MucCay {
                        goi: GoiY {
                            label: alias.clone(),
                            kind: 9,
                            detail: Some(format!("ns ./{nguon}")),
                        },
                        vis: b.vis,
                    });
                }
                subs.push((alias, cay));
            }
            vis_syntax::use_spec::UseMode::From => {
                let Some(item) = b.item.as_deref() else {
                    continue;
                };
                let cay = cay_facade_tep(&target, l, depth + 1, main_owner, cho_pkg);
                if let Some(mut m) = cay.items.into_iter().find(|m| m.goi.label == item) {
                    m.goi.label = b.alias.clone().unwrap_or_else(|| item.to_string());
                    m.vis = b.vis;
                    if !items.iter().any(|x| x.goi.label == m.goi.label) {
                        items.push(m);
                    }
                }
            }
        }
    }
    CayNs { items, subs }
}

/// Bản gốc `thanh_vien_tep` (không đệ quy facade) — gọi lại logic cũ.
fn thanh_vien_tep_goc(p: &Path, l: &vis_loader::modules::Loaded, cho_pkg: bool) -> Vec<MucCay> {
    if let Some(f) = l.files.iter().find(|f| f.path == p) {
        return thanh_vien_module(l, &f.rel);
    }
    let Some(text) = doc_tep_cay(p) else {
        return Vec::new();
    };
    let mode = if p.extension().and_then(|x| x.to_str()) == Some("vish") {
        Mode::Command
    } else {
        Mode::Script
    };
    let parsed = vis_syntax::parse(&text, mode);
    if !parsed.diagnostics.is_empty() {
        return Vec::new();
    }
    let lexed = vis_syntax::lex(&text, mode);
    let mut syms = vis_hir::Symbols::default();
    let mut tbl = TypeTable::new();
    let out = vis_types::lower_into(
        &mut syms,
        &mut tbl,
        &parsed.cst,
        &lexed,
        vis_types::LowerOptions::default(),
    );
    let nguon = p
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let _ = cho_pkg;
    let mut out_items = Vec::new();
    for it in &out.hir.items {
        if let Some(vis) = la_vis(it, &syms) {
            if let Some(g) = goi_y_module(it, &tbl, &nguon) {
                out_items.push(MucCay { goi: g, vis });
            }
        }
    }
    out_items
}

pub(super) fn flatten_ns(
    prefix: &str,
    cay: &CayNs,
    out: &mut Vec<(String, Vec<GoiY>)>,
    cho_pkg: bool,
) {
    let mut members = loc_muc(&cay.items, cho_pkg);
    for (sub, _) in &cay.subs {
        if !members.iter().any(|g| g.label == *sub) {
            members.push(GoiY {
                label: sub.clone(),
                kind: 9,
                detail: Some("module".to_string()),
            });
        }
    }
    out.push((prefix.to_string(), members));
    for (sub, c) in &cay.subs {
        flatten_ns(&format!("{prefix}.{sub}"), c, out, cho_pkg);
    }
}

fn ten_nguon(rel: &str) -> String {
    rel.trim_end_matches(".vis")
        .trim_end_matches(".vish")
        .to_string()
}

/// **ST-880d (ADR-033)**: tầm nhìn hiệu lực của item (`None` nếu `Impl` hoặc `Private`).
/// `Extern` giữ luôn công khai như hành vi cũ; `Use` theo `vis` của khai báo nhập.
pub(super) fn la_vis(it: &HItem, syms: &Symbols) -> Option<Visibility> {
    match it {
        HItem::Extern(_) => Some(Visibility::Public),
        HItem::Impl(_) => None,
        HItem::Use(u) => {
            if u.vis == Visibility::Private {
                None
            } else {
                Some(u.vis)
            }
        }
        _ => it
            .sym()
            .map(|s| syms.visibility_of(s as usize))
            .filter(|v| *v != Visibility::Private),
    }
}

fn goi_y_module(it: &HItem, tbl: &TypeTable, nguon: &str) -> Option<GoiY> {
    phan_tich::goi_y_item(it, tbl).map(|mut g| {
        if let Some(d) = g.detail {
            g.detail = Some(format!("{nguon}: {d}"));
        } else {
            g.detail = Some(format!("{nguon}: {}", g.label));
        }
        g
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_tep_cay_doc_tep_nho_va_choi_qua_tran() {
        let p = std::env::temp_dir().join(format!("vis-lsp-cay-{}.vis", std::process::id()));
        std::fs::write(&p, "pub fn a() -> int:\n    1\n").unwrap();
        assert_eq!(
            doc_tep_cay(&p).as_deref(),
            Some("pub fn a() -> int:\n    1\n")
        );
        std::fs::OpenOptions::new()
            .write(true)
            .open(&p)
            .unwrap()
            .set_len(TRAN_TEP_CAY + 1)
            .unwrap();
        assert!(doc_tep_cay(&p).is_none(), "tệp thưa quá trần phải bị chối");
        let _ = std::fs::remove_file(&p);
        #[cfg(unix)]
        {
            let fifo =
                std::env::temp_dir().join(format!("vis-lsp-cay-{}.fifo", std::process::id()));
            let _ = std::fs::remove_file(&fifo);
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            assert!(doc_tep_cay(&fifo).is_none());
            let f = crate::workspace::mo_doc(&fifo).expect("O_NONBLOCK phải trả ngay");
            assert!(!f.metadata().unwrap().is_file());
            let _ = std::fs::remove_file(&fifo);
        }
    }
}
