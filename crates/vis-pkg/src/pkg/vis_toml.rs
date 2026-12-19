// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.2)** — parser `vis.toml` v2 duy nhất (0 dep ngoài, dùng
//! [`vis_loader::toml`]). Hỗ trợ `[package]` (+`include`/`exclude`/`license`/`description`),
//! `[toolchain] vis`, `[dependencies]`/`[dev-dependencies]` với `version`/`path`/`url`/
//! `registry`/`package`/`workspace`, `[caps]`, `[trust]`, `[diagnostics]` 5 ngữ,
//! `[lint]` allow/deny và `[workspace]` + `[workspace.dependencies]`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use vis_loader::lock_meta::{kiem_path, la_hex64};
use vis_loader::toml::{Table, Val};

use super::semver::{Version, VersionReq};

/// Khai báo một phụ thuộc trong `vis.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DepToml {
    /// Ràng buộc semver (chuỗi thô, đã kiểm hợp lệ khi parse).
    pub version: Option<String>,
    /// `path = "../mylib"` — nguồn cây nguồn cục bộ live-read.
    pub path: Option<String>,
    /// `url = "https://…/x.tar.gz"` hoặc `github:owner/repo@tag`.
    pub url: Option<String>,
    /// `registry = "https://…"` (hoặc thư mục registry cục bộ).
    pub registry: Option<String>,
    /// `package = "ten"` — bí danh gói.
    pub package: Option<String>,
    /// `workspace = true` — lấy từ `[workspace.dependencies]` ở gốc.
    pub workspace: bool,
}

impl DepToml {
    /// Tên gói đích (bí danh `package` nếu có, ngược lại chính khoá).
    pub fn ten_goi<'a>(&'a self, alias: &'a str) -> &'a str {
        self.package.as_deref().unwrap_or(alias)
    }
}

/// `[workspace]` trong `vis.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkspaceToml {
    /// Danh sách thư mục thành viên tương đối (vd `app`, `libs/core`).
    pub members: Vec<String>,
    /// `[workspace.dependencies]` — khai báo dùng chung.
    pub dependencies: BTreeMap<String, DepToml>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisToml {
    pub name: String,
    pub version: String,
    pub entry: Option<String>,
    pub license: Option<String>,
    pub description: Option<String>,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    /// `[toolchain].vis` — nguồn duy nhất cho `visup` (thay `vis-toolchain.toml`/`.vis-version`).
    pub toolchain_vis: Option<String>,
    /// `[dependencies]`: alias → ràng buộc chuỗi (rỗng nếu chỉ có `path`/`url`/`workspace`).
    pub deps: BTreeMap<String, String>,
    /// `[dependencies]` đầy đủ.
    pub dep_specs: BTreeMap<String, DepToml>,
    /// `[dev-dependencies]`: alias → ràng buộc.
    pub dev_deps: BTreeMap<String, String>,
    /// `[dev-dependencies]` đầy đủ.
    pub dev_dep_specs: BTreeMap<String, DepToml>,
    /// `[caps]`: nhóm quyền → danh sách đối tượng.
    pub caps: BTreeMap<String, Vec<String>>,
    /// `[trust].keys` — khoá công khai Ed25519 (64 hex).
    pub trust_keys: Vec<String>,
    /// `[diagnostics].lang` — `vi|en|ja|zh|ko`.
    pub diag_lang: Option<String>,
    /// `[lint].allow` — danh sách rule bị tắt (mã `L00x` hoặc tên rule).
    pub lint_allow: Vec<String>,
    /// `[lint].deny` — danh sách rule nâng mức thành lỗi (mã `L00x` hoặc tên rule).
    pub lint_deny: Vec<String>,
    /// `[workspace]` (monorepo).
    pub workspace: Option<WorkspaceToml>,
}

/// Tên gói hợp lệ: `[a-z][a-z0-9_-]*`, 1..=64, không phải `std`/`pkg`.
pub fn la_ten_hop_le(s: &str) -> bool {
    if s.is_empty() || s.len() > 64 || !s.as_bytes()[0].is_ascii_lowercase() {
        return false;
    }
    if !s
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
    {
        return false;
    }
    !matches!(s, "std" | "pkg")
}

fn loi(m: impl Into<String>) -> String {
    format!("vis.toml: {}", m.into())
}

