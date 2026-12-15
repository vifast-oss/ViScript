// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880/ST-880b** — sửa `vis.toml` giữ nguyên phần còn lại (thêm/xoá mục trong
//! `[dependencies]`/`[dev-dependencies]`) và ghi nguyên tử.

use std::io::Write;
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

/// **ST-889** — bỏ comment `#` ngoài chuỗi (hỗ trợ escape trong `"..."` và literal `'...'`).
fn bo_comment_ngoai_chuoi(s: &str) -> &str {
    let mut trong: Option<char> = None;
    let mut esc = false;
    for (i, c) in s.char_indices() {
        if let Some(q) = trong {
            if q == '"' && esc {
                esc = false;
                continue;
            }
            if q == '"' && c == '\\' {
                esc = true;
                continue;
            }
            if c == q {
                trong = None;
            }
        } else if c == '"' || c == '\'' {
            trong = Some(c);
        } else if c == '#' {
            return &s[..i];
        }
    }
    s
}

/// Tiêu đề bảng `[a.b]` (bỏ comment, chuẩn hoá khoảng trắng quanh `.`); từ chối `[[...]]`.
fn tieu_de_bang(line: &str) -> Option<String> {
    let t = bo_comment_ngoai_chuoi(line).trim();
    if !t.starts_with('[') || !t.ends_with(']') || t.starts_with("[[") {
        return None;
    }
    let inner = &t[1..t.len() - 1];
    let phan: Vec<&str> = inner.split('.').map(str::trim).collect();
    if phan.iter().any(|p| p.is_empty()) {
        return None;
    }
    Some(format!("[{}]", phan.join(".")))
}

fn la_dau_bang(line: &str) -> bool {
    let t = bo_comment_ngoai_chuoi(line).trim();
    t.starts_with("[[") || tieu_de_bang(line).is_some()
}

/// Số ngoặc `{}[]()` đang mở (ngoài chuỗi/comment) của một dòng — phát hiện giá trị nhiều dòng.
fn thu_can_bang(line: &str) -> i32 {
    let t = bo_comment_ngoai_chuoi(line);
    let mut depth = 0i32;
    let mut trong: Option<char> = None;
    let mut esc = false;
    for c in t.chars() {
        if let Some(q) = trong {
            if q == '"' && esc {
                esc = false;
                continue;
            }
            if q == '"' && c == '\\' {
                esc = true;
                continue;
            }
            if c == q {
                trong = None;
            }
        } else {
            match c {
                '"' | '\'' => trong = Some(c),
                '{' | '[' | '(' => depth += 1,
                '}' | ']' | ')' => depth -= 1,
                _ => {}
            }
        }
    }
    depth
}

/// Dòng cuối của giá trị gán tại `bat_dau` (gộp bảng nội tuyến/mảng nhiều dòng).
fn cuoi_gia_tri(lines: &[String], bat_dau: usize, het: usize) -> usize {
    let mut depth = thu_can_bang(&lines[bat_dau]);
    let mut i = bat_dau;
    while depth > 0 && i + 1 < het {
        i += 1;
        depth += thu_can_bang(&lines[i]);
    }
    i
}

/// Tên khoá (đoạn đầu trước `.` ngoài chuỗi) + có phải dotted key không.
fn ten_khoa_va_dotted(line: &str) -> Option<(String, bool)> {
    let t = bo_comment_ngoai_chuoi(line).trim();
    let (k, _) = t.split_once('=')?;
    let k = k.trim();
    if k.is_empty() {
        return None;
    }
    let mut trong: Option<char> = None;
    let mut esc = false;
    let mut cut: Option<usize> = None;
    for (i, c) in k.char_indices() {
        if let Some(q) = trong {
            if q == '"' && esc {
                esc = false;
                continue;
            }
            if q == '"' && c == '\\' {
                esc = true;
                continue;
            }
            if c == q {
                trong = None;
            }
        } else if c == '"' || c == '\'' {
            trong = Some(c);
        } else if c == '.' {
            cut = Some(i);
            break;
        }
    }
    let (first_raw, dotted) = match cut {
        Some(i) => (&k[..i], true),
        None => (k, false),
    };
    let first = first_raw.trim();
    let first = if first.len() >= 2
        && ((first.starts_with('"') && first.ends_with('"'))
            || (first.starts_with('\'') && first.ends_with('\'')))
    {
        &first[1..first.len() - 1]
    } else {
        first
    };
    Some((first.to_string(), dotted))
}

