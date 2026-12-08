// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-296b (VD-281/VD-282)** — metadata thuần cho `vis.lock` + băm/chuẩn hoá nội dung.
//!
//! Tách khỏi `vis-cli::pkg` để `vis-loader` (và WASI) dùng được mà không kéo OS/TLS/SQLite.
//! Đây là **chuyển nguyên** `{bam, chuan_hoa, doc_khoa_cua, GoiKhoa}` cùng các helper đọc lock;
//! `vis-cli::pkg` re-export lại nên mọi đường gọi cũ giữ nguyên hành vi.

use std::collections::BTreeMap;
use std::path::{Component, Path};

use vis_core::value::Value;

use crate::semver::{Version, VersionReq};

/// Băm hex của một chuỗi (SHA-256 thật, qua `vis-bytecode`).
pub fn bam(s: &str) -> String {
    let h = vis_bytecode::source_hash(s);
    let mut out = String::with_capacity(64);
    for b in h {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// Chuẩn hoá **khi ingest**: bỏ BOM, CRLF→LF, đúng **một** LF cuối; từ chối non-UTF-8.
pub fn chuan_hoa(bytes: &[u8]) -> Result<String, String> {
    let s = std::str::from_utf8(bytes).map_err(|e| format!("tệp không phải UTF-8: {e}"))?;
    let s = s.strip_prefix('\u{feff}').unwrap_or(s);
    let s = s.replace("\r\n", "\n");
    let s = s.trim_end_matches('\n');
    if s.is_empty() {
        Ok(String::new())
    } else {
        Ok(format!("{s}\n"))
    }
}

// ----- JSON tiện ích -----

pub fn lay<'a>(kv: &'a [(Value, Value)], k: &str) -> Option<&'a Value> {
    kv.iter().find_map(|(kk, v)| match kk {
        Value::Str(s) if s == k => Some(v),
        _ => None,
    })
}

pub fn chuoi(v: &Value) -> Option<&str> {
    match v {
        Value::Str(s) => Some(s),
        _ => None,
    }
}

pub fn lay_chuoi(kv: &[(Value, Value)], k: &str) -> Option<String> {
    lay(kv, k).and_then(chuoi).map(str::to_string)
}

pub fn la_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Đường dẫn tương đối an toàn: chỉ component `Normal`, không `..`/tuyệt đối/`\`.
pub fn kiem_path(p: &str) -> Result<(), String> {
    if p.is_empty() || p.contains('\\') {
        return Err(format!("đường dẫn `{p}` không hợp lệ"));
    }
    let mut co = false;
    for c in Path::new(p).components() {
        match c {
            Component::Normal(_) => co = true,
            _ => return Err(format!("đường dẫn `{p}` phải tương đối, không `..`/gốc")),
        }
    }
    if co {
        Ok(())
    } else {
        Err(format!("đường dẫn `{p}` không hợp lệ"))
    }
}

// ----- phiên bản theo **số** -----

pub fn so_phien_ban(v: &str) -> Result<Vec<u64>, String> {
    if v.is_empty() {
        return Err("version rỗng".to_string());
    }
    let mut ds = Vec::new();
    for p in v.split('.') {
        ds.push(
            p.parse::<u64>()
                .map_err(|_| format!("version `{v}` không phải số (phần `{p}`)"))?,
        );
    }
    Ok(ds)
}

// ----- vis.lock -----

pub struct TepKhoa {
    pub path: String,
    pub sha256: String,
}

pub struct GoiKhoa {
    pub name: String,
    pub version: String,
    pub sha256: String,
    /// **ST-90 (VD-110)**: entry của gói; `None` = lock **cũ** (fallback quy ước).
    pub entry: Option<String>,
    pub files: Vec<TepKhoa>,
    /// **ST-129 (VD-125)**: ràng buộc đã chọn ra phiên bản này (dạng **chuẩn hoá**);
    /// `None` = lock **định dạng cũ** (không có trường) ⇒ khi ghi lại phải sinh `=<version>`.
    pub version_req: Option<String>,
    /// **ADR-003-B / `#119` (VD-449 W3)**: cạnh phụ thuộc `name → req` của **gói này**
    /// (đọc từ manifest `deps`), đã chuẩn hoá bằng cùng bộ với `roots`. Tuỳ chọn: vắng/`{}` ⇒
    /// không ghi khoá (byte-identical với lock `1.0.0`). `LOCK_PHIEN_BAN` vẫn `2`.
    pub deps: BTreeMap<String, String>,
    /// **ST-412a (ADR-013 Pha 3)**: chữ ký Ed25519 của gói (128 hex). `None` khi chưa ký/offline.
    pub sig: Option<String>,
}

