// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 180 (VD-577)** — khóa tài liệu bắt đầu nhanh: trang phải tồn tại, được README
//! liên kết, và cổng `gate --fast` phải gọi smoke (tránh tài liệu lặng lẽ mục nát).

use std::path::PathBuf;

fn doc() -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/getting-started.md");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("đọc {}: {e}", p.display()))
}

#[test]
fn getting_started_vi_giu_ban_dich() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/vi/getting-started.md");
    let s = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("đọc {}: {e}", p.display()));
    assert!(
        s.contains("vis run chao.vis"),
        "bản vi phải giữ hướng dẫn chạy chao.vis"
    );
}

#[test]
fn getting_started_du_lieu_dung_duoc_ngay() {
    let s = doc();
    for neo in [
        "install.sh",
        "install.ps1",
        "vis run hello.vis",
        "Hello, ViScript!",
        "web/server/static/content/examples/xin-chao.vis",
        "Exit Code",
        "--no-strict-caps",
    ] {
        assert!(s.contains(neo), "getting-started thiếu mốc `{neo}`");
    }
}

#[test]
fn readme_lien_ket_getting_started_va_gate_goi_smoke() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let readme = std::fs::read_to_string(root.join("README.md")).expect("đọc README");
    assert!(
        readme.contains("(docs/getting-started.md)"),
        "README phải liên kết getting-started"
    );
    let gate = std::fs::read_to_string(root.join("bin/vis-dev")).expect("đọc bin/vis-dev");
    assert!(
        gate.contains("test/examples-smoke.sh"),
        "gate --fast phải gọi examples-smoke"
    );
}
