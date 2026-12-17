// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880/ST-880b (ADR-026 §2.4)** — kho nguồn gói (`registry` cục bộ/HTTPS Sparse Index,
//! `path` live-read, `url`/`github:`), chuyển `vis.toml` thành yêu cầu giải và đọc nội dung gói.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use vis_core::host::NetHost;
use vis_loader::lock_meta::GoiKhoa;

use super::resolver::{
    BanMeta, ChuSoHuu, KhoNguon, LoiGiai, NguonChiDinh, Resolver, YeuCauDep, YeuCauGoc,
};
use super::semver::{Version, VersionReq};
use super::store::{duong_tuong_doi, GoiNoiDung};
use super::vis_toml::{doc_toml_co_tran, la_ten_hop_le, parse_vis_toml, DepToml, VisToml};

pub const REGISTRY_MAC_DINH: &str = "https://pkg.vifast.org";

/// Chuẩn hoá registry: URL HTTPS giữ nguyên (bỏ `/` cuối); thư mục cục bộ ⇒ tuyệt đối.
pub fn chuan_hoa_registry(s: &str, goc: &Path) -> Result<String, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err("registry rỗng".to_string());
    }
    if t.starts_with("https://") {
        let base = t.trim_end_matches('/');
        if base.len() <= "https://".len() {
            return Err(format!("registry `{s}` thiếu host"));
        }
        return Ok(base.to_string());
    }
    if t.starts_with("http://") {
        return Err(format!(
            "registry `{s}` dùng HTTP không được phép — chỉ hỗ trợ HTTPS hoặc thư mục cục bộ (không hạ cấp)"
        ));
    }
    if t.contains("://") {
        return Err(format!(
            "registry `{s}` có giao thức lạ — chỉ hỗ trợ thư mục hoặc http(s)://"
        ));
    }
    let p = Path::new(t);
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        let g = if goc.is_absolute() {
            goc.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(goc)
        };
        g.join(p)
    };
    let canon = std::fs::canonicalize(&abs).unwrap_or(abs);
    Ok(canon.to_string_lossy().replace('\\', "/"))
}

/// Mở rộng `github:owner/repo@tag` → URL archive `.tar.gz` của GitHub.
pub fn mo_rong_url(s: &str) -> Result<String, String> {
    let t = s.trim();
    if let Some(rest) = t.strip_prefix("github:") {
        let Some((repo, tag)) = rest.split_once('@') else {
            return Err(format!(
                "URL `{s}` thiếu `@tag` (dạng `github:owner/repo@tag`)"
            ));
        };
        let mut it = repo.split('/');
        let (Some(owner), Some(name), None) = (it.next(), it.next(), it.next()) else {
            return Err(format!(
                "URL GitHub `{s}` phải dạng `github:owner/repo@tag`"
            ));
        };
        if owner.is_empty()
            || name.is_empty()
            || tag.is_empty()
            || owner.contains(char::is_whitespace)
            || name.contains(char::is_whitespace)
            || tag.contains(char::is_whitespace)
        {
            return Err(format!("URL GitHub `{s}` không hợp lệ"));
        }
        let base = std::env::var("VIS_GITHUB_BASE")
            .ok()
            .filter(|s| !s.is_empty())
            .map(|s| s.trim_end_matches('/').to_string())
            .unwrap_or_else(|| "https://github.com".to_string());
        return Ok(format!(
            "{base}/{owner}/{name}/archive/refs/tags/{tag}.tar.gz"
        ));
    }
    if t.starts_with("https://") {
        return Ok(t.to_string());
    }
    if t.starts_with("http://") {
        return Err(format!(
            "URL `{s}` dùng HTTP không được phép — chỉ hỗ trợ HTTPS (không hạ cấp)"
        ));
    }
    Err(format!(
        "URL `{s}` không hợp lệ — cần https://… hoặc github:owner/repo@tag"
    ))
}

