// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.3)** — `vis.lock` v4: TOML nhiều dòng, **không `files[]`**, đồ thị
//! phụ thuộc tường minh `[root]`/`deps = ["alias = name@ver"]`, Merkle `tree_sha256` kiểu
//! `vispkg2`. Xoá sạch JSON/v1/v2/v3/`migrate`; lock định dạng cũ bị từ chối rõ (`VS0706`).
//!
//! Tệp này cũng giữ các tiện ích thuần dùng chung: băm hex, chuẩn hoá nội dung, kiểm đường dẫn
//! tương đối an toàn.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use vis_core::value::Value;

use crate::semver::{Version, VersionReq};
use crate::toml::Val;

/// Băm hex SHA-256 của chuỗi (dùng `vis-bytecode`).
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

// ----- tiện ích JSON cũ (còn dùng bởi registry/checksum DB) -----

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

/// **ST-883** — segment nguy hiểm trên Windows: kết thúc bằng space/chấm (Win32 cắt thành
/// `..`/tên khác) hoặc tên thiết bị (`CON`, `NUL`, `COM1`, `LPT9`…). Kiểm vô điều kiện để
/// gói di động an toàn cả khi giải nén/đọc trên Windows.
fn seg_windows_nguy_hiem(seg: &str) -> bool {
    if seg.ends_with(' ') || seg.ends_with('.') {
        return true;
    }
    let stem = seg.split('.').next().unwrap_or("").trim_end();
    let upper = stem.to_ascii_uppercase();
    if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
        return true;
    }
    let b = upper.as_bytes();
    b.len() == 4 && (upper.starts_with("COM") || upper.starts_with("LPT")) && b[3].is_ascii_digit()
}

/// Đường dẫn tương đối an toàn: chỉ component `Normal`, không `..`/tuyệt đối/`\`.
pub fn kiem_path(p: &str) -> Result<(), String> {
    if p.is_empty() || p.contains('\\') || p.contains('\0') || p.starts_with('/') {
        return Err(format!("đường dẫn `{p}` không hợp lệ"));
    }
    let mut co = false;
    for seg in p.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." || seg_windows_nguy_hiem(seg) {
            return Err(format!("đường dẫn `{p}` phải tương đối, không `..`/gốc"));
        }
        co = true;
    }
    if co {
        Ok(())
    } else {
        Err(format!("đường dẫn `{p}` không hợp lệ"))
    }
}

/// Tách phiên bản theo dấu `.` (số) — tiện ích dùng cho semver/kiểm định dạng.
pub fn so_phien_ban(v: &str) -> Result<Vec<u64>, String> {
    if v.is_empty() {
        return Err("version rỗng".to_string());
    }
    let mut ds = Vec::new();
    for p in v.split('.') {
        // **ST-1135**: chỉ chữ số thập phân (chặn `+5` do parse::<u64> của Rust nhận).
        if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("version `{v}` không phải số (phần `{p}`"));
        }
        ds.push(
            p.parse::<u64>()
                .map_err(|_| format!("version `{v}` không phải số (phần `{p}`"))?,
        );
    }
    Ok(ds)
}

// ============================================================================
// vis.lock v4
// ============================================================================

/// Phiên bản `vis.lock` hiện tại (v4 TOML; không còn JSON/v1/v2/v3).
pub const LOCK_PHIEN_BAN: u16 = 4;

/// Một gói đã ghim trong `vis.lock` v4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoiKhoa {
    pub name: String,
    pub version: String,
    /// `registry+https://…`, `path+../mylib`, `url+https://…` (hoặc `registry+<thư mục>`).
    pub source: String,
    /// Entry tương đối trong gói (vd `src/lib.vis`).
    pub entry: String,
    /// SHA-256 archive `.tar.gz` (không có với phụ thuộc `path`).
    pub archive_sha256: Option<String>,
    /// Merkle root `vispkg2` (không có với phụ thuộc `path`).
    pub tree_sha256: Option<String>,
    /// Chữ ký Ed25519 128 hex nếu có.
    pub sig: Option<String>,
    /// Cạnh phụ thuộc của gói này: alias → `name@ver`.
    pub deps: BTreeMap<String, String>,
}