fn lay_str(t: &Table, k: &str, ngu: &str) -> Result<Option<String>, String> {
    match t.get(k) {
        None => Ok(None),
        Some(Val::Str(s)) => Ok(Some(s.clone())),
        Some(_) => Err(loi(format!("`{ngu}.{k}` phải là chuỗi TOML"))),
    }
}

fn lay_mang_chuoi(t: &Table, k: &str, ngu: &str) -> Result<Vec<String>, String> {
    match t.get(k) {
        None => Ok(Vec::new()),
        Some(Val::Arr(ds)) => {
            let mut out = Vec::new();
            for x in ds {
                match x {
                    Val::Str(s) => out.push(s.clone()),
                    _ => return Err(loi(format!("`{ngu}.{k}` phải là mảng chuỗi TOML"))),
                }
            }
            Ok(out)
        }
        Some(_) => Err(loi(format!("`{ngu}.{k}` phải là mảng chuỗi TOML"))),
    }
}

fn doc_dep(alias: &str, v: &Val) -> Result<DepToml, String> {
    if !la_ten_hop_le(alias) {
        return Err(loi(format!(
            "tên phụ thuộc `{alias}` không hợp lệ (cần [a-z][a-z0-9_-]*, 1..=64)"
        )));
    }
    match v {
        Val::Str(s) => {
            VersionReq::parse(s)
                .map_err(|e| loi(format!("ràng buộc của `{alias}` không hợp lệ: {e}")))?;
            Ok(DepToml {
                version: Some(s.clone()),
                ..Default::default()
            })
        }
        Val::Tbl(t) => {
            for k in t.keys() {
                if !matches!(
                    k.as_str(),
                    "version" | "path" | "url" | "registry" | "package" | "workspace"
                ) {
                    return Err(loi(format!(
                        "khoá `{k}` trong phụ thuộc `{alias}` không được hỗ trợ"
                    )));
                }
            }
            let version = lay_str(t, "version", alias)?;
            if let Some(r) = &version {
                VersionReq::parse(r).map_err(|e| {
                    loi(format!("ràng buộc của `{alias}` không hợp lệ: `{r}`: {e}"))
                })?;
            }
            let path = lay_str(t, "path", alias)?;
            let url = lay_str(t, "url", alias)?;
            let registry = lay_str(t, "registry", alias)?;
            let package = lay_str(t, "package", alias)?;
            if let Some(p) = &package {
                if !la_ten_hop_le(p) {
                    return Err(loi(format!("`{alias}.package` = `{p}` không hợp lệ")));
                }
            }
            let workspace = match t.get("workspace") {
                None => false,
                Some(Val::Bool(b)) => *b,
                Some(_) => return Err(loi(format!("`{alias}.workspace` phải là bool"))),
            };
            if workspace && (version.is_some() || path.is_some() || url.is_some()) {
                return Err(loi(format!(
                    "`{alias}`: `workspace = true` không đi kèm version/path/url"
                )));
            }
            if let Some(p) = &path {
                if p.trim().is_empty() {
                    return Err(loi(format!("`{alias}.path` rỗng")));
                }
            }
            if let Some(u) = &url {
                if u.trim().is_empty() {
                    return Err(loi(format!("`{alias}.url` rỗng")));
                }
            }
            if let Some(r) = &registry {
                if r.trim().is_empty() {
                    return Err(loi(format!("`{alias}.registry` rỗng")));
                }
            }
            if !workspace && version.is_none() && path.is_none() && url.is_none() {
                return Err(loi(format!(
                    "`{alias}` phải có `version`, `path`, `url` hoặc `workspace = true`"
                )));
            }
            Ok(DepToml {
                version,
                path,
                url,
                registry,
                package,
                workspace,
            })
        }
        _ => Err(loi(format!(
            "giá trị của `{alias}` phải là chuỗi ràng buộc hoặc bảng nội tuyến `{{ … }}`"
        ))),
    }
}

fn doc_bang_dep(tbl: &Table, ten_bang: &str) -> Result<BTreeMap<String, DepToml>, String> {
    let mut out = BTreeMap::new();
    for (alias, v) in tbl {
        let d = doc_dep(alias, v)
            .map_err(|e| e.replace("vis.toml: ", &format!("vis.toml: [{ten_bang}] ")))?;
        out.insert(alias.clone(), d);
    }
    Ok(out)
}

