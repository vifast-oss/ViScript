// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.5)** — nhận diện dự án `vis.toml`, `-p <member>` workspace, đường dẫn
//! entry mặc định (`src/main.vis → main.vis → src/lib.vis → lib.vis`) và tiền xử lý argv cho
//! `vis run/check/fmt/test/bench/doc` không tham số.

use std::path::{Path, PathBuf};

use vis_pkg::pkg::vis_toml::{doc_vis_toml, entry_du_an, tim_goc_workspace, VisToml};

/// Chế độ đồng bộ đi kèm lệnh dự án.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SyncMode {
    #[default]
    Normal,
    Offline,
    Locked,
    Frozen,
}

pub struct BoiCanh {
    pub tom: VisToml,
    pub dir_chon: PathBuf,
}

impl BoiCanh {
    /// Entry của gói/thành viên đang chọn.
    pub fn entry(&self) -> Result<PathBuf, String> {
        entry_du_an(&self.dir_chon, &self.tom).ok_or_else(|| {
            format!(
                "không thấy entry trong `{}` — thêm `package.entry` hoặc tạo src/main.vis/main.vis/src/lib.vis/lib.vis",
                self.dir_chon.display()
            )
        })
    }

    /// Mọi tệp `.vis`/`.vish` thuộc gói/thành viên (bỏ thư mục ẩn/vendor/target).
    pub fn tep_nguon(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        gom_nguon(&self.dir_chon, &mut out);
        out.sort();
        out
    }

    /// Thư mục/tệp mặc định cho `vis test` không tham số.
    pub fn duong_test(&self) -> PathBuf {
        for c in ["tests", "test"] {
            let p = self.dir_chon.join(c);
            if p.is_dir() {
                return p;
            }
        }
        if let Ok(e) = self.entry() {
            return e;
        }
        self.dir_chon.clone()
    }
}

fn gom_nguon(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut ds: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    ds.sort();
    for p in ds {
        let Some(ten) = p.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        // **ST-1017**: bỏ qua symlink dưới gốc (mục đích interp/fmt không ghi ra ngoài cây).
        let Some(ft) = std::fs::symlink_metadata(&p).map(|m| m.file_type()).ok() else {
            continue;
        };
        if ft.is_dir() && !ft.is_symlink() {
            if ten.starts_with('.') || matches!(ten, "vendor" | "target" | "node_modules") {
                continue;
            }
            gom_nguon(&p, out);
        } else if ft.is_file()
            && matches!(
                p.extension().and_then(|x| x.to_str()),
                Some("vis") | Some("vish")
            )
        {
            out.push(p);
        }
    }
}

/// Kết quả tách `-p <member>` + `--offline`/`--locked`/`--frozen` khỏi argv (giữ `--` + prog args).
pub struct DaTach {
    pub rest: Vec<String>,
    pub member: Option<String>,
    pub mode: SyncMode,
}

pub fn tach_tuy_chon(args: &[String]) -> Result<DaTach, String> {
    let mut rest = Vec::new();
    let mut member: Option<String> = None;
    let mut mode = SyncMode::Normal;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--" {
            rest.extend_from_slice(&args[i..]);
            break;
        }
        match a {
            "-p" | "--package" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    return Err("`-p` cần tên thành viên workspace".to_string());
                };
                if member.is_some() {
                    return Err("`-p` lặp lại".to_string());
                }
                member = Some(v.clone());
            }
            s if s.starts_with("-p=") => {
                let v = &s[3..];
                if v.is_empty() {
                    return Err("`-p` cần tên thành viên workspace".to_string());
                }
                if member.is_some() {
                    return Err("`-p` lặp lại".to_string());
                }
                member = Some(v.to_string());
            }
            "--offline" => mode = SyncMode::Offline,
            "--locked" => mode = SyncMode::Locked,
            "--frozen" => mode = SyncMode::Frozen,
            _ => rest.push(args[i].clone()),
        }
        i += 1;
    }
    Ok(DaTach { rest, member, mode })
}

