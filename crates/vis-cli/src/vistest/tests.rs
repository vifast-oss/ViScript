// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-311d (VD-286)** — test đơn vị của `vis test` (`vistest.rs`), tách ra cùng thư mục.

use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;

use super::*;
use vis_core::json;
use vis_core::value::Value;

/// Đo đỏ ST-101b: newline/tab/control trong `message` làm JSON **không parse được**.
#[test]
fn esc_json_newline_tab_control_parse_duoc() {
    let goc = "a\"b\\c\n\t\r\u{1}";
    let body = format!("{{\"m\":\"{}\"}}", esc_json(goc));
    let v = json::decode(&body).expect("JSON phải hợp lệ");
    let Value::Map(kv) = v else {
        panic!("không phải map")
    };
    let m = kv.iter().find_map(|(k, v)| match (k, v) {
        (Value::Str(k), Value::Str(v)) if k == "m" => Some(v.clone()),
        _ => None,
    });
    assert_eq!(m.as_deref(), Some(goc));
}

/// `sh -c <script>` — `test fn` ViScript không in được ra stderr, cũng không chạy được lệnh
/// ngoài, nên hai ca dưới gọi thẳng `chay_co_han` với một con `sh`.
///
/// **ST-139 (Agent 0)**: chỉ Unix — `/bin/sh` không có trên Windows. `test_timeout.rs` cũng đã
/// dùng `ps` (Unix) từ ST-105, nhưng ca **unit** này chạy trong `cargo test --workspace` của
/// cổng trên mọi nền, nên phải tự chặn để `gate --fast` không đỏ trên Windows (ST-136).
#[cfg(unix)]
fn sh(script: &str) -> Command {
    let mut c = Command::new("/bin/sh");
    c.arg("-c").arg(script);
    c
}

/// Nợ #89 (issue #23): con in ~200 KB ra **stderr** (> buffer pipe ~64 KiB) rồi thoát ngay ⇒
/// không được báo quá hạn oan, stderr phải về **đủ**.
#[cfg(unix)]
#[test]
fn stderr_nhieu_khong_bi_qua_han_oan() {
    let t0 = std::time::Instant::now();
    let (ma, _out, err, qua_han) = chay_co_han(
        &mut sh("i=0; while [ $i -lt 20000 ]; do echo 0123456789 >&2; i=$((i+1)); done"),
        3_000,
    );
    assert!(!qua_han, "báo quá hạn oan sau {:?}", t0.elapsed());
    assert_eq!(ma, 0);
    assert_eq!(err.len(), 20_000 * 11, "stderr phải về đủ");
    assert!(t0.elapsed().as_millis() < 3_000);
}

/// **ST-324a (#88)**: quá hạn kill **cả cây** — cháu `sleep 5` giữ đầu ghi stdout/stderr phải
/// chết cùng con, output không bị cụt, và hàm vẫn trả `quá hạn` trong < 3 s.
#[cfg(unix)]
#[test]
fn chau_giu_ong_khong_lam_treo() {
    let pid_file = std::env::temp_dir().join(format!("vis-st324a-chau-{}.pid", std::process::id()));
    let _ = std::fs::remove_file(&pid_file);
    let lenh = format!(
        "sleep 5 & echo $! > {}; echo ROOT-OK; sleep 10",
        pid_file.display()
    );
    let t0 = std::time::Instant::now();
    let (_ma, out, _err, qua_han) = chay_co_han(&mut sh(&lenh), 300);
    let dt = t0.elapsed();
    assert!(qua_han);
    assert!(
        dt.as_millis() < 3_000,
        "{dt:?} ≥ 3 s ⇒ đang chờ cháu đóng ống"
    );
    assert!(
        out.contains("ROOT-OK"),
        "output bị cụt do cháu giữ ống: {out:?}"
    );

    let pid: u32 = std::fs::read_to_string(&pid_file)
        .expect("cháu phải kịp ghi pid")
        .trim()
        .parse()
        .expect("pid cháu phải là số");
    std::thread::sleep(std::time::Duration::from_millis(500));
    let con_song = Command::new("/bin/sh")
        .arg("-c")
        .arg(format!("kill -0 {pid} 2>/dev/null"))
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    assert!(!con_song, "cháu {pid} vẫn sống sau 500 ms (#88 chưa đóng)");
    let _ = std::fs::remove_file(&pid_file);
}