fn doc_toml_dir(dir: &Path) -> Result<VisToml, String> {
    let p = dir.join("vis.toml");
    let src = doc_toml_co_tran(&p)?;
    parse_vis_toml(&src).map_err(|e| format!("{}: {e}", p.display()))
}

fn entry_cua_dir(dir: &Path, t: &VisToml) -> Option<String> {
    if let Some(e) = &t.entry {
        return Some(e.clone());
    }
    for c in ["src/main.vis", "main.vis", "src/lib.vis", "lib.vis"] {
        if dir.join(c).is_file() {
            return Some(c.to_string());
        }
    }
    None
}

type KhoCache = RefCell<BTreeMap<(String, NguonChiDinh), Result<Vec<BanMeta>, String>>>;

/// Kho nguồn có cache theo `(tên, nguồn)`.
pub struct Catalog<'a> {
    pub goc_du_an: PathBuf,
    pub default_registry: String,
    pub net: &'a mut dyn NetHost,
    pub trust_keys: Vec<[u8; 32]>,
    pub require_sig: bool,
    pub allow_unsigned_local: bool,
    pub offline: bool,
    cache: KhoCache,
}

impl<'a> Catalog<'a> {
    pub fn moi(goc_du_an: PathBuf, default_registry: String, net: &'a mut dyn NetHost) -> Self {
        Catalog {
            goc_du_an,
            default_registry,
            net,
            trust_keys: Vec::new(),
            require_sig: false,
            allow_unsigned_local: false,
            offline: false,
            cache: RefCell::new(BTreeMap::new()),
        }
    }

    /// Chuyển một bảng `[dependencies]`/`[dev-dependencies]` thành yêu cầu giải.
    pub fn chuyen_deps(
        &self,
        deps: &BTreeMap<String, DepToml>,
        base_dir: &Path,
        default_reg: &str,
    ) -> Result<BTreeMap<String, YeuCauDep>, String> {
        let mut out = BTreeMap::new();
        for (alias, dep) in deps {
            if dep.workspace {
                return Err(format!(
                    "`{alias}` dùng `workspace = true` nhưng không có `[workspace.dependencies]` tương ứng"
                ));
            }
            if !la_ten_hop_le(alias) {
                return Err(format!("tên phụ thuộc `{alias}` không hợp lệ"));
            }
            let mut target = dep.package.clone().unwrap_or_else(|| alias.clone());
            let mut req = match &dep.version {
                Some(r) => VersionReq::parse(r)
                    .map_err(|e| format!("ràng buộc của `{alias}` không hợp lệ: {e}"))?,
                None => VersionReq::parse(">=0.0.0").expect("req mặc định"),
            };
            let nguon = if let Some(p) = &dep.path {
                let dir = {
                    let d = Path::new(p);
                    if d.is_absolute() {
                        d.to_path_buf()
                    } else {
                        base_dir.join(d)
                    }
                };
                if !dir.is_dir() {
                    return Err(format!(
                        "phụ thuộc `{alias}`: thư mục `{}` không tồn tại",
                        dir.display()
                    ));
                }
                let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
                let tt = doc_toml_dir(&dir)?;
                if tt.name.is_empty() {
                    return Err(format!("`{}` thiếu `[package]`", dir.display()));
                }
                if let Some(pkg) = &dep.package {
                    if pkg != &tt.name {
                        return Err(format!(
                            "`{alias}.package` = `{pkg}` nhưng `{}` khai tên `{}`",
                            dir.display(),
                            tt.name
                        ));
                    }
                } else if !la_ten_hop_le(alias) {
                    return Err(format!("alias phụ thuộc `{alias}` không hợp lệ"));
                }
                if dep.version.is_none() {
                    // path cố định đúng phiên bản của gói đích
                    target = tt.name.clone();
                    req = VersionReq::parse(&format!("={}", tt.version))
                        .map_err(|e| format!("version `{}` của `{alias}`: {e}", tt.version))?;
                } else if dep.package.is_none() {
                    target = tt.name.clone();
                }
                let rel = duong_tuong_doi(&self.goc_du_an, &dir);
                NguonChiDinh::Path {
                    duong: dir,
                    lock_source: format!("path+{rel}"),
                }
            } else if let Some(u) = &dep.url {
                let url = mo_rong_url(u)?;
                NguonChiDinh::Url { url }
            } else {
                let base = match &dep.registry {
                    Some(r) => {
                        if r.starts_with("https://") || r.starts_with("http://") {
                            chuan_hoa_registry(r, &self.goc_du_an)?
                        } else {
                            chuan_hoa_registry(r, base_dir)?
                        }
                    }
                    None => default_reg.to_string(),
                };
                NguonChiDinh::Registry(base)
            };
            if !la_ten_hop_le(&target) {
                return Err(format!("tên gói `{target}` của `{alias}` không hợp lệ"));
            }
            out.insert(alias.clone(), YeuCauDep { target, req, nguon });
        }
        Ok(out)
    }