/// Nhận diện dự án gần nhất từ `cwd`, tuỳ chọn chọn thành viên `-p`.
pub fn boi_canh(cwd: &Path, member: Option<&str>) -> Result<Option<BoiCanh>, String> {
    let Some((toml_path, tom)) = doc_vis_toml(cwd)? else {
        return Ok(None);
    };
    let goc = toml_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    if let Some(m) = member {
        // **ST-889**: từ thư mục thành viên, `-p <member>` nhận diện workspace gốc qua
        // `tim_goc_workspace` thay vì đòi `[workspace]` ngay trong member.
        let (ws_toml, ws_tom, ws_goc) = if tom.workspace.is_some() {
            (toml_path.clone(), tom.clone(), goc.clone())
        } else if let Some(root) = tim_goc_workspace(cwd)? {
            let Some((p2, t2)) = doc_vis_toml(&root)? else {
                return Err(format!(
                    "`-p {m}`: không đọc được workspace `{}`",
                    root.display()
                ));
            };
            (p2, t2, root)
        } else {
            return Err(format!(
                "`-p {m}` chỉ dùng trong workspace có `[workspace]` (không thấy ở `{}`)",
                toml_path.display()
            ));
        };
        let Some(ws) = &ws_tom.workspace else {
            return Err(format!(
                "`-p {m}` chỉ dùng trong workspace có `[workspace]` (không thấy ở `{}`)",
                ws_toml.display()
            ));
        };
        for p in &ws.members {
            let dir = ws_goc.join(p);
            let (mp, mt) =
                doc_vis_toml(&dir)?.ok_or_else(|| format!("thành viên `{p}` thiếu `vis.toml`"))?;
            if p == m || mt.name == m || mt.name.replace('_', "-") == m.replace('_', "-") {
                let _ = mp;
                return Ok(Some(BoiCanh {
                    tom: mt,
                    dir_chon: dir,
                }));
            }
        }
        return Err(format!(
            "không có thành viên workspace `{m}` (có: {})",
            ws.members.join(", ")
        ));
    }
    Ok(Some(BoiCanh { tom, dir_chon: goc }))
}

fn co_vi_tri(rest: &[String], flags_co_gia_tri: &[&str], dung_hai_gach: bool) -> bool {
    let mut i = 0;
    while i < rest.len() {
        let a = rest[i].as_str();
        if dung_hai_gach && a == "--" {
            break;
        }
        if flags_co_gia_tri.contains(&a) {
            i += 2;
            continue;
        }
        if a.starts_with('-') {
            i += 1;
            continue;
        }
        return true;
    }
    false
}

fn tu_dong_dong_bo(cwd: &Path, mode: SyncMode) -> Result<(), String> {
    if doc_vis_toml(cwd)?.is_none() {
        return Ok(());
    }
    // **ST-889**: gốc workspace được `dong_bo_tu_dong` tự nhận diện qua `tim_goc_workspace`.
    let mut net = vis_host_native::net::Net::moi(false);
    vis_pkg::pkg::dong_bo_tu_dong(
        cwd,
        mode == SyncMode::Offline,
        mode == SyncMode::Locked,
        mode == SyncMode::Frozen,
        &mut net,
    )
}

/// Tiền xử lý `vis run`: thêm entry dự án khi không có tệp/`--stdin`/`-e`.
pub fn chuan_bi_run(rest: &[String]) -> Result<Vec<String>, String> {
    let dt = tach_tuy_chon(rest)?;
    if let Ok(cwd_sync) = std::env::current_dir() {
        tu_dong_dong_bo(&cwd_sync, dt.mode)?;
    }
    let co_stdin = dt.rest.iter().any(|a| a == "--stdin" || a == "-e");
    let co_file = co_vi_tri(
        &dt.rest,
        &[
            "--workers",
            "--max-budget",
            "--profile",
            "--grant",
            "--lang",
            "--fs-mock",
            "--test-entry",
            "--bench-entry",
            "--bench-warmup",
            "--bench-iters",
            "-e",
        ],
        true,
    );
    if !co_file && !co_stdin {
        let cwd = std::env::current_dir().map_err(|e| format!("cwd: {e}"))?;
        if let Some(bc) = boi_canh(&cwd, dt.member.as_deref())? {
            let entry = bc.entry()?;
            let mut out = dt.rest.clone();
            let pos = out.iter().position(|a| a == "--").unwrap_or(out.len());
            out.insert(pos, entry.to_string_lossy().to_string());
            return Ok(out);
        }
    }
    Ok(dt.rest)
}

