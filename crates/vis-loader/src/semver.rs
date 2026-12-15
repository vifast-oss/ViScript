// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-127 (VD-125)** — semver tối giản cho registry cục bộ của `vis pkg`: [`Version`],
//! [`VersionReq`] và so khớp ràng buộc.
//!
//! # Ngữ nghĩa (chốt ở VD-125, **không** tự thêm)
//!
//! - Phiên bản là `MAJOR.MINOR.PATCH` **số nguyên**; **prerelease/build metadata bị từ chối** kèm
//!   chẩn đoán ([`LoiSemver`]) — VD-125.
//! - Toán tử: `^` `~` `=` `>` `>=` `<` `<=`; **dấu phẩy = AND**; **không có toán tử ⇒ hiểu là `^`**
//!   (giống Cargo, **kể cả** luật `^0.x`).
//! - Không có `||`, không `*`/`x`, không khoảng `a - b`, không `!=` — các dạng đó **từ chối**.
//! - Thiếu thành phần (`1`, `1.2`) **được phép trong ràng buộc** (điền 0 khi so sánh); với `^`/`~`
//!   luật chặn trên của Cargo phụ thuộc **số thành phần đã ghi** (`^0` = `<1.0.0`, `^0.0` = `<0.1.0`),
//!   nên [`Khoang`] giữ `n` = số thành phần.
//!
//! Không crate mới (tự viết parser), không `unsafe`, không I/O.

#![allow(dead_code)] // `VersionReq`/`Khoang` chưa nối vào đường chạy ở ST-127 (resolver dùng ở
                     // ST-128, lock ghi `version_req` ở ST-129); bỏ `allow` này khi đã nối (JOURNAL ST-127).

use std::fmt;

/// Lỗi cú pháp semver: giữ **nguyên văn** chuỗi gốc + lý do (tiếng Việt). Không panic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoiSemver {
    /// Chuỗi gốc đã nhận (nguyên văn, kể cả khoảng trắng) — để thông điệp chỉ đúng chỗ sai.
    pub goc: String,
    /// Lý do (tiếng Việt).
    pub ly_do: String,
}

impl LoiSemver {
    fn moi(goc: &str, ly_do: impl Into<String>) -> Self {
        Self {
            goc: goc.to_string(),
            ly_do: ly_do.into(),
        }
    }
}