/// Định dạng **hiện tại** của `vis.lock` (ST-409c/ADR-013: v3).
pub const LOCK_PHIEN_BAN: u16 = 3;

/// Toàn bộ `vis.lock` đã đọc.
pub struct Khoa {
    /// `1` = cũ, `2` = có roots/version_req, `3` = v2.0 (manifest_hash/checksum_db).
    pub phien_ban: u16,
    /// Ràng buộc **gốc** người dùng đòi (`pkg add`), đã chuẩn hoá.
    pub roots: BTreeMap<String, String>,
    pub goi: Vec<GoiKhoa>,
    /// **ADR-013 (v3)**: SHA-256 của `vis.toml` (nếu có). Vắng ở lock cũ/migrate thuần.
    pub manifest_hash: Option<String>,
    /// **ADR-013 (v3)**: nguồn checksum DB (`url|offline`).
    pub checksum_db: Option<String>,
}

/// Đọc một map `tên → ràng buộc` (`roots` hoặc `deps`) từ JSON lock bằng **cùng** bộ chuẩn hoá.
/// Khoá vắng ⇒ map rỗng (tương thích ngược); sai kiểu / req hỏng ⇒ lỗi rõ, không đổi mã cũ.
fn doc_map_req(kv: &[(Value, Value)], field: &str) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    if let Some(rv) = lay(kv, field) {
        let Value::Map(rm) = rv else {
            return Err(format!("`vis.lock` hỏng: `{field}` phải là object"));
        };
        for (k, v) in rm.iter() {
            let Some(ten) = chuoi(k) else {
                return Err(format!(
                    "`vis.lock` hỏng: tên trong `{field}` phải là chuỗi"
                ));
            };
            let Some(req) = chuoi(v) else {
                return Err(format!("`vis.lock` hỏng: `{field}.{ten}` phải là chuỗi"));
            };
            let chuan = VersionReq::parse(req)
                .map_err(|e| format!("`vis.lock` hỏng: `{field}.{ten}`: {e}"))?
                .chuan_hoa();
            out.insert(ten.to_string(), chuan);
        }
    }
    Ok(out)
}

impl Khoa {
    /// Lock định dạng cũ (hoặc thiếu trường mới) ⇒ cần **migrate** khi ghi.
    pub fn can_migrate(&self) -> bool {
        self.phien_ban < LOCK_PHIEN_BAN || self.goi.iter().any(|g| g.version_req.is_none())
    }
}

/// **VS3-5b**: nâng lock cũ lên [`LOCK_PHIEN_BAN`] **an toàn** — mỗi gói thiếu `version_req` được
/// **ghim** đúng phiên bản đang có (`=<version>`), không nới ràng buộc; `roots` giữ nguyên (lock cũ
/// không có `roots` ⇒ để trống, `roots_tu_lock` đã ghim khi cần). Trả `true` nếu cần ghi.
pub fn nang_cap_lock(khoa: &mut Khoa) -> bool {
    let can = khoa.can_migrate();
    if can {
        for g in &mut khoa.goi {
            if g.version_req.is_none() {
                g.version_req = Some(format!("={}.0.0", g.version).replacen("=.0.0", "=", 0));
                // chuẩn hoá: nếu version đã đủ 3 thành phần thì giữ; nếu thiếu thì đệm 0.
                let req = match VersionReq::parse(&format!("={}", g.version)) {
                    Ok(r) => r.chuan_hoa(),
                    Err(_) => {
                        // version cũ có thể thiếu thành phần => đệm 0
                        let v = dem_du_3(&g.version);
                        format!("={v}")
                    }
                };
                g.version_req = Some(req);
            } else if let Some(r) = &g.version_req {
                // chuẩn hoá req cũ thiếu thành phần khi migrate
                if VersionReq::parse(r).is_err() {
                    if let Some(fixed) = chuan_hoa_req_loi(r) {
                        g.version_req = Some(fixed);
                    }
                }
            }
        }
        khoa.phien_ban = LOCK_PHIEN_BAN;
        if khoa.manifest_hash.is_none() {
            khoa.manifest_hash = None;
        }
        if khoa.checksum_db.is_none() {
            khoa.checksum_db = None;
        }
    }
    can
}