/// Phân tích `vis.toml` (v2). Lỗi có tiền tố `vis.toml:`.
pub fn parse_vis_toml(src: &str) -> Result<VisToml, String> {
    let root = vis_loader::toml::parse(src).map_err(loi)?;
    for k in root.keys() {
        if !matches!(
            k.as_str(),
            "package"
                | "toolchain"
                | "dependencies"
                | "dev-dependencies"
                | "caps"
                | "trust"
                | "diagnostics"
                | "lint"
                | "workspace"
        ) {
            return Err(loi(format!(
                "bảng `[{k}]` không được hỗ trợ (hợp lệ: package/toolchain/dependencies/dev-dependencies/caps/trust/diagnostics/lint/workspace)"
            )));
        }
    }
    // [package] — cho phép gốc workspace ảo (chỉ [workspace]) không có [package].
    let pkg = match root.get("package") {
        None => None,
        Some(Val::Tbl(t)) => Some(t),
        Some(_) => return Err(loi("`[package]` phải là bảng")),
    };
    let mut name = String::new();
    let mut version = String::new();
    let mut entry = None;
    let mut license = None;
    let mut description = None;
    let mut include = Vec::new();
    let mut exclude = Vec::new();
    if let Some(t) = pkg {
        for k in t.keys() {
            if !matches!(
                k.as_str(),
                "name" | "version" | "entry" | "license" | "description" | "include" | "exclude"
            ) {
                return Err(loi(format!("khoá `package.{k}` không được hỗ trợ")));
            }
        }
        name = lay_str(t, "name", "package")?.ok_or_else(|| loi("thiếu `package.name`"))?;
        if !la_ten_hop_le(&name) {
            return Err(loi(format!(
                "`package.name` = `{name}` không hợp lệ (cần [a-z][a-z0-9_-]*, 1..=64, không `std`/`pkg`)"
            )));
        }
        version =
            lay_str(t, "version", "package")?.ok_or_else(|| loi("thiếu `package.version`"))?;
        Version::parse(&version)
            .map_err(|e| loi(format!("`package.version` không hợp lệ: {e}")))?;
        entry = lay_str(t, "entry", "package")?;
        if let Some(e) = &entry {
            if e.is_empty() {
                return Err(loi("`package.entry` rỗng"));
            }
            kiem_path(e).map_err(|e| loi(format!("`package.entry`: {e}")))?;
        }
        license = lay_str(t, "license", "package")?;
        description = lay_str(t, "description", "package")?;
        include = lay_mang_chuoi(t, "include", "package")?;
        exclude = lay_mang_chuoi(t, "exclude", "package")?;
    }
    // [toolchain]
    let mut toolchain_vis = None;
    if let Some(v) = root.get("toolchain") {
        let Val::Tbl(t) = v else {
            return Err(loi("`[toolchain]` phải là bảng"));
        };
        for k in t.keys() {
            if k != "vis" {
                return Err(loi(format!("khoá `toolchain.{k}` không được hỗ trợ")));
            }
        }
        let v = lay_str(t, "vis", "toolchain")?
            .ok_or_else(|| loi("`[toolchain]` cần `vis = \"<ver|stable>\"`"))?;
        if v.trim().is_empty() {
            return Err(loi("`toolchain.vis` rỗng"));
        }
        toolchain_vis = Some(v);
    }
    // [dependencies] / [dev-dependencies]
    let mut dep_specs = BTreeMap::new();
    if let Some(v) = root.get("dependencies") {
        let Val::Tbl(t) = v else {
            return Err(loi("`[dependencies]` phải là bảng"));
        };
        dep_specs = doc_bang_dep(t, "dependencies")?;
    }
    let mut dev_dep_specs = BTreeMap::new();
    if let Some(v) = root.get("dev-dependencies") {
        let Val::Tbl(t) = v else {
            return Err(loi("`[dev-dependencies]` phải là bảng"));
        };
        dev_dep_specs = doc_bang_dep(t, "dev-dependencies")?;
    }
    // **ST-889**: hai bảng không dùng chung alias (nếu không dev ghi đè deps trong lock).
    for a in dep_specs.keys() {
        if dev_dep_specs.contains_key(a) {
            return Err(loi(format!(
                "alias `{a}` trùng giữa [dependencies] và [dev-dependencies] — xoá một bên trước (hai bảng không dùng chung alias)"
            )));
        }
    }
    let mut deps = BTreeMap::new();
    for (a, d) in &dep_specs {
        deps.insert(a.clone(), d.version.clone().unwrap_or_default());
    }
    let mut dev_deps = BTreeMap::new();
    for (a, d) in &dev_dep_specs {
        dev_deps.insert(a.clone(), d.version.clone().unwrap_or_default());
    }
    // [caps]
    let mut caps = BTreeMap::new();
    if let Some(v) = root.get("caps") {
        let Val::Tbl(t) = v else {
            return Err(loi("`[caps]` phải là bảng"));
        };
        for (k, val) in t {
            if k.is_empty() {
                return Err(loi("tên nhóm quyền rỗng"));
            }
            let Val::Arr(ds) = val else {
                return Err(loi(format!(
                    "`caps.{k}` phải là mảng chuỗi TOML, ví dụ [\"/tmp\"]"
                )));
            };
            let mut out = Vec::new();
            for x in ds {
                match x {
                    Val::Str(s) => out.push(s.clone()),
                    _ => {
                        return Err(loi(format!(
                            "`caps.{k}` phải là mảng chuỗi TOML, ví dụ [\"/tmp\"]"
                        )))
                    }
                }
            }
            caps.insert(k.clone(), out);
        }
    }
    // [trust]
    let mut trust_keys = Vec::new();
    if let Some(v) = root.get("trust") {
        let Val::Tbl(t) = v else {
            return Err(loi("`[trust]` phải là bảng"));
        };
        for k in t.keys() {
            if k != "keys" {
                return Err(loi(format!("khoá `trust.{k}` không được hỗ trợ")));
            }
        }
        let keys = lay_mang_chuoi(t, "keys", "trust")?;
        for k in keys {
            if !la_hex64(&k) {
                return Err(loi(format!(
                    "`trust.keys` có khoá không phải 64 hex: `{k}`"
                )));
            }
            trust_keys.push(k.to_ascii_lowercase());
        }
    }
    // [diagnostics]
    let mut diag_lang = None;
    if let Some(v) = root.get("diagnostics") {
        let Val::Tbl(t) = v else {
            return Err(loi("`[diagnostics]` phải là bảng"));
        };
        for k in t.keys() {
            if k != "lang" {
                return Err(loi(format!("khoá `diagnostics.{k}` không được hỗ trợ")));
            }
        }
        if let Some(v) = t.get("lang") {
            let Val::Str(s) = v else {
                return Err(loi("`diagnostics.lang` phải là chuỗi TOML"));
            };
            if !matches!(s.as_str(), "vi" | "en" | "ja" | "zh" | "ko") {
                return Err(loi(
                    "`diagnostics.lang` chỉ nhận \"vi\"|\"en\"|\"ja\"|\"zh\"|\"ko\"",
                ));
            }
            diag_lang = Some(s.clone());
        }
    }
    // [lint]
    let mut lint_allow = Vec::new();
    let mut lint_deny = Vec::new();
    if let Some(v) = root.get("lint") {
        let Val::Tbl(t) = v else {
            return Err(loi("`[lint]` phải là bảng"));
        };
        for k in t.keys() {
            if k != "allow" && k != "deny" {
                return Err(loi(format!(
                    "khoá `lint.{k}` không được hỗ trợ (chỉ allow/deny)"
                )));
            }
        }
        lint_allow = lay_mang_chuoi(t, "allow", "lint")?;
        lint_deny = lay_mang_chuoi(t, "deny", "lint")?;
    }
    // [workspace] + [workspace.dependencies]
    let mut workspace = None;
    if let Some(v) = root.get("workspace") {
        let Val::Tbl(t) = v else {
            return Err(loi("`[workspace]` phải là bảng"));
        };
        let mut members = Vec::new();
        let mut wdeps = BTreeMap::new();
        for (k, val) in t {
            match k.as_str() {
                "members" => {
                    let Val::Arr(ds) = val else {
                        return Err(loi("`workspace.members` phải là mảng chuỗi"));
                    };
                    for x in ds {
                        let Val::Str(s) = x else {
                            return Err(loi("`workspace.members` phải là mảng chuỗi"));
                        };
                        let s = s.trim_end_matches('/').to_string();
                        if s.is_empty() {
                            return Err(loi("`workspace.members` có mục rỗng"));
                        }
                        kiem_path(&s).map_err(|e| loi(format!("`workspace.members`: {e}")))?;
                        members.push(s);
                    }
                }
                "dependencies" => {
                    let Val::Tbl(dt) = val else {
                        return Err(loi("`workspace.dependencies` phải là bảng"));
                    };
                    wdeps = doc_bang_dep(dt, "workspace.dependencies")?;
                }
                _ => {
                    return Err(loi(format!(
                        "khoá `workspace.{k}` không được hỗ trợ (chỉ members/dependencies)"
                    )))
                }
            }
        }
        workspace = Some(WorkspaceToml {
            members,
            dependencies: wdeps,
        });
    }
    if pkg.is_none() && workspace.is_none() {
        return Err(loi("thiếu `[package]` hoặc `[workspace]`"));
    }
    if pkg.is_none() && workspace.as_ref().is_some_and(|w| w.members.is_empty()) {
        return Err(loi(
            "gốc workspace ảo (không có `[package]`) cần `workspace.members` không rỗng",
        ));
    }
    Ok(VisToml {
        name,
        version,
        entry,
        license,
        description,
        include,
        exclude,
        toolchain_vis,
        deps,
        dep_specs,
        dev_deps,
        dev_dep_specs,
        caps,
        trust_keys,
        diag_lang,
        lint_allow,
        lint_deny,
        workspace,
    })
}