impl fmt::Display for LoiSemver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}`: {}", self.goc, self.ly_do)
    }
}

impl std::error::Error for LoiSemver {}

/// Loại prerelease được phép trên track v2.0 (ADR-013 #115): `alpha.N` hoặc `rc.N`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PreKind {
    Alpha,
    Rc,
}

impl PreKind {
    fn hang(self) -> u8 {
        match self {
            PreKind::Alpha => 0,
            PreKind::Rc => 1,
        }
    }
}

impl fmt::Display for PreKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PreKind::Alpha => f.write_str("alpha"),
            PreKind::Rc => f.write_str("rc"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pre {
    pub kind: PreKind,
    pub n: u64,
}

impl fmt::Display for Pre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.kind, self.n)
    }
}

fn parse_pre(goc: &str, s: &str) -> Result<Pre, LoiSemver> {
    let (kind, n_str) = if let Some(v) = s.strip_prefix("alpha.") {
        (PreKind::Alpha, v)
    } else if let Some(v) = s.strip_prefix("rc.") {
        (PreKind::Rc, v)
    } else {
        return Err(LoiSemver::moi(
            goc,
            "prerelease chỉ hỗ trợ `-alpha.N` hoặc `-rc.N` (ADR-013/#115)",
        ));
    };
    if n_str.is_empty() || !n_str.bytes().all(|b| b.is_ascii_digit()) {
        return Err(LoiSemver::moi(
            goc,
            "số prerelease phải là số nguyên không âm",
        ));
    }
    if n_str.len() > 1 && n_str.starts_with('0') {
        return Err(LoiSemver::moi(
            goc,
            format!("số prerelease `{n_str}` có 0 đứng đầu"),
        ));
    }
    let n = n_str
        .parse::<u64>()
        .map_err(|_| LoiSemver::moi(goc, format!("số prerelease `{n_str}` tràn u64")))?;
    Ok(Pre { kind, n })
}

/// Tách `MAJOR.MINOR.PATCH[-pre]` — trả `(major, minor, patch, pre, số thành phần số đã ghi)`.
///
/// **ST-409c (VD-475, ADR-013 #115)**: yêu cầu **đủ 3 thành phần** số; prerelease chỉ
/// `alpha.N`/`rc.N`; không hỗ trợ build metadata `+...`.
fn tac_so(goc: &str, s: &str) -> Result<(u64, u64, u64, Option<Pre>, u8), LoiSemver> {
    if s.is_empty() {
        return Err(LoiSemver::moi(goc, "thiếu số phiên bản"));
    }
    if s.contains('+') {
        return Err(LoiSemver::moi(
            goc,
            "build metadata `+...` bị từ chối (ADR-013/#115)",
        ));
    }
    let (core, pre) = match s.split_once('-') {
        Some((c, p)) => (c, Some(parse_pre(goc, p)?)),
        None => (s, None),
    };
    let phan: Vec<&str> = core.split('.').collect();
    if phan.len() != 3 {
        return Err(LoiSemver::moi(
            goc,
            format!(
                "phiên bản phải đủ MAJOR.MINOR.PATCH (nhận {} thành phần); gợi ý: ghi đủ 3 thành phần, ví dụ `1.2.0`",
                phan.len()
            ),
        ));
    }
    let mut so = [0u64; 3];
    for (i, p) in phan.iter().enumerate() {
        if p.is_empty() {
            return Err(LoiSemver::moi(goc, "thành phần rỗng (`.`)"));
        }
        if !p.bytes().all(|b| b.is_ascii_digit()) {
            return Err(LoiSemver::moi(
                goc,
                format!("thành phần `{p}` không phải số nguyên"),
            ));
        }
        if p.len() > 1 && p.starts_with('0') {
            return Err(LoiSemver::moi(goc, format!("số `{p}` có 0 đứng đầu")));
        }
        so[i] = p
            .parse::<u64>()
            .map_err(|_| LoiSemver::moi(goc, format!("số `{p}` tràn u64")))?;
    }
    Ok((so[0], so[1], so[2], pre, 3))
}

/// Phiên bản `MAJOR.MINOR.PATCH[-alpha.N|-rc.N]` (ADR-013/#115).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<Pre>,
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let a = (self.major, self.minor, self.patch);
        let b = (other.major, other.minor, other.patch);
        match a.cmp(&b) {
            std::cmp::Ordering::Equal => match (&self.pre, &other.pre) {
                (None, None) => std::cmp::Ordering::Equal,
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (Some(x), Some(y)) => (x.kind.hang(), x.n).cmp(&(y.kind.hang(), y.n)),
            },
            o => o,
        }
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Version {
    /// Tạo từ ba số (không prerelease).
    pub fn moi(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
            pre: None,
        }
    }

    /// Đọc `MAJOR.MINOR.PATCH[-alpha.N|-rc.N]` (bỏ khoảng trắng hai đầu).
    pub fn parse(s: &str) -> Result<Self, LoiSemver> {
        let t = s.trim();
        let (major, minor, patch, pre, n) = tac_so(s, t)?;
        if n != 3 {
            return Err(LoiSemver::moi(
                s,
                format!("phiên bản phải đủ MAJOR.MINOR.PATCH (nhận {n} thành phần)"),
            ));
        }
        Ok(Self {
            major,
            minor,
            patch,
            pre,
        })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.pre {
            Some(p) => write!(f, "{}.{}.{}-{}", self.major, self.minor, self.patch, p),
            None => write!(f, "{}.{}.{}", self.major, self.minor, self.patch),
        }
    }
}

/// Toán tử so khớp — **đúng bảy** dạng của VD-125.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToanTu {
    Caret,
    Tilde,
    Bang,
    Lon,
    LonBang,
    Nho,
    NhoBang,
}

impl ToanTu {
    /// Dấu in ra (dạng chuẩn hoá trong lock).
    pub fn dau(self) -> &'static str {
        match self {
            ToanTu::Caret => "^",
            ToanTu::Tilde => "~",
            ToanTu::Bang => "=",
            ToanTu::Lon => ">",
            ToanTu::LonBang => ">=",
            ToanTu::Nho => "<",
            ToanTu::NhoBang => "<=",
        }
    }
}

/// Một ràng buộc đơn: `toán tử` + `MAJOR.MINOR.PATCH[-pre]` (ADR-013/#115: đủ 3 thành phần).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Khoang {
    pub tt: ToanTu,
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// Số thành phần **đã ghi** (luôn 3 trên track v2.0).
    pub n: u8,
    /// Prerelease cơ sở (nếu có).
    pub pre: Option<Pre>,
}

impl Khoang {
    /// Cận dưới.
    fn san(&self) -> Version {
        Version {
            major: self.major,
            minor: self.minor,
            patch: self.patch,
            pre: self.pre,
        }
    }

    /// Chặn trên **không kể** — chỉ `^`/`~` có; luật Cargo, phụ thuộc `n`.
    /// **ST-1101**: `checked_add` — tràn `u64` trả `None` (khop dùng nhánh tương đương).
    fn tren(self) -> Option<Version> {
        match self.tt {
            ToanTu::Caret => match self.n {
                // `^0` ⇒ <1.0.0
                1 => self.major.checked_add(1).map(|m| Version::moi(m, 0, 0)),
                // `^0.0` ⇒ <0.1.0; `^1.2` ⇒ <2.0.0
                2 if self.major == 0 => self.minor.checked_add(1).map(|m| Version::moi(0, m, 0)),
                2 => self.major.checked_add(1).map(|m| Version::moi(m, 0, 0)),
                // `^0.2.3` ⇒ <0.3.0; `^0.0.3` ⇒ <0.0.4; `^1.2.3` ⇒ <2.0.0
                _ if self.major > 0 => self.major.checked_add(1).map(|m| Version::moi(m, 0, 0)),
                _ if self.minor > 0 => self.minor.checked_add(1).map(|m| Version::moi(0, m, 0)),
                _ => self.patch.checked_add(1).map(|p| Version::moi(0, 0, p)),
            },
            ToanTu::Tilde => {
                if self.n == 1 {
                    // `~1` ⇒ <2.0.0
                    self.major.checked_add(1).map(|m| Version::moi(m, 0, 0))
                } else {
                    // `~1.2` / `~1.2.3` / `~0.0.3` ⇒ <major.(minor+1).0
                    self.minor
                        .checked_add(1)
                        .map(|m| Version::moi(self.major, m, 0))
                }
            }
            _ => None,
        }
    }

    /// **ST-1101** — khi `tren()` tràn `u64`, kiểm cận trên vô hình bằng tiền tố tương đương.
    fn duoi_khong_tran(self, v: &Version) -> bool {
        match self.tt {
            ToanTu::Caret => match self.n {
                2 if self.major == 0 => v.major == 0,
                _ if self.major == 0 && self.minor == 0 && self.n >= 3 => {
                    v.major == 0 && v.minor == 0
                }
                _ => v.major == self.major,
            },
            ToanTu::Tilde => v.major == self.major,
            _ => false,
        }
    }

    /// Phiên bản `v` có thoả **một** ràng buộc này không.
    pub fn khop(&self, v: &Version) -> bool {
        let san = self.san();
        match self.tt {
            ToanTu::Bang => *v == san,
            ToanTu::Lon => *v > san,
            ToanTu::LonBang => *v >= san,
            ToanTu::Nho => *v < san,
            ToanTu::NhoBang => *v <= san,
            ToanTu::Caret | ToanTu::Tilde => {
                if *v < san {
                    return false;
                }
                match self.tren() {
                    Some(t) => *v < t,
                    None => self.duoi_khong_tran(v),
                }
            }
        }
    }
}

impl fmt::Display for Khoang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.tt.dau())?;
        match self.n {
            1 => write!(f, "{}", self.major),
            2 => write!(f, "{}.{}", self.major, self.minor),
            _ => write!(f, "{}.{}.{}", self.major, self.minor, self.patch),
        }
    }
}

/// Tập ràng buộc **AND** (dấu phẩy) — `VersionReq::khop` = **mọi** khoang đều thoả.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionReq {
    ds: Vec<Khoang>,
}

impl VersionReq {
    /// Một ràng buộc **chặt** (không thoả mãn gì) — hữu ích cho ca xung đột; in ra `>…`? Không:
    /// dùng `parse("^0.0.0")` khi cần; hàm này chỉ tạo từ danh sách đã có.
    pub fn tu_ds(ds: Vec<Khoang>) -> Self {
        Self { ds }
    }

    /// Đọc chuỗi ràng buộc: `^1.2.3, <2.0.0`; **không** toán tử ⇒ `^`; **dấu phẩy = AND**.
    ///
    /// Từ chối: rỗng, `||`, khoảng `a - b`, `!=`, `*`/`x`, thành phần rỗng giữa hai dấu phẩy,
    /// prerelease/build metadata.
    pub fn parse(s: &str) -> Result<Self, LoiSemver> {
        let t = s.trim();
        if t.is_empty() {
            return Err(LoiSemver::moi(s, "ràng buộc rỗng"));
        }
        if t.contains("||") {
            return Err(LoiSemver::moi(
                s,
                "chỉ hỗ trợ AND (dấu phẩy); `||` không có trong VS2 (VD-125)",
            ));
        }
        if t.contains(" - ") {
            return Err(LoiSemver::moi(
                s,
                "khoảng `a - b` không hỗ trợ (VD-125: chỉ ^ ~ = > >= < <= và dấu phẩy = AND)",
            ));
        }
        let mut ds = Vec::new();
        for phan in t.split(',') {
            let p = phan.trim();
            if p.is_empty() {
                return Err(LoiSemver::moi(s, "thành phần rỗng giữa hai dấu phẩy"));
            }
            ds.push(doc_khoang(s, p)?);
        }
        Ok(Self { ds })
    }

    /// Danh sách khoang (giữ **thứ tự đã ghi** — in chuẩn hoá tất định).
    pub fn ds(&self) -> &[Khoang] {
        &self.ds
    }

    /// `v` có thoả **mọi** ràng buộc không (AND).
    pub fn khop(&self, v: &Version) -> bool {
        self.ds.iter().all(|k| k.khop(v))
    }

    /// Chuỗi **chuẩn hoá** (dùng cho `version_req` trong lock): `>=1.0.0, <2.0.0`.
    pub fn chuan_hoa(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for VersionReq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, k) in self.ds.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{k}")?;
        }
        Ok(())
    }
}

/// Đọc **một** khoang: tách toán tử (không có ⇒ `^`), rồi đọc số.
fn doc_khoang(goc: &str, p: &str) -> Result<Khoang, LoiSemver> {
    let (tt, con) = if let Some(r) = p.strip_prefix(">=") {
        (ToanTu::LonBang, r)
    } else if let Some(r) = p.strip_prefix("<=") {
        (ToanTu::NhoBang, r)
    } else if let Some(r) = p.strip_prefix('>') {
        (ToanTu::Lon, r)
    } else if let Some(r) = p.strip_prefix('<') {
        (ToanTu::Nho, r)
    } else if let Some(r) = p.strip_prefix('^') {
        (ToanTu::Caret, r)
    } else if let Some(r) = p.strip_prefix('~') {
        (ToanTu::Tilde, r)
    } else if let Some(r) = p.strip_prefix('=') {
        (ToanTu::Bang, r)
    } else {
        // VD-125: **không** toán tử ⇒ hiểu là `^` (giống Cargo).
        (ToanTu::Caret, p)
    };
    if con.starts_with('!') || p.starts_with('!') {
        return Err(LoiSemver::moi(goc, "`!=` không hỗ trợ (VD-125)"));
    }
    if con == "*" || con.eq_ignore_ascii_case("x") {
        return Err(LoiSemver::moi(
            goc,
            "`*`/`x` không hỗ trợ (VD-125: ghi ràng buộc tường minh)",
        ));
    }
    if con.is_empty() {
        return Err(LoiSemver::moi(
            goc,
            format!("thiếu số sau toán tử `{}`", tt.dau()),
        ));
    }
    let (major, minor, patch, pre, n) = tac_so(goc, con)?;
    Ok(Khoang {
        tt,
        major,
        minor,
        patch,
        n,
        pre,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap_or_else(|e| panic!("Version::parse({s:?}) đỏ: {e}"))
    }

    fn req(s: &str) -> VersionReq {
        VersionReq::parse(s).unwrap_or_else(|e| panic!("VersionReq::parse({s:?}) đỏ: {e}"))
    }

    fn khop(s: &str, phien_ban: &str) -> bool {
        req(s).khop(&v(phien_ban))
    }

    // ----- 1..16: Version::parse -----

    #[test]
    fn version_doc_binh_thuong() {
        assert_eq!(v("1.2.3"), Version::moi(1, 2, 3));
        assert_eq!(v("0.0.0"), Version::moi(0, 0, 0));
        assert_eq!(v("10.20.30"), Version::moi(10, 20, 30));
        assert_eq!(v(" 1.2.3 "), Version::moi(1, 2, 3), "bỏ khoảng trắng");
        assert_eq!(v("18446744073709551615.0.0").major, u64::MAX);
    }

    #[test]
    fn version_tu_choi_thieu_thua_thanh_phan() {
        for s in ["1.2", "1", "", "1.2.3.4", "1..3", "1.2."] {
            assert!(Version::parse(s).is_err(), "phải từ chối {s:?}");
        }
        let e = Version::parse("1.2").unwrap_err().to_string();
        assert!(e.contains("MAJOR.MINOR.PATCH"), "{e}");
        assert!(e.contains("1.2"), "phải nêu chuỗi gốc: {e}");
    }

    #[test]
    fn version_prerelease_kiem_soat_adr013() {
        // ST-409c / ADR-013 #115: hỗ trợ alpha.N và rc.N.
        let a = Version::parse("2.0.0-alpha.1").unwrap();
        assert_eq!(a.major, 2);
        assert_eq!(a.minor, 0);
        assert_eq!(a.patch, 0);
        assert!(a.pre.is_some());
        assert_eq!(a.to_string(), "2.0.0-alpha.1");
        let rc = Version::parse("1.0.0-rc.2").unwrap();
        assert!(
            a < Version::parse("2.0.0").unwrap(),
            "prerelease < bản phát hành"
        );
        assert!(Version::parse("1.0.0-alpha.1").unwrap() < rc, "alpha < rc");
        // vẫn từ chối dạng tự do / build metadata
        for s in [
            "1.2.3-beta",
            "1.2.3-beta.1",
            "1.2.3+build5",
            "1.0.0-rc.1+x",
            "1.0.0-alpha",
        ] {
            assert!(Version::parse(s).is_err(), "phải từ chối {s:?}");
        }
    }

    #[test]
    fn version_tu_choi_khong_phai_so_va_so_0_dau() {
        for s in ["1.2.x", "1.-2.3", "01.2.3", "1.02.3", "1.2.03", "a.b.c"] {
            assert!(Version::parse(s).is_err(), "phải từ chối {s:?}");
        }
        assert!(Version::parse("01.2.3")
            .unwrap_err()
            .ly_do
            .contains("0 đứng đầu"));
    }

    #[test]
    fn version_in_ra_va_thu_tu() {
        assert_eq!(v("1.2.3").to_string(), "1.2.3");
        assert!(v("1.2.3") < v("1.3.0"));
        assert!(v("1.10.0") > v("1.9.0"), "so theo **số**, không theo chuỗi");
        assert!(v("2.0.0") > v("1.99.99"));
    }

    // ----- 17..24: VersionReq::parse lỗi -----

    #[test]
    fn req_tu_choi_cu_phap_la() {
        for s in [
            "",
            "^",
            "^1.2.3 || ^2.0.0",
            "*",
            "x",
            "!=1.0.0",
            "1.2.3 - 2.0.0",
            ">=1.0.0,",
            ",>=1.0.0",
            ">=1.0.0,,<2.0.0",
            "^1.2.3-beta",
        ] {
            assert!(VersionReq::parse(s).is_err(), "phải từ chối {s:?}");
        }
    }

    #[test]
    fn req_loi_neu_dung_ly_do() {
        let e = VersionReq::parse("^1.0.0 || ^2.0.0").unwrap_err();
        assert!(
            e.ly_do.contains("||") && e.ly_do.contains("dấu phẩy"),
            "{e}"
        );
        let e = VersionReq::parse("*").unwrap_err();
        assert!(e.ly_do.contains("*"), "{e}");
        let e = VersionReq::parse(">=1.0.0,").unwrap_err();
        assert!(e.ly_do.contains("dấu phẩy"), "{e}");
        let e = VersionReq::parse("^1.2.3-beta.1").unwrap_err();
        assert!(
            e.ly_do.contains("alpha.N") || e.ly_do.contains("rc.N"),
            "{e}"
        );
        // #115: thiếu thành phần bị từ chối kèm gợi ý.
        let e = VersionReq::parse("^1.2").unwrap_err();
        assert!(e.ly_do.contains("MAJOR.MINOR.PATCH"), "{e}");
    }

    // ----- 25..37: từng toán tử -----

    #[test]
    fn caret_thuong() {
        assert!(khop("^1.2.3", "1.2.3"));
        assert!(khop("^1.2.3", "1.9.9"));
        assert!(khop("^1.2.3", "1.2.4"));
        assert!(!khop("^1.2.3", "1.2.2"));
        assert!(!khop("^1.2.3", "2.0.0"));
        assert!(!khop("^1.2.3", "0.9.9"));
    }

    #[test]
    fn caret_0x_theo_cargo() {
        // ^0.2.3 ⇒ >=0.2.3 <0.3.0
        assert!(khop("^0.2.3", "0.2.3"));
        assert!(khop("^0.2.3", "0.2.9"));
        assert!(!khop("^0.2.3", "0.3.0"));
        assert!(!khop("^0.2.3", "0.2.2"));
        // ^0.0.3 ⇒ >=0.0.3 <0.0.4
        assert!(khop("^0.0.3", "0.0.3"));
        assert!(!khop("^0.0.3", "0.0.4"));
        // ^0.0.0 ⇒ chỉ đúng 0.0.0
        assert!(khop("^0.0.0", "0.0.0"));
        assert!(!khop("^0.0.0", "0.0.1"));
        // ST-409c / ADR-013 #115: ràng buộc thiếu thành phần bị từ chối.
        for s in ["^0.0", "^0", "^1", "~1", "=1", "=1.2"] {
            assert!(VersionReq::parse(s).is_err(), "phải từ chối {s:?}");
        }
    }

    #[test]
    fn tilde_theo_cargo() {
        // ~1.2.3 ⇒ >=1.2.3 <1.3.0
        assert!(khop("~1.2.3", "1.2.3"));
        assert!(khop("~1.2.3", "1.2.9"));
        assert!(!khop("~1.2.3", "1.3.0"));
        assert!(!khop("~1.2.3", "1.2.2"));
        // ~0.0.3 ⇒ >=0.0.3 <0.1.0
        assert!(khop("~0.0.3", "0.0.9"));
        assert!(!khop("~0.0.3", "0.1.0"));
        // #115: dạng thiếu thành phần bị từ chối.
        assert!(VersionReq::parse("~1.2").is_err());
        assert!(VersionReq::parse("~1").is_err());
        assert!(VersionReq::parse("~0.0").is_err());
    }

    #[test]
    fn bang_dung_chinh_xac() {
        assert!(khop("=1.2.3", "1.2.3"));
        assert!(!khop("=1.2.3", "1.2.4"));
        assert!(!khop("=1.2.3", "1.2.2"));
        // #115: thiếu thành phần bị từ chối (không còn điền 0).
        assert!(VersionReq::parse("=1.2").is_err());
        assert!(VersionReq::parse("=1").is_err());
    }

    #[test]
    fn lon_va_lon_bang() {
        assert!(khop(">1.2.3", "1.2.4"));
        assert!(!khop(">1.2.3", "1.2.3"));
        assert!(!khop(">1.2.3", "1.2.2"));
        assert!(khop(">=1.2.3", "1.2.3"));
        assert!(khop(">=1.2.3", "9.0.0"));
        assert!(!khop(">=1.2.3", "1.2.2"));
        // #115: thiếu thành phần bị từ chối.
        assert!(VersionReq::parse(">1.2").is_err());
    }

    #[test]
    fn nho_va_nho_bang() {
        assert!(khop("<1.2.3", "1.2.2"));
        assert!(!khop("<1.2.3", "1.2.3"));
        assert!(khop("<=1.2.3", "1.2.3"));
        assert!(!khop("<=1.2.3", "1.2.4"));
        // #115: thiếu thành phần bị từ chối.
        assert!(VersionReq::parse("<2").is_err());
    }

    #[test]
    fn khong_toan_tu_hieu_la_caret() {
        assert!(khop("1.2.3", "1.9.0"));
        assert!(!khop("1.2.3", "2.0.0"));
        assert!(!khop("1.2.3", "1.2.2"));
        // Không toán tử ⇒ cùng ngữ nghĩa `^`.
        assert_eq!(req("1.2.3"), req("^1.2.3"));
        // #115: thiếu thành phần bị từ chối.
        assert!(VersionReq::parse("1.0").is_err());
        assert!(VersionReq::parse("1").is_err());
    }

    // ----- 40..46: AND, chuẩn hoá, thứ tự -----

    #[test]
    fn dau_phay_la_and() {
        assert!(khop(">=1.2.0, <1.5.0", "1.4.9"));
        assert!(!khop(">=1.2.0, <1.5.0", "1.5.0"));
        assert!(!khop(">=1.2.0, <1.5.0", "1.1.9"));
        // Ba khoang.
        assert!(khop(">=1.0.0, <2.0.0, >=1.4.0", "1.4.0"));
        assert!(!khop(">=1.0.0, <2.0.0, >=1.4.0", "1.3.9"));
        // Trộn `^` với chặn trên.
        assert!(khop("^1.0.0, <1.4.0", "1.3.9"));
        assert!(!khop("^1.0.0, <1.4.0", "1.4.0"));
        // Khoảng rỗng ⇒ không phiên bản nào thoả (ca xung đột cổ điển).
        let r = req(">=2.0.0, <1.0.0");
        assert!(!r.khop(&v("1.5.0")));
        assert!(!r.khop(&v("2.0.0")));
    }

    #[test]
    fn chuan_hoa_in_ra() {
        assert_eq!(req("1.2.3").to_string(), "^1.2.3");
        assert_eq!(req(" 1.2.3 ").to_string(), "^1.2.3");
        assert_eq!(req(">=1.0.0,<2.0.0").to_string(), ">=1.0.0, <2.0.0");
        assert_eq!(req("=1.2.3").to_string(), "=1.2.3");
        assert_eq!(req("^1.2.3").chuan_hoa(), "^1.2.3");
        // Giữ **thứ tự** đã ghi (tất định).
        assert_eq!(req("<2.0.0, >=1.0.0").to_string(), "<2.0.0, >=1.0.0");
        assert_eq!(req("<2.0.0, >=1.0.0").ds().len(), 2);
    }

    #[test]
    fn binh_dang_ngu_nghia() {
        assert_eq!(req("^1.2.0"), req("^1.2.0"));
        assert_eq!(req("1.2.3"), req("^1.2.3"));
        assert_eq!(req(">=1.0.0,<2.0.0"), req(">=1.0.0, <2.0.0"));
        assert_ne!(req(">=1.0.0"), req(">1.0.0"));
        // #115: dạng thiếu thành phần không còn hợp lệ.
        assert!(VersionReq::parse("^1.2").is_err());
    }

    #[test]
    fn st1101_tren_tran_u64_khong_panic() {
        let max = "18446744073709551615";
        let r = req(&format!("^{max}.0.0"));
        assert!(r.khop(&v(&format!("{max}.0.0"))));
        assert!(r.khop(&v(&format!("{max}.9.9"))));
        assert!(!r.khop(&v("18446744073709551614.0.0")));
        let r2 = req(&format!("^0.0.{max}"));
        assert!(r2.khop(&v(&format!("0.0.{max}"))));
        assert!(!r2.khop(&v("0.1.0")));
        let r3 = req(&format!("~0.{max}.0"));
        assert!(r3.khop(&v(&format!("0.{max}.9"))));
        assert!(!r3.khop(&v("1.0.0")));
        let r4 = req(&format!("~{max}.0.0"));
        assert!(r4.khop(&v(&format!("{max}.0.9"))));
        assert!(!r4.khop(&v(&format!("{max}.1.0"))));
        assert!(!r4.khop(&v(&format!("0.{max}.0"))));
    }

    #[test]
    fn toan_tu_in_dung_dau() {
        assert_eq!(ToanTu::Caret.dau(), "^");
        assert_eq!(ToanTu::Tilde.dau(), "~");
        assert_eq!(ToanTu::Bang.dau(), "=");
        assert_eq!(ToanTu::Lon.dau(), ">");
        assert_eq!(ToanTu::LonBang.dau(), ">=");
        assert_eq!(ToanTu::Nho.dau(), "<");
        assert_eq!(ToanTu::NhoBang.dau(), "<=");
    }

    #[test]
    fn tu_ds_va_mot_so_ca_bien() {
        // `tu_ds` giữ nguyên danh sách đã có.
        let k = Khoang {
            tt: ToanTu::Bang,
            major: 1,
            minor: 0,
            patch: 0,
            n: 3,
            pre: None,
        };
        let r = VersionReq::tu_ds(vec![k]);
        assert!(r.khop(&v("1.0.0")));
        assert!(!r.khop(&v("1.0.1")));
        assert_eq!(r.to_string(), "=1.0.0");
        // Phiên bản rất lớn vẫn so đúng.
        assert!(khop(
            ">=18446744073709551615.0.0",
            "18446744073709551615.0.0"
        ));
        assert!(!khop(
            ">18446744073709551615.0.0",
            "18446744073709551615.0.0"
        ));
    }
}