impl GoiKhoa {
    /// Khoá định danh `name@version`.
    pub fn key(&self) -> String {
        format!("{}@{}", self.name, self.version)
    }

    /// Tách giá trị `name@ver` của một cạnh phụ thuộc.
    pub fn tach_dep(s: &str) -> Option<(&str, &str)> {
        let (name, ver) = s.rsplit_once('@')?;
        if name.is_empty() || ver.is_empty() {
            return None;
        }
        Some((name, ver))
    }

    /// Tên thư mục kho `name@ver-<tree16>` nếu có `tree_sha256`.
    pub fn ten_kho(&self) -> Option<String> {
        self.tree_sha256
            .as_deref()
            .map(|t| crate::home::ten_kho(&self.name, &self.version, t))
    }
}

/// Mục `[workspace_member.<name>]` — phụ thuộc riêng của một thành viên workspace.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ThanhVienKhoa {
    /// Đường dẫn tương đối từ gốc workspace (vd `app`).
    pub path: String,
    pub deps: BTreeMap<String, String>,
    pub dev_deps: BTreeMap<String, String>,
}

/// Toàn bộ `vis.lock` v4 đã đọc.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Khoa {
    pub manifest_hash: Option<String>,
    pub checksum_db: Option<String>,
    /// `[root].deps`: alias → `name@ver`.
    pub root_deps: BTreeMap<String, String>,
    /// `[root].dev_deps`: alias → `name@ver`.
    pub root_dev_deps: BTreeMap<String, String>,
    /// `[workspace_member.<name>]`.
    pub workspace_members: BTreeMap<String, ThanhVienKhoa>,
    pub goi: Vec<GoiKhoa>,
}

impl Khoa {
    /// Tìm gói theo `name@version`.
    pub fn tim(&self, name: &str, version: &str) -> Option<&GoiKhoa> {
        self.goi
            .iter()
            .find(|g| g.name == name && g.version == version)
    }

    /// Tìm gói theo giá trị cạnh `name@ver`.
    pub fn tim_theo_cap(&self, cap: &str) -> Option<&GoiKhoa> {
        let (n, v) = GoiKhoa::tach_dep(cap)?;
        self.tim(n, v)
    }

    /// Tập `name@ver` mà bất kỳ thành viên/root nào tham chiếu (dùng cho `gc`/`vendor`).
    pub fn tat_ca_cap(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        out.extend(self.root_deps.values().cloned());
        out.extend(self.root_dev_deps.values().cloned());
        for m in self.workspace_members.values() {
            out.extend(m.deps.values().cloned());
            out.extend(m.dev_deps.values().cloned());
        }
        for g in &self.goi {
            out.extend(g.deps.values().cloned());
        }
        out
    }
}

/// Merkle `vispkg2`: `SHA256("vispkg2\n" + Σ sorted(relpath + "\0" + file_sha + "\n"))`.
pub fn bam_cay_v2(files: &[(String, String)]) -> String {
    let mut ds = files.to_vec();
    ds.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut s = String::from("vispkg2\n");
    for (p, h) in ds {
        s.push_str(&p);
        s.push('\0');
        s.push_str(&h);
        s.push('\n');
    }
    bam(&s)
}

fn loi_lock(m: &str) -> String {
    format!("{}: `vis.lock` hỏng: {m}", vis_diag::code(706))
}

fn loi_dinh_dang_cu(chi_tiet: &str) -> String {
    format!(
        "{}: `vis.lock` {chi_tiet} không còn được dùng trên v4 — hãy tạo lại bằng `vis sync`",
        vis_diag::code(706)
    )
}

fn kiem_ten_goi(s: &str) -> Result<(), String> {
    if s.is_empty() || s.len() > 64 || !s.as_bytes()[0].is_ascii_lowercase() {
        return Err(format!("tên gói `{s}` không hợp lệ"));
    }
    if !s
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
    {
        return Err(format!("tên gói `{s}` không hợp lệ"));
    }
    Ok(())
}

