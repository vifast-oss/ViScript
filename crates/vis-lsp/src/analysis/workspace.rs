// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-277** — `workspace/symbol` cho LSP.
//!
//! Quét **thư mục gốc phiên** (`initialize.params.rootUri`, fallback `workspaceFolders[0].uri`,
//! rồi `rootPath` tuyệt đối — xem `server/run.rs`) tìm `*.vis`/`*.vish`, dùng cây ký hiệu
//! (`phan_tich`) để trả `SymbolInformation[]`. Giới hạn an toàn: 2.000 tệp, độ sâu 8,
//! mỗi tệp tối đa 16 MiB, bỏ `.git`/`target`/`node_modules`, không đi theo symlink; 200 ký hiệu.
//!
//! Không có root hợp lệ ⇒ mảng rỗng (không đoán thư mục hiện tại).

use std::path::{Path, PathBuf};

use vis_core::value::Value;
use vis_syntax::Mode;

use super::jsonrpc::{m, phan_hoi, s};
use super::phan_tich::phan_tich;
use super::vi_tri::khoang;

const MAX_FILES: usize = 2000;
const MAX_DEPTH: usize = 8;
const MAX_SYMS: usize = 200;
/// **ST-913** — trần byte cho từng tệp quét workspace (khớp cap body khung LSP).
const MAX_TEP_BYTE: u64 = 16 * 1024 * 1024;

/// **ST-1110** — mở chỉ-đọc không chặn trên Unix (O_NONBLOCK) để khe metadata→open
/// không thể treo trên FIFO; nền khác giữ `File::open` (không có FIFO POSIX).
#[cfg(all(
    unix,
    any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
))]
pub(crate) fn mo_doc(p: &Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    #[cfg(any(target_os = "linux", target_os = "android"))]
    const O_NONBLOCK: i32 = 0o4000;
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    const O_NONBLOCK: i32 = 0x0004;
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(p)
}

#[cfg(not(all(
    unix,
    any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
)))]
pub(crate) fn mo_doc(p: &Path) -> std::io::Result<std::fs::File> {
    std::fs::File::open(p)
}

fn doc_tep(p: &Path) -> Option<String> {
    use std::io::Read;
    if let Ok(m) = std::fs::metadata(p) {
        // **ST-1087**: chỉ tệp thường (FIFO/thiết bị không treo), thêm kiểm trên handle.
        if !m.is_file() || m.len() > MAX_TEP_BYTE {
            return None;
        }
    }
    // **ST-930**: trần cứng cả khi tệp phình giữa metadata và đọc (cắt giữa UTF-8 ⇒ None).
    // **ST-1110**: mở O_NONBLOCK để FIFO tráo giữa metadata và open không treo.
    let f = mo_doc(p).ok()?;
    let md = f.metadata().ok()?;
    if !md.is_file() || md.len() > MAX_TEP_BYTE {
        return None;
    }
    let mut s = String::new();
    f.take(MAX_TEP_BYTE + 1).read_to_string(&mut s).ok()?;
    if s.len() as u64 > MAX_TEP_BYTE {
        return None;
    }
    Some(s)
}

fn la_tep(p: &Path) -> bool {
    matches!(
        p.extension().and_then(|e| e.to_str()),
        Some("vis") | Some("vish")
    )
}

/// **ST-1105** — gom tối đa `ngan_sach` mục rồi sắp (chặn collect+sort cả thư mục khổng lồ).
fn gom_muc(rd: std::fs::ReadDir, ngan_sach: usize) -> Vec<PathBuf> {
    let mut ds: Vec<PathBuf> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .take(ngan_sach)
        .collect();
    ds.sort();
    ds
}

fn gom(p: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if out.len() >= MAX_FILES || depth > MAX_DEPTH {
        return;
    }
    let Ok(rd) = std::fs::read_dir(p) else {
        return;
    };
    let ds = gom_muc(rd, MAX_FILES.saturating_sub(out.len()));
    for x in ds {
        if out.len() >= MAX_FILES {
            break;
        }
        let Ok(ft) = x.symlink_metadata() else {
            continue;
        };
        if ft.file_type().is_symlink() {
            continue;
        }
        if ft.is_dir() {
            let ten = x.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if matches!(ten, ".git" | "target" | "node_modules") {
                continue;
            }
            gom(&x, out, depth + 1);
        } else if ft.is_file() && la_tep(&x) {
            out.push(x);
        }
    }
}

