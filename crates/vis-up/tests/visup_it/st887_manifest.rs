// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-887** — kiểm URL HTTPS/loopback, channel2 chặt, resolver manifest và ghép base GitHub.

use super::net_update::{host_target, http_resp, run_visup, serve_once, tmp};
use std::net::TcpListener;

/// **ST-888** — `vis-up` giải tar PAX (`x` path dài) và GNU longname (`L`) đúng tên >100 byte.
#[test]
fn st888_tar_pax_va_gnu_longname() {
    let long = format!("deep/{}/{}", "a".repeat(60), "b".repeat(60));
    let long_file = format!("{long}/tep.txt");
    for (tag, fmt) in [("pax", "PAX_FORMAT"), ("gnu", "GNU_FORMAT")] {
        let home = tmp(&format!("tar-{tag}"));
        let tgz = home.join(format!("long-{tag}.tar.gz"));
        let py = format!(
            "import tarfile,io,sys\nout=sys.argv[1]\nwith tarfile.open(out,'w:gz',format=tarfile.{fmt}) as tf:\n  data=b'noi-dung-dai\\n'\n  ti=tarfile.TarInfo(name=sys.argv[2])\n  ti.size=len(data)\n  tf.addfile(ti, io.BytesIO(data))\n"
        );
        let st = std::process::Command::new("python3")
            .arg("-c")
            .arg(&py)
            .arg(&tgz)
            .arg(&long_file)
            .status()
            .expect("chạy python3");
        assert!(st.success(), "tạo tar {tag} lỗi");
        let out = home.join("out");
        vis_up::archive::giai_nen(&tgz, &out).unwrap_or_else(|e| panic!("{tag}: {e}"));
        let got = std::fs::read_to_string(out.join(&long_file))
            .unwrap_or_else(|e| panic!("{tag}: thiếu tệp dài: {e}"));
        assert_eq!(got, "noi-dung-dai\n", "{tag}");
        let _ = std::fs::remove_dir_all(&home);
    }
}

#[test]
fn st887_url_loopback_va_version_hop_le() {
    assert!(vis_up::net::kiem_url_an_toan("https://example.com/x").is_ok());
    for ok in [
        "http://127.0.0.1:8080/x",
        "http://127.0.0.2/x",
        "http://localhost/x",
        "http://[::1]/x",
    ] {
        assert!(
            vis_up::net::kiem_url_an_toan(ok).is_ok(),
            "phải cho loopback: {ok}"
        );
    }
    for bad in [
        "http://example.com/x",
        "http://8.8.8.8/x",
        "ftp://example.com/x",
        "https://exa mple/x",
        "/relative/x",
    ] {
        assert!(
            vis_up::net::kiem_url_an_toan(bad).is_err(),
            "phải từ chối: {bad}"
        );
    }
    for ok in ["0.7.0", "1.4.0", "1.2.3-beta.1", "1.2.3-beta.1+build.5"] {
        assert!(vis_up::net::la_version_hop_le(ok), "hợp lệ: {ok}");
    }
    for bad in ["", "1.4", "v1.4.0", "1.02.3", "1..3", "../1.2.3", "abc"] {
        assert!(!vis_up::net::la_version_hop_le(bad), "phải từ chối: {bad}");
    }
}

#[test]
fn st887_ung_vien_manifest_ba_layout() {
    let v = vis_up::net::ung_vien_manifest(vis_up::net::DEFAULT_DIST, "0.7.0");
    assert_eq!(
        v[0],
        "https://github.com/vifast-oss/ViScript/releases/download/v0.7.0/channel-stable.json"
    );
    let v = vis_up::net::ung_vien_manifest(
        "https://github.com/vifast-oss/ViScript/releases/download",
        "stable",
    );
    assert_eq!(
        v[0],
        "https://github.com/vifast-oss/ViScript/releases/latest/download/channel-stable.json"
    );
    assert_eq!(
        v[1],
        "https://github.com/vifast-oss/ViScript/releases/download/channel-stable.json"
    );
    let v = vis_up::net::ung_vien_manifest("http://127.0.0.1:9", "1.4.0");
    assert_eq!(v, vec!["http://127.0.0.1:9/v1.4.0/channel-stable.json"]);
    let v = vis_up::net::ung_vien_manifest("http://127.0.0.1:9", "stable");
    assert_eq!(v, vec!["http://127.0.0.1:9/channel-stable.json"]);
}

fn manifest_hop_le(base: &str) -> String {
    let target = host_target();
    let zeros = "00".repeat(32);
    format!(
        r#"{{"format":"visup-channel2","channel":"stable","version":"1.4.0","date":"2026-12-15","targets":{{"{target}":{{"vis":{{"url":"{base}/dl/a.tar.gz","archive":"a.tar.gz","sha256":"{zeros}","size":1}},"visup":{{"url":"{base}/dl/visup","file":"visup","sha256":"{zeros}","size":1}}}}}}}}"#
    )
}