/// **VD-270**: `--slowest` in `<ms> ms` khi ≥ 1 ms, `<us> us` khi dưới 1 ms (cắt xuống).
#[test]
fn slowest_dinh_dang_thoi_gian() {
    use std::time::Duration;
    assert_eq!(dinh_dang_thoi_gian(Duration::from_micros(0)), "0 us");
    assert_eq!(dinh_dang_thoi_gian(Duration::from_micros(999)), "999 us");
    assert_eq!(dinh_dang_thoi_gian(Duration::from_micros(1_500)), "1 ms");
    assert_eq!(dinh_dang_thoi_gian(Duration::from_millis(2_500)), "2500 ms");
}

/// **VD-270**: `--slowest` sắp **giảm dần**; thời gian **bằng nhau** giữ **thứ tự gốc**;
/// lấy tối đa N mục.
#[test]
fn slowest_sap_giam_dan_hoa_giu_thu_tu_goc() {
    use std::time::Duration;
    let ds = vec![
        ("a".to_string(), Duration::from_millis(5)),
        ("b".to_string(), Duration::from_millis(9)),
        ("c".to_string(), Duration::from_millis(5)),
        ("d".to_string(), Duration::from_millis(1)),
    ];
    let ra = sap_xep_slowest(ds.clone(), 3);
    let tens: Vec<&str> = ra.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(
        tens,
        ["b", "a", "c"],
        "hoà 5 ms phải giữ thứ tự gốc (a rồi c)"
    );
    assert_eq!(sap_xep_slowest(ds, 99).len(), 4, "N > số mục ⇒ in hết");
}

/// **ST-230**: PATH cho tiến trình con có thư mục binary ở **đầu**, phần PATH cũ giữ nguyên
/// thứ tự phía sau; thư mục rỗng ⇒ không đổi PATH (nhánh `current_exe()` fallback `"vis"`).
#[test]
fn path_voi_muc_dau_them_dau_va_giu_phan_con_lai() {
    let p = super::path_voi_muc_dau(Path::new("/tmp/muc-vis"))
        .expect("PATH phải join được (không chứa ký tự cấm)");
    let ds: Vec<PathBuf> = std::env::split_paths(&p).collect();
    assert_eq!(ds.first(), Some(&PathBuf::from("/tmp/muc-vis")));
    let cu: Vec<PathBuf> =
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
    assert_eq!(&ds[1..], &cu[..], "PATH cũ phải giữ nguyên thứ tự");
    assert!(
        super::path_voi_muc_dau(Path::new("")).is_none(),
        "thư mục rỗng ⇒ không đổi PATH"
    );
}