fn vi_tri(text: &str, start: usize, end: usize) -> Value {
    let ((l0, c0), (l1, c1)) = khoang(text, vis_syntax::Span::new(start, end));
    m(vec![
        (
            "start",
            m(vec![
                ("line", Value::Int(l0 as i64)),
                ("character", Value::Int(c0 as i64)),
            ]),
        ),
        (
            "end",
            m(vec![
                ("line", Value::Int(l1 as i64)),
                ("character", Value::Int(c1 as i64)),
            ]),
        ),
    ])
}

/// Phản hồi `workspace/symbol` (`SymbolInformation[]`).
pub fn tra_loi_symbol(root: Option<&Path>, query: &str, id: &Value) -> Vec<u8> {
    let Some(root) = root else {
        return phan_hoi(id, Value::list(Vec::new()));
    };
    let mut files = Vec::new();
    gom(root, &mut files, 0);
    let mut out: Vec<Value> = Vec::new();
    for p in files {
        let Some(text) = doc_tep(&p) else {
            continue;
        };
        let mode = if p.extension().and_then(|e| e.to_str()) == Some("vish") {
            Mode::Command
        } else {
            Mode::Script
        };
        let kq = phan_tich(&text, mode);
        let uri = super::duong_thanh_uri(&p, cfg!(windows));
        for k in &kq.ky_hieu {
            if !query.is_empty() && !k.ten.contains(query) {
                continue;
            }
            out.push(m(vec![
                ("name", s(&k.ten)),
                ("kind", Value::Int(k.kind as i64)),
                (
                    "location",
                    m(vec![
                        ("uri", s(&uri)),
                        ("range", vi_tri(&kq.text, k.span.start, k.span.end)),
                    ]),
                ),
            ]));
            if out.len() >= MAX_SYMS {
                break;
            }
        }
        if out.len() >= MAX_SYMS {
            break;
        }
    }
    phan_hoi(id, Value::list(out))
}