    fn ban_tu_thu_muc(
        &self,
        dir: &Path,
        name_yeu_cau: &str,
        nguon: NguonChiDinh,
        source: String,
        default_reg: &str,
    ) -> Result<BanMeta, String> {
        let t = doc_toml_dir(dir)?;
        if t.name.is_empty() {
            return Err(format!("`{}` thiếu `[package]`", dir.display()));
        }
        if t.name != name_yeu_cau {
            return Err(format!(
                "gói trong `{}` khai tên `{}` nhưng đang tìm `{name_yeu_cau}`",
                dir.display(),
                t.name
            ));
        }
        let entry = entry_cua_dir(dir, &t)
            .ok_or_else(|| format!("gói `{}` thiếu entry trong {}", t.name, dir.display()))?;
        if !dir.join(&entry).is_file() {
            return Err(format!(
                "gói `{}`: entry `{entry}` không tồn tại trong {}",
                t.name,
                dir.display()
            ));
        }
        let version = Version::parse(&t.version)
            .map_err(|e| format!("phiên bản của `{}` không hợp lệ: {e}", t.name))?;
        let deps = self.chuyen_deps(&t.dep_specs, dir, default_reg)?;
        let yanked = dir.join(".yanked").exists();
        Ok(BanMeta {
            name: t.name,
            version,
            entry,
            deps,
            yanked,
            source,
            archive_sha256: None,
            tree_sha256: None,
            sig: None,
            nguon,
            vi_tri: Some(std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf())),
            archive: None,
        })
    }

    fn liet_ke_thu(&mut self, ten: &str, nguon: &NguonChiDinh) -> Result<Vec<BanMeta>, String> {
        match nguon {
            NguonChiDinh::Path { duong, lock_source } => {
                let b = self.ban_tu_thu_muc(
                    duong,
                    ten,
                    nguon.clone(),
                    lock_source.clone(),
                    &self.default_registry,
                )?;
                Ok(vec![b])
            }
            NguonChiDinh::Registry(base) => {
                if base.starts_with("http://") {
                    return Err(format!(
                        "{}: registry `{base}` dùng HTTP không được phép — chỉ hỗ trợ HTTPS (không hạ cấp)",
                        vis_diag::code(706)
                    ));
                }
                if base.starts_with("https://") {
                    // Sparse Index HTTPS — triển khai ở ST-880b (cùng hàm `sparse.rs`).
                    super::sparse::liet_ke_https(self, ten, base)
                } else {
                    let dir = Path::new(base).join(ten);
                    if !dir.is_dir() {
                        // Sparse Index cục bộ: `index/.../<ten>.json` + archive `.tar.gz`
                        if Path::new(base).join("index").is_dir() {
                            return super::sparse::liet_ke_cuc_bo(self, ten, base);
                        }
                        return Ok(Vec::new());
                    }
                    let mut ds = Vec::new();
                    let mut loi = Vec::new();
                    if let Ok(rd) = std::fs::read_dir(&dir) {
                        let mut con: Vec<PathBuf> =
                            rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
                        con.sort();
                        for vd in con {
                            if !vd.is_dir() {
                                continue;
                            }
                            let Some(vs) = vd.file_name().and_then(|s| s.to_str()) else {
                                continue;
                            };
                            if Version::parse(vs).is_err() {
                                continue;
                            }
                            let source = format!("registry+{base}");
                            match self.ban_tu_thu_muc(&vd, ten, nguon.clone(), source, base) {
                                Ok(b) => {
                                    // **ST-1263**: registry thư mục cũng phải tuân thủ
                                    // `--require-sig`/khoá tin cậy như sparse/HTTPS.
                                    super::sparse::kiem_ky(self, base, &b)?;
                                    ds.push(b);
                                }
                                Err(e) => loi.push(e),
                            }
                        }
                    }
                    if ds.is_empty() && !loi.is_empty() {
                        return Err(loi.remove(0));
                    }
                    Ok(ds)
                }
            }
            NguonChiDinh::Url { url } => super::url_pkg::liet_ke_url(self, ten, url, nguon),
        }
    }

    /// Đọc nội dung đầy đủ của một gói đã chọn.
    pub fn doc_noi_dung(&mut self, m: &BanMeta) -> Result<GoiNoiDung, String> {
        match &m.nguon {
            NguonChiDinh::Path { duong, .. } => {
                let g = GoiNoiDung::tu_thu_muc(duong, Some(&m.entry))?;
                if g.name != m.name || g.version != m.version.to_string() {
                    return Err(format!(
                        "gói path `{}` đổi tên/phiên bản giữa chừng",
                        duong.display()
                    ));
                }
                Ok(g)
            }
            NguonChiDinh::Registry(base) => {
                if base.starts_with("http://") {
                    return Err(format!(
                        "{}: registry `{base}` dùng HTTP không được phép — chỉ hỗ trợ HTTPS (không hạ cấp)",
                        vis_diag::code(706)
                    ));
                }
                if base.starts_with("https://") {
                    return super::sparse::tai_noi_dung(self, m, base);
                }
                if let Some(dir) = &m.vi_tri {
                    if dir.join("vis.toml").is_file() {
                        super::sparse::kiem_ky(self, base, m)?;
                        let g = GoiNoiDung::tu_thu_muc(dir, Some(&m.entry))?;
                        return Ok(g);
                    }
                }
                if Path::new(base).join("index").is_dir() {
                    return super::sparse::tai_noi_dung(self, m, base);
                }
                Err(format!(
                    "không tìm thấy nội dung `{}@{}` trong registry `{base}`",
                    m.name, m.version
                ))
            }
            NguonChiDinh::Url { url } => super::url_pkg::tai_noi_dung_url(self, m, url),
        }
    }
}

