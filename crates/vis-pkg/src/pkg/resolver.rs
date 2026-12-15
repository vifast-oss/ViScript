// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 / ST-880b (ADR-026 §2.3)** — bộ giải MVS **đa major** tất định.
//!
//! Khoá hợp nhất là `(name, compat_major)`: với `major ≥ 1` là `(major, 0)`, với `0.x` là
//! `(0, minor)`. Trong cùng compat major chọn đúng **một** bản nhỏ nhất không `yanked` thoả mọi
//! ràng buộc (quay lui khi ngõ cụt); các major khác nhau (`web@1.x` và `web@2.x`) cùng tồn tại.
//! Bốn nguồn (`registry`, `path`, `url`, Sparse Index) đi qua trait [`KhoNguon`].

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::semver::{Version, VersionReq};

/// Nơi lấy gói cho một cạnh phụ thuộc.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum NguonChiDinh {
    /// Registry (URL HTTPS hoặc thư mục cục bộ đã chuẩn hoá).
    Registry(String),
    /// Nguồn `path` live-read: đường dẫn tuyệt đối + chuỗi `source` tương đối ghi vào lock.
    Path { duong: PathBuf, lock_source: String },
    /// Nguồn `url` `.tar.gz` trực tiếp (đã mở rộng `github:`).
    Url { url: String },
}

/// Một cạnh phụ thuộc cần giải.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YeuCauDep {
    pub target: String,
    pub req: VersionReq,
    pub nguon: NguonChiDinh,
}

/// Metadata một phiên bản gói trong kho nguồn.
#[derive(Debug, Clone)]
pub struct BanMeta {
    pub name: String,
    pub version: Version,
    pub entry: String,
    pub deps: BTreeMap<String, YeuCauDep>,
    pub yanked: bool,
    /// `source` ghi vào `vis.lock` (vd `registry+https://…`, `path+../mylib`, `url+https://…`).
    pub source: String,
    pub archive_sha256: Option<String>,
    pub tree_sha256: Option<String>,
    pub sig: Option<String>,
    pub nguon: NguonChiDinh,
    /// Vị trí cục bộ (thư mục gói hoặc archive đã tải) nếu có.
    pub vi_tri: Option<PathBuf>,
    /// Đường dẫn archive tương đối trong Sparse Index (nếu có).
    pub archive: Option<String>,
}

/// Kho nguồn cung cấp danh sách phiên bản theo `(tên, nguồn)`.
pub trait KhoNguon {
    fn liet_ke(&mut self, ten: &str, nguon: &NguonChiDinh) -> Result<Vec<BanMeta>, String>;
}

/// Chủ sở hữu một tập cạnh phụ thuộc.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ChuSoHuu {
    Goc,
    ThanhVien(String),
    Goi(String, String),
}

impl ChuSoHuu {
    pub fn mo_ta(&self) -> String {
        match self {
            ChuSoHuu::Goc => "gốc".to_string(),
            ChuSoHuu::ThanhVien(n) => format!("thành viên {n}"),
            ChuSoHuu::Goi(n, v) => format!("{n}@{v}"),
        }
    }
}

/// Một ràng buộc gốc/thành viên đưa vào bộ giải.
#[derive(Debug, Clone)]
pub struct YeuCauGoc {
    pub owner: ChuSoHuu,
    pub alias: String,
    pub dep: YeuCauDep,
}

/// Kết quả giải: các gói đã chọn + ánh xạ `(owner, alias) → (name, version)`.
#[derive(Debug, Clone, Default)]
pub struct LoiGiai {
    pub chon: Vec<BanMeta>,
    pub cap: BTreeMap<(ChuSoHuu, String), (String, String)>,
}

impl LoiGiai {
    /// Các cạnh phụ thuộc của một chủ sở hữu dạng `alias → name@ver` để ghi lock.
    pub fn deps_lock(&self, owner: &ChuSoHuu) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for ((o, alias), (name, ver)) in &self.cap {
            if o == owner {
                out.insert(alias.clone(), format!("{name}@{ver}"));
            }
        }
        out
    }
}