fn ten_khoa(line: &str) -> Option<String> {
    ten_khoa_va_dotted(line).map(|(k, _)| k)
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
        if tieu_de_bang(l).as_deref() == Some("[trust]") {
            st = Some(i);
            continue;
        }
        if st.is_some() && la_dau_bang(l) {
            end = i;
            break;
        }
    }
    if let Some(s0) = st {
        let mut kh: Option<usize> = None;
        for (i, dong) in lines.iter().enumerate().take(end).skip(s0 + 1) {
            if ten_khoa(dong).as_deref() == Some("keys") {
                kh = Some(i);
                break;
            }
        }
        if let Some(k) = kh {
            let mut het = k;
            let mut depth = thu_can_bang(&lines[k]);
            while het + 1 < end && depth > 0 {
                het += 1;
                depth += thu_can_bang(&lines[het]);
            }
            if het < end && depth <= 0 {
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
        if tieu_de_bang(l).as_deref() == Some(header) {
            start = Some(i);
            continue;
        }
        if start.is_some() && la_dau_bang(l) {
            end = i;
            break;
        }
    }
    let dong_moi = format!("{alias} = {value}\n");
    if let Some(st) = start {
        for i in (st + 1)..end {
            if let Some((k, dotted)) = ten_khoa_va_dotted(&lines[i]) {
                if k == alias {
                    if dotted {
                        return Err(format!(
                            "khoá dạng dotted `{alias}.*` chưa sửa tự động được — hãy viết lại dạng bảng nội tuyến trong vis.toml"
                        ));
                    }
                    let het = cuoi_gia_tri(&lines, i, end);
                    lines.splice(i..=het, std::iter::once(dong_moi));
                    let out = lines.concat();
                    parse_vis_toml(&out)?;
                    return Ok(out);
                }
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
/// **ST-889**: tiêu đề có comment, giá trị bảng nội tuyến/mảng nhiều dòng; giá trị chưa đóng ⇒ lỗi.
pub fn xoa_phu_thuoc(src: &str, alias: &str) -> Result<(String, bool), String> {
    let mut lines: Vec<String> = src.split_inclusive('\n').map(str::to_string).collect();
    let mut section = String::new();
    let mut xoa = false;
    let mut i = 0;
    while i < lines.len() {
        if let Some(h) = tieu_de_bang(&lines[i]) {
            section = h;
            i += 1;
            continue;
        }
        if la_dau_bang(&lines[i]) {
            section.clear();
            i += 1;
            continue;
        }
        if section == "[dependencies]" || section == "[dev-dependencies]" {
            if let Some((k, dotted)) = ten_khoa_va_dotted(&lines[i]) {
                if k == alias {
                    let mut depth = thu_can_bang(&lines[i]);
                    let mut j = i;
                    while depth > 0 && j + 1 < lines.len() && !la_dau_bang(&lines[j + 1]) {
                        j += 1;
                        depth += thu_can_bang(&lines[j]);
                    }
                    if depth > 0 {
                        return Err(format!(
                            "phụ thuộc `{alias}` có giá trị nhiều dòng chưa đóng — sửa vis.toml thủ công"
                        ));
                    }
                    if dotted && j > i {
                        return Err(format!(
                            "khoá dotted `{alias}.*` nhiều dòng chưa xoá tự động được — sửa vis.toml thủ công"
                        ));
                    }
                    lines.splice(i..=j, std::iter::empty());
                    xoa = true;
                    continue;
                }
            }
        }
        i += 1;
    }
    Ok((lines.concat(), xoa))
}

/// Ghi tệp nguyên tử qua tệp tạm cùng thư mục + `rename`.
/// **ST-984**: tmp mở bằng `create_new` với tên có stamp nanos (không đoán trước) và thử tối đa
/// 8 tên — symlink trồng tại tên tmp cũ chỉ-gồm-pid không còn bị đi theo/ghi đè; đường dọn tmp
/// chỉ xoá tệp do chính lần ghi này tạo ra. Ghi xong `sync_all` như khuôn `ghi_co_sync` (ST-949).
/// **ST-1003**: rename xong gọi `super::dong_bo_cha` (như ST-1002 ở `ghi_tmp_create_new`)
/// để tên đích bền qua sự cố; lỗi fsync thư mục được helper nuốt (best-effort).
pub fn ghi_atomic(p: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
    }
    let ten = p
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "vis.toml".to_string());
    let pid = std::process::id();
    let mut loi_cuoi: Option<std::io::Error> = None;
    for i in 0..8u32 {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp = p.with_file_name(format!(".{ten}.tmp-{pid}-{stamp}-{i}"));
        let mut f = match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
        {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                loi_cuoi = Some(e);
                continue;
            }
            Err(e) => return Err(format!("lỗi ghi `{}`: {e}", tmp.display())),
        };
        if let Err(e) = f.write_all(bytes).and_then(|_| f.sync_all()) {
            drop(f);
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("lỗi ghi `{}`: {e}", tmp.display()));
        }
        drop(f);
        if let Err(e) = std::fs::rename(&tmp, p) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("lỗi đổi tên `{}`: {e}", p.display()));
        }
        super::dong_bo_cha(p);
        return Ok(());
    }
    Err(format!(
        "lỗi tạo tệp tạm cho `{}`: {}",
        p.display(),
        loi_cuoi
            .map(|e| e.to_string())
            .unwrap_or_else(|| "đã thử 8 tên".to_string())
    ))
}

