// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880/ST-880b** — sửa `vis.toml` giữ nguyên phần còn lại (thêm/xoá mục trong
//! `[dependencies]`/`[dev-dependencies]`) và ghi nguyên tử.

use std::path::Path;

use vis_loader::lock_meta::la_hex64;

use super::vis_toml::{parse_vis_toml, DepToml};

fn quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Biểu diễn một phụ thuộc theo cú pháp TOML của `vis.toml`.
pub fn format_dep(d: &DepToml) -> String {
    let don_gian = d.version.is_some()
        && d.path.is_none()
        && d.url.is_none()
        && d.registry.is_none()
        && d.package.is_none()
        && !d.workspace
        && d.source.is_none();
    if don_gian {
        return quote(d.version.as_deref().unwrap_or(""));
    }
    let mut phan: Vec<String> = Vec::new();
    if let Some(v) = &d.version {
        phan.push(format!("version = {}", quote(v)));
    }
    if let Some(v) = &d.path {
        phan.push(format!("path = {}", quote(v)));
    }
    if let Some(v) = &d.url {
        phan.push(format!("url = {}", quote(v)));
    }
    if let Some(v) = &d.registry {
        phan.push(format!("registry = {}", quote(v)));
    }
    if let Some(v) = &d.package {
        phan.push(format!("package = {}", quote(v)));
    }
    if let Some(v) = &d.source {
        phan.push(format!("source = {}", quote(v)));
    }
    if d.workspace {
        phan.push("workspace = true".to_string());
    }
    format!("{{ {} }}", phan.join(", "))
}

fn ten_khoa(line: &str) -> Option<&str> {
    let t = line.trim();
    let (k, _) = t.split_once('=')?;
    let k = k.trim();
    if k.len() >= 2 && k.starts_with('"') && k.ends_with('"') {
        Some(&k[1..k.len() - 1])
    } else {
        Some(k)
    }
}

/// Thêm khoá công khai Ed25519 vào `[trust].keys` (giữ phần còn lại của `vis.toml`).
pub fn them_trust_keys(src: &str, keys: &[String]) -> Result<String, String> {
    let tom = parse_vis_toml(src)?;
    let mut tat_ca: Vec<String> = tom.trust_keys.clone();
    for raw in keys {
        for phan in raw
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|p| !p.is_empty())
        {
            let k = phan.to_ascii_lowercase();
            if !la_hex64(&k) {
                return Err(format!(
                    "khoá công khai Ed25519 không phải 64 hex: `{phan}`"
                ));
            }
            if !tat_ca.contains(&k) {
                tat_ca.push(k);
            }
        }
    }
    if tat_ca.len() == tom.trust_keys.len() {
        return Ok(src.to_string());
    }
    let mang = format!(
        "[{}]",
        tat_ca
            .iter()
            .map(|k| quote(k))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut lines: Vec<String> = src.split_inclusive('\n').map(str::to_string).collect();
    if !lines.is_empty() && !lines.last().unwrap().ends_with('\n') {
        let n = lines.len();
        lines[n - 1].push('\n');
    }
    let mut st: Option<usize> = None;
    let mut end = lines.len();
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t == "[trust]" {
            st = Some(i);
            continue;
        }
        if st.is_some() && t.starts_with('[') && t.ends_with(']') {
            end = i;
            break;
        }
    }
    if let Some(s0) = st {
        let mut kh: Option<usize> = None;
        for (i, dong) in lines.iter().enumerate().take(end).skip(s0 + 1) {
            if ten_khoa(dong) == Some("keys") {
                kh = Some(i);
                break;
            }
        }
        if let Some(k) = kh {
            let mut het = k;
            while het < end && !lines[het].contains(']') {
                het += 1;
            }
            if het < end {
                lines.splice(k..=het, std::iter::once(format!("keys = {mang}\n")));
                let out = lines.concat();
                parse_vis_toml(&out)?;
                return Ok(out);
            }
        }
        let dong = format!("keys = {mang}\n");
        lines.insert(s0 + 1, dong);
        let out = lines.concat();
        parse_vis_toml(&out)?;
        return Ok(out);
    }
    let mut out = lines.concat();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&format!("\n[trust]\nkeys = {mang}\n"));
    parse_vis_toml(&out)?;
    Ok(out)
}

/// Thêm/cập nhật `alias = value` trong `[dependencies]` (hoặc `[dev-dependencies]` khi `dev`).
pub fn them_phu_thuoc(src: &str, alias: &str, value: &str, dev: bool) -> Result<String, String> {
    let header = if dev {
        "[dev-dependencies]"
    } else {
        "[dependencies]"
    };
    let mut lines: Vec<String> = src.split_inclusive('\n').map(str::to_string).collect();
    if !lines.is_empty() && !lines.last().unwrap().ends_with('\n') {
        let n = lines.len();
        lines[n - 1].push('\n');
    }
    // tìm dải dòng của bảng
    let mut start: Option<usize> = None;
    let mut end = lines.len();
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t == header {
            start = Some(i);
            continue;
        }
        if start.is_some() && t.starts_with('[') && t.ends_with(']') {
            end = i;
            break;
        }
    }
    let dong_moi = format!("{alias} = {value}\n");
    if let Some(st) = start {
        for i in (st + 1)..end {
            if ten_khoa(&lines[i]) == Some(alias) {
                lines[i] = dong_moi;
                return Ok(lines.concat());
            }
        }
        let mut pos = end;
        while pos > st + 1 && lines[pos - 1].trim().is_empty() {
            pos -= 1;
        }
        lines.insert(pos, dong_moi);
        Ok(lines.concat())
    } else {
        let mut s = src.to_string();
        if !s.ends_with('\n') {
            s.push('\n');
        }
        s.push('\n');
        s.push_str(header);
        s.push('\n');
        s.push_str(&dong_moi);
        Ok(s)
    }
}

/// Xoá `alias` khỏi `[dependencies]`/`[dev-dependencies]`; trả `(nội dung mới, có xoá)`.
pub fn xoa_phu_thuoc(src: &str, alias: &str) -> (String, bool) {
    let mut lines: Vec<String> = src.split_inclusive('\n').map(str::to_string).collect();
    let mut section = String::new();
    let mut xoa = false;
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim().to_string();
        if t.starts_with('[') && t.ends_with(']') {
            section = t;
            i += 1;
            continue;
        }
        if (section == "[dependencies]" || section == "[dev-dependencies]")
            && ten_khoa(&lines[i]) == Some(alias)
        {
            lines.remove(i);
            xoa = true;
            continue;
        }
        i += 1;
    }
    (lines.concat(), xoa)
}

/// Ghi tệp nguyên tử qua tệp tạm cùng thư mục + `rename`.
pub fn ghi_atomic(p: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
    }
    let ten = p
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "vis.toml".to_string());
    let tmp = p.with_file_name(format!(".{ten}.tmp-{}", std::process::id()));
    std::fs::write(&tmp, bytes).map_err(|e| format!("lỗi ghi `{}`: {e}", tmp.display()))?;
    std::fs::rename(&tmp, p).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("lỗi đổi tên `{}`: {e}", p.display())
    })
}

/// Thêm/sửa phụ thuộc rồi kiểm lại cú pháp `vis.toml`.
pub fn sua_va_kiem(p: &Path, src_moi: &str) -> Result<(), String> {
    parse_vis_toml(src_moi)?;
    ghi_atomic(p, src_moi.as_bytes())
}