/// **ST-399a (ADR-007)** — thu thập `(uri, text)` workspace cho references/rename xuyên tệp.
/// Ưu tiên overlay tài liệu đang mở, bỏ `.git`/`target`/`.vis`, giới hạn 200 tệp.
pub(crate) fn thu_thap_van_ban_workspace(
    root: Option<&Path>,
    tai_lieu_mo: &[(String, String)],
    uri_hien_tai: &str,
) -> Vec<(String, String)> {
    let mut da_co: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut out: Vec<(String, String)> = Vec::new();
    da_co.insert(uri_hien_tai.to_string());
    for (u, t) in tai_lieu_mo {
        if u == uri_hien_tai || !da_co.insert(u.clone()) {
            continue;
        }
        let chuan = if t.contains('\r') {
            t.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            t.clone()
        };
        out.push((u.clone(), chuan));
    }
    let Some(root) = root else {
        out.sort_by(|a, b| a.0.cmp(&b.0));
        return out;
    };
    let mut files = Vec::new();
    gom(root, &mut files, 0);
    for p in files {
        if out.len() >= 200 {
            break;
        }
        let uri = super::duong_thanh_uri(&p, cfg!(windows));
        if !da_co.insert(uri.clone()) {
            continue;
        }
        let Some(text) = doc_tep(&p) else {
            continue;
        };
        let chuan = if text.contains('\r') {
            text.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            text
        };
        out.push((uri, chuan));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    if out.len() > 200 {
        out.truncate(200);
    }
    out
}

/// **ST-278**: fallback định nghĩa xuyên tệp — quét `*.vis`/`*.vish` dưới `root` tìm item cấp tệp
/// trùng tên (tối đa 20 vị trí). Không có ⇒ `result:null`.
pub fn tra_loi_definition(root: Option<&Path>, ten: &str, id: &Value) -> Vec<u8> {
    let Some(root) = root else {
        return phan_hoi(id, Value::none());
    };
    let mut files = Vec::new();
    gom(root, &mut files, 0);
    let mut locs: Vec<Value> = Vec::new();
    for p in files {
        let Some(text) = doc_tep(&p) else {
            continue;
        };
        let mode = if p.extension().and_then(|e| e.to_str()) == Some("vish") {
            Mode::Command
        } else {
            Mode::Script
        };
        let kq = phan_tich(&text, mode);
        let uri = super::duong_thanh_uri(&p, cfg!(windows));
        for k in &kq.ky_hieu {
            if k.ten != ten {
                continue;
            }
            locs.push(m(vec![
                ("uri", s(&uri)),
                ("range", vi_tri(&kq.text, k.span.start, k.span.end)),
            ]));
            if locs.len() >= 20 {
                break;
            }
        }
        if locs.len() >= 20 {
            break;
        }
    }
    if locs.is_empty() {
        phan_hoi(id, Value::none())
    } else {
        phan_hoi(id, Value::list(locs))
    }
}

#[cfg(test)]
mod tests {
    use super::tra_loi_symbol;
    use vis_core::value::Value;

    #[test]
    fn symbol_uri_chuan_hoa_percent_utf8() {
        let n = std::process::id();
        let d = std::env::temp_dir().join(format!("vis-lsp-st297-{n}"));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("tmp");
        std::fs::write(d.join("a b-é.vis"), "fn alpha():\n    print(1)\n").expect("ghi");
        let out = tra_loi_symbol(Some(&d), "alph", &Value::Int(7));
        let _ = std::fs::remove_dir_all(&d);
        let s = String::from_utf8_lossy(&out);
        assert!(s.contains(r#""name":"alpha""#), "{s}");
        assert!(
            s.contains(r#""uri":"file:///"#),
            "URI phải `file:///…` (không `file://C:`): {s}"
        );
        assert!(s.contains("a%20b-%C3%A9.vis"), "thiếu percent-encode: {s}");
        assert!(!s.contains(r"file://C:"), "sai URI drive: {s}");
        assert!(!s.contains("a b-é.vis"), "URI chưa encode: {s}");
        assert!(
            !s.contains(r"C:\\"),
            "không được có backslash trong URI: {s}"
        );
    }
    #[cfg(unix)]
    #[test]
    fn st1087_doc_tep_tu_choi_fifo_va_thu_muc() {
        let d = std::env::temp_dir().join(format!("vis-lsp-ws1087-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let fifo = d.join("a.vis");
        assert!(std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success());
        assert!(super::doc_tep(&fifo).is_none());
        assert!(super::doc_tep(&d).is_none());
        let ok = d.join("ok.vis");
        std::fs::write(&ok, "print(1)\n").unwrap();
        assert_eq!(super::doc_tep(&ok).as_deref(), Some("print(1)\n"));
        let _ = std::fs::remove_dir_all(&d);
    }
    #[cfg(all(
        unix,
        any(
            target_os = "linux",
            target_os = "android",
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "dragonfly"
        )
    ))]
    #[test]
    fn st1110_mo_doc_khong_treo_fifo() {
        let d = std::env::temp_dir().join(format!("vis-lsp-1110-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let fifo = d.join("f.vis");
        assert!(std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success());
        let f = super::mo_doc(&fifo).expect("O_NONBLOCK mở FIFO phải trả ngay");
        assert!(!f.metadata().unwrap().is_file());
        assert!(super::doc_tep(&fifo).is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn st1105_gom_muc_ton_trong_ngan_sach_va_sap_duong_dan() {
        let d = std::env::temp_dir().join(format!("vis-lsp-ws1105-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for ten in ["h", "b", "f", "a", "g"] {
            std::fs::write(d.join(ten), "x").unwrap();
        }
        let ds = super::gom_muc(std::fs::read_dir(&d).unwrap(), 3);
        assert_eq!(ds.len(), 3);
        assert!(ds.windows(2).all(|w| w[0] <= w[1]), "{ds:?}");
        assert!(super::gom_muc(std::fs::read_dir(&d).unwrap(), 0).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }
}