/// Đệm phiên bản thiếu thành phần thành `MAJOR.MINOR.PATCH` (chỉ dùng cho migrate v2->v3).
pub fn dem_du_3(v: &str) -> String {
    let parts: Vec<&str> = v.trim().split('.').collect();
    match parts.len() {
        1 => format!("{}.0.0", parts[0]),
        2 => format!("{}.{}.0", parts[0], parts[1]),
        _ => v.trim().to_string(),
    }
}

/// Cố chuẩn hoá req thiếu thành phần (migrate v2->v3). Trả None nếu không cứu được.
fn chuan_hoa_req_loi(r: &str) -> Option<String> {
    let r = r.trim();
    // tách toán tử
    let (op, rest) = if let Some(x) = r.strip_prefix(">=") {
        (">=", x)
    } else if let Some(x) = r.strip_prefix("<=") {
        ("<=", x)
    } else if let Some(x) = r.strip_prefix('^') {
        ("^", x)
    } else if let Some(x) = r.strip_prefix('~') {
        ("~", x)
    } else if let Some(x) = r.strip_prefix('=') {
        ("=", x)
    } else if let Some(x) = r.strip_prefix('>') {
        (">", x)
    } else if let Some(x) = r.strip_prefix('<') {
        ("<", x)
    } else {
        ("^", r)
    };
    let fixed = dem_du_3(rest);
    let out = format!("{op}{fixed}");
    VersionReq::parse(&out).ok().map(|v| v.chuan_hoa())
}

pub fn doc_lock(duong: &Path, bat_buoc: bool) -> Result<Khoa, String> {
    doc_lock_noi_bo(duong, bat_buoc, false)
}

/// Đọc lock cho `vis pkg migrate`: chấp nhận v2/v1 để nâng cấp lên v3.
pub fn doc_lock_cho_migrate(duong: &Path) -> Result<Khoa, String> {
    doc_lock_noi_bo(duong, true, true)
}

