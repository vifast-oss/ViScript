// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 180 (VD-577)** — khóa tài liệu bắt đầu nhanh: trang phải tồn tại, được README
//! liên kết, và cổng `gate --fast` phải gọi smoke (tránh tài liệu lặng lẽ mục nát).

use std::path::PathBuf;

fn doc() -> String {
    let p =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/vi/guide/getting-started.md");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("đọc {}: {e}", p.display()))
}

#[test]
fn getting_started_english_mirror() {
    let p =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/en/guide/getting-started.md");
    let s = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("đọc {}: {e}", p.display()));
    assert!(
        s.contains("vis run hello.vis"),
        "bản tiếng Anh phải có hướng dẫn chạy hello.vis"
    );
}

#[test]
fn getting_started_du_lieu_dung_duoc_ngay() {
    let s = doc();
    for neo in [
        "install.sh",
        "install.ps1",
        "vis run chao.vis",
        "Xin chào, ViScript!",
        "web/server/static/content/examples/xin-chao.vis",
        "Mã thoát",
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
        readme.contains("(docs/vi/guide/getting-started.md)"),
        "README phải liên kết getting-started tiếng Việt"
    );
    let gate = std::fs::read_to_string(root.join("bin/vis-dev")).expect("đọc bin/vis-dev");
    assert!(
        gate.contains("test/examples-smoke.sh"),
        "gate --fast phải gọi examples-smoke"
    );
}
