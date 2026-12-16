// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-927 (VD-927 0.8-E)** — `self update --url` không khóa phải có `--sha256` (fail-closed);
//! đường `--sha256` đúng vẫn qua.

use std::net::TcpListener;
use std::process::Command;

use super::{http_resp, serve_once, sha256_hex_bytes, tmp, visup_bin};
use crate::{copy_exec, run_cmd};

fn run_ban_sao(
    home: &std::path::Path,
    bin: &std::path::Path,
    args: &[&str],
) -> (i32, String, String) {
    let mut cmd = Command::new(bin);
    cmd.env("VIS_HOME", home)
        .env_remove("VISUP_DIST_KEY")
        .args(args);
    let out = run_cmd(&mut cmd).expect("chạy visup bản sao");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn st927_self_update_url_khong_khoa_khong_sha_bi_tu_choi() {
    let home = tmp("self-url-nosha");
    let bin = home.join(if cfg!(windows) { "visup.exe" } else { "visup" });
    std::fs::create_dir_all(&home).unwrap();
    copy_exec(&visup_bin(), &bin).unwrap();
    let before = std::fs::read(&bin).unwrap();
    // Cổng 1 đóng: guard phải chặn trước mọi thao tác mạng và trước khi sửa binary.
    let (c, _o, e) = run_ban_sao(
        &home,
        &bin,
        &["self", "update", "--url", "http://127.0.0.1:1/visup"],
    );
    assert_eq!(c, 2, "thiếu neo toàn diện phải exit 2: {e}");
    assert!(
        e.contains("--sha256") && e.contains("fail-closed"),
        "lỗi phải nêu --sha256/fail-closed: {e}"
    );
    assert_eq!(
        std::fs::read(&bin).unwrap(),
        before,
        "binary không được sửa"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn st927_self_update_url_co_sha_dung_qua() {
    let home = tmp("self-url-sha");
    let bin = home.join(if cfg!(windows) { "visup.exe" } else { "visup" });
    std::fs::create_dir_all(&home).unwrap();
    copy_exec(&visup_bin(), &bin).unwrap();
    let payload = std::fs::read(visup_bin()).unwrap();
    let sha = sha256_hex_bytes(&payload);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    serve_once(listener, vec![http_resp(200, &payload, &[])]);
    let url = format!("http://127.0.0.1:{}/visup", addr.port());
    let (c, o, e) = run_ban_sao(
        &home,
        &bin,
        &["self", "update", "--url", &url, "--sha256", &sha],
    );
    assert_eq!(c, 0, "sha đúng phải cập nhật được: stdout={o} stderr={e}");
    assert!(bin.is_file(), "binary đích phải tồn tại sau cập nhật");
    assert_eq!(std::fs::read(&bin).unwrap(), payload);
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn st927_self_update_from_file_khong_anchor_bi_tu_choi() {
    let home = tmp("self-file-nosha");
    let bin = home.join(if cfg!(windows) { "visup.exe" } else { "visup" });
    std::fs::create_dir_all(&home).unwrap();
    copy_exec(&visup_bin(), &bin).unwrap();
    let before = std::fs::read(&bin).unwrap();
    let src = visup_bin();
    let (c, _o, e) = run_ban_sao(
        &home,
        &bin,
        &["self", "update", "--from-file", src.to_str().unwrap()],
    );
    assert_eq!(c, 2, "thiếu neo --from-file phải exit 2: {e}");
    assert!(
        e.contains("--sha256") && e.contains("fail-closed"),
        "lỗi phải nêu --sha256/fail-closed: {e}"
    );
    assert_eq!(
        std::fs::read(&bin).unwrap(),
        before,
        "binary không được sửa"
    );
    let _ = std::fs::remove_dir_all(&home);
}