fn kiem_alias(s: &str) -> Result<(), String> {
    if s.is_empty() || s.len() > 64 {
        return Err(format!("alias phụ thuộc `{s}` không hợp lệ"));
    }
    if !s
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
    {
        return Err(format!("alias phụ thuộc `{s}` không hợp lệ"));
    }
    Ok(())
}

fn doc_mang_cap(v: &Val, ten: &str) -> Result<BTreeMap<String, String>, String> {
    let Val::Arr(ds) = v else {
        return Err(loi_lock(&format!("`{ten}` phải là mảng chuỗi")));
    };
    let mut out = BTreeMap::new();
    for x in ds {
        let Val::Str(s) = x else {
            return Err(loi_lock(&format!("`{ten}[]` phải là chuỗi")));
        };
        let Some((alias, cap)) = s.split_once('=') else {
            return Err(loi_lock(&format!(
                "`{ten}` mục `{s}` phải dạng `alias = name@version`"
            )));
        };
        let alias = alias.trim();
        let cap = cap.trim();
        kiem_alias(alias).map_err(|e| loi_lock(&e))?;
        let Some((n, ver)) = GoiKhoa::tach_dep(cap) else {
            return Err(loi_lock(&format!("`{ten}` mục `{s}` thiếu `name@version`")));
        };
        kiem_ten_goi(n).map_err(|e| loi_lock(&e))?;
        Version::parse(ver).map_err(|e| loi_lock(&format!("version `{ver}`: {e}")))?;
        if out
            .insert(alias.to_string(), format!("{n}@{ver}"))
            .is_some()
        {
            return Err(loi_lock(&format!("`{ten}` trùng alias `{alias}`")));
        }
    }
    Ok(out)
}

fn doc_goi_khoa(t: &crate::toml::Table) -> Result<GoiKhoa, String> {
    for k in t.keys() {
        if matches!(
            k.as_str(),
            "name"
                | "version"
                | "source"
                | "entry"
                | "archive_sha256"
                | "tree_sha256"
                | "sig"
                | "deps"
        ) {
            continue;
        }
        if k == "files" {
            return Err(loi_lock(
                "`[[package]]` v4 không có `files[]` — chỉ `tree_sha256` (hãy tạo lại bằng `vis sync`)",
            ));
        }
        return Err(loi_lock(&format!("`[[package]]` có khoá lạ `{k}`")));
    }
    let lay_s = |k: &str| -> Result<String, String> {
        match t.get(k) {
            Some(Val::Str(s)) => Ok(s.clone()),
            _ => Err(loi_lock(&format!("package thiếu `{k}`"))),
        }
    };
    let name = lay_s("name")?;
    let version = lay_s("version")?;
    kiem_ten_goi(&name).map_err(|e| loi_lock(&e))?;
    Version::parse(&version).map_err(|e| loi_lock(&format!("version `{version}`: {e}")))?;
    let source = lay_s("source")?;
    if source.is_empty() {
        return Err(loi_lock("package `source` rỗng"));
    }
    if !(source.starts_with("registry+")
        || source.starts_with("path+")
        || source.starts_with("url+"))
    {
        return Err(loi_lock(&format!(
            "`source` của `{name}` không hợp lệ (`{source}`; cần registry+/path+/url+)"
        )));
    }
    let entry = lay_s("entry")?;
    kiem_path(&entry).map_err(|e| loi_lock(&e))?;
    let archive_sha256 = match t.get("archive_sha256") {
        Some(Val::Str(s)) => {
            if !la_hex64(s) {
                return Err(loi_lock("`archive_sha256` phải 64 hex"));
            }
            Some(s.to_ascii_lowercase())
        }
        Some(_) => return Err(loi_lock("`archive_sha256` phải là chuỗi")),
        None => None,
    };
    let tree_sha256 = match t.get("tree_sha256") {
        Some(Val::Str(s)) => {
            if !la_hex64(s) {
                return Err(loi_lock("`tree_sha256` phải 64 hex"));
            }
            Some(s.to_ascii_lowercase())
        }
        Some(_) => return Err(loi_lock("`tree_sha256` phải là chuỗi")),
        None => None,
    };
    let la_path = source.starts_with("path+");
    if !la_path {
        if tree_sha256.is_none() {
            return Err(loi_lock(&format!(
                "package `{name}@{version}` thiếu `tree_sha256`"
            )));
        }
        if archive_sha256.is_none() && source.starts_with("url+") {
            return Err(loi_lock(&format!(
                "package `{name}@{version}` nguồn url thiếu `archive_sha256`"
            )));
        }
    }
    let sig = match t.get("sig") {
        Some(Val::Str(s)) => {
            if s.len() != 128 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(loi_lock("`sig` phải 128 hex"));
            }
            Some(s.to_ascii_lowercase())
        }
        Some(_) => return Err(loi_lock("`sig` phải là chuỗi")),
        None => None,
    };
    let deps = match t.get("deps") {
        Some(v) => doc_mang_cap(v, "deps")?,
        None => BTreeMap::new(),
    };
    Ok(GoiKhoa {
        name,
        version,
        source,
        entry,
        archive_sha256,
        tree_sha256,
        sig,
        deps,
    })
}

