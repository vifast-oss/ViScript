// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1320 (VD-960)** — gợi ý đường dẫn module trong `use`/`from` (tách từ `goi_y.rs`).

use crate::phan_tich::{GoiY, KetQua};

/// Danh sách gợi ý tại `byte` — đã khử trùng, lọc tiền tố, sắp theo byte, cap 200.
/// **ST-1320 (VD-960)** — gợi ý đường dẫn module ngay sau `use`/`from` (kể cả `pub`/`pub(pkg)`):
/// `std/<module>` lấy từ `MODULES`; đường dẫn tương đối `./...`/`../...`/tên trần gợi ý mục con
/// (file `.vis`/`.vish` bỏ đuôi, thư mục có `/`) trong thư mục tệp hiện tại. Chỉ trả **đoạn cuối**
/// để client thay đúng phần đang gõ; không đụng completion ngoài ngữ cảnh `use`/`from`.
pub(super) fn goi_y_use_path(kq: &KetQua, byte: usize) -> Option<Vec<GoiY>> {
    let text = &kq.text;
    let b = byte.min(text.len());
    let line_start = text[..b].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line = &text[line_start..b];
    let mut t = line.trim_start();
    if let Some(rest) = t.strip_prefix("pub") {
        let r = rest.trim_start();
        if let Some(r2) = r.strip_prefix("(pkg)") {
            t = r2.trim_start();
        } else if let Some(r2) = r.strip_prefix("( pkg )") {
            t = r2.trim_start();
        } else if let Some(r2) = rest.strip_prefix("(pkg)") {
            t = r2.trim_start();
        } else if rest.starts_with(char::is_whitespace) {
            t = r;
        }
    }
    let after = match t.strip_prefix("use").or_else(|| t.strip_prefix("from")) {
        Some(r) if r.starts_with(char::is_whitespace) => r.trim_start(),
        _ => return None,
    };
    if after.contains(char::is_whitespace) || after.contains(',') || after.contains(':') {
        return None;
    }
    if !after
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/'))
    {
        return None;
    }
    if let Some(pref) = after.strip_prefix("std/") {
        let mut ds: Vec<GoiY> = vis_hir::stdlib::MODULES
            .iter()
            .filter(|m| m.starts_with(pref))
            .map(|m| GoiY {
                label: (*m).to_string(),
                kind: 9,
                detail: Some(format!("std/{m}")),
            })
            .collect();
        ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
        ds.truncate(200);
        return Some(ds);
    }
    // Đường dẫn tương đối (hoặc tên module trần) — phân giải theo thư mục tệp đang mở.
    let duong = crate::uri_thanh_duong(&kq.uri)?;
    let goc = std::path::Path::new(&duong)
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    let cut = after.rfind('/');
    let (thu_muc_tg, doan) = match cut {
        Some(i) => (&after[..i], &after[i + 1..]),
        None => ("", after),
    };
    if after.starts_with('/') {
        return None;
    }
    let thu_muc = if thu_muc_tg.is_empty() {
        goc.to_path_buf()
    } else {
        goc.join(thu_muc_tg)
    };
    let Ok(rd) = std::fs::read_dir(&thu_muc) else {
        return None;
    };
    let mut ds: Vec<GoiY> = Vec::new();
    let mut da = std::collections::HashSet::new();
    for e in rd.flatten().take(4096) {
        let ten = e.file_name().to_string_lossy().to_string();
        if !ten.starts_with(doan) {
            continue;
        }
        let p = e.path();
        let (label, kind) = if p.is_dir() {
            (format!("{ten}/"), 19)
        } else {
            let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("");
            if ext != "vis" && ext != "vish" {
                continue;
            }
            let stem = p.file_stem().and_then(|x| x.to_str()).unwrap_or(&ten);
            (stem.to_string(), 17)
        };
        if da.insert(label.clone()) {
            ds.push(GoiY {
                label,
                kind,
                detail: None,
            });
        }
    }
    ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
    ds.truncate(200);
    Some(ds)
}