/// **ST-410a**: băm SHA-256 hex 64 ký tự của nội dung `vis.toml` sau khi chuẩn hoá `\r\n -> \n`.
pub fn bam_vis_toml(src: &str) -> String {
    vis_loader::lock_meta::bam_vis_toml(src)
}

/// Tìm `vis.toml` bằng parent-walk tối đa 8 bậc; dừng ở `.git`/`$HOME`/gốc; cấm symlink.
pub fn tim_vis_toml(bat_dau: &Path) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let mut cur = if bat_dau.is_file() {
        bat_dau.parent()?.to_path_buf()
    } else {
        bat_dau.to_path_buf()
    };
    for _ in 0..=8 {
        let cand = cur.join("vis.toml");
        if cand.is_file() {
            if let Ok(meta) = std::fs::symlink_metadata(&cand) {
                if meta.file_type().is_symlink() {
                    return None;
                }
            }
            return Some(cand);
        }
        if cur.join(".git").exists() {
            return None;
        }
        if let Some(h) = &home {
            if &cur == h {
                return None;
            }
        }
        let parent = cur.parent()?;
        if parent == cur {
            return None;
        }
        cur = parent.to_path_buf();
    }
    None
}

/// **ST-1055** — trần manifest `vis.toml` (16 MiB, cùng ngưỡng lock/bundle).
pub(super) const TRAN_TOML_BYTES: usize = 16 * 1024 * 1024;