type CapMaps = (BTreeMap<String, String>, BTreeMap<String, String>);

fn doc_root(v: &Val) -> Result<CapMaps, String> {
    let Val::Tbl(t) = v else {
        return Err(loi_lock("`root` phải là bảng"));
    };
    for k in t.keys() {
        if !matches!(k.as_str(), "deps" | "dev_deps") {
            return Err(loi_lock(&format!("`[root]` có khoá lạ `{k}`")));
        }
    }
    let deps = match t.get("deps") {
        Some(v) => doc_mang_cap(v, "root.deps")?,
        None => BTreeMap::new(),
    };
    let dev = match t.get("dev_deps") {
        Some(v) => doc_mang_cap(v, "root.dev_deps")?,
        None => BTreeMap::new(),
    };
    for a in deps.keys() {
        if dev.contains_key(a) {
            return Err(loi_lock(&format!(
                "alias `{a}` trùng giữa root.deps và root.dev_deps"
            )));
        }
    }
    Ok((deps, dev))
}

fn doc_thanh_vien(ten: &str, t: &crate::toml::Table) -> Result<ThanhVienKhoa, String> {
    for k in t.keys() {
        if !matches!(k.as_str(), "path" | "deps" | "dev_deps") {
            return Err(loi_lock(&format!(
                "workspace_member.{ten} có khoá lạ `{k}`"
            )));
        }
    }
    let path = match t.get("path") {
        Some(Val::Str(s)) => s.clone(),
        _ => return Err(loi_lock("workspace_member thiếu `path`")),
    };
    kiem_path(&path).map_err(|e| loi_lock(&e))?;
    let deps = match t.get("deps") {
        Some(v) => doc_mang_cap(v, "workspace_member.deps")?,
        None => BTreeMap::new(),
    };
    let dev_deps = match t.get("dev_deps") {
        Some(v) => doc_mang_cap(v, "workspace_member.dev_deps")?,
        None => BTreeMap::new(),
    };
    for a in deps.keys() {
        if dev_deps.contains_key(a) {
            return Err(loi_lock(&format!(
                "alias `{a}` trùng giữa workspace_member.{ten}.deps và dev_deps"
            )));
        }
    }
    Ok(ThanhVienKhoa {
        path,
        deps,
        dev_deps,
    })
}

/// **ST-1030** — trần kích thước `vis.lock` (16 MiB).
const TRAN_LOCK_BYTES: u64 = 16 * 1024 * 1024;