impl KhoNguon for Catalog<'_> {
    fn liet_ke(&mut self, ten: &str, nguon: &NguonChiDinh) -> Result<Vec<BanMeta>, String> {
        let key = (ten.to_string(), nguon.clone());
        if let Some(r) = self.cache.borrow().get(&key) {
            return r.clone();
        }
        let r = self.liet_ke_thu(ten, nguon);
        self.cache.borrow_mut().insert(key, r.clone());
        r
    }
}

/// Cấu hình dự án đã đọc (root + workspace members).
pub struct DuAn {
    pub goc: PathBuf,
    pub root: VisToml,
    pub root_src: String,
    pub thanh_vien: Vec<ThanhVien>,
}

pub struct ThanhVien {
    pub ten: String,
    pub path: String,
    pub dir: PathBuf,
    pub tom: VisToml,
    pub src: String,
}

/// Đọc `vis.toml` gốc và các thành viên workspace.
pub fn doc_du_an(goc: &Path) -> Result<DuAn, String> {
    let p = goc.join("vis.toml");
    let root_src = doc_toml_co_tran(&p)?;
    let root = parse_vis_toml(&root_src).map_err(|e| format!("{}: {e}", p.display()))?;
    let mut thanh_vien = Vec::new();
    if let Some(ws) = &root.workspace {
        for m in &ws.members {
            let dir = goc.join(m);
            let mp = dir.join("vis.toml");
            let src = doc_toml_co_tran(&mp)?;
            let tom = parse_vis_toml(&src).map_err(|e| format!("{}: {e}", mp.display()))?;
            if tom.name.is_empty() {
                return Err(format!(
                    "thành viên `{m}`: `{}` thiếu `[package].name`",
                    mp.display()
                ));
            }
            if thanh_vien.iter().any(|tv: &ThanhVien| tv.ten == tom.name) {
                return Err(format!("trùng tên thành viên `{}`", tom.name));
            }
            thanh_vien.push(ThanhVien {
                ten: tom.name.clone(),
                path: m.clone(),
                dir,
                tom,
                src,
            });
        }
    }
    Ok(DuAn {
        goc: goc.to_path_buf(),
        root,
        root_src,
        thanh_vien,
    })
}