/// **ST-1055** — đọc `vis.toml` có trần: từ chối symlink/không-phải-tệp-thường trước khi mở
/// (FIFO không treo), kiểm lại trên handle đã mở và đọc `take(max+1)` (chống phình sau kiểm).
pub(super) fn doc_toml_co_tran(p: &Path) -> Result<String, String> {
    // **ST-1171**: helper fsio chung (O_NONBLOCK + kiểm handle + trần), từ chối symlink.
    let b = vis_core::host::fsio::doc_tep_thuong_co_tran(p, TRAN_TOML_BYTES as u64, true).map_err(
        |e| {
            if e.kind() == std::io::ErrorKind::InvalidData {
                let msg = e.to_string();
                if msg == "không phải tệp thường" {
                    return format!("`{}` không phải tệp thường (hoặc là symlink)", p.display());
                }
                if msg.starts_with("vượt trần ") {
                    return format!("`{}` vượt trần {} byte", p.display(), TRAN_TOML_BYTES);
                }
            }
            format!("không đọc được `{}`: {e}", p.display())
        },
    )?;
    String::from_utf8(b).map_err(|_| format!("`{}` không phải UTF-8", p.display()))
}

pub fn doc_vis_toml(bat_dau: &Path) -> Result<Option<(PathBuf, VisToml)>, String> {
    let Some(p) = tim_vis_toml(bat_dau) else {
        return Ok(None);
    };
    let src = doc_toml_co_tran(&p)?;
    let t = parse_vis_toml(&src).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(Some((p, t)))
}