/// Đọc `vis.lock` v4; vắng tệp + `!bat_buoc` ⇒ [`Khoa::default`].
pub fn doc_lock(duong: &Path, bat_buoc: bool) -> Result<Khoa, String> {
    use std::io::Read;
    // **ST-1074**: kiểm tệp thường + cỡ trước khi mở để `vis.lock` là FIFO không treo
    // (metadata đi theo symlink như hành vi cũ); rồi kiểm lại trên handle chống đua.
    match std::fs::metadata(duong) {
        Ok(md) if !md.is_file() || md.len() > TRAN_LOCK_BYTES => {
            return Err(format!(
                "không đọc được `{}`: không phải tệp thường hoặc vượt trần {TRAN_LOCK_BYTES} byte",
                duong.display()
            ));
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !bat_buoc => {
            return Ok(Khoa::default())
        }
        Err(e) => return Err(format!("không đọc được `{}`: {e}", duong.display())),
    }
    let f = match std::fs::File::open(duong) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !bat_buoc => {
            return Ok(Khoa::default())
        }
        Err(e) => return Err(format!("không đọc được `{}`: {e}", duong.display())),
    };
    let meta = f
        .metadata()
        .map_err(|e| format!("không đọc được `{}`: {e}", duong.display()))?;
    if !meta.is_file() || meta.len() > TRAN_LOCK_BYTES {
        return Err(format!(
            "không đọc được `{}`: không phải tệp thường hoặc vượt trần {TRAN_LOCK_BYTES} byte",
            duong.display()
        ));
    }
    let mut bytes = Vec::new();
    f.take(TRAN_LOCK_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("không đọc được `{}`: {e}", duong.display()))?;
    if bytes.len() as u64 > TRAN_LOCK_BYTES {
        return Err(format!(
            "không đọc được `{}`: vượt trần {TRAN_LOCK_BYTES} byte",
            duong.display()
        ));
    }
    let text =
        std::str::from_utf8(&bytes).map_err(|e| loi_lock(&format!("không phải UTF-8: {e}")))?;
    let trim = text.trim_start();
    if trim.starts_with('{') {
        return Err(loi_dinh_dang_cu("JSON v1/v2/v3"));
    }
    let root = crate::toml::parse(text).map_err(|e| loi_lock(&e))?;
    for k in root.keys() {
        if !matches!(
            k.as_str(),
            "lock_version"
                | "manifest_hash"
                | "checksum_db"
                | "root"
                | "package"
                | "workspace_member"
        ) {
            return Err(loi_lock(&format!("khoá cấp gốc lạ `{k}`")));
        }
    }
    let phien = match root.get("lock_version") {
        Some(Val::Int(4)) => 4,
        Some(Val::Int(v)) => return Err(loi_dinh_dang_cu(&format!("v{v}"))),
        Some(_) => return Err(loi_lock("`lock_version` phải là số 4")),
        None => {
            return Err(loi_dinh_dang_cu(
                "thiếu `lock_version = 4` (định dạng JSON/v1-v3)",
            ))
        }
    };
    let _ = phien;
    let manifest_hash = match root.get("manifest_hash") {
        Some(Val::Str(s)) => {
            if !la_hex64(s) {
                return Err(loi_lock("`manifest_hash` phải 64 hex"));
            }
            Some(s.to_ascii_lowercase())
        }
        Some(_) => return Err(loi_lock("`manifest_hash` phải là chuỗi")),
        None => None,
    };
    let checksum_db = match root.get("checksum_db") {
        Some(Val::Str(s)) => Some(s.clone()),
        Some(_) => return Err(loi_lock("`checksum_db` phải là chuỗi")),
        None => None,
    };
    let (root_deps, root_dev_deps) = match root.get("root") {
        Some(v) => doc_root(v)?,
        None => (BTreeMap::new(), BTreeMap::new()),
    };
    let mut workspace_members = BTreeMap::new();
    if let Some(v) = root.get("workspace_member") {
        let Val::Tbl(t) = v else {
            return Err(loi_lock("`workspace_member` phải là bảng"));
        };
        for (name, tv) in t {
            let Val::Tbl(tt) = tv else {
                return Err(loi_lock(&format!("`workspace_member.{name}` phải là bảng")));
            };
            workspace_members.insert(name.clone(), doc_thanh_vien(name, tt)?);
        }
    }
    let mut goi = Vec::new();
    if let Some(v) = root.get("package") {
        let Val::Arr(ds) = v else {
            return Err(loi_lock("`package` phải là mảng `[[package]]`"));
        };
        let mut thay = BTreeSet::new();
        for x in ds {
            let Val::Tbl(t) = x else {
                return Err(loi_lock("`[[package]]` phải là bảng"));
            };
            let g = doc_goi_khoa(t)?;
            if !thay.insert((g.name.clone(), g.version.clone())) {
                return Err(loi_lock(&format!(
                    "package `{}@{}` lặp lại",
                    g.name, g.version
                )));
            }
            goi.push(g);
        }
    }
    goi.sort_by(|a, b| {
        a.name
            .as_bytes()
            .cmp(b.name.as_bytes())
            .then_with(|| cmp_ver(&a.version, &b.version))
    });
    // **ST-889**: mọi cạnh phụ thuộc phải trỏ tới một `[[package]]` có thật trong lock.
    let co_goi: BTreeSet<(String, String)> = goi
        .iter()
        .map(|g| (g.name.clone(), g.version.clone()))
        .collect();
    let kiem_canh = |noi: &str, ds: &BTreeMap<String, String>| -> Result<(), String> {
        for (alias, cap) in ds {
            let Some((n, v)) = GoiKhoa::tach_dep(cap) else {
                return Err(loi_lock(&format!(
                    "cạnh `{alias} = {cap}` ({noi}) sai định dạng name@version"
                )));
            };
            if !co_goi.contains(&(n.to_string(), v.to_string())) {
                return Err(loi_lock(&format!(
                    "cạnh `{alias} = {cap}` ({noi}) trỏ tới gói không có trong vis.lock — chạy `vis sync`"
                )));
            }
        }
        Ok(())
    };
    kiem_canh("root.deps", &root_deps)?;
    kiem_canh("root.dev_deps", &root_dev_deps)?;
    for (name, tv) in &workspace_members {
        kiem_canh(&format!("workspace_member.{name}.deps"), &tv.deps)?;
        kiem_canh(&format!("workspace_member.{name}.dev_deps"), &tv.dev_deps)?;
    }
    for g in &goi {
        kiem_canh(&format!("{}@{}", g.name, g.version), &g.deps)?;
    }
    Ok(Khoa {
        manifest_hash,
        checksum_db,
        root_deps,
        root_dev_deps,
        workspace_members,
        goi,
    })
}