#[test]
fn st887_parse_channel2_kiem_chat() {
    let base = "https://example.com";
    let ok = manifest_hop_le(base);
    assert!(
        vis_up::net::parse_channel_manifest(&ok).is_ok(),
        "mẫu chuẩn phải hợp lệ"
    );
    let target = host_target();
    let zeros = "00".repeat(32);
    let mut bad_cases: Vec<(String, &str)> = Vec::new();
    for (channel, nhan) in [("prod", "channel"), ("", "channel")] {
        let j = ok.replace(
            "\"channel\":\"stable\"",
            &format!("\"channel\":\"{channel}\""),
        );
        bad_cases.push((j, nhan));
    }
    for (ver, nhan) in [("abc", "version"), ("1.4", "version")] {
        let j = ok.replace("\"version\":\"1.4.0\"", &format!("\"version\":\"{ver}\""));
        bad_cases.push((j, nhan));
    }
    bad_cases.push((ok.replace("\"targets\":{", "\"targets\":{},"), ""));
    bad_cases.push((
        ok.replace(&format!("\"{target}\":"), "\"../evil\":"),
        "triple",
    ));
    bad_cases.push((
        ok.replace("\"archive\":\"a.tar.gz\"", "\"archive\":\"a b.tar.gz\""),
        "archive",
    ));
    bad_cases.push((
        ok.replace("\"archive\":\"a.tar.gz\"", "\"archive\":\"CON.tar.gz\""),
        "archive",
    ));
    bad_cases.push((
        ok.replace("\"file\":\"visup\"", "\"file\":\"nul.txt\""),
        "tệp",
    ));
    bad_cases.push((ok.replace("\"size\":1}}", "\"size\":0}}"), "size"));
    bad_cases.push((ok.replace("\"size\":1}}", "\"size\":1.5}}"), "size"));
    bad_cases.push((ok.replace("\"size\":1}}", "\"size\":\"1\"}}"), "size"));
    bad_cases.push((ok.replace(&zeros, &"zz".repeat(32)), "sha256"));
    bad_cases.push((
        ok.replace(
            &format!("\"sha256\":\"{zeros}\"",),
            &format!("\"sha256\":\"{}\"", "0".repeat(63)),
        ),
        "sha256",
    ));
    bad_cases.push((
        ok.replace(
            "\"url\":\"https://example.com/dl/a.tar.gz\"",
            "\"url\":\"http://example.com/dl/a.tar.gz\"",
        ),
        "loopback",
    ));
    bad_cases.push((
        ok.replace(
            "\"url\":\"https://example.com/dl/a.tar.gz\"",
            "\"url\":\"dl/a.tar.gz\"",
        ),
        "tuyệt đối",
    ));
    bad_cases.push((
        ok.replace(
            "\"format\":\"visup-channel2\"",
            "\"format\":\"visup-channel2\",\"extra\":1",
        ),
        "khoá lạ",
    ));
    for (j, nhan) in bad_cases {
        let e = vis_up::net::parse_channel_manifest(&j).unwrap_err();
        assert!(!e.is_empty(), "phải từ chối manifest lỗi ({nhan}): {j}");
    }
    assert!(
        vis_up::net::parse_json(r#"{"a":1,"a":2}"#).is_err(),
        "JSON trùng khoá phải bị từ chối"
    );
}

#[test]
fn st887_http_ngoai_loopback_bi_tu_choi_truoc_connect() {
    let e = vis_up::net::get("http://example.com/channel-stable.json").unwrap_err();
    assert!(
        e.contains("loopback") || e.contains("https"),
        "lỗi phải nêu rõ cổng HTTPS/loopback: {e}"
    );
}

#[test]
fn st887_manifest_lech_channel_bi_tu_choi() {
    let home = tmp("lech-channel");
    let base = "https://example.com";
    let m = manifest_hop_le(base).replace("\"channel\":\"stable\"", "\"channel\":\"beta\"");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let b = format!("http://127.0.0.1:{}", addr.port());
    let m = m.replace(base, &b);
    serve_once(
        listener,
        vec![http_resp(
            200,
            m.as_bytes(),
            &[("Content-Type", "application/json")],
        )],
    );
    let (c, _o, e) = run_visup(
        &home,
        &["update", "stable", "--dist-server", &b, "--allow-unsigned"],
    );
    assert_ne!(c, 0, "manifest lệch channel phải bị từ chối");
    assert!(
        e.contains("channel") || e.contains("≠"),
        "lỗi phải nêu lệch channel: {e}"
    );
    assert!(
        !home.join("channels/stable").exists(),
        "không được ghi channels/stable khi lệch channel"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn st887_check_ghim_qua_base_latest_rewrite() {
    let home = tmp("ghim-latest");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let root = format!("http://127.0.0.1:{}", addr.port());
    let m = manifest_hop_le(&root).replace("/dl/", "/releases/download/v1.4.0/");
    serve_once(
        listener,
        vec![http_resp(
            200,
            m.as_bytes(),
            &[("Content-Type", "application/json")],
        )],
    );
    let (c, o, e) = run_visup(
        &home,
        &[
            "check",
            "1.4.0",
            "--dist-server",
            &format!("{root}/releases/latest/download"),
            "--allow-unsigned",
        ],
    );
    assert_eq!(c, 0, "check ghim phải rewrite URL: {e}\n{o}");
    assert!(o.contains("1.4.0"), "{o}");
    let _ = std::fs::remove_dir_all(&home);
}