/// Giải `workspace = true` của một phụ thuộc theo `[workspace.dependencies]` của gốc.
pub fn hieu_luc_dep(
    alias: &str,
    dep: &DepToml,
    ws_deps: &BTreeMap<String, DepToml>,
) -> Result<DepToml, String> {
    if !dep.workspace {
        return Ok(dep.clone());
    }
    let Some(w) = ws_deps.get(alias) else {
        return Err(format!(
            "`{alias}` khai `workspace = true` nhưng `[workspace.dependencies]` không có `{alias}`"
        ));
    };
    if w.workspace {
        return Err(format!(
            "`[workspace.dependencies].{alias}` không được `workspace = true`"
        ));
    }
    let mut d = w.clone();
    if dep.package.is_some() {
        d.package = dep.package.clone();
    }
    Ok(d)
}

/// Băm manifest của dự án (gốc; nếu workspace gồm cả các thành viên theo thứ tự tên).
pub fn bam_manifest_du_an(da: &DuAn) -> String {
    if da.thanh_vien.is_empty() {
        return super::vis_toml::bam_vis_toml(&da.root_src);
    }
    let mut s = da.root_src.clone();
    let mut ds: Vec<&ThanhVien> = da.thanh_vien.iter().collect();
    ds.sort_by(|a, b| a.ten.as_bytes().cmp(b.ten.as_bytes()));
    for tv in ds {
        s.push_str("\n# member ");
        s.push_str(&tv.path);
        s.push('\n');
        s.push_str(&tv.src);
    }
    super::vis_toml::bam_vis_toml(&s)
}

/// Dựng các yêu cầu gốc/thành viên cho bộ giải.
pub fn yeu_cau_du_an(
    da: &DuAn,
    cat: &Catalog<'_>,
    default_reg: &str,
) -> Result<Vec<YeuCauGoc>, String> {
    let mut out = Vec::new();
    let ws_deps = da
        .root
        .workspace
        .as_ref()
        .map(|w| w.dependencies.clone())
        .unwrap_or_default();
    let mut root_dep_specs = BTreeMap::new();
    for (a, d) in &da.root.dep_specs {
        root_dep_specs.insert(a.clone(), hieu_luc_dep(a, d, &ws_deps)?);
    }
    let mut root_dev_specs = BTreeMap::new();
    for (a, d) in &da.root.dev_dep_specs {
        root_dev_specs.insert(a.clone(), hieu_luc_dep(a, d, &ws_deps)?);
    }
    let root_deps = cat.chuyen_deps(&root_dep_specs, &da.goc, default_reg)?;
    for (alias, dep) in root_deps {
        out.push(YeuCauGoc {
            owner: ChuSoHuu::Goc,
            alias,
            dep,
        });
    }
    let root_dev = cat.chuyen_deps(&root_dev_specs, &da.goc, default_reg)?;
    for (alias, dep) in root_dev {
        out.push(YeuCauGoc {
            owner: ChuSoHuu::Goc,
            alias,
            dep,
        });
    }
    for tv in &da.thanh_vien {
        let mut ds = BTreeMap::new();
        for (a, d) in &tv.tom.dep_specs {
            ds.insert(a.clone(), hieu_luc_dep(a, d, &ws_deps)?);
        }
        let deps = cat.chuyen_deps(&ds, &tv.dir, default_reg)?;
        for (alias, dep) in deps {
            out.push(YeuCauGoc {
                owner: ChuSoHuu::ThanhVien(tv.ten.clone()),
                alias,
                dep,
            });
        }
        let mut dvs = BTreeMap::new();
        for (a, d) in &tv.tom.dev_dep_specs {
            dvs.insert(a.clone(), hieu_luc_dep(a, d, &ws_deps)?);
        }
        let devs = cat.chuyen_deps(&dvs, &tv.dir, default_reg)?;
        for (alias, dep) in devs {
            out.push(YeuCauGoc {
                owner: ChuSoHuu::ThanhVien(tv.ten.clone()),
                alias,
                dep,
            });
        }
    }
    Ok(out)
}