fn cmp_ver(a: &str, b: &str) -> std::cmp::Ordering {
    match (Version::parse(a), Version::parse(b)) {
        (Ok(x), Ok(y)) => x.cmp(&y),
        _ => a.cmp(b),
    }
}

/// Danh sách gói của lock (đường dùng bởi loader).
pub fn doc_khoa(duong: &Path, bat_buoc: bool) -> Result<Vec<GoiKhoa>, String> {
    Ok(doc_lock(duong, bat_buoc)?.goi)
}

/// Đọc + validate `vis.lock` trong `dir`.
pub fn doc_khoa_cua(dir: &Path) -> Result<Vec<GoiKhoa>, String> {
    doc_khoa(&dir.join("vis.lock"), true)
}

/// Đọc `vis.lock` trong `dir` (cần toàn bộ đồ thị).
pub fn doc_lock_cua(dir: &Path) -> Result<Khoa, String> {
    doc_lock(&dir.join("vis.lock"), true)
}

// ----- ghi lock v4 -----

fn chuoi_toml(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn mang_cap_toml(m: &BTreeMap<String, String>) -> String {
    let mut ds: Vec<String> = m
        .iter()
        .map(|(alias, cap)| format!("{} = {cap}", alias))
        .collect();
    ds.sort();
    let mut out = String::from("[");
    for (i, s) in ds.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&chuoi_toml(s));
    }
    out.push(']');
    out
}

fn ten_bang(k: &str) -> String {
    if !k.is_empty()
        && k.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        k.to_string()
    } else {
        chuoi_toml(k)
    }
}