#[cfg(unix)]
#[test]
fn st1017_gom_vistest_bo_qua_symlink_va_vong_lap() {
    let d = std::env::temp_dir().join(format!("vis-st1017-vt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let trong = d.join("trong");
    let ngoai = d.join("ngoai");
    std::fs::create_dir_all(&trong).unwrap();
    std::fs::create_dir_all(&ngoai).unwrap();
    std::fs::write(trong.join("a.vis"), "test fn x():\n    1\n").unwrap();
    std::fs::write(ngoai.join("b.vis"), "test fn y():\n    1\n").unwrap();
    std::os::unix::fs::symlink(&ngoai, trong.join("ext")).unwrap();
    std::os::unix::fs::symlink(&trong, trong.join("loop")).unwrap();
    let mut out = Vec::new();
    gom(&trong, &mut out);
    assert_eq!(out, vec![trong.join("a.vis")]);
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1038** — output con vượt trần bị cắt ở 8 MiB nhưng vẫn drain hết (không quá hạn oan).
#[cfg(unix)]
#[test]
fn st1038_output_qua_tran_bi_cat_va_drain() {
    let script = "i=0; while [ $i -lt 900 ]; do printf '%010000d' 0; i=$((i+1)); done";
    let (ma, out, _err, qua_han) = chay_co_han(&mut sh(script), 10_000);
    assert_eq!(ma, 0);
    assert!(!qua_han, "không được quá hạn khi output > trần");
    assert_eq!(out.len(), 8 * 1024 * 1024, "phải cắt đúng trần 8 MiB");
}

#[cfg(unix)]
#[test]
fn st1082_doc_tep_test_tran_va_fifo_khong_treo() {
    let d = std::env::temp_dir().join(format!("vis-st1082-vt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let nho = d.join("a.out");
    std::fs::write(&nho, "abc\n").unwrap();
    assert_eq!(doc_tep_test(&nho).unwrap(), "abc\n");
    let fifo = d.join("fifo.out");
    assert!(Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    let e = doc_tep_test(&fifo).unwrap_err();
    assert!(e.to_string().contains("tệp thường"), "{e}");
    let lon = d.join("lon.out");
    let f = std::fs::File::create(&lon).unwrap();
    f.set_len(16 * 1024 * 1024 + 1).unwrap();
    drop(f);
    assert!(doc_tep_test(&lon).is_err());
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1383 (0.13-6d, ADR-040)** — `doc_tep_byte_test` đọc **byte thô** (giữ nguyên dòng SPDX và
/// newline cuối, không bỏ/cắt).
#[test]
fn st1383_doc_tep_byte_test_giu_nguyen_byte() {
    let d = std::env::temp_dir().join(format!("vis-st1383-bytes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("a.snap");
    let raw = b"# SPDX-License-Identifier: MIT OR Apache-2.0\nxin chao\n";
    std::fs::write(&p, raw).unwrap();
    assert_eq!(doc_tep_byte_test(&p).unwrap(), raw);
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1383 (0.13-6d, ADR-040)** — `ghi_snap_an_toan`: ghi/đè nguyên tử trong gốc (kể cả gốc là
/// chính tệp fixture), từ chối đích symlink, fixture symlink và thư mục con symlink ra ngoài gốc.
#[test]
fn st1383_ghi_snap_an_toan_va_tu_choi_symlink() {
    let d = std::env::temp_dir().join(format!("vis-st1383-write-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("a.vis");
    std::fs::write(&f, "print(1)\n").unwrap();
    let s = d.join("a.snap");
    ghi_snap_an_toan(&d, &f, &s, b"1\n").unwrap();
    assert_eq!(std::fs::read(&s).unwrap(), b"1\n");
    ghi_snap_an_toan(&d, &f, &s, b"2\n").unwrap();
    assert_eq!(std::fs::read(&s).unwrap(), b"2\n");
    // Gốc truyền vào là chính tệp fixture ⇒ cho phép ghi cạnh nó.
    ghi_snap_an_toan(&f, &f, &s, b"3\n").unwrap();
    assert_eq!(std::fs::read(&s).unwrap(), b"3\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        // Đích symlink bị từ chối, tệp ngoài giữ nguyên.
        let ngoai = d.join("ngoai.txt");
        std::fs::write(&ngoai, b"cu").unwrap();
        let link = d.join("link.snap");
        symlink(&ngoai, &link).unwrap();
        let e = ghi_snap_an_toan(&d, &f, &link, b"moi").unwrap_err();
        assert!(e.contains("không phải tệp thường"), "{e}");
        assert_eq!(std::fs::read(&ngoai).unwrap(), b"cu");
        // Thư mục con là symlink ra ngoài gốc ⇒ snapshot ngoài gốc bị từ chối.
        let ngoai_dir =
            std::env::temp_dir().join(format!("vis-st1383-ngoai-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&ngoai_dir);
        std::fs::create_dir_all(&ngoai_dir).unwrap();
        std::fs::write(ngoai_dir.join("b.vis"), "print(2)\n").unwrap();
        let sub = d.join("sub");
        symlink(&ngoai_dir, &sub).unwrap();
        let f2 = sub.join("b.vis");
        let snap2 = sub.join("b.snap");
        let e = ghi_snap_an_toan(&d, &f2, &snap2, b"2\n").unwrap_err();
        assert!(e.contains("ngoài gốc"), "{e}");
        assert!(!ngoai_dir.join("b.snap").exists());
        let _ = std::fs::remove_dir_all(&ngoai_dir);
        // Fixture là symlink bị từ chối.
        let f_link = d.join("flink.vis");
        symlink(&f, &f_link).unwrap();
        let e = ghi_snap_an_toan(&d, &f_link, &d.join("flink.snap"), b"x").unwrap_err();
        assert!(e.contains("không phải tệp thường"), "{e}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1377 (0.13-6d)** — `esc_xml` thoát đủ 5 thực thể XML và thay ký tự điều khiển C0 không hợp lệ.
#[test]
fn esc_xml_thoat_du_va_thay_ky_tu_dieu_khien() {
    assert_eq!(esc_xml("a&b<c>d\"e'f"), "a&amp;b&lt;c&gt;d&quot;e&apos;f");
    assert_eq!(esc_xml("ok\t\n\r"), "ok\t\n\r");
    assert_eq!(esc_xml("x\u{0}\u{1}\u{8}\u{1f}y"), "x    y");
}

/// **ST-1377 (0.13-6d)** — `junit_body`: đếm tests/failures, testcase đỏ có `<failure>`, tên/thông
/// điệp được escape, tổng thời gian cộng đúng từ `durations`.
#[test]
fn junit_body_sinh_testsuite_hop_le() {
    use std::time::Duration;
    let cases = vec![
        CaJson {
            ten: "a<b>&\"x\"".to_string(),
            ok: true,
            msg: String::new(),
        },
        CaJson {
            ten: "ca đỏ".to_string(),
            ok: false,
            msg: "lỗi <x> & \u{1}".to_string(),
        },
    ];
    let tg = vec![
        ("a".to_string(), Duration::from_millis(1250)),
        ("b".to_string(), Duration::from_millis(750)),
    ];
    let xml = junit_body(&cases, 1, &tg);
    assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"));
    assert!(
        xml.contains("tests=\"2\" failures=\"1\" errors=\"0\" skipped=\"0\" time=\"2.000\""),
        "{xml}"
    );
    assert!(
        xml.contains("<testcase name=\"a&lt;b&gt;&amp;&quot;x&quot;\" time=\"1.250\"/>"),
        "{xml}"
    );
    assert!(
        xml.contains("<testcase name=\"ca đỏ\" time=\"0.750\">"),
        "{xml}"
    );
    assert!(
        xml.contains("<failure message=\"lỗi &lt;x&gt; &amp;  \">lỗi &lt;x&gt; &amp;  </failure>"),
        "{xml}"
    );
    assert!(xml.ends_with("</testsuite>\n"));
}

/// **ST-1402** — fixture MVP: `before_each`/`after_each` sinh wrapper main; không có hook giữ
/// nguyên đường cũ; hook `async` bị bỏ qua; test tên `main` không đụng `fn main` người dùng.
#[test]
fn st1402_bien_doi_fixture_hook_wrapper() {
    let khong = "test fn mot():\n    assert 1 == 1\n";
    assert_eq!(
        bien_doi_test_thanh_main(khong, "mot").as_deref(),
        Some("fn main():\n    assert 1 == 1\n")
    );

    let co = "var state = 0\n\nfn before_each():\n    state = state + 1\n\nfn after_each():\n    assert state == 2\n\ntest fn mot():\n    assert state == 1\n    state = 2\n";
    let out = bien_doi_test_thanh_main(co, "mot").expect("có test mot");
    assert!(out.contains("fn __vis_fixture_test_than():"), "{out}");
    let vi_main = out.find("fn main():").expect("wrapper main");
    let goi_before = out.find("    before_each()\n").expect("gọi before");
    let goi_test = out
        .find("    __vis_fixture_test_than()\n")
        .expect("gọi test");
    let goi_after = out.find("    defer after_each()\n").expect("defer after");
    assert!(
        vi_main < goi_before && goi_before < goi_after && goi_after < goi_test,
        "{out}"
    );
    let parsed = vis_syntax::parse(&out, Mode::Script);
    assert!(
        parsed.diagnostics.is_empty(),
        "wrapper phải parse sạch: {:?}",
        parsed.diagnostics
    );

    let chi_before = "fn before_each():\n    let x = 1\n\ntest fn mot():\n    assert true\n";
    let out = bien_doi_test_thanh_main(chi_before, "mot").expect("mot");
    assert!(out.contains("    before_each()\n"));
    assert!(!out.contains("    after_each()\n"));

    let chi_after = "fn after_each():\n    let x = 1\n\ntest fn mot():\n    assert true\n";
    let out = bien_doi_test_thanh_main(chi_after, "mot").expect("mot");
    assert!(!out.contains("    before_each()\n"));
    assert!(out.contains("    defer after_each()\n"));

    // `async fn before_each` không phải hook.
    let la = "async fn before_each() -> int:\n    return 1\n\ntest fn mot():\n    assert true\n";
    let out = bien_doi_test_thanh_main(la, "mot").expect("mot");
    assert!(out.contains("fn main():\n    assert true"), "{out}");
    assert!(!out.contains("__vis_fixture_test_than"), "{out}");

    // Test tên `main` + hook + `fn main` người dùng: wrapper main mới, main cũ đổi tên.
    let trung = "fn main():\n    let x = 1\n\nfn before_each():\n    let y = 2\n\ntest fn main():\n    assert true\n";
    let out = bien_doi_test_thanh_main(trung, "main").expect("main");
    assert!(out.contains("__vis_test_main_goc"), "{out}");
    assert!(out.contains("fn __vis_fixture_test_than():"), "{out}");
    assert!(
        out.contains("fn main():\n    before_each()\n    __vis_fixture_test_than()"),
        "{out}"
    );
    let parsed = vis_syntax::parse(&out, Mode::Script);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
}