/// Lỗi không giải được kèm chuỗi ràng buộc (in thành `VS0704` ở tầng CLI).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoiXungDot {
    pub ten: String,
    pub rang_buoc: Vec<(String, VersionReq)>,
    pub co: Vec<Version>,
    pub loi_manh: Vec<String>,
}

impl LoiXungDot {
    pub fn chuoi_rang_buoc(&self) -> String {
        let mut ds: Vec<String> = self
            .rang_buoc
            .iter()
            .map(|(nguon, req)| format!("`{req}` (từ {nguon})"))
            .collect();
        ds.sort();
        ds.dedup();
        ds.join(" + ")
    }
}

impl std::fmt::Display for LoiXungDot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "không phiên bản `{}` nào thoả đồng thời {}",
            self.ten,
            self.chuoi_rang_buoc()
        )?;
        if self.co.is_empty() {
            write!(f, "; kho nguồn không có phiên bản `{}` nào", self.ten)?;
        } else {
            let ds: Vec<String> = self.co.iter().map(ToString::to_string).collect();
            write!(f, "; kho có: {}", ds.join(", "))?;
        }
        if let Some(dau) = self.loi_manh.first() {
            write!(f, "; lỗi: {dau}")?;
        }
        Ok(())
    }
}

impl std::error::Error for LoiXungDot {}

/// Khoá compat major: `major ≥ 1` → `(major, 0)`; `0.x` → `(0, minor)`.
pub fn compat_major(v: &Version) -> (u64, u64) {
    if v.major >= 1 {
        (v.major, 0)
    } else {
        (0, v.minor)
    }
}

type Compat = (u64, u64);
type KhoaGoi = (String, Compat);

#[derive(Clone)]
struct TrangThai {
    chon: BTreeMap<KhoaGoi, BanMeta>,
    cap: BTreeMap<(ChuSoHuu, String), (String, String)>,
    rang: BTreeMap<KhoaGoi, Vec<(String, VersionReq)>>,
}

pub struct Resolver<'a> {
    kho: &'a mut dyn KhoNguon,
    xung_dot: Option<LoiXungDot>,
    /// **ST-889**: ghim cứng phiên bản cho gói ngoài mục tiêu `update <tên>`.
    ghim_cung: BTreeMap<KhoaGoi, Version>,
}

impl<'a> Resolver<'a> {
    pub fn moi(kho: &'a mut dyn KhoNguon) -> Self {
        Resolver {
            kho,
            xung_dot: None,
            ghim_cung: BTreeMap::new(),
        }
    }

    /// **ST-889**: ghim cứng `(name, compat_major) → version` (dùng cho `update <tên>`);
    /// ràng buộc sau phải khớp đúng version đã ghim, mâu thuẫn ⇒ giải thất bại để tầng gọi quyết định.
    pub fn dat_ghim_cung(&mut self, ghim: &BTreeMap<(String, (u64, u64)), String>) {
        self.ghim_cung.clear();
        for ((name, comp), ver) in ghim {
            if let Ok(v) = Version::parse(ver) {
                self.ghim_cung.insert((name.clone(), *comp), v);
            }
        }
    }

    fn ghi_nho(&mut self, xd: LoiXungDot) {
        let thay = match &self.xung_dot {
            None => true,
            Some(cu) => {
                xd.rang_buoc.len() > cu.rang_buoc.len()
                    || (xd.rang_buoc.len() == cu.rang_buoc.len() && xd.ten < cu.ten)
            }
        };
        if thay {
            self.xung_dot = Some(xd);
        }
    }

    fn giai_re(&mut self, goc: &[YeuCauGoc]) -> Option<TrangThai> {
        let tt = TrangThai {
            chon: BTreeMap::new(),
            cap: BTreeMap::new(),
            rang: BTreeMap::new(),
        };
        self.tim(&tt, goc)
    }

