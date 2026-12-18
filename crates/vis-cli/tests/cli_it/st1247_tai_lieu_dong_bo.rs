// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1247 (VD-930)** — khoá đồng bộ phiên bản trên tài liệu phát hành và chặn tuyên bố
//! phiên bản cũ đang hiện hành trong `bin/vis-state-check` (C11/C12).
//!
//! Test chạy script Python bằng cây tạm tối giản (không đụng cây repo) và thêm một ca kiểm
//! trực tiếp cây repo thật để bắt tài liệu phát hành trôi khỏi `Cargo.toml`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn goc_repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Python {
    chuong_trinh: String,
    tien_to: Vec<String>,
}

fn python() -> Python {
    let mut ung_vien = Vec::new();
    if let Ok(p) = std::env::var("PYTHON") {
        if !p.is_empty() {
            ung_vien.push((p, Vec::new()));
        }
    }
    ung_vien.push(("python3".to_string(), Vec::new()));
    ung_vien.push(("python".to_string(), Vec::new()));
    ung_vien.push(("py".to_string(), vec!["-3".to_string()]));
    for (chuong_trinh, tien_to) in ung_vien {
        let mut c = Command::new(&chuong_trinh);
        c.args(&tien_to).arg("--version");
        if let Ok(o) = c.output() {
            let ban = format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            );
            if o.status.success() && ban.contains("Python 3") {
                return Python {
                    chuong_trinh,
                    tien_to,
                };
            }
        }
    }
    panic!("không tìm thấy Python 3 để chạy bin/vis-state-check (đặt PYTHON=...)");
}

fn chay_state_check(root: &Path) -> (i32, String, String) {
    let py = python();
    let mut c = Command::new(&py.chuong_trinh);
    c.args(&py.tien_to)
        .arg(goc_repo().join("bin/vis-state-check"))
        .arg("--root")
        .arg(root)
        .arg("--quiet")
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1");
    let o = c.output().expect("chạy bin/vis-state-check");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"),
        String::from_utf8_lossy(&o.stderr).replace("\r\n", "\n"),
    )
}

struct CayTam(PathBuf);