/// Sinh văn bản `vis.lock` v4 — tất định byte (hai lần ghi cùng [`Khoa`] ra cùng byte).
pub fn khoa_thanh_toml(khoa: &Khoa) -> String {
    let mut s = String::new();
    s.push_str("# Tự sinh bởi `vis` — không sửa tay.\n");
    s.push_str(&format!("lock_version = {LOCK_PHIEN_BAN}\n"));
    if let Some(h) = &khoa.manifest_hash {
        s.push_str(&format!("manifest_hash = {}\n", chuoi_toml(h)));
    }
    if let Some(c) = &khoa.checksum_db {
        s.push_str(&format!("checksum_db = {}\n", chuoi_toml(c)));
    }
    s.push('\n');
    s.push_str("[root]\n");
    s.push_str(&format!("deps = {}\n", mang_cap_toml(&khoa.root_deps)));
    s.push_str(&format!(
        "dev_deps = {}\n",
        mang_cap_toml(&khoa.root_dev_deps)
    ));
    for (ten, tv) in &khoa.workspace_members {
        s.push('\n');
        s.push_str(&format!("[workspace_member.{}]\n", ten_bang(ten)));
        s.push_str(&format!("path = {}\n", chuoi_toml(&tv.path)));
        s.push_str(&format!("deps = {}\n", mang_cap_toml(&tv.deps)));
        s.push_str(&format!("dev_deps = {}\n", mang_cap_toml(&tv.dev_deps)));
    }
    let mut goi = khoa.goi.clone();
    goi.sort_by(|a, b| {
        a.name
            .as_bytes()
            .cmp(b.name.as_bytes())
            .then_with(|| cmp_ver(&a.version, &b.version))
    });
    for g in &goi {
        s.push('\n');
        s.push_str("[[package]]\n");
        s.push_str(&format!("name = {}\n", chuoi_toml(&g.name)));
        s.push_str(&format!("version = {}\n", chuoi_toml(&g.version)));
        s.push_str(&format!("source = {}\n", chuoi_toml(&g.source)));
        s.push_str(&format!("entry = {}\n", chuoi_toml(&g.entry)));
        if let Some(a) = &g.archive_sha256 {
            s.push_str(&format!("archive_sha256 = {}\n", chuoi_toml(a)));
        }
        if let Some(t) = &g.tree_sha256 {
            s.push_str(&format!("tree_sha256 = {}\n", chuoi_toml(t)));
        }
        if let Some(sig) = &g.sig {
            s.push_str(&format!("sig = {}\n", chuoi_toml(sig)));
        }
        if !g.deps.is_empty() {
            s.push_str(&format!("deps = {}\n", mang_cap_toml(&g.deps)));
        }
    }
    s
}

/// Ghi `vis.lock` nguyên tử (tệp tạm cạnh đích + `rename`).
pub fn ghi_lock(duong: &Path, khoa: &Khoa) -> Result<(), String> {
    let text = khoa_thanh_toml(khoa);
    let dir = duong.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("không tạo được thư mục `{}`: {e}", dir.display()))?;
    let ten = duong
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "vis.lock".to_string());
    use std::io::Write;
    let mut tmp = dir.join(format!(".{ten}.tmp-{}", std::process::id()));
    let mut file = {
        let mut f = None;
        for thu in 0..8 {
            let cand = if thu == 0 {
                tmp.clone()
            } else {
                dir.join(format!(".{ten}.tmp-{}-{thu}", std::process::id()))
            };
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&cand)
            {
                Ok(m) => {
                    tmp = cand;
                    f = Some(m);
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("lỗi tạo `{}`: {e}", cand.display())),
            }
        }
        f.ok_or_else(|| format!("không tạo được tệp tạm cho `{}` sau 8 lần", duong.display()))?
    };
    if let Err(e) = file
        .write_all(text.as_bytes())
        .and_then(|_| file.sync_all())
    {
        drop(file);
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("lỗi ghi `{}`: {e}", tmp.display()));
    }
    drop(file);
    std::fs::rename(&tmp, duong).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("lỗi đổi tên `{}`: {e}", duong.display())
    })?;
    // **ST-1030**: fsync thư mục cha best-effort sau rename.
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

/// Băm SHA-256 nội dung `vis.toml` sau khi chuẩn hoá CRLF→LF.
pub fn bam_vis_toml(src: &str) -> String {
    bam(&src.replace("\r\n", "\n"))
}

/// Biến một ràng buộc `VersionReq` thành chuỗi chuẩn hoá (tiện ích cho pkg).
pub fn chuan_hoa_req(s: &str) -> Result<String, String> {
    VersionReq::parse(s)
        .map(|r| r.chuan_hoa())
        .map_err(|e| format!("ràng buộc `{s}` không hợp lệ: {e}"))
}

#[cfg(test)]
#[path = "lock_meta_tests.rs"]
mod tests;