/// **ST-889** — gốc workspace chứa `bat_dau`: chính nó nếu `vis.toml` gần nhất có `[workspace]`;
/// nếu không, leo tối đa 8 bậc cha tìm `[workspace]` khai thành viên chứa thư mục đó.
/// `None` = dự án đơn (hành vi cũ giữ nguyên); gặp workspace không khai member ⇒ dừng, không leo qua.
pub fn tim_goc_workspace(bat_dau: &Path) -> Result<Option<PathBuf>, String> {
    let Some((p, tom)) = doc_vis_toml(bat_dau)? else {
        return Ok(None);
    };
    let gan = p
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    if tom.workspace.is_some() {
        return Ok(Some(gan));
    }
    let gan_c = std::fs::canonicalize(&gan).unwrap_or_else(|_| gan.clone());
    let mut cur = gan.parent().map(Path::to_path_buf);
    for _ in 0..8 {
        let Some(dir) = cur else { break };
        let cand = dir.join("vis.toml");
        if cand.is_file() {
            if std::fs::symlink_metadata(&cand)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false)
            {
                return Ok(None);
            }
            let src = doc_toml_co_tran(&cand)?;
            let wt = parse_vis_toml(&src).map_err(|e| format!("{}: {e}", cand.display()))?;
            if let Some(ws) = &wt.workspace {
                let goc_c = std::fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone());
                let khop = gan_c
                    .strip_prefix(&goc_c)
                    .map(|r| {
                        let rel = r.to_string_lossy().replace('\\', "/");
                        let rel = rel.trim_start_matches("./").trim_end_matches('/');
                        ws.members.iter().any(|m| {
                            let m = m.trim_start_matches("./").trim_end_matches('/');
                            m == rel
                        })
                    })
                    .unwrap_or(false);
                return Ok(khop.then_some(dir));
            }
        }
        if dir.join(".git").exists() {
            break;
        }
        cur = dir.parent().map(Path::to_path_buf);
    }
    Ok(None)
}