    fn tim(&mut self, tt: &TrangThai, pending: &[YeuCauGoc]) -> Option<TrangThai> {
        let Some((yc, rest)) = pending.split_first() else {
            return Some(tt.clone());
        };
        let owner_ten = yc.owner.mo_ta();
        // 1) Thử ghép vào gói đã chọn cùng tên và thoả ràng buộc (ưu tiên phiên bản nhỏ nhất).
        let mut da_chon: Vec<(KhoaGoi, BanMeta)> = tt
            .chon
            .iter()
            .filter(|(_, m)| {
                m.name == yc.dep.target && yc.dep.req.khop(&m.version) && m.nguon == yc.dep.nguon
            })
            .map(|(k, m)| (k.clone(), m.clone()))
            .collect();
        da_chon.sort_by_key(|a| a.1.version);
        for (khoa, m) in &da_chon {
            let mut tt2 = tt.clone();
            tt2.cap.insert(
                (yc.owner.clone(), yc.alias.clone()),
                (m.name.clone(), m.version.to_string()),
            );
            tt2.rang
                .entry(khoa.clone())
                .or_default()
                .push((owner_ten.clone(), yc.dep.req.clone()));
            if let Some(kq) = self.tim(&tt2, rest) {
                return Some(kq);
            }
        }
        // 2) Lấy danh sách phiên bản từ kho nguồn.
        let ds = match self.kho.liet_ke(&yc.dep.target, &yc.dep.nguon) {
            Ok(d) => d,
            Err(e) => {
                self.ghi_nho(LoiXungDot {
                    ten: yc.dep.target.clone(),
                    rang_buoc: vec![(owner_ten, yc.dep.req.clone())],
                    co: Vec::new(),
                    loi_manh: vec![e],
                });
                return None;
            }
        };
        let co: Vec<Version> = ds.iter().map(|m| m.version).collect();
        let mut ung: Vec<BanMeta> = ds
            .iter()
            .filter(|m| m.name == yc.dep.target && !m.yanked && yc.dep.req.khop(&m.version))
            .cloned()
            .collect();
        if !self.ghim_cung.is_empty() {
            ung.retain(|m| {
                let key = (m.name.clone(), compat_major(&m.version));
                self.ghim_cung.get(&key).is_none_or(|pv| pv == &m.version)
            });
        }
        ung.sort_by_key(|a| a.version);
        if ung.is_empty() {
            let mut rb = vec![(owner_ten, yc.dep.req.clone())];
            for (k, v) in &tt.rang {
                if k.0 == yc.dep.target {
                    rb.extend(v.clone());
                }
            }
            self.ghi_nho(LoiXungDot {
                ten: yc.dep.target.clone(),
                rang_buoc: rb,
                co,
                loi_manh: Vec::new(),
            });
            return None;
        }
        // 3) Thử từng ứng viên (tăng dần — MVS), tôn trọng một phiên bản / compat major.
        for m in ung {
            let comp = compat_major(&m.version);
            let key = (m.name.clone(), comp);
            if let Some(sel) = tt.chon.get(&key) {
                if sel.version != m.version || sel.nguon != m.nguon {
                    let mut rb = tt.rang.get(&key).cloned().unwrap_or_default();
                    rb.push((owner_ten.clone(), yc.dep.req.clone()));
                    let ly_do = if sel.version != m.version {
                        format!(
                            "compat {:?} đã chọn `{}@{}` (không thể chọn thêm `{}`)",
                            comp, sel.name, sel.version, m.version
                        )
                    } else {
                        format!(
                            "đã chọn `{}@{}` từ nguồn `{}` — không thể dùng lại cho nguồn `{}`",
                            sel.name, sel.version, sel.source, m.source
                        )
                    };
                    self.ghi_nho(LoiXungDot {
                        ten: yc.dep.target.clone(),
                        rang_buoc: rb,
                        co: co.clone(),
                        loi_manh: vec![ly_do],
                    });
                }
                continue;
            }
            let mut tt2 = tt.clone();
            tt2.chon.insert(key.clone(), m.clone());
            tt2.rang
                .entry(key.clone())
                .or_default()
                .push((owner_ten.clone(), yc.dep.req.clone()));
            let ver_s = m.version.to_string();
            tt2.cap.insert(
                (yc.owner.clone(), yc.alias.clone()),
                (m.name.clone(), ver_s.clone()),
            );
            // Đưa deps của gói mới chọn lên trước phần còn lại (tất định theo BTreeMap alias).
            let mut rest2: Vec<YeuCauGoc> = Vec::with_capacity(rest.len() + m.deps.len());
            for (alias, d) in &m.deps {
                rest2.push(YeuCauGoc {
                    owner: ChuSoHuu::Goi(m.name.clone(), ver_s.clone()),
                    alias: alias.clone(),
                    dep: d.clone(),
                });
            }
            rest2.extend_from_slice(rest);
            if let Some(kq) = self.tim(&tt2, &rest2) {
                return Some(kq);
            }
        }
        None
    }

