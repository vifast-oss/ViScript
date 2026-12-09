// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 146 (VD-544)** — SemVer 2.0.0 thuần Rust: kiểm cú pháp + so **thứ tự ưu tiên**
//! (bỏ qua build metadata). 0 dependency, 0 `unsafe`.
//!
//! Cú pháp theo <https://semver.org/lang/vi/>: `major.minor.patch` (số không âm, **không**
//! leading zero), tuỳ chọn `-prerelease` và `+build`; mỗi identifier chỉ `[0-9A-Za-z-]`,
//! identifier **số** của prerelease không được leading zero.
//!
//! So sánh: major/minor/patch theo số; có prerelease **thấp hơn** không có; prerelease so
//! từng identifier (số so theo số, số < chữ, chữ so ASCII, tập dài hơn thắng khi các identifier
//! đầu bằng nhau). Build **không** tham gia thứ tự (đúng SemVer §10).

#[derive(Debug, Clone, PartialEq, Eq)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
    /// `None` = không có prerelease; `Some(vec![])` không xảy ra (prerelease rỗng là lỗi).
    pre: Option<Vec<String>>,
}

fn hop_le_identifier(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn la_so(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn so_khong_leading_zero(s: &str) -> bool {
    s == "0" || (s.as_bytes().first() != Some(&b'0') && la_so(s))
}

fn parse_so(s: &str, ten: &str) -> Result<u64, String> {
    if !so_khong_leading_zero(s) {
        return Err(format!(
            "`{ten}` phải là số không âm không leading zero, được {s:?}"
        ));
    }
    s.parse::<u64>()
        .map_err(|_| format!("`{ten}` vượt miền u64: {s:?}"))
}

impl SemVer {
    fn parse(src: &str) -> Result<Self, String> {
        let (rest, build) = match src.split_once('+') {
            Some((r, b)) => (r, Some(b)),
            None => (src, None),
        };
        if let Some(b) = build {
            if b.is_empty() || !b.split('.').all(hop_le_identifier) {
                return Err(format!("build metadata không hợp lệ: {b:?}"));
            }
        }
        let (core, pre) = match rest.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (rest, None),
        };
        let phan: Vec<&str> = core.split('.').collect();
        if phan.len() != 3 {
            return Err(format!(
                "cần đúng `major.minor.patch`, được {} phần: {core:?}",
                phan.len()
            ));
        }
        let major = parse_so(phan[0], "major")?;
        let minor = parse_so(phan[1], "minor")?;
        let patch = parse_so(phan[2], "patch")?;
        let pre = match pre {
            None => None,
            Some(p) => {
                if p.is_empty() {
                    return Err("prerelease rỗng sau `-`".to_string());
                }
                let ids: Vec<String> = p.split('.').map(str::to_string).collect();
                if ids.iter().any(|x| !hop_le_identifier(x)) {
                    return Err(format!(
                        "prerelease có identifier rỗng/ký tự lạ: {p:?} (chỉ [0-9A-Za-z-])"
                    ));
                }
                if ids.iter().any(|x| la_so(x) && !so_khong_leading_zero(x)) {
                    return Err(format!(
                        "identifier số của prerelease có leading zero: {p:?}"
                    ));
                }
                Some(ids)
            }
        };
        Ok(SemVer {
            major,
            minor,
            patch,
            pre,
        })
    }

    fn cmp_pre(a: &Option<Vec<String>>, b: &Option<Vec<String>>) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        match (a, b) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(x), Some(y)) => {
                for (u, v) in x.iter().zip(y.iter()) {
                    let o = match (la_so(u), la_so(v)) {
                        (true, true) => {
                            // Cả hai không leading zero ⇒ so độ dài số rồi byte.
                            u.len().cmp(&v.len()).then_with(|| u.cmp(v))
                        }
                        (true, false) => Ordering::Less,
                        (false, true) => Ordering::Greater,
                        (false, false) => u.cmp(v),
                    };
                    if o != Ordering::Equal {
                        return o;
                    }
                }
                x.len().cmp(&y.len())
            }
        }
    }
}

/// `true` ⇔ `src` là SemVer 2.0.0 hợp lệ.
pub fn is_valid(src: &str) -> bool {
    SemVer::parse(src).is_ok()
}

/// So **thứ tự ưu tiên** SemVer: `-1` nếu `a < b`, `0` nếu bằng (bỏ qua build), `1` nếu
/// `a > b`. Chuỗi không hợp lệ ⇒ `Err` mô tả lỗi (không panic).
pub fn compare(a: &str, b: &str) -> Result<i8, String> {
    let x = SemVer::parse(a).map_err(|e| format!("`semver.compare`: {a:?}: {e}"))?;
    let y = SemVer::parse(b).map_err(|e| format!("`semver.compare`: {b:?}: {e}"))?;
    let o = (x.major, x.minor, x.patch)
        .cmp(&(y.major, y.minor, y.patch))
        .then_with(|| SemVer::cmp_pre(&x.pre, &y.pre));
    Ok(match o {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hop_le_co_ban() {
        for s in [
            "0.0.0",
            "1.2.3",
            "10.20.30",
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-0.3.7",
            "1.0.0-x.7.z.92",
            "1.0.0+20130313144700",
            "1.0.0-beta+exp.sha.5114f85",
            "1.0.0-alpha.beta.1+build-7",
        ] {
            assert!(is_valid(s), "phải hợp lệ: {s}");
        }
    }

    #[test]
    fn tu_choi_sai_cu_phap() {
        for s in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "01.2.3",
            "1.02.3",
            "1.2.03",
            "1.2.-3",
            "-1.2.3",
            "1.2.3-",
            "1.2.3+",
            "1.2.3-alpha..1",
            "1.2.3-alpha.01",
            "1.2.3-alpha_1",
            "1.2.3+build..1",
            "1.2.3+build+2",
            " 1.2.3",
            "1.2.3 ",
            "v1.2.3",
            "1.2.3-á",
        ] {
            assert!(!is_valid(s), "phải từ chối: {s:?}");
        }
    }

    #[test]
    fn thu_tu_theo_dac_ta() {
        // Dãy mẫu ở semver.org §11, so từng cặp liền kề.
        let day = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
            "1.0.1",
            "1.1.0",
            "2.0.0",
        ];
        for c in day.windows(2) {
            assert_eq!(compare(c[0], c[1]), Ok(-1), "{} < {}", c[0], c[1]);
            assert_eq!(compare(c[1], c[0]), Ok(1), "{} > {}", c[1], c[0]);
        }
        for s in day {
            assert_eq!(compare(s, s), Ok(0));
        }
    }

    #[test]
    fn build_khong_anh_huong() {
        assert_eq!(compare("1.2.3+a", "1.2.3+b"), Ok(0));
        assert_eq!(compare("1.2.3", "1.2.3+build.9"), Ok(0));
        assert_eq!(compare("1.2.3-alpha+x", "1.2.3-alpha+y"), Ok(0));
    }

    #[test]
    fn so_rat_dai_so_theo_do_dai() {
        assert_eq!(
            compare(
                "1.0.0-999999999999999999999999999999",
                "1.0.0-1000000000000000000000000000000"
            ),
            Ok(-1)
        );
    }

    #[test]
    fn khong_hop_le_tra_err() {
        let e = compare("1.2", "1.2.3").unwrap_err();
        assert!(e.contains("major.minor.patch"), "{e}");
        assert!(compare("1.2.3", "x.y.z").is_err());
    }
}