/// Tiền xử lý `vis check`: thêm entry dự án khi không có tệp/`--stdin`.
pub fn chuan_bi_check(rest: &[String]) -> Result<Vec<String>, String> {
    let dt = tach_tuy_chon(rest)?;
    if let Ok(cwd_sync) = std::env::current_dir() {
        tu_dong_dong_bo(&cwd_sync, dt.mode)?;
    }
    let co_stdin = dt.rest.iter().any(|a| a == "--stdin");
    let co_file = co_vi_tri(&dt.rest, &["--lang"], false);
    if !co_file && !co_stdin {
        let cwd = std::env::current_dir().map_err(|e| format!("cwd: {e}"))?;
        if let Some(bc) = boi_canh(&cwd, dt.member.as_deref())? {
            let entry = bc.entry()?;
            let mut out = dt.rest.clone();
            out.push(entry.to_string_lossy().to_string());
            return Ok(out);
        }
    }
    Ok(dt.rest)
}

/// Tiền xử lý `vis fmt`: không có đường dẫn ⇒ tất cả tệp nguồn dự án (mặc định `--write`).
pub fn chuan_bi_fmt(rest: &[String]) -> Result<Vec<String>, String> {
    let dt = tach_tuy_chon(rest)?;
    // `--mode <script|command>` có giá trị; các cờ còn lại là boolean.
    let mut i = 0;
    let mut co_path = false;
    while i < dt.rest.len() {
        let a = dt.rest[i].as_str();
        if a == "--mode" || a == "--lang" || a == "--line-width" {
            i += 2;
            continue;
        }
        if a.starts_with('-') {
            i += 1;
            continue;
        }
        co_path = true;
        break;
    }
    if co_path {
        return Ok(dt.rest);
    }
    let cwd = std::env::current_dir().map_err(|e| format!("cwd: {e}"))?;
    let Some(bc) = boi_canh(&cwd, dt.member.as_deref())? else {
        return Ok(dt.rest);
    };
    let files = bc.tep_nguon();
    if files.is_empty() {
        return Err(format!(
            "không có tệp `.vis`/`.vish` trong `{}`",
            bc.dir_chon.display()
        ));
    }
    let mut out = dt.rest.clone();
    if !out
        .iter()
        .any(|a| matches!(a.as_str(), "--write" | "--check" | "--indent-report"))
    {
        out.insert(0, "--write".to_string());
    }
    for f in files {
        out.push(f.to_string_lossy().to_string());
    }
    Ok(out)
}

/// Tiền xử lý `vis test`: không có đường dẫn ⇒ `tests/`/`test/`/entry của dự án.
pub fn chuan_bi_test(rest: &[String]) -> Result<Vec<String>, String> {
    let dt = tach_tuy_chon(rest)?;
    if let Ok(cwd_sync) = std::env::current_dir() {
        tu_dong_dong_bo(&cwd_sync, dt.mode)?;
    }
    let co_file = co_vi_tri(
        &dt.rest,
        &[
            "--cap",
            "--reporter",
            "--json-out",
            "--timeout",
            "--filter",
            "--repeat",
            "--seed",
            "--shard",
            "--jobs",
            "--slowest",
            "--lang",
        ],
        false,
    );
    if !co_file {
        let cwd = std::env::current_dir().map_err(|e| format!("cwd: {e}"))?;
        if let Some(bc) = boi_canh(&cwd, dt.member.as_deref())? {
            let mut out = dt.rest.clone();
            out.push(bc.duong_test().to_string_lossy().to_string());
            return Ok(out);
        }
    }
    Ok(dt.rest)
}