/// Dựng `vis.lock` v4 + nội dung các gói từ lời giải.
pub struct KetQuaGiai {
    pub khoa: super::lock_meta::Khoa,
    pub noi_dung: Vec<GoiNoiDung>,
}

pub fn dung_khoa_va_noi_dung(
    da: &DuAn,
    giai: LoiGiai,
    cat: &mut Catalog<'_>,
    checksum_db: Option<String>,
) -> Result<KetQuaGiai, String> {
    let mut goi_khoa = Vec::new();
    let mut noi_dung = Vec::new();
    for m in &giai.chon {
        let g = cat.doc_noi_dung(m)?;
        if let Some(t) = &m.tree_sha256 {
            if t != &g.tree_sha256 {
                return Err(format!(
                    "{}: `tree_sha256` tính được lệch metadata (`{}` vs `{t}`)",
                    m.name, g.tree_sha256
                ));
            }
        }
        let la_path = matches!(m.nguon, NguonChiDinh::Path { .. });
        let deps_lock = giai.deps_lock(&ChuSoHuu::Goi(m.name.clone(), m.version.to_string()));
        let mut kh = m.clone();
        kh.tree_sha256 = if la_path {
            None
        } else {
            Some(g.tree_sha256.clone())
        };
        goi_khoa.push(GoiKhoa {
            name: kh.name.clone(),
            version: kh.version.to_string(),
            source: kh.source.clone(),
            entry: kh.entry.clone(),
            archive_sha256: kh.archive_sha256.clone(),
            tree_sha256: kh.tree_sha256.clone(),
            sig: kh.sig.clone(),
            deps: deps_lock,
        });
        noi_dung.push(g);
    }
    // Lọc cap theo aliases của từng bảng để tách deps/dev_deps.
    let mut root_deps = BTreeMap::new();
    let mut root_dev = BTreeMap::new();
    for alias in da.root.dep_specs.keys() {
        if let Some((n, v)) = giai.cap.get(&(ChuSoHuu::Goc, alias.clone())) {
            root_deps.insert(alias.clone(), format!("{n}@{v}"));
        }
    }
    for alias in da.root.dev_dep_specs.keys() {
        if let Some((n, v)) = giai.cap.get(&(ChuSoHuu::Goc, alias.clone())) {
            root_dev.insert(alias.clone(), format!("{n}@{v}"));
        }
    }
    let mut members = BTreeMap::new();
    for tv in &da.thanh_vien {
        let mut deps = BTreeMap::new();
        for alias in tv.tom.dep_specs.keys() {
            if let Some((n, v)) = giai
                .cap
                .get(&(ChuSoHuu::ThanhVien(tv.ten.clone()), alias.clone()))
            {
                deps.insert(alias.clone(), format!("{n}@{v}"));
            }
        }
        let mut dev = BTreeMap::new();
        for alias in tv.tom.dev_dep_specs.keys() {
            if let Some((n, v)) = giai
                .cap
                .get(&(ChuSoHuu::ThanhVien(tv.ten.clone()), alias.clone()))
            {
                dev.insert(alias.clone(), format!("{n}@{v}"));
            }
        }
        members.insert(
            tv.ten.clone(),
            super::lock_meta::ThanhVienKhoa {
                path: tv.path.clone(),
                deps,
                dev_deps: dev,
            },
        );
    }
    goi_khoa.sort_by(|a, b| {
        a.name.as_bytes().cmp(b.name.as_bytes()).then_with(|| {
            let va = Version::parse(&a.version).ok();
            let vb = Version::parse(&b.version).ok();
            va.cmp(&vb)
        })
    });
    let khoa = super::lock_meta::Khoa {
        manifest_hash: Some(bam_manifest_du_an(da)),
        checksum_db: Some(checksum_db.unwrap_or_else(|| "offline".to_string())),
        root_deps,
        root_dev_deps: root_dev,
        workspace_members: members,
        goi: goi_khoa,
    };
    Ok(KetQuaGiai { khoa, noi_dung })
}