fn doc_lock_noi_bo(duong: &Path, bat_buoc: bool, cho_migrate: bool) -> Result<Khoa, String> {
    let bytes = match std::fs::read(duong) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !bat_buoc => {
            return Ok(Khoa {
                phien_ban: LOCK_PHIEN_BAN,
                roots: BTreeMap::new(),
                goi: Vec::new(),
                manifest_hash: None,
                checksum_db: None,
            })
        }
        Err(e) => return Err(format!("không đọc được `{}`: {e}", duong.display())),
    };
    let text =
        std::str::from_utf8(&bytes).map_err(|e| format!("`vis.lock` không phải UTF-8: {e}"))?;
    let v = vis_core::json::decode(text).map_err(|e| format!("`vis.lock` hỏng: {e}"))?;
    let Value::Map(kv) = &v else {
        return Err("`vis.lock` hỏng: phải là object".to_string());
    };
    let phien_ban = match lay(kv, "lock") {
        Some(Value::Int(1)) => 1u16,
        Some(Value::Int(2)) => 2u16,
        Some(Value::Int(3)) => 3u16,
        _ => {
            return Err(format!(
                "`vis.lock` hỏng: thiếu `lock` = 1, 2 hoặc {LOCK_PHIEN_BAN}"
            ))
        }
    };
    if !cho_migrate && phien_ban < LOCK_PHIEN_BAN {
        return Err(format!(
            "`vis.lock` định dạng v{phien_ban} không còn được dùng trên v2.0; hãy chạy `vis pkg migrate` để nâng lên v{LOCK_PHIEN_BAN} (ADR-013/#115)"
        ));
    }
    // `roots` có ở định dạng 2/3; vắng ⇒ map rỗng.
    let roots = doc_map_req(kv, "roots")?;
    let manifest_hash = lay_chuoi(kv, "manifest_hash");
    let checksum_db = lay_chuoi(kv, "checksum_db");
    let Some(Value::List(ps)) = lay(kv, "packages") else {
        return Err("`vis.lock` hỏng: thiếu `packages`".to_string());
    };
    let mut out = Vec::new();
    for p in ps.iter() {
        let Value::Map(p) = p else {
            return Err("`vis.lock` hỏng: `packages[]` phải là object".to_string());
        };
        let name = lay_chuoi(p, "name")
            .ok_or_else(|| "`vis.lock` hỏng: package thiếu `name`".to_string())?;
        let mut version = lay_chuoi(p, "version")
            .ok_or_else(|| "`vis.lock` hỏng: package thiếu `version`".to_string())?;
        if cho_migrate {
            // v2->v3: chuẩn hoá version thiếu thành phần.
            if Version::parse(&version).is_err() {
                version = dem_du_3(&version);
            }
            Version::parse(&version)
                .map_err(|e| format!("`vis.lock` hỏng: version `{version}`: {e}"))?;
        } else {
            // v3: bắt buộc đủ 3 thành phần (#115).
            Version::parse(&version)
                .map_err(|e| format!("`vis.lock` hỏng: version `{version}`: {e}"))?;
        }
        let sha256 = lay_chuoi(p, "sha256")
            .ok_or_else(|| "`vis.lock` hỏng: package thiếu `sha256`".to_string())?;
        if !la_hex64(&sha256) {
            return Err("`vis.lock` hỏng: `sha256` package không phải 64 hex".to_string());
        }
        let Some(Value::List(fs)) = lay(p, "files") else {
            return Err("`vis.lock` hỏng: package thiếu `files`".to_string());
        };
        let mut files = Vec::new();
        for f in fs.iter() {
            let Value::Map(f) = f else {
                return Err("`vis.lock` hỏng: `files[]` phải là object".to_string());
            };
            let path = lay_chuoi(f, "path")
                .ok_or_else(|| "`vis.lock` hỏng: file thiếu `path`".to_string())?;
            kiem_path(&path)?;
            let sha = lay_chuoi(f, "sha256")
                .ok_or_else(|| "`vis.lock` hỏng: file thiếu `sha256`".to_string())?;
            if !la_hex64(&sha) {
                return Err("`vis.lock` hỏng: `sha256` file không phải 64 hex".to_string());
            }
            files.push(TepKhoa {
                path,
                sha256: sha.to_ascii_lowercase(),
            });
        }
        files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
        let entry = match lay_chuoi(p, "entry") {
            Some(e) => {
                kiem_path(&e)?;
                Some(e)
            }
            None => None, // lock cũ: fallback quy ước (không cảnh báo)
        };
        // **ST-129**: `version_req` (định dạng cũ **không** có) — chuẩn hoá khi đọc.
        let version_req = match lay_chuoi(p, "version_req") {
            Some(r) => {
                let parsed = if cho_migrate {
                    match VersionReq::parse(&r) {
                        Ok(v) => v,
                        Err(_) => {
                            let fixed = chuan_hoa_req_loi(&r).ok_or_else(|| {
                                format!("`vis.lock` hỏng: `version_req` của `{name}`: `{r}` không hợp lệ")
                            })?;
                            VersionReq::parse(&fixed).map_err(|e| {
                                format!("`vis.lock` hỏng: `version_req` của `{name}`: {e}")
                            })?
                        }
                    }
                } else {
                    VersionReq::parse(&r)
                        .map_err(|e| format!("`vis.lock` hỏng: `version_req` của `{name}`: {e}"))?
                };
                Some(parsed.chuan_hoa())
            }
            None => None,
        };
        // **ADR-003-B / `#119` (VD-449 W3)**: `deps` của gói (vắng/`{}` ⇒ rỗng).
        let deps = doc_map_req(p, "deps")?;
        let sig = lay_chuoi(p, "sig");
        out.push(GoiKhoa {
            name,
            version,
            sha256: sha256.to_ascii_lowercase(),
            entry,
            files,
            version_req,
            deps,
            sig,
        });
    }
    out.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));
    Ok(Khoa {
        phien_ban,
        roots,
        goi: out,
        manifest_hash,
        checksum_db,
    })
}

/// Như [`doc_lock`] nhưng chỉ trả danh sách gói (đường cũ của `use pkg.*`/LSP).
pub fn doc_khoa(duong: &Path, bat_buoc: bool) -> Result<Vec<GoiKhoa>, String> {
    Ok(doc_lock(duong, bat_buoc)?.goi)
}

/// Đọc + validate `vis.lock` trong `dir` — dùng cho `use pkg.*` (ST-71).
pub fn doc_khoa_cua(dir: &Path) -> Result<Vec<GoiKhoa>, String> {
    doc_khoa(&dir.join("vis.lock"), true)
}