    /// Giải toàn bộ đồ thị từ các ràng buộc gốc/thành viên.
    pub fn giai(&mut self, goc: &[YeuCauGoc]) -> Result<LoiGiai, LoiXungDot> {
        self.xung_dot = None;
        let Some(tt) = self.giai_re(goc) else {
            return Err(self.xung_dot.take().unwrap_or_else(|| LoiXungDot {
                ten: goc
                    .first()
                    .map(|y| y.dep.target.clone())
                    .unwrap_or_default(),
                rang_buoc: Vec::new(),
                co: Vec::new(),
                loi_manh: Vec::new(),
            }));
        };
        let mut chon: Vec<BanMeta> = tt.chon.values().cloned().collect();
        chon.sort_by(|a, b| {
            a.name
                .as_bytes()
                .cmp(b.name.as_bytes())
                .then_with(|| a.version.cmp(&b.version))
        });
        Ok(LoiGiai { chon, cap: tt.cap })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    struct KhoGia(BTreeMap<String, Vec<BanMeta>>);
    impl KhoNguon for KhoGia {
        fn liet_ke(&mut self, ten: &str, _nguon: &NguonChiDinh) -> Result<Vec<BanMeta>, String> {
            Ok(self.0.get(ten).cloned().unwrap_or_default())
        }
    }

    fn meta(ten: &str, ver: &str, deps: &[(&str, &str, &str)]) -> BanMeta {
        let mut d = BTreeMap::new();
        for (alias, target, req) in deps {
            d.insert(
                alias.to_string(),
                YeuCauDep {
                    target: target.to_string(),
                    req: VersionReq::parse(req).unwrap(),
                    nguon: NguonChiDinh::Registry("reg".into()),
                },
            );
        }
        BanMeta {
            name: ten.into(),
            version: Version::parse(ver).unwrap(),
            entry: "src/lib.vis".into(),
            deps: d,
            yanked: false,
            source: "registry+reg".into(),
            archive_sha256: None,
            tree_sha256: None,
            sig: None,
            nguon: NguonChiDinh::Registry("reg".into()),
            vi_tri: None,
            archive: None,
        }
    }

    fn req(alias: &str, target: &str, r: &str) -> YeuCauGoc {
        YeuCauGoc {
            owner: ChuSoHuu::Goc,
            alias: alias.into(),
            dep: YeuCauDep {
                target: target.into(),
                req: VersionReq::parse(r).unwrap(),
                nguon: NguonChiDinh::Registry("reg".into()),
            },
        }
    }

    #[test]
    fn da_major_cung_ton_tai() {
        let mut m = BTreeMap::new();
        m.insert(
            "a".to_string(),
            vec![meta("a", "1.0.0", &[("c", "c", "^1.0.0")])],
        );
        m.insert(
            "b".to_string(),
            vec![meta("b", "1.0.0", &[("c", "c", "^2.0.0")])],
        );
        m.insert(
            "c".to_string(),
            vec![meta("c", "1.2.0", &[]), meta("c", "2.0.1", &[])],
        );
        let mut kho = KhoGia(m);
        let mut r = Resolver::moi(&mut kho);
        let g = r
            .giai(&[req("a", "a", "^1.0.0"), req("b", "b", "^1.0.0")])
            .unwrap();
        assert_eq!(g.chon.len(), 4);
        assert!(g
            .chon
            .iter()
            .any(|x| x.name == "c" && x.version.to_string() == "1.2.0"));
        assert!(g
            .chon
            .iter()
            .any(|x| x.name == "c" && x.version.to_string() == "2.0.1"));
        let da = g.deps_lock(&ChuSoHuu::Goi("a".into(), "1.0.0".into()));
        assert_eq!(da.get("c").map(String::as_str), Some("c@1.2.0"));
        let db = g.deps_lock(&ChuSoHuu::Goi("b".into(), "1.0.0".into()));
        assert_eq!(db.get("c").map(String::as_str), Some("c@2.0.1"));
    }

    #[test]
    fn mvs_chon_nho_nhat_va_quay_lui() {
        let mut m = BTreeMap::new();
        m.insert(
            "a".to_string(),
            vec![meta("a", "1.0.0", &[("b", "b", ">=1.0.0")])],
        );
        m.insert(
            "b".to_string(),
            vec![
                meta("b", "1.0.0", &[("c", "c", "^9.0.0")]),
                meta("b", "1.1.0", &[("c", "c", "^1.0.0")]),
            ],
        );
        m.insert("c".to_string(), vec![meta("c", "1.2.0", &[])]);
        let mut kho = KhoGia(m);
        let g = Resolver::moi(&mut kho)
            .giai(&[req("a", "a", "^1.0.0")])
            .unwrap();
        let b = g.chon.iter().find(|x| x.name == "b").unwrap();
        assert_eq!(b.version.to_string(), "1.1.0");
    }

    #[test]
    fn ghim_cung_giu_ban_cu_va_loi_khi_buoc_doi() {
        let mut m = BTreeMap::new();
        m.insert(
            "a".to_string(),
            vec![meta("a", "1.0.0", &[("b", "b", ">=1.0.0")])],
        );
        m.insert(
            "b".to_string(),
            vec![meta("b", "1.0.0", &[]), meta("b", "1.1.0", &[])],
        );
        let mut ghim = BTreeMap::new();
        ghim.insert(("b".to_string(), (1, 0)), "1.0.0".to_string());
        let mut kho = KhoGia(m);
        let mut r = Resolver::moi(&mut kho);
        r.dat_ghim_cung(&ghim);
        let g = r.giai(&[req("a", "a", "^1.0.0")]).unwrap();
        let b = g.chon.iter().find(|x| x.name == "b").unwrap();
        assert_eq!(b.version.to_string(), "1.0.0");
        let mut kho2 = KhoGia({
            let mut x = BTreeMap::new();
            x.insert(
                "b".to_string(),
                vec![meta("b", "1.0.0", &[]), meta("b", "1.1.0", &[])],
            );
            x
        });
        let mut r2 = Resolver::moi(&mut kho2);
        r2.dat_ghim_cung(&ghim);
        let e = r2.giai(&[req("b", "b", ">=1.1.0")]).unwrap_err();
        assert!(e.to_string().contains('b'), "{e}");
    }

    #[test]
    fn xung_dot_nguon_khac_khong_dung_ke() {
        struct KhoNguonHai(Vec<BanMeta>);
        impl KhoNguon for KhoNguonHai {
            fn liet_ke(&mut self, ten: &str, nguon: &NguonChiDinh) -> Result<Vec<BanMeta>, String> {
                Ok(self
                    .0
                    .iter()
                    .filter(|m| m.name == ten && &m.nguon == nguon)
                    .cloned()
                    .collect())
            }
        }
        let mut ma = meta("a", "1.0.0", &[("x", "x", "^1.0.0")]);
        let mut mb = meta("b", "1.0.0", &[("x", "x", "^1.0.0")]);
        ma.nguon = NguonChiDinh::Registry("reg-a".into());
        ma.source = "registry+reg-a".into();
        mb.nguon = NguonChiDinh::Registry("reg-b".into());
        mb.source = "registry+reg-b".into();
        let mut mx_a = meta("x", "1.0.0", &[]);
        mx_a.nguon = NguonChiDinh::Registry("reg-a".into());
        mx_a.source = "registry+reg-a".into();
        let mut mx_b = meta("x", "1.0.0", &[]);
        mx_b.nguon = NguonChiDinh::Registry("reg-b".into());
        mx_b.source = "registry+reg-b".into();
        let mut kho = KhoNguonHai(vec![ma, mx_a, mx_b, mb]);
        let mut r = Resolver::moi(&mut kho);
        let e = r
            .giai(&[req("a", "a", "^1.0.0"), req("b", "b", "^1.0.0")])
            .unwrap_err()
            .to_string();
        assert!(e.contains("nguồn"), "{e}");
    }

    #[test]
    fn st890_property_do_thi_nho_mvs_khong_panic() {
        let mut s: u64 = 0x1357_9BDF_2468_ACE0;
        for ca in 0..50u32 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let ten_ds = ["a", "b", "c", "d", "e"];
            let nten = (s as usize) % 4 + 2;
            let mut m: BTreeMap<String, Vec<BanMeta>> = BTreeMap::new();
            for i in 0..nten {
                let name = ten_ds[i];
                let mut ds = Vec::new();
                for ver in ["1.0.0", "1.1.0", "2.0.0"] {
                    let mut deps = Vec::new();
                    for t in ten_ds.iter().take(nten).skip(i + 1) {
                        s ^= s << 13;
                        s ^= s >> 7;
                        s ^= s << 17;
                        if (s as usize).is_multiple_of(2) {
                            let r = if (s >> 8) & 1 == 0 {
                                ">=1.0.0"
                            } else {
                                "^1.0.0"
                            };
                            deps.push((t.to_string(), t.to_string(), r.to_string()));
                        }
                    }
                    let dr: Vec<(&str, &str, &str)> = deps
                        .iter()
                        .map(|(a, b, c)| (a.as_str(), b.as_str(), c.as_str()))
                        .collect();
                    let mut bm = meta(name, ver, &dr);
                    s ^= s << 13;
                    s ^= s >> 7;
                    s ^= s << 17;
                    bm.yanked = (s as usize).is_multiple_of(9) && ver != "1.0.0";
                    ds.push(bm);
                }
                m.insert(name.to_string(), ds);
            }
            let reqs: Vec<YeuCauGoc> = (0..nten)
                .map(|i| req(ten_ds[i], ten_ds[i], ">=1.0.0"))
                .collect();
            let mut kho = KhoGia(m.clone());
            let g = Resolver::moi(&mut kho).giai(&reqs);
            if let Ok(g) = g {
                let mut seen: BTreeSet<(String, Compat)> = BTreeSet::new();
                for b in &g.chon {
                    assert!(!b.yanked);
                    assert!(
                        seen.insert((b.name.clone(), compat_major(&b.version))),
                        "ca={ca}"
                    );
                    let ds = &m[&b.name];
                    assert!(
                        ds.iter().any(|x| x.version == b.version && !x.yanked),
                        "chọn bản lạ ca={ca}"
                    );
                }
            }
        }
    }

    #[test]
    fn cung_compat_nang_ban_khi_rang_buoc_sau_can_cao_hon() {
        let mut m = BTreeMap::new();
        m.insert(
            "a".to_string(),
            vec![meta("a", "1.0.0", &[("c", "c", ">=1.2.0")])],
        );
        m.insert(
            "c".to_string(),
            vec![
                meta("c", "1.0.0", &[]),
                meta("c", "1.1.0", &[]),
                meta("c", "1.2.0", &[]),
            ],
        );
        let mut kho = KhoGia(m);
        let g = Resolver::moi(&mut kho)
            .giai(&[req("c", "c", "^1.0.0"), req("a", "a", "^1.0.0")])
            .unwrap();
        let cs: Vec<&BanMeta> = g.chon.iter().filter(|x| x.name == "c").collect();
        assert_eq!(cs.len(), 1, "cùng compat major chỉ 1 bản");
        assert_eq!(cs[0].version.to_string(), "1.2.0");
    }
}