/// Entry của dự án: `package.entry` nếu có; nếu không, thử theo thứ tự
/// `src/main.vis` → `main.vis` → `src/lib.vis` → `lib.vis`. Trả `None` nếu không tìm thấy.
pub fn entry_du_an(goc: &Path, t: &VisToml) -> Option<PathBuf> {
    if let Some(e) = &t.entry {
        let p = goc.join(e);
        return p.is_file().then_some(p);
    }
    for c in ["src/main.vis", "main.vis", "src/lib.vis", "lib.vis"] {
        let p = goc.join(c);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Thư mục gốc của dự án chứa `vis.toml` (parent-walk), `None` nếu không có.
pub fn goc_du_an(bat_dau: &Path) -> Option<PathBuf> {
    tim_vis_toml(bat_dau).and_then(|p| p.parent().map(Path::to_path_buf))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("vis-toml-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn tim_goc_workspace_nhan_thanh_vien() {
        let d = tmp("ws");
        std::fs::write(d.join("vis.toml"), "[workspace]\nmembers = [\"app\"]\n").unwrap();
        std::fs::create_dir_all(d.join("app/src")).unwrap();
        std::fs::write(
            d.join("app/vis.toml"),
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        let dc = std::fs::canonicalize(&d).unwrap();
        // So sánh sau canonicalize: Windows thêm tiền tố `\\?\` khi canonicalize, còn hàm trả
        // đường dẫn gốc (không bắt buộc canonical) như Unix.
        let can = |r: Option<PathBuf>| r.map(|p| std::fs::canonicalize(&p).unwrap_or(p));
        assert_eq!(
            can(tim_goc_workspace(&d.join("app")).unwrap()),
            Some(dc.clone())
        );
        assert_eq!(
            can(tim_goc_workspace(&d.join("app/src")).unwrap()),
            Some(dc.clone())
        );
        assert_eq!(can(tim_goc_workspace(&d).unwrap()), Some(dc));
        let single = tmp("single");
        std::fs::write(
            single.join("vis.toml"),
            "[package]\nname = \"x\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        assert_eq!(tim_goc_workspace(&single).unwrap(), None);
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&single);
    }

    #[test]
    fn tu_choi_alias_trung_deps_dev() {
        let src = "[package]\nname = \"a\"\nversion = \"0.1.0\"\n\n[dependencies]\nx = \"^1.0.0\"\n\n[dev-dependencies]\nx = \"^1.0.0\"\n";
        let e = parse_vis_toml(src).unwrap_err();
        assert!(e.contains("trùng") && e.contains('x'), "{e}");
    }

    #[test]
    fn st890_fuzz_parse_vis_toml_va_bat_bien() {
        let corpus = [
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nhttp = { version = \"^1.0.0\", registry = \"https://pkg.vifast.org\" }\n\n[trust]\nkeys = [\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"]\n",
            "[workspace]\nmembers = [\"app\"]\n\n[workspace.dependencies]\nx = { path = \"../x\" }\n",
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\n[dev-dependencies]\nd = { url = \"https://x/y.tar.gz\", version = \"^0.2.0\" }\n[caps]\nfs = [\"src/**\"]\n",
        ];
        let mut s: u64 = 0xCAFE_BABE_1234_5678;
        for ca in 0..1200u32 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let mut v = corpus[(ca as usize) % corpus.len()].as_bytes().to_vec();
            let n = (s as usize) % 5 + 1;
            for _ in 0..n {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                if v.is_empty() {
                    break;
                }
                let i = (s as usize) % v.len();
                match (s as usize) % 3 {
                    0 => {
                        let pat = b"[]{}\"=.\\#\n abc0123";
                        v[i] = pat[((s >> 8) as usize) % pat.len()];
                    }
                    1 => {
                        v.insert(i, b"[]{}\"=\n#"[((s >> 8) as usize) % 8]);
                    }
                    _ => {
                        v.remove(i);
                    }
                }
            }
            let text = String::from_utf8_lossy(&v).to_string();
            let r = std::panic::catch_unwind(|| parse_vis_toml(&text));
            assert!(r.is_ok(), "panic ca={ca} input={text:?}");
            if let Ok(Ok(t)) = r {
                if !t.name.is_empty() {
                    assert!(la_ten_hop_le(&t.name), "name lạ: {}", t.name);
                }
                if let Some(e) = &t.entry {
                    assert!(vis_loader::lock_meta::kiem_path(e).is_ok(), "entry {e:?}");
                }
                for (a, d) in t.dep_specs.iter().chain(t.dev_dep_specs.iter()) {
                    assert!(la_ten_hop_le(a), "alias {a:?}");
                    if let Some(rq) = &d.version {
                        assert!(VersionReq::parse(rq).is_ok(), "req {rq:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn st1177_truong_legacy_bi_tu_choi_va_format_dep_khong_sinh_source() {
        let ek = "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2026\"\n";
        assert!(parse_vis_toml(ek).unwrap_err().contains("edition"));
        let vk = "[package]\nname = \"a\"\nversion = \"0.1.0\"\nvis = \"0.7.0\"\n";
        assert!(parse_vis_toml(vk).is_err());
        let sd = "[package]\nname = \"a\"\nversion = \"0.1.0\"\n[dependencies]\nx = { version = \"^1.0.0\", source = \"https://x\" }\n";
        assert!(parse_vis_toml(sd).unwrap_err().contains("source"));
        let d = DepToml {
            version: Some("^1.0.0".into()),
            url: Some("https://x".into()),
            ..Default::default()
        };
        assert!(!super::super::sua_toml::format_dep(&d).contains("source"));
    }

    #[test]
    fn st1055_doc_toml_co_tran_chan_qua_tran() {
        let d = tmp("st1055");
        let p = d.join("vis.toml");
        let f = std::fs::File::create(&p).unwrap();
        f.set_len(TRAN_TOML_BYTES as u64 + 1).unwrap();
        drop(f);
        let e = doc_vis_toml(&d).unwrap_err();
        assert!(e.contains("vượt trần"), "{e}");
        let e2 = doc_toml_co_tran(&p).unwrap_err();
        assert!(e2.contains("vượt trần"), "{e2}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn st1055_doc_toml_co_tran_tu_choi_symlink_va_fifo() {
        let d = tmp("st1055u");
        let that = d.join("that.toml");
        std::fs::write(&that, "[package]\nname = \"a\"\nversion = \"0.1.0\"\n").unwrap();
        let link = d.join("vis.toml");
        std::os::unix::fs::symlink(&that, &link).unwrap();
        let e = doc_toml_co_tran(&link).unwrap_err();
        assert!(e.contains("symlink"), "{e}");
        let fifo = d.join("fifo.toml");
        assert!(std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success());
        let e2 = doc_toml_co_tran(&fifo).unwrap_err();
        assert!(e2.contains("tệp thường"), "{e2}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
