// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-870 (VD-892/ADR-025)** — cảnh báo `VS0417`/`VS0418`, đa ngữ 5 ngôn ngữ (`MsgId` +
//! `long_help` `zh`/`ko`) và bất biến `--lang vi` byte-identical.

use std::path::{Path, PathBuf};
use std::process::Command;

fn vis(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .env_remove("VIS_LANG")
        .args(args)
        .output()
        .expect("chạy `vis`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn tmp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-st870-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn check_nguon(d: &Path, tag: &str, src: &str, extra: &[&str]) -> (i32, String, String) {
    let p = d.join(format!("{tag}.vis"));
    std::fs::write(&p, src).expect("ghi nguồn");
    let mut a = vec!["check"];
    a.extend_from_slice(extra);
    a.push(p.to_str().expect("utf8"));
    let out = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(a)
        .output()
        .expect("chạy check");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn st870_vs0417_must_use_va_mien_tru() {
    let d = tmp_dir("must-use");
    let nguon = r#"use std/fs
use std/str

fn f_result() -> Result[int, str]:
    Ok(1)

fn main():
    var xs = [1, 2, 3]
    xs.map(x => x + 1)
    str.trim("  a  ")
    f_result()
    let _ = xs.map(x => x + 1)
    let y = xs.map(x => x + 1)
    print(y.len())
    xs.push(4)
    fs.write("/tmp/khong-ghi-that-st870.txt", "hi")
    let z = fn(a: int) -> list[int]:
        [a].map(v => v + 1)
    print(z(1).len())
"#;
    let (code, out, err) = check_nguon(&d, "w", nguon, &[]);
    assert_eq!(code, 0, "warning không làm đỏ: {out}{err}");
    assert!(out.contains("ok 1"), "{out}");
    assert!(err.contains("warning VS0417"), "phải có VS0417: {err}");
    let n = err.matches("warning VS0417").count();
    assert_eq!(
        n, 3,
        "đúng 3 câu bỏ kết quả thuần (map, trim, f_result): {err}"
    );
    // Các ngôn ngữ khác đều bản địa, không rơi câu Việt.
    for (lang, sub) in [
        ("en", "ignored return value"),
        ("ja", "戻り値を無視"),
        ("zh", "忽略了纯调用"),
        ("ko", "반환값을 무시"),
    ] {
        let (c, _, e) = check_nguon(&d, "w", nguon, &["--lang", lang]);
        assert_eq!(c, 0, "{lang}: {e}");
        assert!(e.contains(sub), "{lang} thiếu `{sub}`: {e}");
        assert!(!e.contains("bỏ qua giá trị"), "{lang} còn tiếng Việt: {e}");
    }
    // `--json`: severity warning, ok=true, exit 0.
    let (c, o, e) = check_nguon(&d, "w", nguon, &["--json", "--lang", "en"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("\"ok\":true"), "{o}");
    assert!(o.contains("\"severity\":\"warning\""), "{o}");
    assert!(o.contains("ignored return value"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st870_vs0417_test_fn_mien() {
    let d = tmp_dir("must-use-test");
    let src = "test fn t():\n    [1, 2].map(x => x + 1)\n    print(\"ok\")\n";
    let (code, out, err) = check_nguon(&d, "t", src, &[]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!err.contains("VS0417"), "test fn không cảnh báo: {err}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st870_vs0418_if_let_irrefutable() {
    let d = tmp_dir("if-let");
    let nguon = r#"type Diem:
    x: int
    y: int

fn main():
    if let v = 5:
        print(v)
    let d: Diem = {x: 1, y: 2}
    if let {x, y} = d:
        print(x + y)
    let co: int? = Some(7)
    if let Some(n) = co:
        print(n)
    let xs = [1, 2]
    if let [] = xs:
        print(0)
    let (a, b) = (1, 2)
    if let (x, y) = (a, b):
        print(x + y)
    while let w = false:
        break
"#;
    let (code, out, err) = check_nguon(&d, "w", nguon, &[]);
    assert_eq!(code, 0, "warning không làm đỏ: {out}{err}");
    assert!(out.contains("ok 1"), "{out}");
    assert!(err.contains("warning VS0418"), "phải có VS0418: {err}");
    let n = err.matches("warning VS0418").count();
    assert_eq!(
        n, 4,
        "đúng 4 irrefutable (bind, record, tuple, while): {err}"
    );
    // en/zh/ko bản địa
    for (lang, sub) in [
        ("en", "always irrefutable"),
        ("ja", "常に一致"),
        ("zh", "总是匹配"),
        ("ko", "항상 일치"),
    ] {
        let (c, _, e) = check_nguon(&d, "w", nguon, &["--lang", lang]);
        assert_eq!(c, 0, "{lang}: {e}");
        assert!(e.contains(sub), "{lang} thiếu `{sub}`: {e}");
        assert!(!e.contains("luôn khớp"), "{lang} còn tiếng Việt: {e}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st870_vs0418_khong_bao_oan_loi_kieu() {
    let d = tmp_dir("if-let-loi");
    // Pattern sai kiểu / subject lỗi / pattern bác được: chỉ lỗi gốc, không VS0418.
    for (tag, src) in [
        (
            "a",
            "fn main():\n    if let Some(v) = 5:\n        print(v)\n",
        ),
        (
            "b",
            "fn main():\n    if let (a, b) = khong_co():\n        print(a)\n",
        ),
        (
            "c",
            "fn main():\n    let co: int? = None\n    if let v = co:\n        print(v)\n",
        ),
    ] {
        let (code, out, err) = check_nguon(&d, tag, src, &[]);
        assert_eq!(code, 1, "{tag}: {out}{err}");
        let all = format!("{out}{err}");
        assert!(!all.contains("VS0418"), "{tag} không báo VS0418: {all}");
        if tag == "c" {
            assert!(all.contains("VS0412"), "{all}");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st870_ngon_ngu_chan_doan_va_trap() {
    let d = tmp_dir("ngon-ngu");
    // Lỗi cú pháp: check --lang 5 ngôn ngữ dùng câu mã bản địa, không rơi Việt.
    let p = d.join("syntax.vis");
    std::fs::write(&p, "fn main():\n    print(1 +\n").expect("ghi");
    for (lang, sub) in [
        ("en", "syntax error"),
        ("ja", "構文エラー"),
        ("zh", "语法错误"),
        ("ko", "구문 오류"),
    ] {
        let (c, out, err) = vis(&["check", "--lang", lang, p.to_str().unwrap()]);
        assert_eq!(c, 1, "{lang}: {out}{err}");
        assert!(out.contains(sub), "{lang}: {out}");
        assert!(!out.contains("lỗi cú pháp"), "{lang} còn Việt: {out}");
    }
    // `run --dry --lang` cũng bản địa hóa lỗi cú pháp.
    let (c, _, err) = vis(&["run", "--dry", "--lang", "en", p.to_str().unwrap()]);
    assert_eq!(c, 2, "{err}");
    assert!(err.contains("syntax error"), "{err}");
    assert!(!err.contains("không"), "còn tiếng Việt: {err}");
    // Lỗi kiểu 5 ngôn ngữ (VS0412 có MsgId).
    let q = d.join("type.vis");
    std::fs::write(&q, "fn main():\n    let x: int = \"a\"\n").expect("ghi");
    for (lang, sub) in [
        ("en", "type mismatch"),
        ("ja", "型の不一致"),
        ("zh", "类型不匹配"),
        ("ko", "타입 불일치"),
    ] {
        let (c, out, err) = vis(&["check", "--lang", lang, q.to_str().unwrap()]);
        assert_eq!(c, 1, "{lang}: {out}{err}");
        let all = format!("{out}{err}");
        assert!(all.contains(sub), "{lang}: {all}");
        assert!(!all.contains("kiểu không khớp"), "{lang} còn Việt: {all}");
    }
    // Trap runtime VS0503 đủ 5 ngôn ngữ và `--lang vi` byte-identical với mặc định.
    let r = d.join("trap.vis");
    std::fs::write(&r, "fn main():\n    let xs = [1]\n    print(xs[3])\n").expect("ghi");
    let vi_mac_dinh = vis(&["run", "--no-cache", r.to_str().unwrap()]);
    let vi_co = vis(&["run", "--no-cache", "--lang", "vi", r.to_str().unwrap()]);
    assert_eq!(vi_mac_dinh, vi_co, "Lang::Vi phải byte-identical");
    for (lang, sub) in [
        ("en", "out of range"),
        ("ja", "範囲外"),
        ("zh", "超出范围"),
        ("ko", "범위를 벗어났습니다"),
    ] {
        let (c, _, err) = vis(&["run", "--no-cache", "--lang", lang, r.to_str().unwrap()]);
        assert_eq!(c, 101, "{lang}: {err}");
        assert!(err.contains(sub), "{lang} thiếu `{sub}`: {err}");
        assert!(!err.contains("ngoài phạm vi"), "{lang} còn Việt: {err}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st963_divbyzero_lang_en_va_vi_byte_identical() {
    let d = tmp_dir("div0-lang");
    let p = d.join("div0.vis");
    std::fs::write(
        &p,
        "fn main():\n    let a = 10\n    let b = 0\n    print(a / b)\n",
    )
    .expect("ghi");
    let path = p.to_str().unwrap();
    let mac_dinh = vis(&["run", "--no-cache", path]);
    let vi = vis(&["run", "--no-cache", "--lang", "vi", path]);
    assert_eq!(mac_dinh, vi, "mặc định và --lang vi phải byte-identical");
    assert_eq!(mac_dinh.0, 101, "{:?}", mac_dinh);
    assert!(mac_dinh.2.contains("chia cho 0 (`/0`)"), "{:?}", mac_dinh);
    let en = vis(&["run", "--no-cache", "--lang", "en", path]);
    assert_eq!(en.0, 101, "{en:?}");
    assert!(en.2.contains("division by zero (`/0`)"), "{en:?}");
    assert!(!en.2.contains("chia cho 0"), "{en:?}");
    for (expr, want, khong) in [
        ("a // b", "division by zero (`//0`)", "chia cho 0"),
        ("a % b", "remainder by zero (`%0`)", "lấy dư cho 0"),
    ] {
        std::fs::write(
            &p,
            format!("fn main():\n    let a = 10\n    let b = 0\n    print({expr})\n"),
        )
        .expect("ghi");
        let en = vis(&["run", "--no-cache", "--lang", "en", path]);
        assert_eq!(en.0, 101, "{expr}: {en:?}");
        assert!(en.2.contains(want), "{expr}: {en:?}");
        assert!(!en.2.contains(khong), "{expr}: {en:?}");
    }
    std::fs::write(&p, "fn main():\n    let s = 10kb\n    print(s % 0)\n").expect("ghi");
    let en = vis(&["run", "--no-cache", "--lang", "en", path]);
    assert_eq!(en.0, 101, "{en:?}");
    assert!(en.2.contains("remainder by zero"), "{en:?}");
    assert!(!en.2.contains("(`"), "không được thừa hậu tố: {en:?}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st956_test_bench_lang_chuyen_tiep_va_exit2() {
    let d = tmp_dir("lang-testbench");
    let t = d.join("t.vis");
    std::fs::write(&t, "test fn am():\n    let xs = [1]\n    print(xs[-1])\n").expect("ghi");
    let tp = t.to_str().unwrap();
    let (c, o, e) = vis(&["test", "--no-strict-caps", "--lang", "en", tp]);
    assert_eq!(c, 1, "{o}{e}");
    let all = format!("{o}{e}");
    assert!(all.contains("negative index"), "thiếu bản dịch en: {all}");
    assert!(!all.contains("chỉ số âm"), "còn tiếng Việt: {all}");
    let (c, o, e) = vis(&["test", "--no-strict-caps", tp]);
    assert_eq!(c, 1, "{o}{e}");
    assert!(
        format!("{o}{e}").contains("chỉ số âm"),
        "mặc định phải giữ tiếng Việt: {o}{e}"
    );
    for args in [
        vec!["test", "--lang"],
        vec!["test", "--lang", "xx"],
        vec!["bench", "--lang"],
    ] {
        let (c, _o, e) = vis(&args);
        assert_eq!(c, 2, "{args:?}: {e}");
        assert!(e.contains("--lang"), "{args:?}: {e}");
    }
    let b = d.join("b.vis");
    std::fs::write(&b, "bench fn am():\n    let xs = [1]\n    print(xs[-1])\n").expect("ghi");
    let (c, o, e) = vis(&[
        "bench",
        "--no-strict-caps",
        "--lang",
        "en",
        "--warmup",
        "0",
        "--iters",
        "1",
        "--samples",
        "1",
        b.to_str().unwrap(),
    ]);
    assert_ne!(c, 0, "{o}{e}");
    let all = format!("{o}{e}");
    assert!(
        all.contains("negative index"),
        "bench thiếu bản dịch en: {all}"
    );
    assert!(!all.contains("chỉ số âm"), "bench còn tiếng Việt: {all}");
    // Đường fixture (không phải `test fn`): file `.vis` không kèm `.err` chạy qua
    // `vistest::tien_trinh::chay` — ca đỏ khi trap và TAP mang message đã dịch (ST-956 D4/st973-T3).
    let fx = d.join("am.vis");
    std::fs::write(&fx, "fn main():\n    let xs = [1]\n    print(xs[-1])\n").expect("ghi fixture");
    let fxp = fx.to_str().unwrap();
    let (c, o, e) = vis(&["test", "--no-strict-caps", "--lang", "en", fxp]);
    assert_ne!(c, 0, "{o}{e}");
    let all = format!("{o}{e}");
    assert!(
        all.contains("negative index"),
        "fixture thiếu bản dịch en: {all}"
    );
    assert!(!all.contains("chỉ số âm"), "fixture còn tiếng Việt: {all}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st870_long_help_zh_ko_va_explain() {
    for ma in ["VS0101", "VS0201", "VS0417", "VS0418", "VS0503", "VS0701"] {
        let (c, en, e) = vis(&["explain", "--long", "--lang", "en", ma]);
        assert_eq!(c, 0, "{ma}: {e}");
        for (lang, label) in [("zh", "原因:"), ("ko", "원인:")] {
            let (c, out, e) = vis(&["explain", "--long", "--lang", lang, ma]);
            assert_eq!(c, 0, "{ma}/{lang}: {e}");
            assert!(
                out.contains(label),
                "{ma}/{lang} thiếu nhãn `{label}`: {out}"
            );
            assert!(
                out.contains("Cách sửa:") || out.contains("修复:") || out.contains("수정:"),
                "{out}"
            );
            assert_ne!(out, en, "{ma}/{lang} không được trùng bản EN");
            assert!(!out.contains("Cause:"), "{ma}/{lang} lẫn nhãn EN: {out}");
        }
        let (c, js, e) = vis(&["explain", "--long", "--json", "--lang", "ko", ma]);
        assert_eq!(c, 0, "{ma}/ko json: {e}");
        assert!(js.contains("\"cause\"") && js.contains("\"fix\""), "{js}");
    }
    let (c, out, e) = vis(&["explain", "VS0417", "--lang", "zh"]);
    assert_eq!(c, 0, "{e}");
    assert!(
        out.contains("must_use") && !out.contains("bỏ qua giá trị"),
        "{out}"
    );
    let (c, out, e) = vis(&["explain", "VS0418", "--lang", "ko"]);
    assert_eq!(c, 0, "{e}");
    assert!(
        out.contains("irrefutable") && !out.contains("luôn khớp"),
        "{out}"
    );
    // `check --json --with-help --lang zh`: cause/fix bản địa cho warning mới.
    let d = tmp_dir("with-help");
    let (c, out, e) = check_nguon(
        &d,
        "h",
        "fn main():\n    if let v = 5:\n        print(v)\n",
        &["--json", "--with-help", "--lang", "zh"],
    );
    assert_eq!(c, 0, "{out}{e}");
    assert!(out.contains("\"code\":\"VS0418\""), "{out}");
    assert!(
        out.contains("\"cause\":\"") && !out.contains("irrefutable pattern"),
        "{out}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-984** — tràn i64 lúc chạy dịch qua funnel `overflow()` (`OverflowI64`, ST-955/st973-T1).
#[test]
fn st984_overflow_lang_en() {
    let d = tmp_dir("overflow-lang");
    let p = d.join("o.vis");
    std::fs::write(
        &p,
        "fn main():\n    let x = 9223372036854775807 + 1\n    print(x)\n",
    )
    .expect("ghi");
    let path = p.to_str().unwrap();
    let (c, _o, e) = vis(&["run", "--no-cache", "--lang", "en", path]);
    assert_eq!(c, 101, "{e}");
    assert!(e.contains("VS0507"), "{e}");
    assert!(e.contains("overflow at runtime"), "thiếu bản dịch en: {e}");
    assert!(!e.contains("tràn i64 lúc chạy"), "còn tiếng Việt: {e}");
    let (c2, _o2, e2) = vis(&["run", "--no-cache", path]);
    assert_eq!(c2, 101, "{e2}");
    assert!(e2.contains("tràn i64 lúc chạy"), "{e2}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1219_runtime_msgid_sendclosed_deadlock_budget() {
    let d = tmp_dir("runtime-lang");
    // VS0504 SendClosed
    let p = d.join("closed.vis");
    std::fs::write(
        &p,
        "fn main():\n    let c = chan[int](1)\n    c.close()\n    let _ = c.send(1)\n",
    )
    .expect("ghi");
    let path = p.to_str().unwrap();
    let vi = vis(&["run", "--no-cache", path]);
    assert_eq!(vi.0, 101, "{vi:?}");
    assert!(vi.2.contains("kênh đã `close`"), "{vi:?}");
    let vi_cli = vis(&["run", "--no-cache", "--lang", "vi", path]);
    assert_eq!(vi, vi_cli, "Vi byte-identical");
    let en = vis(&["run", "--no-cache", "--lang", "en", path]);
    assert_eq!(en.0, 101, "{en:?}");
    assert!(en.2.contains("cannot `send` to a closed channel"), "{en:?}");
    assert!(!en.2.contains("kênh đã"), "{en:?}");
    for (lang, sub) in [
        ("ja", "閉じたチャネル"),
        ("zh", "已关闭的通道"),
        ("ko", "닫힌 채널"),
    ] {
        let r = vis(&["run", "--no-cache", "--lang", lang, path]);
        assert_eq!(r.0, 101, "{lang}: {r:?}");
        assert!(r.2.contains(sub), "{lang}: {r:?}");
        assert!(!r.2.contains("kênh đã"), "{lang}: {r:?}");
    }

    // VS0505 DeadlockKind (send_full + chan0)
    let p = d.join("dead.vis");
    std::fs::write(
        &p,
        "fn main():\n    let c = chan[int](1)\n    let _ = c.send(1)\n    let _ = c.send(2)\n",
    )
    .expect("ghi");
    let path = p.to_str().unwrap();
    let vi = vis(&["run", "--no-cache", path]);
    assert_eq!(vi.0, 101, "{vi:?}");
    assert!(vi.2.contains("deadlock") && vi.2.contains("đầy"), "{vi:?}");
    for (lang, sub) in [
        ("en", "**full** channel"),
        ("ja", "**満杯**"),
        ("zh", "**已满**"),
        ("ko", "**가득한**"),
    ] {
        let r = vis(&["run", "--no-cache", "--lang", lang, path]);
        assert_eq!(r.0, 101, "{lang}: {r:?}");
        assert!(r.2.contains(sub), "{lang}: {r:?}");
        assert!(!r.2.contains("đầy"), "{lang}: {r:?}");
    }
    let p0 = d.join("chan0.vis");
    std::fs::write(
        &p0,
        "fn main():\n    let c = chan[int](0)\n    let _ = c.send(1)\n",
    )
    .expect("ghi");
    let p0s = p0.to_str().unwrap();
    let en = vis(&["run", "--no-cache", "--lang", "en", p0s]);
    assert_eq!(en.0, 101, "{en:?}");
    assert!(en.2.contains("rendezvous channel `chan(0)`"), "{en:?}");
    assert!(!en.2.contains("rendezvous `chan(0)` và"), "{en:?}");

    // VS0510 BudgetExceeded
    let p = d.join("budget.vis");
    std::fs::write(
        &p,
        "fn main():\n    var s = 0\n    for i in 0..1000:\n        s = s + i\n    print(s)\n",
    )
    .expect("ghi");
    let path = p.to_str().unwrap();
    let vi = vis(&["run", "--no-cache", "--max-budget", "10", path]);
    assert_eq!(vi.0, 101, "{vi:?}");
    assert!(vi.2.contains("vượt ngân sách ngữ nghĩa"), "{vi:?}");
    for (lang, sub) in [
        ("en", "semantic budget exceeded"),
        ("ja", "意味予算"),
        ("zh", "超出语义预算"),
        ("ko", "시맨틱 예산 초과"),
    ] {
        let r = vis(&[
            "run",
            "--no-cache",
            "--max-budget",
            "10",
            "--lang",
            lang,
            path,
        ]);
        assert_eq!(r.0, 101, "{lang}: {r:?}");
        assert!(r.2.contains(sub), "{lang}: {r:?}");
        assert!(!r.2.contains("vượt ngân sách ngữ nghĩa"), "{lang}: {r:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1225_cross_worker_write_lang() {
    let d = tmp_dir("cross-lang");
    let p = d.join("cross.vis");
    std::fs::write(
        &p,
        "var counter = 0\n\nasync fn tang():\n    counter = counter + 1\n\nfn main():\n    let t = spawn tang()\n    await t\n    print(counter)\n",
    )
    .expect("ghi");
    let path = p.to_str().unwrap();
    for extra in [&["--workers", "2"][..], &["--workers", "2", "--interp"][..]] {
        let mut a: Vec<&str> = vec!["run", "--no-cache", "--no-strict-caps"];
        a.extend_from_slice(extra);
        a.push(path);
        let vi = vis(&a);
        assert_eq!(vi.0, 101, "{extra:?}: {vi:?}");
        assert!(
            vi.2.contains("ghi chéo worker") && vi.2.contains("tang"),
            "{extra:?}: {vi:?}"
        );
        let mut b = a.clone();
        b.push("--lang");
        b.push("en");
        // --lang đứng sau tệp vẫn được run nhận diện theo cờ toàn lệnh.
        let en = vis(&b);
        assert_eq!(en.0, 101, "{extra:?}: {en:?}");
        assert!(en.2.contains("cross-worker write"), "{extra:?}: {en:?}");
        assert!(en.2.contains("tang"), "{extra:?}: {en:?}");
        assert!(!en.2.contains("ghi chéo worker"), "{extra:?}: {en:?}");
    }
    // Đường `final_join` (không await): pool-join dựng CrossWrite → VS0509 cả hai engine.
    let p2 = d.join("cross-noawait.vis");
    std::fs::write(
        &p2,
        "var counter = 0\n\nasync fn tang():\n    counter = counter + 1\n\nfn main():\n    let t = spawn tang()\n    print(1)\n",
    )
    .expect("ghi");
    let path2 = p2.to_str().unwrap();
    for extra in [&["--workers", "2"][..], &["--workers", "2", "--interp"][..]] {
        let mut a: Vec<&str> = vec!["run", "--no-cache", "--no-strict-caps"];
        a.extend_from_slice(extra);
        a.push(path2);
        let vi = vis(&a);
        assert_eq!(vi.0, 101, "noawait {extra:?}: {vi:?}");
        assert!(
            vi.2.contains("ghi chéo worker") && vi.2.contains("VS0509"),
            "noawait {extra:?}: {vi:?}"
        );
        let mut b = a.clone();
        b.push("--lang");
        b.push("en");
        let en = vis(&b);
        assert_eq!(en.0, 101, "noawait {extra:?}: {en:?}");
        assert!(
            en.2.contains("cross-worker write"),
            "noawait {extra:?}: {en:?}"
        );
        assert!(
            !en.2.contains("ghi chéo worker"),
            "noawait {extra:?}: {en:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1227_spawnfn_not_sendable_lang() {
    let d = tmp_dir("spawnfn-lang");
    let p = d.join("spawnfn.vis");
    std::fs::write(
        &p,
        "fn main():\n    let f = fn(x: int) -> int: x + 1\n    print(await spawn f(1))\n",
    )
    .expect("ghi");
    let path = p.to_str().unwrap();
    for extra in [&["--workers", "2"][..], &["--workers", "2", "--interp"][..]] {
        let mut a: Vec<&str> = vec!["run", "--no-cache", "--no-strict-caps"];
        a.extend_from_slice(extra);
        a.push(path);
        let vi = vis(&a);
        assert_eq!(vi.0, 101, "{extra:?}: {vi:?}");
        assert!(
            vi.2.contains("`spawn` closure không Sendable"),
            "{extra:?}: {vi:?}"
        );
        let mut b = a.clone();
        b.push("--lang");
        b.push("en");
        let en = vis(&b);
        assert_eq!(en.0, 101, "{extra:?}: {en:?}");
        assert!(
            en.2.contains("is not Sendable with `--workers > 1`"),
            "{extra:?}: {en:?}"
        );
        assert!(!en.2.contains("không Sendable"), "{extra:?}: {en:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1229_not_sendable_arg_va_snapshot_lang() {
    let d = tmp_dir("notsend-lang");
    let engines: [(&str, &[&str]); 2] = [
        ("vm", &["--workers", "2"][..]),
        ("interp", &["--workers", "2", "--interp"][..]),
    ];
    // Đối số spawn không Sendable (điểm trực tiếp ở luồng chính).
    let pa = d.join("arg.vis");
    std::fs::write(
        &pa,
        "async fn tang(s: stream[int]):\n    print(1)\n\nfn main():\n    let t = spawn tang(stream([1, 2]))\n    let _ = await t\n",
    )
    .expect("ghi");
    // Biến top-level không Sendable ⇒ snapshot trước khi tạo job.
    let ps = d.join("snap.vis");
    std::fs::write(
        &ps,
        "var s = stream([1, 2])\n\nasync fn tang():\n    print(1)\n\nfn main():\n    let t = spawn tang()\n    let _ = await t\n",
    )
    .expect("ghi");
    for (nhan, extra) in engines {
        for (path, en_sub, vi_sub) in [
            (
                pa.to_str().unwrap(),
                "argument is not Sendable",
                "đối số không Sendable: `stream` không Sendable (VS0508)",
            ),
            (
                ps.to_str().unwrap(),
                "is not Sendable",
                "snapshot worker lỗi",
            ),
        ] {
            let mut a: Vec<&str> = vec!["run", "--no-cache", "--no-strict-caps"];
            a.extend_from_slice(extra);
            a.push(path);
            let vi = vis(&a);
            assert_eq!(vi.0, 101, "{nhan} {path}: {vi:?}");
            assert!(
                vi.2.contains("VS0508") && vi.2.contains(vi_sub),
                "{nhan} vi: {vi:?}"
            );
            let mut b = a.clone();
            b.push("--lang");
            b.push("en");
            let en = vis(&b);
            assert_eq!(en.0, 101, "{nhan} {path}: {en:?}");
            assert!(
                en.2.contains(en_sub) && en.2.contains("a stream"),
                "{nhan} en: {en:?}"
            );
            assert!(
                !en.2.contains("không Sendable"),
                "{nhan} en còn Việt: {en:?}"
            );
            if path == ps.to_str().unwrap() {
                let snap_sub = if nhan == "vm" {
                    "snapshot global"
                } else {
                    "snapshot variable"
                };
                assert!(en.2.contains(snap_sub), "{nhan} snap en: {en:?}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1230_assert_failed_lang() {
    let d = tmp_dir("assert-lang");
    let p1 = d.join("a1.vis");
    std::fs::write(&p1, "fn main():\n    assert(false, \"boom\")\n").expect("ghi");
    let p2 = d.join("a2.vis");
    std::fs::write(&p2, "fn main():\n    assert_err(Ok(3))\n").expect("ghi");
    for (path, en_sub, vi_sub) in [
        (
            p1.to_str().unwrap(),
            "assertion failed",
            "assert thất bại: boom",
        ),
        (
            p2.to_str().unwrap(),
            "assert_err failed",
            "assert_err thất bại: nhận Ok(3)",
        ),
    ] {
        let vi = vis(&["run", "--no-cache", path]);
        assert_eq!(vi.0, 101, "{path}: {vi:?}");
        assert!(vi.2.contains(vi_sub), "vi {path}: {vi:?}");
        let en = vis(&["run", "--no-cache", "--lang", "en", path]);
        assert_eq!(en.0, 101, "{path}: {en:?}");
        assert!(en.2.contains(en_sub), "en {path}: {en:?}");
        assert!(!en.2.contains("thất bại"), "en còn Việt {path}: {en:?}");
        if path == p1.to_str().unwrap() {
            assert!(
                en.2.contains("boom"),
                "en giữ thông điệp người dùng: {en:?}"
            );
        } else {
            assert!(en.2.contains("Ok(3)"), "en nêu giá trị Ok: {en:?}");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1233_ket_qua_task_khong_sendable_lang() {
    let d = tmp_dir("result-notsend");
    let p = d.join("ret.vis");
    std::fs::write(
        &p,
        "async fn tang() -> stream[int]:\n    stream([1, 2])\n\nfn main():\n    let t = spawn tang()\n    let _ = await t\n    print(1)\n",
    )
    .expect("ghi");
    let path = p.to_str().unwrap();
    for (nhan, extra, vi_sub) in [
        (
            "vm",
            &["--workers", "2"][..],
            "kết quả task VM không Sendable (VS0508)",
        ),
        (
            "interp",
            &["--workers", "2", "--interp"][..],
            "kết quả task không Sendable (VS0508)",
        ),
    ] {
        let mut a: Vec<&str> = vec!["run", "--no-cache", "--no-strict-caps"];
        a.extend_from_slice(extra);
        a.push(path);
        let vi = vis(&a);
        assert_eq!(vi.0, 101, "{nhan}: {vi:?}");
        assert!(
            vi.2.contains("VS0506") && vi.2.contains(vi_sub) && vi.2.contains("`stream`"),
            "{nhan} vi: {vi:?}"
        );
        let mut b = a.clone();
        b.push("--lang");
        b.push("en");
        let en = vis(&b);
        assert_eq!(en.0, 101, "{nhan}: {en:?}");
        assert!(
            en.2.contains("VS0506"),
            "{nhan} en giữ mã ngoài VS0506: {en:?}"
        );
        assert!(
            en.2.contains("task result is not Sendable") && en.2.contains("a stream"),
            "{nhan} en: {en:?}"
        );
        assert!(
            !en.2.contains("error inside the task body"),
            "{nhan} en còn mẫu chung: {en:?}"
        );
        assert!(
            !en.2.contains("không Sendable"),
            "{nhan} en còn Việt: {en:?}"
        );
        let mut cj = a.clone();
        cj.push("--lang");
        cj.push("ja");
        let ja = vis(&cj);
        assert_eq!(ja.0, 101, "{nhan} ja: {ja:?}");
        assert!(
            ja.2.contains("タスク結果は送信できません") && ja.2.contains("ストリーム"),
            "{nhan} ja: {ja:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1236_assertdiff_lang_moi_ho() {
    let d = tmp_dir("assertdiff-lang");
    let cases: [(&str, &str, &str, &str); 5] = [
        (
            "list",
            "fn main():\n    assert_eq([1, 2, 3], [1, 2])\n",
            "left length 3 ≠ right length 2",
            "độ dài trái 3 ≠ phải 2",
        ),
        (
            "record-anon",
            "fn main():\n    assert_eq({a: 1}, {a: 1, b: 2})\n",
            "missing on the left",
            "thiếu ở trái",
        ),
        (
            "record",
            "type P:\n    x: int\n    y: int\n\nfn main():\n    assert_eq({x: 1, y: 2}, {x: 1, y: 3})\n",
            "left = 2, right = 3",
            "trái = 2, phải = 3",
        ),
        (
            "bytes",
            "fn main():\n    assert_eq(b\"ab\", b\"ac\")\n",
            "bytes differ from position 1",
            "bytes khác từ vị trí 1",
        ),
        (
            "ne",
            "fn main():\n    assert_ne([1, 2], [1, 2], \"khac\")\n",
            "assert_ne failed: khac: left == right = [1, 2]",
            "assert_ne thất bại: khac: trái == phải = [1, 2]",
        ),
    ];
    for (nhan, src, en_sub, vi_sub) in cases {
        let p = d.join(format!("{nhan}.vis"));
        std::fs::write(&p, src).expect("ghi");
        let path = p.to_str().unwrap();
        let vi = vis(&["run", "--no-cache", path]);
        assert_eq!(vi.0, 101, "{nhan} vi: {vi:?}");
        assert!(vi.2.contains(vi_sub), "{nhan} vi: {vi:?}");
        let en = vis(&["run", "--no-cache", "--lang", "en", path]);
        assert_eq!(en.0, 101, "{nhan} en: {en:?}");
        assert!(en.2.contains(en_sub), "{nhan} en: {en:?}");
        assert!(
            !en.2.contains("tại $") && !en.2.contains("thất bại") && !en.2.contains("trái"),
            "{nhan} en còn Việt: {en:?}"
        );
        // Parity hai engine: interp cho cùng stderr (payload dùng chung một hiện thực).
        let en_i = vis(&["run", "--no-cache", "--interp", "--lang", "en", path]);
        assert_eq!(en_i, en, "{nhan} interp≠VM en");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1262** — dạng `--lang=<mã>` được chấp nhận đồng nhất ở check/run/doc/bundle/test/bench.
#[test]
fn st1262_lang_dang_bang_gia_tri() {
    let d = tmp_dir("lang-eq");
    let bad = d.join("bad.vis");
    std::fs::write(&bad, "fn a(\n").expect("ghi bad");
    let bp = bad.to_str().unwrap();
    for args in [
        vec!["check", "--lang=en", bp],
        vec!["run", "--lang=en", bp],
        vec!["doc", "--lang=en", bp],
        vec!["bundle", "--lang=en", bp],
    ] {
        let (c, o, e) = vis(&args);
        assert_ne!(c, 0, "{args:?}: {o}{e}");
        let all = format!("{o}{e}");
        assert!(
            !all.contains("mong định danh")
                && !all.contains("không parse được")
                && !all.contains("không đóng gói"),
            "{args:?} còn tiếng Việt: {all}"
        );
    }
    let ok_t = d.join("t.vis");
    std::fs::write(&ok_t, "test fn ok():\n    assert 1 == 1\n").expect("ghi test");
    let (c, o, e) = vis(&[
        "test",
        "--no-strict-caps",
        "--lang=en",
        ok_t.to_str().unwrap(),
    ]);
    assert_eq!(c, 0, "--lang=en test: {o}{e}");
    let ok_b = d.join("b.vis");
    std::fs::write(&ok_b, "bench fn ok():\n    let x = 1 + 1\n    print(x)\n").expect("ghi bench");
    let (c, o, e) = vis(&[
        "bench",
        "--no-strict-caps",
        "--lang=en",
        "--warmup",
        "0",
        "--iters",
        "1",
        "--samples",
        "1",
        ok_b.to_str().unwrap(),
    ]);
    assert_eq!(c, 0, "--lang=en bench: {o}{e}");
    for args in [
        vec!["check", "--lang=", bp],
        vec!["run", "--lang=", bp],
        vec!["doc", "--lang=", bp],
        vec!["bundle", "--lang=", bp],
        vec!["test", "--lang=", ok_t.to_str().unwrap()],
        vec!["bench", "--lang=", ok_b.to_str().unwrap()],
    ] {
        let (c, _o, e) = vis(&args);
        assert_eq!(c, 2, "{args:?}: {e}");
        assert!(e.contains("--lang"), "{args:?}: {e}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