impl CayTam {
    fn moi(tag: &str) -> Self {
        static DEM: AtomicUsize = AtomicUsize::new(0);
        let n = DEM.fetch_add(1, Ordering::Relaxed);
        let goc = std::env::temp_dir().join(format!("vis-st1247-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&goc);
        std::fs::create_dir_all(goc.join("agent")).expect("tạo agent tạm");
        std::fs::create_dir_all(goc.join("docs")).expect("tạo docs tạm");
        Self(goc)
    }

    fn goc(&self) -> &Path {
        &self.0
    }

    fn ghi(&self, rel: &str, noi_dung: &str) {
        let p = self.0.join(rel);
        if let Some(cha) = p.parent() {
            std::fs::create_dir_all(cha).expect("tạo thư mục cha");
        }
        std::fs::write(p, noi_dung).expect("ghi tệp tạm");
    }
}

impl Drop for CayTam {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Dựng cây tối giản cùng khuôn `mk_sl_ver` trong `test/fixtures/run_fixtures.sh`.
fn cay_tai_lieu(tag: &str, cargo_ver: &str, doc_ver: &str) -> CayTam {
    let c = CayTam::moi(tag);
    c.ghi(
        "agent/API-STD.txt",
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nf\tf()\n",
    );
    c.ghi(
        "agent/API-CODES.txt",
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nVS0001\tx\n",
    );
    c.ghi(
        "agent/QUEUE.md",
        "# SPDX-License-Identifier: MIT OR Apache-2.0\n| ST-1 | x |\n",
    );
    c.ghi(
        "agent/ACTIVE.md",
        "# Trạng thái hiện hành ViScript (API-STD 1/1 module · `1` QUEUE (cuối `ST-1` DONE))\n- **Kiến trúc & Chất lượng kho**: `API-STD = 1`, `API-CODES = 1`\n",
    );
    c.ghi(
        "Cargo.toml",
        &format!(
            "# SPDX-License-Identifier: MIT OR Apache-2.0\n[workspace.package]\nversion = \"{cargo_ver}\"\n"
        ),
    );
    c.ghi(
        "README.md",
        &format!(
            "API-STD = 1\nPhiên bản: **`{doc_ver}`** (phát hành công khai hiện hành 2026-12-18)\nvis --version     # vis {doc_ver}\nvisup --version   # visup {doc_ver}\n"
        ),
    );
    c.ghi(
        "docs/vi/thu-vien-chuan.md",
        &format!("Mốc hiện tại trên `main`: **1 hàm / 1 module** (`v{doc_ver}`)\n"),
    );
    c.ghi(
        "docs/COMPATIBILITY.md",
        "`main` hiện hành 1 — xem ghi chú\n",
    );
    c
}

#[test]
fn state_check_bat_lech_tai_lieu_va_tuyen_bo_phien_ban_cu() {
    let khop = cay_tai_lieu("khop", "0.9.0", "0.9.0");
    let (ma, out, err) = chay_state_check(khop.goc());
    assert_eq!(ma, 0, "cây khớp phải xanh: stdout={out:?} stderr={err:?}");

    let lech = cay_tai_lieu("lech", "0.9.0", "0.8.0");
    let (ma, out, err) = chay_state_check(lech.goc());
    assert_eq!(
        ma, 1,
        "lệch phiên bản phải đỏ: stdout={out:?} stderr={err:?}"
    );
    assert!(
        out.contains("SỐ-LIỆU phiên bản tài liệu") && out.contains("README.md"),
        "thiếu chẩn đoán lệch tài liệu: {out:?}"
    );

    let cu = cay_tai_lieu("cu", "0.9.0", "0.9.0");
    cu.ghi(
        "README.md",
        &format!(
            "{}\n## Hạn chế (`v0.8.0` hiện hành)\n",
            std::fs::read_to_string(cu.goc().join("README.md")).expect("đọc README")
        ),
    );
    let (ma, out, err) = chay_state_check(cu.goc());
    assert_eq!(ma, 1, "tuyên bố cũ phải đỏ: stdout={out:?} stderr={err:?}");
    assert!(
        out.contains("SỐ-LIỆU phiên bản cũ"),
        "thiếu chẩn đoán phiên bản cũ: {out:?}"
    );

    let tran = cay_tai_lieu("tran", "0.9.0", "0.9.0");
    tran.ghi("docs/xu-ly-mau.md", "Tài liệu cho ViScript v0.8.0.\n");
    tran.ghi(
        "web/server/static/guide/tour.html",
        "<p>ViScript 0.8.0</p>\n",
    );
    let (ma, out, err) = chay_state_check(tran.goc());
    assert_eq!(
        ma, 1,
        "phiên bản trần/web phải đỏ: stdout={out:?} stderr={err:?}"
    );
    assert!(
        out.contains("docs/xu-ly-mau.md") && out.contains("web/server/static/guide/tour.html"),
        "thiếu chẩn đoán drift trần/web: {out:?}"
    );

    let lich_su = cay_tai_lieu("lich-su", "0.9.0", "0.9.0");
    lich_su.ghi(
        "README.md",
        &format!(
            "{}\nGhi chú lịch sử: phiên bản `0.8.0` là bản trước.\n",
            std::fs::read_to_string(lich_su.goc().join("README.md")).expect("đọc README")
        ),
    );
    let (ma, out, err) = chay_state_check(lich_su.goc());
    assert_eq!(
        ma, 0,
        "ghi chú lịch sử có nhãn phải được phép: stdout={out:?} stderr={err:?}"
    );
}

#[test]
fn repo_that_tai_lieu_dong_bo_phien_ban() {
    let (ma, out, err) = chay_state_check(&goc_repo());
    assert_eq!(
        ma, 0,
        "repo thật phải đồng bộ tài liệu phát hành với Cargo.toml: stdout={out:?} stderr={err:?}"
    );
}