/// Tiền xử lý `vis bench`: không có đường dẫn ⇒ thư mục gói/thành viên.
pub fn chuan_bi_bench(rest: &[String]) -> Result<Vec<String>, String> {
    let dt = tach_tuy_chon(rest)?;
    if let Ok(cwd_sync) = std::env::current_dir() {
        tu_dong_dong_bo(&cwd_sync, dt.mode)?;
    }
    let co_file = co_vi_tri(
        &dt.rest,
        &[
            "--cap",
            "--filter",
            "--json-out",
            "--compare",
            "--warmup",
            "--iters",
            "--samples",
            "--lang",
        ],
        false,
    );
    if !co_file {
        let cwd = std::env::current_dir().map_err(|e| format!("cwd: {e}"))?;
        if let Some(bc) = boi_canh(&cwd, dt.member.as_deref())? {
            let mut out = dt.rest.clone();
            out.push(bc.dir_chon.to_string_lossy().to_string());
            return Ok(out);
        }
    }
    Ok(dt.rest)
}

/// Tiền xử lý `vis doc`: không có path và không `--std` ⇒ thư mục gói/thành viên.
pub fn chuan_bi_doc(rest: &[String]) -> Result<Vec<String>, String> {
    let dt = tach_tuy_chon(rest)?;
    let co_std = dt.rest.iter().any(|a| a == "--std");
    let co_file = co_vi_tri(
        &dt.rest,
        &["--format", "--out", "--module", "--lang"],
        false,
    );
    if !co_file && !co_std {
        let cwd = std::env::current_dir().map_err(|e| format!("cwd: {e}"))?;
        if let Some(bc) = boi_canh(&cwd, dt.member.as_deref())? {
            let mut out = dt.rest.clone();
            out.push(bc.dir_chon.to_string_lossy().to_string());
            return Ok(out);
        }
    }
    Ok(dt.rest)
}

/// **ST-880 (ADR-026 §2.5)** — nạp `[caps]` từ `vis.toml` làm mặc định cho các tham số `cap[...]`
/// không khai `@` trong `main` (CLI `--grant` cùng tên thắng). `dir`/`file` nhận hậu tố
/// `:read`/`:write`; `proc` góp allowlist lệnh.
pub(crate) fn ap_caps_tu_vis_toml(
    tep: &Path,
    ds: &mut [crate::quyen::CapKhai],
    grants: &mut Vec<(String, String)>,
) {
    let Ok(Some((_, tom))) = doc_vis_toml(tep) else {
        return;
    };
    if tom.caps.is_empty() {
        return;
    }
    let mut da_dung: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for c in ds.iter_mut() {
        if !c.path.is_empty() {
            continue;
        }
        if grants.iter().any(|(n, _)| n == &c.name) {
            continue;
        }
        let key = c.kind.to_ascii_lowercase();
        let Some(ds_vals) = tom.caps.get(&key) else {
            continue;
        };
        if ds_vals.is_empty() {
            continue;
        }
        if c.kind == "Proc" {
            for v in ds_vals {
                grants.push((c.name.clone(), v.clone()));
            }
            continue;
        }
        let idx = da_dung.entry(key).or_insert(0);
        if let Some(raw) = ds_vals.get(*idx) {
            *idx += 1;
            if matches!(c.kind.as_str(), "Dir" | "File") {
                let (p, w) = if let Some(p) = raw.strip_suffix(":write") {
                    (p, true)
                } else if let Some(p) = raw.strip_suffix(":read") {
                    (p, false)
                } else {
                    (raw.as_str(), false)
                };
                c.path = p.to_string();
                if w {
                    c.write = true;
                }
            } else {
                c.path = raw.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use super::*;

    #[cfg(unix)]
    #[test]
    fn st1017_gom_nguon_bo_qua_symlink_va_vong_lap() {
        let d = std::env::temp_dir().join(format!("vis-st1017-duan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let trong = d.join("trong");
        let ngoai = d.join("ngoai");
        std::fs::create_dir_all(&trong).unwrap();
        std::fs::create_dir_all(&ngoai).unwrap();
        std::fs::write(trong.join("a.vis"), "print(1)").unwrap();
        std::fs::write(ngoai.join("b.vis"), "print(2)").unwrap();
        std::os::unix::fs::symlink(&ngoai, trong.join("ext")).unwrap();
        std::os::unix::fs::symlink(&trong, trong.join("loop")).unwrap();
        let mut out = Vec::new();
        gom_nguon(&trong, &mut out);
        assert_eq!(out, vec![trong.join("a.vis")]);
        let _ = std::fs::remove_dir_all(&d);
    }
}
