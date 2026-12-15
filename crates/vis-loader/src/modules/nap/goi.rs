// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.3)** — chủ sở hữu tệp, tập phụ thuộc được phép và giải
//! `use pkg/<alias>[/<module>]` (Strict Isolation, dev-dep, đa major).

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use vis_diag::{MODULE_CODES, NAME_CODES};
use vis_syntax::use_spec::{doc_use, UseBinding, UseMode, Visibility};
use vis_syntax::NodeKind;

use crate::lock_meta::{GoiKhoa, Khoa};

use super::super::duong_dan::{
    chuan_hoa, doc_tep_goi_moi, goc_goi_dir, kiem_cay_goi, rel_cua, ung_vien,
};
use super::{DichUse, Nap};

/// Chủ sở hữu một tệp đang nạp — quyết định tập phụ thuộc được phép (`ADR-026` §2.3) và
/// biên `Visibility::Package` cùng gói (`ADR-033`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum ChuSoHuu {
    Goc,
    ThanhVien(String),
    Goi(String, String),
}

type CapMaps = (BTreeMap<String, String>, BTreeMap<String, String>);
type LoiNap = (&'static vis_diag::Code, String);

impl ChuSoHuu {
    fn mo_ta(&self) -> String {
        match self {
            ChuSoHuu::Goc => "gói dự án".to_string(),
            ChuSoHuu::ThanhVien(n) => format!("thành viên `{n}`"),
            ChuSoHuu::Goi(n, v) => format!("`{n}@{v}`"),
        }
    }

    /// **ST-880d (ADR-033)**: khoá ổn định để so cùng gói giữa loader và tầng hạ/LSP.
    pub(super) fn khoa(&self) -> String {
        match self {
            ChuSoHuu::Goc => "goc".to_string(),
            ChuSoHuu::ThanhVien(n) => format!("tv:{n}"),
            ChuSoHuu::Goi(n, v) => format!("goi:{n}@{v}"),
        }
    }
}

/// **ST-880d (ADR-033)**: đọc `use_spec` của một tệp trong gói cho cổng `entry`
/// (`.vish` đọc vùng khai báo đầu tệp như loader).
fn bindings_cua_tep(
    text: &str,
    path: &Path,
) -> Result<Vec<UseBinding>, (&'static vis_diag::Code, String)> {
    let mode = match path.extension().and_then(|x| x.to_str()) {
        Some("vish") => vis_syntax::Mode::Command,
        _ => vis_syntax::Mode::Script,
    };
    let parsed = vis_syntax::parse(text, mode);
    if let Some(d) = parsed.diagnostics.first() {
        return Err((d.code, d.message.clone()));
    }
    if mode == vis_syntax::Mode::Command {
        let norm = &parsed.text;
        let mut end = 0usize;
        let mut da_gap = false;
        for n in parsed.cst.root.children() {
            match n.kind {
                NodeKind::CmdKhai => {
                    end = end.max(n.span.end);
                    da_gap = true;
                }
                _ if !da_gap => {}
                _ => break,
            }
        }
        let prefix = norm.get(..end.min(norm.len())).unwrap_or("");
        let po = vis_syntax::parse(prefix, vis_syntax::Mode::Script);
        return Ok(doc_use(&po.cst.root, &po.cst.tokens, &po.text));
    }
    Ok(doc_use(&parsed.cst.root, &parsed.cst.tokens, &parsed.text))
}

fn tim_alias(map: &BTreeMap<String, String>, alias: &str) -> Option<String> {
    if let Some(v) = map.get(alias) {
        return Some(v.clone());
    }
    let g1 = alias.replace('_', "-");
    if let Some(v) = map.get(&g1) {
        return Some(v.clone());
    }
    let g2 = alias.replace('-', "_");
    map.get(&g2).cloned()
}

impl Nap<'_> {
    fn lay_khoa(&self) -> Result<&Khoa, (&'static vis_diag::Code, String)> {
        self.khoa
            .as_ref()
            .map_err(|e| (&MODULE_CODES[5], format!("{e} (VS0706)")))
    }

    pub(super) fn chu_so_huu(&self, path: &Path) -> ChuSoHuu {
        let c = chuan_hoa(path);
        let mut tot: Option<(usize, ChuSoHuu)> = None;
        for (root, (n, v)) in &self.goi_goc {
            if c.starts_with(root) {
                let len = root.as_os_str().len();
                if tot.as_ref().map(|(l, _)| len > *l).unwrap_or(true) {
                    tot = Some((len, ChuSoHuu::Goi(n.clone(), v.clone())));
                }
            }
        }
        if let Some((_, t)) = tot {
            return t;
        }
        if let Ok(k) = &self.khoa {
            for (ten, tv) in &k.workspace_members {
                let r = chuan_hoa(&self.goc_khoa.join(&tv.path));
                if c.starts_with(&r) {
                    return ChuSoHuu::ThanhVien(ten.clone());
                }
            }
        }
        ChuSoHuu::Goc
    }

    pub(super) fn rel_cho(&self, path: &Path) -> String {
        let c = chuan_hoa(path);
        let mut tot: Option<(usize, String)> = None;
        for (root, (n, v)) in &self.goi_goc {
            if let Ok(r) = c.strip_prefix(root) {
                let len = root.as_os_str().len();
                let rel = format!("pkg/{n}@{v}/{}", r.to_string_lossy().replace('\\', "/"));
                if tot.as_ref().map(|(l, _)| len > *l).unwrap_or(true) {
                    tot = Some((len, rel));
                }
            }
        }
        match tot {
            Some((_, r)) => r,
            None => rel_cua(&self.main_dir, &self.goc_khoa, &c),
        }
    }

    fn cap_map(&self, owner: &ChuSoHuu) -> Result<CapMaps, LoiNap> {
        let k = self.lay_khoa()?;
        match owner {
            ChuSoHuu::Goc => Ok((k.root_deps.clone(), k.root_dev_deps.clone())),
            ChuSoHuu::ThanhVien(n) => {
                let Some(tv) = k.workspace_members.get(n) else {
                    return Err((
                        &MODULE_CODES[5],
                        format!("workspace member `{n}` không có trong `vis.lock` — chạy `vis sync` (VS0706)"),
                    ));
                };
                Ok((tv.deps.clone(), tv.dev_deps.clone()))
            }
            ChuSoHuu::Goi(n, v) => {
                let Some(g) = k.tim(n, v) else {
                    return Err((
                        &MODULE_CODES[5],
                        format!("`vis.lock` thiếu gói `{n}@{v}` — chạy `vis sync` (VS0706)"),
                    ));
                };
                Ok((g.deps.clone(), BTreeMap::new()))
            }
        }
    }

    fn lay_goi_root(
        &mut self,
        name: &str,
        ver: &str,
    ) -> Result<(GoiKhoa, PathBuf), (&'static vis_diag::Code, String)> {
        let g = match &self.khoa {
            Ok(k) => k.tim(name, ver).cloned().ok_or_else(|| {
                (
                    &MODULE_CODES[5],
                    format!("`vis.lock` thiếu gói `{name}@{ver}` — chạy `vis sync` (VS0706)"),
                )
            })?,
            Err(e) => return Err((&MODULE_CODES[5], format!("{e} (VS0706)"))),
        };
        let root = goc_goi_dir(&self.goc_khoa, &g)
            .map_err(|e| (&MODULE_CODES[5], format!("{e} (VS0706)")))?;
        let root = chuan_hoa(&root);
        self.goi_goc
            .insert(root.clone(), (name.to_string(), ver.to_string()));
        let cap = (name.to_string(), ver.to_string());
        if g.tree_sha256.is_some() && !self.goi_da_kiem.contains(&cap) {
            kiem_cay_goi(&root, &g)?;
            self.goi_da_kiem.insert(cap);
        }
        Ok((g, root))
    }

    /// **ST-880 (ADR-026 §2.3) + ST-880d (ADR-033 §3)**: `use pkg/<alias>` giải thẳng
    /// `goi.entry`; `use pkg/<alias>/<s1>[/...]` chỉ đi theo chuỗi `pub use` mức `Public` từ
    /// `entry` (Phương án A — khoá cổng `entry`, chặn deep-import tuyệt đối, chu trình
    /// `VS0702`), không quét thẳng tệp nội bộ trên đĩa.
    fn giai_pkg(
        &mut self,
        seg: &[String],
        owner: &ChuSoHuu,
        cho_dev: bool,
    ) -> Result<DichUse, (&'static vis_diag::Code, String)> {
        let Some(alias) = seg.get(1).filter(|s| !s.is_empty()) else {
            return Err((
                &MODULE_CODES[5],
                "`use pkg/<alias>` thiếu tên gói (VS0706)".to_string(),
            ));
        };
        let (deps, devs) = self.cap_map(owner)?;
        let cap = if let Some(c) = tim_alias(&deps, alias) {
            c
        } else if let Some(c) = tim_alias(&devs, alias) {
            if cho_dev {
                c
            } else {
                return Err((
                    &NAME_CODES[0],
                    format!(
                        "`{alias}` là `[dev-dependencies]` — chỉ dùng trong `test fn`/`vis test`, không thấy ở mã sản phẩm (VS0301)"
                    ),
                ));
            }
        } else {
            return Err((
                &MODULE_CODES[5],
                format!(
                    "phụ thuộc `{alias}` không được khai báo cho {} — chạy `vis add {alias}` (VS0706)",
                    owner.mo_ta()
                ),
            ));
        };
        let Some((name, ver)) = GoiKhoa::tach_dep(&cap) else {
            return Err((
                &MODULE_CODES[5],
                format!("cạnh phụ thuộc `{alias}` hỏng trong `vis.lock`: `{cap}` (VS0706)"),
            ));
        };
        let (name, ver) = (name.to_string(), ver.to_string());
        let (g, root) = self.lay_goi_root(&name, &ver)?;
        let entry_rel = g.entry.clone();
        let mut cur_path = chuan_hoa(&root.join(&entry_rel));
        if !cur_path.starts_with(&root) || !cur_path.is_file() {
            return Err((
                &MODULE_CODES[5],
                format!(
                    "gói `{name}@{ver}`: `entry` `{entry_rel}` không có hoặc thoát biên (VS0706)"
                ),
            ));
        }
        if seg.len() == 2 {
            let rel = format!("pkg/{name}@{ver}/{entry_rel}");
            return Ok(DichUse::Mod(cur_path, rel));
        }
        // **ST-880d Phương án A**: khoá cổng `entry` — chỉ theo `pub use` (`Visibility::Public`).
        let goi_owner = ChuSoHuu::Goi(name.clone(), ver.clone());
        let segs = &seg[2..];
        let mut da_tham: Vec<PathBuf> = vec![cur_path.clone()];
        for (k, s_k) in segs.iter().enumerate() {
            if k >= 16 || da_tham.len() > 16 {
                return Err((
                    &MODULE_CODES[1],
                    format!("chu trình cổng `entry` của gói `{alias}` quá 16 bậc (VS0702)"),
                ));
            }
            let cur_rel = cur_path
                .strip_prefix(&root)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .map_err(|_| {
                    (
                        &MODULE_CODES[5],
                        format!("đường dẫn nội bộ của gói `{alias}` thoát biên (VS0706)"),
                    )
                })?;
            let text = doc_tep_goi_moi(&root, &cur_rel)?;
            let binds = bindings_cua_tep(&text, &cur_path)?;
            let b = binds
                .iter()
                .find(|b| {
                    b.mode == UseMode::Namespace
                        && b.vis == Visibility::Public
                        && b.local_name() == *s_k
                })
                .ok_or_else(|| {
                    (
                        &NAME_CODES[0],
                        format!(
                            "module `{}` là nội bộ của gói `{alias}` — chỉ nhập qua cổng công khai `entry` hoặc khai `pub use` ở entry",
                            segs[..=k].join("/")
                        ),
                    )
                })?;
            let tu_dir = cur_path.parent().unwrap_or(&root).to_path_buf();
            let dich = self.giai_use_moi(&b.path, &tu_dir, &goi_owner, false)?;
            let cuoi = k + 1 == segs.len();
            match dich {
                DichUse::Std(m) => {
                    if cuoi {
                        return Ok(DichUse::Std(m));
                    }
                    return Err((
                        &NAME_CODES[0],
                        format!(
                            "module `{}` là nội bộ của gói `{alias}` — chỉ nhập qua cổng công khai `entry` hoặc khai `pub use` ở entry",
                            segs[..=k].join("/")
                        ),
                    ));
                }
                DichUse::Mod(p, rel) => {
                    let p_can = chuan_hoa(&p);
                    if !p_can.starts_with(&root) {
                        return Err((
                            &MODULE_CODES[5],
                            format!("đường dẫn nội bộ của gói `{name}@{ver}` thoát biên (VS0706)"),
                        ));
                    }
                    if cuoi {
                        return Ok(DichUse::Mod(p_can, rel));
                    }
                    if da_tham.contains(&p_can) || da_tham.len() >= 16 {
                        return Err((
                            &MODULE_CODES[1],
                            format!(
                                "chu trình `pub use` tại cổng `entry` của gói `{alias}` (VS0702)"
                            ),
                        ));
                    }
                    da_tham.push(p_can.clone());
                    cur_path = p_can;
                }
            }
        }
        unreachable!("vòng lặp cổng entry luôn trả ở đoạn cuối")
    }

    /// **ST-868 (VD-894)** — đích của một `use`/`from` sau khi giải đường dẫn.
    pub(super) fn giai_use_moi(
        &mut self,
        path: &[String],
        tu_dir: &Path,
        owner: &ChuSoHuu,
        cho_dev: bool,
    ) -> Result<DichUse, (&'static vis_diag::Code, String)> {
        let dau = path.first().map(String::as_str).unwrap_or("");
        if dau == "std" {
            let m2 = path.get(1).cloned().unwrap_or_default();
            return Ok(DichUse::Std(m2));
        }
        if dau == "pkg" {
            return self.giai_pkg(path, owner, cho_dev);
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
        let root = match owner {
            ChuSoHuu::Goi(n, v) => self
                .goi_goc
                .iter()
                .find(|(_, (nn, vv))| nn == n && vv == v)
                .map(|(r, _)| r.clone())
                .unwrap_or_else(|| chuan_hoa(&self.goc_du_an)),
            // **ST-880d (ADR-033 §2.3)**: thành viên workspace chỉ thấy trong thư mục chính
            // mình — `use ../other_member/...` thoát biên ⇒ VS0701.
            ChuSoHuu::ThanhVien(n) => match &self.khoa {
                Ok(k) => match k.workspace_members.get(n) {
                    Some(tv) => chuan_hoa(&self.goc_khoa.join(&tv.path)),
                    None => chuan_hoa(&self.goc_du_an),
                },
                Err(_) => chuan_hoa(&self.goc_du_an),
            },
            ChuSoHuu::Goc => chuan_hoa(&self.goc_du_an),
        };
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
                let r = self.rel_cho(&c);
                return Ok(DichUse::Mod(c, r));
            }
        }
        Err((
            &MODULE_CODES[0],
            format!("không thấy tệp module `{ten}` (đã thử .vis/.vish)"),
        ))
    }
}