/// Thêm/sửa phụ thuộc rồi kiểm lại cú pháp `vis.toml`.
pub fn sua_va_kiem(p: &Path, src_moi: &str) -> Result<(), String> {
    parse_vis_toml(src_moi)?;
    ghi_atomic(p, src_moi.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies] # chú thích\na = {\n  version = \"^1.0.0\",\n  registry = \"https://pkg.vifast.org\"\n}\nb = \"^0.5.0\"\n\n[dev-dependencies] # dev\nd = { version = \"^0.2.0\", path = \"../d\",\n  package = \"dd\" }\n";

    #[test]
    fn tieu_de_co_comment_va_gia_tri_nhieu_dong() {
        let out = them_phu_thuoc(SRC, "b", "\"^0.6.0\"", false).unwrap();
        assert!(parse_vis_toml(&out).is_ok());
        assert!(out.contains("b = \"^0.6.0\""), "{out}");
        assert!(out.contains("[dependencies] # chú thích"), "{out}");
        let thay = them_phu_thuoc(SRC, "a", "{ version = \"^1.2.0\" }", false).unwrap();
        assert!(parse_vis_toml(&thay).is_ok());
        assert!(!thay.contains("version = \"^1.0.0\""), "{thay}");
        assert!(thay.contains("a = { version = \"^1.2.0\" }"), "{thay}");
        let them = them_phu_thuoc(SRC, "c", "\"^2.0.0\"", false).unwrap();
        let t = parse_vis_toml(&them).unwrap();
        assert_eq!(t.deps.get("c").map(String::as_str), Some("^2.0.0"));
        assert!(them.find("c = ").unwrap() < them.find("[dev-dependencies]").unwrap());
        let (xoa, co) = xoa_phu_thuoc(SRC, "a").unwrap();
        assert!(co);
        let tx = parse_vis_toml(&xoa).unwrap();
        assert!(!tx.deps.contains_key("a"), "{xoa}");
        assert!(xoa.contains("b = \"^0.5.0\""), "{xoa}");
        let (xoa2, co2) = xoa_phu_thuoc(SRC, "d").unwrap();
        assert!(co2);
        let td = parse_vis_toml(&xoa2).unwrap();
        assert!(!td.dev_deps.contains_key("d"), "{xoa2}");
    }

    #[test]
    fn tu_choi_dotted_khi_them_va_dotted_nhieu_dong_khi_xoa() {
        let dotted = "[dependencies]\na.version = \"^1.0.0\"\n";
        assert!(them_phu_thuoc(dotted, "a", "\"^1.0.0\"", false).is_err());
        let unclosed = "[dependencies]\na = {\n  version = \"^1.0.0\"\n";
        assert!(xoa_phu_thuoc(unclosed, "a").is_err());
        let multi_dotted = "[dependencies]\na = {\n  version = \"^1.0.0\"\n}\na.path = \"../a\"\n";
        let r = xoa_phu_thuoc(multi_dotted, "a");
        // `a = {…}` xoá được cả khối; dòng dotted còn lại tách thành thao tác riêng.
        assert!(r.is_ok(), "{r:?}");
    }

    /// **ST-984**: symlink trồng tại tên tmp CŨ (chỉ-gồm-pid) trỏ tới tệp thường nạn nhân —
    /// bản cũ ghi theo link rồi rename link vào đích; bản mới phải ghi đúng đích thật qua tên
    /// tmp mới, nạn nhân và symlink trồng sẵn đều nguyên vẹn.
    #[cfg(unix)]
    #[test]
    fn st984_ghi_atomic_khong_theo_symlink_o_ten_cu() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static DEM: AtomicUsize = AtomicUsize::new(0);
        let n = DEM.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("vis-st984u4-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let dich = d.join("vis.toml");
        let nan = d.join("nan_nhan.txt");
        std::fs::write(&nan, b"VICTIM").unwrap();
        let tmp_cu = d.join(format!(".vis.toml.tmp-{}", std::process::id()));
        std::os::unix::fs::symlink(&nan, &tmp_cu).unwrap();
        ghi_atomic(&dich, b"x = 1\n").expect("phải ghi được qua tên tmp mới");
        assert_eq!(std::fs::read(&dich).unwrap(), b"x = 1\n");
        assert_eq!(
            std::fs::read(&nan).unwrap(),
            b"VICTIM",
            "nạn nhân không được bị ghi theo symlink"
        );
        assert!(
            tmp_cu.symlink_metadata().unwrap().file_type().is_symlink(),
            "symlink trồng sẵn không bị đụng"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **ST-984**: rename lỗi (đích là thư mục không rỗng) vẫn dọn tmp do ta tạo, không sót rác.
    #[test]
    fn st984_ghi_atomic_don_tmp_khi_rename_loi() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static DEM: AtomicUsize = AtomicUsize::new(0);
        let n = DEM.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("vis-st984u5-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let dich = d.join("vis.toml");
        std::fs::create_dir_all(&dich).unwrap();
        std::fs::write(dich.join("giu.txt"), b"x").unwrap();
        assert!(ghi_atomic(&dich, b"x = 1\n").is_err());
        let rac: Vec<String> = std::fs::read_dir(&d)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|ten| ten.starts_with(".vis.toml.tmp-"))
            .collect();
        assert!(rac.is_empty(), "không sót tmp rác: {rac:?}");
        assert_eq!(std::fs::read(dich.join("giu.txt")).unwrap(), b"x");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **ST-1003**: ghi đè lên tệp đã có vẫn đúng nội dung đích và không sót tmp
    /// (đường thành công sau khi thêm fsync thư mục cha — fsync tự nó chỉ kiểm chứng
    /// được bằng parity với ST-1002/`dong_bo_cha`).
    #[test]
    fn st1003_ghi_atomic_ghi_de_thanh_cong_khong_sot_tmp() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static DEM: AtomicUsize = AtomicUsize::new(0);
        let n = DEM.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("vis-st1003-atomic-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let dich = d.join("vis.toml");
        std::fs::write(&dich, b"cu = 1\n").unwrap();
        ghi_atomic(&dich, b"x = 1\n").expect("ghi đè phải thành công");
        assert_eq!(std::fs::read(&dich).unwrap(), b"x = 1\n");
        let rac: Vec<String> = std::fs::read_dir(&d)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|t| t.starts_with(".vis.toml.tmp-"))
            .collect();
        assert!(rac.is_empty(), "không sót tmp rác: {rac:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn trust_header_co_comment_va_mang_nhieu_dong() {
        let src = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[trust] # khoa\nkeys = [\n  \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\",\n]\n\n[caps]\nfs = [\"src/**\"]\n";
        let k = "ab".repeat(32);
        let out = them_trust_keys(src, std::slice::from_ref(&k)).unwrap();
        let t = parse_vis_toml(&out).unwrap();
        assert!(t.trust_keys.contains(&k), "{out}");
        assert!(out.contains("[caps]"), "{out}");
    }
}