/// **ST-889** — giải toàn dự án với bảng ghim cứng `(name, compat_major) → version` cho
/// `update <tên>`. `ghim` rỗng ⇒ hành vi cũ nguyên vẹn.
pub fn giai_moi_ghim(
    cwd: &Path,
    tc: &super::lenh::TuyChon,
    net: &mut dyn NetHost,
    ghim: &BTreeMap<(String, (u64, u64)), String>,
) -> Result<(DuAn, KetQuaGiai), String> {
    let da = doc_du_an(cwd)?;
    giai_tu_du_an(da, tc, net, ghim)
}

/// **ST-1184 (VD-927 0.8-E)** — giải từ `DuAn` đã dựng sẵn (dry-run: manifest gốc giả định
/// trong bộ nhớ, không ghi `vis.toml`); caller thật dùng `giai_moi_ghim`.
pub fn giai_tu_du_an(
    da: DuAn,
    tc: &super::lenh::TuyChon,
    net: &mut dyn NetHost,
    ghim: &BTreeMap<(String, (u64, u64)), String>,
) -> Result<(DuAn, KetQuaGiai), String> {
    let cwd = da.goc.clone();
    let default_reg = super::lenh::default_registry(&cwd, tc)?;
    let keys = super::gop_trust_keys(&da.root, &tc.keys)?;
    let mut cat = Catalog::moi(cwd, default_reg.clone(), net);
    cat.trust_keys = keys;
    cat.require_sig = tc.require_sig;
    cat.allow_unsigned_local = tc.allow_unsigned;
    cat.offline = tc.offline;
    let reqs: Vec<YeuCauGoc> = yeu_cau_du_an(&da, &cat, &default_reg)?;
    let giai = {
        let mut r = Resolver::moi(&mut cat);
        r.dat_ghim_cung(ghim);
        r.giai(&reqs)
            .map_err(|e| format!("{}: {e}", vis_diag::code(704)))?
    };
    let kq = dung_khoa_va_noi_dung(&da, giai, &mut cat, Some("offline".to_string()))?;
    Ok((da, kq))
}

/// Giải toàn dự án không ghim (tương đương `giai_moi_ghim` với bảng rỗng).
pub fn giai_moi(
    cwd: &Path,
    tc: &super::lenh::TuyChon,
    net: &mut dyn NetHost,
) -> Result<(DuAn, KetQuaGiai), String> {
    giai_moi_ghim(cwd, tc, net, &BTreeMap::new())
}

/// **ST-1184 (VD-927 0.8-E)** — giải từ `DuAn` đã dựng sẵn (dry-run `add`/`remove`).
pub fn giai_tu_moi(
    da: DuAn,
    tc: &super::lenh::TuyChon,
    net: &mut dyn NetHost,
) -> Result<(DuAn, KetQuaGiai), String> {
    giai_tu_du_an(da, tc, net, &BTreeMap::new())
}
