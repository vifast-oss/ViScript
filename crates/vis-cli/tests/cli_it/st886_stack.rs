// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-886** — `vis check`/`fmt`/`run` gặp nguồn lồng sâu/chuỗi module dài trả chẩn đoán, không abort.

use std::path::PathBuf;
use std::process::Command;

fn vis_bin() -> &'static str {
    env!("CARGO_BIN_EXE_vis")
}

fn tmp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-st886-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

#[test]
fn check_fmt_run_nguon_long_sau_khong_abort() {
    let d = tmp_dir("deep");
    let file = d.join("sau.vis");
    let src = format!(
        "fn main():\n    print({}1{})\n",
        "(".repeat(1000),
        ")".repeat(1000)
    );
    std::fs::write(&file, &src).expect("ghi nguồn sâu");

    let check = Command::new(vis_bin())
        .args(["check", &file.to_string_lossy()])
        .output()
        .expect("chạy vis check");
    assert_eq!(
        check.status.code(),
        Some(1),
        "check phải thoát thường (không tín hiệu); stderr={}",
        String::from_utf8_lossy(&check.stderr)
    );
    let out = String::from_utf8_lossy(&check.stdout);
    assert!(out.contains("VS0201"), "check phải báo VS0201: {out}");

    let fmt = Command::new(vis_bin())
        .args(["fmt", "--write", &file.to_string_lossy()])
        .output()
        .expect("chạy vis fmt");
    assert!(
        !fmt.status.success(),
        "fmt nguồn lồng sâu phải báo lỗi; stdout={} stderr={}",
        String::from_utf8_lossy(&fmt.stdout),
        String::from_utf8_lossy(&fmt.stderr)
    );
    assert!(fmt.status.code().is_some(), "fmt không được abort");
    assert_eq!(
        std::fs::read_to_string(&file).expect("đọc lại"),
        src,
        "fmt lỗi cú pháp không được sửa tệp"
    );

    let run = Command::new(vis_bin())
        .args(["run", &file.to_string_lossy()])
        .output()
        .expect("chạy vis run");
    assert_eq!(
        run.status.code(),
        Some(2),
        "run phải dừng ở khâu nạp với exit 2"
    );
    let err = format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(err.contains("VS0201"), "run phải báo VS0201: {err}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st899_noi_suy_long_sau_khong_abort() {
    let d = tmp_dir("interp-depth");
    let mut e = "1".to_string();
    for _ in 0..200 {
        e = format!("\"{{{}}}\"", e);
    }
    let f = d.join("sau.vis");
    std::fs::write(&f, format!("fn main():\n    print({e})\n")).expect("ghi");
    let check = Command::new(vis_bin())
        .args(["check", "--syntax", &f.to_string_lossy()])
        .output()
        .expect("chạy vis check");
    assert_eq!(check.status.code(), Some(1), "check phải báo lỗi gọn");
    let out = String::from_utf8_lossy(&check.stdout);
    assert!(out.contains("VS0201") && out.contains("nội suy"), "{out}");
    let run = Command::new(vis_bin())
        .args(["run", "--no-cache", &f.to_string_lossy()])
        .output()
        .expect("chạy vis run");
    assert!(run.status.code().is_some(), "run không được abort");
    assert!(run.status.code() != Some(101), "không được là trap runtime");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st893_await_va_spawn_long_sau_khong_abort() {
    let d = tmp_dir("await");
    for (ten, src) in [
        ("await", format!("let x = {}f()\n", "await ".repeat(1000))),
        ("spawn", format!("let x = {}f(1)\n", "spawn ".repeat(1000))),
    ] {
        let f = d.join(format!("{ten}.vis"));
        std::fs::write(&f, &src).expect("ghi nguồn");
        let check = Command::new(vis_bin())
            .args(["check", "--syntax", &f.to_string_lossy()])
            .output()
            .expect("chạy vis check");
        assert_eq!(
            check.status.code(),
            Some(1),
            "{ten}: check phải thoát thường; stderr={}",
            String::from_utf8_lossy(&check.stderr)
        );
        let out = String::from_utf8_lossy(&check.stdout);
        assert!(out.contains("VS0201"), "{ten}: phải báo VS0201: {out}");
        let fmt = Command::new(vis_bin())
            .args(["fmt", "--write", &f.to_string_lossy()])
            .output()
            .expect("chạy vis fmt");
        assert!(fmt.status.code().is_some(), "{ten}: fmt không được abort");
        assert!(!fmt.status.success());
        assert_eq!(std::fs::read_to_string(&f).unwrap(), src);
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-928**: DAG chia sẻ 25 tầng `==` vẫn nhanh (memo cặp Rc) và `show` không đổi byte.
#[test]
fn st928_dag_eq_nhanh_va_show_giu_nguyen() {
    let d = tmp_dir("st928dag");
    let mut src = String::from("fn main():\n    let x0 = [1]\n");
    for i in 1..=25 {
        src.push_str(&format!("    let x{i} = [x{}, x{}]\n", i - 1, i - 1));
    }
    src.push_str("    print(x25 == x25)\n    print([[1], [2]])\n");
    let f = d.join("dag.vis");
    std::fs::write(&f, src).expect("ghi dag");
    let o = Command::new(vis_bin())
        .args(["run", "--no-cache", &f.to_string_lossy()])
        .output()
        .expect("chạy vis run dag");
    assert_eq!(
        o.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&o.stderr)
    );
    let out = String::from_utf8_lossy(&o.stdout);
    // **ST-984**: so toàn bộ stdout (hai dòng duy nhất của chương trình) thay vì `contains` lỏng.
    assert_eq!(
        out, "true\n[[1], [2]]\n",
        "DAG eq + show phải giữ nguyên byte"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn chuoi_module_qua_sau_bao_loi_khong_abort() {
    let d = tmp_dir("chain");
    std::fs::write(d.join("main.vis"), "use ./m0\nfn main():\n    print(1)\n").expect("ghi main");
    for i in 0..170 {
        let nxt = if i + 1 < 170 {
            format!("use ./m{}\n", i + 1)
        } else {
            String::new()
        };
        std::fs::write(
            d.join(format!("m{i}.vis")),
            format!("{nxt}pub fn f{i}() -> int:\n    return {i}\n"),
        )
        .expect("ghi module");
    }
    let main = d.join("main.vis");
    let check = Command::new(vis_bin())
        .args(["check", &main.to_string_lossy()])
        .output()
        .expect("chạy vis check chuỗi module");
    assert_eq!(
        check.status.code(),
        Some(1),
        "chuỗi module quá sâu phải thoát thường; stderr={}",
        String::from_utf8_lossy(&check.stderr)
    );
    let out = String::from_utf8_lossy(&check.stdout);
    assert!(out.contains("quá sâu"), "phải báo chuỗi use quá sâu: {out}");
    let _ = std::fs::remove_dir_all(&d);
}
