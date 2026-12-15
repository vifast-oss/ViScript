// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.3)** — chủ sở hữu tệp, tập phụ thuộc được phép và giải
//! `use pkg/<alias>[/<module>]` (Strict Isolation, dev-dep, đa major).

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use vis_diag::{MODULE_CODES, NAME_CODES};

use crate::lock_meta::{GoiKhoa, Khoa};

use super::super::duong_dan::{
    chon_tep_pkg, chuan_hoa, goc_goi_dir, kiem_cay_goi, rel_cua, ung_vien,
};
use super::{DichUse, Nap};

/// Chủ sở hữu một tệp đang nạp — quyết định tập phụ thuộc được phép (`ADR-026` §2.3).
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

    /// **ST-880 (ADR-026 §2.3)**: `use pkg/<alias>[/<module>]` — Strict Dependency Isolation
    /// (cấm phantom ⇒ `VS0706`, dev-dep ở mã sản phẩm ⇒ `VS0301`), đa major theo `(name, ver)`.
    fn giai_pkg(
        &mut self,
        seg: &[String],
        owner: &ChuSoHuu,
        cho_dev: bool,
    ) -> Result<(PathBuf, String), (&'static vis_diag::Code, String)> {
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
        let relpath = chon_tep_pkg(&root, &g, &seg[2..])
            .map_err(|e| (&MODULE_CODES[5], format!("{e} (VS0706)")))?;
        let full = chuan_hoa(&root.join(&relpath));
        if !full.starts_with(&root) {
            return Err((
                &MODULE_CODES[5],
                format!("đường dẫn `{relpath}` của gói `{name}@{ver}` thoát biên (VS0706)"),
            ));
        }
        let rel = format!("pkg/{name}@{ver}/{relpath}");
        Ok((full, rel))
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
            let (p, r) = self.giai_pkg(path, owner, cho_dev)?;
            return Ok(DichUse::Mod(p, r));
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
            _ => chuan_hoa(&self.goc_du_an),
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
