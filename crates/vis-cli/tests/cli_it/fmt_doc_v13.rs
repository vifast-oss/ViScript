// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-401c** (Sóng 91, Track v1.3, ADR-009) — E2E cho `vis fmt --normalize-space` và `vis doc`.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

fn tmp_dir(tag: &str) -> PathBuf {
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-fmtdoc-v13-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn vis_env(cwd: &PathBuf, args: &[&str], envs: &[(&str, &str)]) -> (i32, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_vis"));
    cmd.current_dir(cwd).env_remove("VIS_LANG").args(args);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let o = cmd.output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn vis(cwd: &PathBuf, args: &[&str]) -> (i32, String, String) {
    vis_env(cwd, args, &[])
}

fn vis_stdin(cwd: &PathBuf, args: &[&str], stdin: &str) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .env_remove("VIS_LANG")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn vis");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let o = child.wait_with_output().expect("wait");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn fmt_mac_dinh_giu_nguyen_khoang_trang_trong_dong() {
    let d = tmp_dir("def");
    let f = d.join("a.vis");
    let src = "let x  =  1\n";
    std::fs::write(&f, src).unwrap();
    let (c, o, e) = vis(&d, &["fmt", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, src, "mặc định phải giữ byte-identical");
}

/// **ST-783** — `--normalize-space` không được tách gán ghép `+=`/`-=`/… (hai token dính).
#[test]
fn fmt_normalize_space_giu_gan_ghep() {
    let d = tmp_dir("aug");
    let src = "fn f():\n    var a = 1\n    a += 2\n    var b = 1\n    b -= 1\n    var c = 1\n    c *= 3\n    var d = 8.0\n    d /= 2.0\n    var e = 4\n    e //= 2\n    var g = 5\n    g %= 2\n    print(a + b + c + e + g)\n";
    let (c, o, e) = vis_stdin(&d, &["fmt", "--stdin", "--normalize-space"], src);
    assert_eq!(c, 0, "stderr: {e}");
    for op in ["+=", "-=", "*=", "/=", "//=", "%="] {
        assert!(o.contains(op), "mất `{op}` trong:\n{o}");
    }
    let f = d.join("b.vis");
    std::fs::write(&f, &o).unwrap();
    let (c2, o2, e2) = vis(&d, &["check", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c2, 0, "bản đã fmt phải check xanh:\n{o2}{e2}");
}

#[test]
fn fmt_normalize_space_bieu_thuc_va_idempotent() {
    let d = tmp_dir("norm");
    let f = d.join("a.vis");
    let src = "fn  f( a :  int , b : int ) -> int:\n    let  x  =  1 + 2\n    print( \"a   =   b\" )  # c  =  d\n\n\n\n    x\n";
    std::fs::write(&f, src).unwrap();
    let (c, o, e) = vis(&d, &["fmt", "--normalize-space", f.to_str().unwrap()]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("fn f(a: int, b: int) -> int:"), "chữ ký: {o}");
    assert!(o.contains("let x = 1 + 2"), "biểu thức: {o}");
    assert!(o.contains("\"a   =   b\""), "chuỗi phải giữ nguyên: {o}");
    assert!(o.contains("# c  =  d"), "comment phải giữ nguyên: {o}");
    assert!(!o.contains("\n\n\n"), "không được quá 1 dòng trống: {o}");
    // idempotent qua --stdin
    let (c2, o2, e2) = vis_stdin(&d, &["fmt", "--stdin", "--normalize-space"], &o);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert_eq!(o2, o, "idempotent");
    // --check
    std::fs::write(&f, &o).unwrap();
    let (c3, _o3, _e3) = vis(
        &d,
        &["fmt", "--check", "--normalize-space", f.to_str().unwrap()],
    );
    assert_eq!(c3, 0, "đã chuẩn thì check pass");
    let bad = "let  x=1\n";
    std::fs::write(&f, bad).unwrap();
    let (c4, _o4, _e4) = vis(
        &d,
        &["fmt", "--check", "--normalize-space", f.to_str().unwrap()],
    );
    assert_eq!(c4, 1, "chưa chuẩn thì check exit 1");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn fmt_normalize_space_khong_pha_generic_va_so_am() {
    let d = tmp_dir("safe");
    let f = d.join("a.vis");
    let src = "fn f(a: list[int], b: Result[int, Error]) -> int:\n    let x = -1\n    let r = 0..10\n    f(x)\n    a.b\n    x?\n    0\n";
    std::fs::write(&f, src).unwrap();
    let (c, o, e) = vis(&d, &["fmt", "--normalize-space", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, src, "không được phá cú pháp/token nhạy cảm");
}

#[test]
fn doc_thu_muc_md_va_json_lien_ket_use() {
    let d = tmp_dir("docdir");
    std::fs::write(
        d.join("util.vis"),
        "## Tiện ích\npub fn cong(a: int, b: int) -> int:\n    a + b\n\nfn noi_bo() -> int:\n    1\n",
    )
    .unwrap();
    std::fs::write(
        d.join("main.vis"),
        "use ./util\n\n## Lệnh chạy\ncmd run():\n    print(cong(1, 2))\n",
    )
    .unwrap();
    let (c, o, e) = vis(&d, &["doc", d.to_str().unwrap()]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("## Mục lục"), "thiếu mục lục: {o}");
    assert!(
        o.contains("./util") || o.contains("util.vis"),
        "thiếu liên kết util: {o}"
    );
    assert!(o.contains("cmd run"), "thiếu cmd: {o}");
    let (c2, o2, e2) = vis(&d, &["doc", d.to_str().unwrap(), "--format", "json"]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert!(o2.contains("\"files\""), "json thiếu files: {o2}");
    assert!(o2.contains("\"uses\""), "json thiếu uses: {o2}");
    assert!(o2.contains("./util"), "json thiếu use ./util: {o2}");
}

#[test]
fn doc_public_only_an_ham_noi_bo() {
    let d = tmp_dir("docpub");
    let f = d.join("a.vis");
    std::fs::write(
        &f,
        "## Tiện ích\npub fn cong(a: int, b: int) -> int:\n    a + b\n\nfn noi_bo() -> int:\n    1\n\n## Lệnh\ncmd run():\n    print(1)\n",
    )
    .unwrap();
    let (c, o, e) = vis(&d, &["doc", f.to_str().unwrap(), "--public-only"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("pub fn cong"), "thiếu pub fn: {o}");
    assert!(o.contains("cmd run"), "thiếu cmd: {o}");
    assert!(!o.contains("noi_bo"), "lộ hàm nội bộ: {o}");
    // thư mục
    let (c2, o2, e2) = vis(&d, &["doc", d.to_str().unwrap(), "--public-only"]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert!(o2.contains("pub fn cong"), "dir thiếu pub fn: {o2}");
    assert!(!o2.contains("noi_bo"), "dir lộ hàm nội bộ: {o2}");
}

#[test]
fn doc_thu_muc_loi_cu_phap_exit_2() {
    let d = tmp_dir("docerr");
    std::fs::write(d.join("ok.vis"), "pub fn a() -> int:\n    1\n").unwrap();
    std::fs::write(d.join("bad.vis"), "fn a(\n").unwrap();
    let (c, _o, e) = vis(&d, &["doc", d.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 2, "phải exit 2 khi có lỗi cú pháp: {e}");
}

#[test]
fn doc_cmd_khong_nuot_than_lenh() {
    let d = tmp_dir("doccmd");
    let f = d.join("a.vis");
    std::fs::write(
        &f,
        "cmd build(--release: bool = false):\n    print(\"hello\")\n",
    )
    .unwrap();
    let (c, o, e) = vis(&d, &["doc", f.to_str().unwrap(), "--public-only"]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(
        o.contains("cmd build(--release: bool = false):"),
        "thiếu chữ ký cmd: {o}"
    );
    assert!(
        !o.contains("print(\"hello\")"),
        "không được nuốt thân lệnh: {o}"
    );
}

/// **ST-735a (VD-769)** — `vis doc --format html`: escape HTML, mục lục + liên kết `use ./`.
#[test]
fn doc_html_escape_va_lien_ket_noi_bo() {
    let d = tmp_dir("dochtml");
    std::fs::write(
        d.join("util.vis"),
        "## Tiện ích <&>\npub fn cong(a: int) -> int:\n    a\n",
    )
    .unwrap();
    std::fs::write(
        d.join("main.vis"),
        "use ./util\n\n## Chạy\ncmd run():\n    print(1)\n",
    )
    .unwrap();
    let (c, o, e) = vis(&d, &["doc", d.to_str().unwrap(), "--format", "html"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.starts_with("<!doctype html>"), "thiếu doctype: {o}");
    assert!(o.contains("<meta charset=\"utf-8\">"), "thiếu charset: {o}");
    assert!(o.contains("href=\"#util-vis\""), "thiếu liên kết util: {o}");
    assert!(o.contains("Tiện ích &lt;&amp;&gt;"), "escape sai: {o}");
    assert!(
        o.contains("pub fn cong(a: int) -&gt; int:"),
        "escape chữ ký sai: {o}"
    );
    assert!(!o.contains("<script"), "không được chèn script: {o}");
    let f = d.join("util.vis");
    let (c2, o2, e2) = vis(
        &d,
        &[
            "doc",
            f.to_str().unwrap(),
            "--format",
            "html",
            "--public-only",
        ],
    );
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert!(o2.contains("pub fn cong"), "thiếu item: {o2}");
    assert!(!o2.contains("noi_bo"), "public-only lộ hàm nội bộ: {o2}");
}

/// **ST-736a (VD-770)** — `vis doc --format html --out <dir>`: bộ trang tĩnh + index + ghi đè.
#[test]
fn doc_html_out_ghi_bo_trang_tinh() {
    let d = tmp_dir("docout");
    std::fs::write(
        d.join("util.vis"),
        "## Tiện ích <&>\npub fn cong(a: int) -> int:\n    a\n",
    )
    .unwrap();
    std::fs::write(
        d.join("main.vis"),
        "use ./util\n\n## Chạy\ncmd run():\n    print(1)\n",
    )
    .unwrap();
    let out = d.join("site");
    let (c, o, e) = vis(
        &d,
        &[
            "doc",
            d.to_str().unwrap(),
            "--format",
            "html",
            "--out",
            out.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("đã ghi"), "thiếu thông báo: {o}");
    let index = std::fs::read_to_string(out.join("index.html")).expect("index.html");
    assert!(index.contains("href=\"main-vis.html\""), "index: {index}");
    assert!(index.contains("href=\"util-vis.html\""), "index: {index}");
    let util = std::fs::read_to_string(out.join("util-vis.html")).expect("util-vis.html");
    assert!(util.contains("Tiện ích &lt;&amp;&gt;"), "escape: {util}");
    assert!(
        util.contains("href=\"index.html\""),
        "thiếu quay lại mục lục: {util}"
    );
    // chạy lại phải ghi đè, không lỗi
    let (c2, _o2, e2) = vis(
        &d,
        &[
            "doc",
            d.to_str().unwrap(),
            "--format",
            "html",
            "--out",
            out.to_str().unwrap(),
        ],
    );
    assert_eq!(c2, 0, "ghi đè: {e2}");
    // --out chỉ đi với html
    let (c3, _o3, e3) = vis(
        &d,
        &[
            "doc",
            d.to_str().unwrap(),
            "--format",
            "json",
            "--out",
            out.to_str().unwrap(),
        ],
    );
    // tệp đơn: ghi index.html
    let f = d.join("util.vis");
    let out1 = d.join("site1");
    let (c4, _o4, e4) = vis(
        &d,
        &[
            "doc",
            f.to_str().unwrap(),
            "--format",
            "html",
            "--out",
            out1.to_str().unwrap(),
        ],
    );
    let co_index = out1.join("index.html").is_file();
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c3, 2, "json + --out phải exit 2");
    assert!(e3.contains("--out"), "stderr: {e3}");
    assert_eq!(c4, 0, "tệp đơn: {e4}");
    assert!(co_index, "tệp đơn phải ghi index.html");
}

/// **ST-737a (VD-771)** — `vis doc --std`: tra cứu 461 hàm từ `FUNCS` (md/json/html/out).
#[test]
fn doc_std_md_json_html_va_out() {
    let d = tmp_dir("docstd");
    let (c, o, e) = vis(&d, &["doc", "--std"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("# API std ViScript"), "thiếu tiêu đề: {o}");
    assert!(o.contains("## std/str"), "thiếu module: {o}");
    assert!(o.contains("### str.trim(str) -> str"), "thiếu chữ ký: {o}");
    let (c2, o2, e2) = vis(&d, &["doc", "--std", "--format", "json"]);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert!(o2.contains("\"modules\""), "json thiếu modules: {o2}");
    assert!(
        o2.contains("\"name\":\"str.trim\""),
        "json thiếu str.trim: {o2}"
    );
    let (c3, o3, e3) = vis(&d, &["doc", "--std", "--format", "html"]);
    assert_eq!(c3, 0, "stderr: {e3}");
    assert!(
        o3.starts_with("<!doctype html>"),
        "html thiếu doctype: {o3}"
    );
    assert!(o3.contains("str.trim(str) -&gt; str"), "html escape: {o3}");
    let out = d.join("api");
    let (c4, o4, e4) = vis(
        &d,
        &[
            "doc",
            "--std",
            "--format",
            "html",
            "--out",
            out.to_str().unwrap(),
        ],
    );
    assert_eq!(c4, 0, "stderr: {e4}");
    assert!(o4.contains("đã ghi"), "thiếu thông báo: {o4}");
    let index = std::fs::read_to_string(out.join("index.html")).expect("index.html");
    assert!(index.contains("str.trim"), "index thiếu str.trim: {index}");
    let (c5, _o5, e5) = vis(&d, &["doc", "--std", "x.vis"]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c5, 2, "`--std` + path phải exit 2");
    assert!(e5.contains("--std"), "stderr: {e5}");
}

/// **ST-1245** — `vis doc --std` là generator một nguồn (`FUNCS`/`API-STD`) xuất 5 ngôn ngữ:
/// tiêu đề md/html theo `--lang`/`VIS_LANG`, đủ 461 chữ ký mọi ngôn ngữ, JSON trung lập và
/// giống nhau qua 5 ngôn ngữ (chỉ đổi nhãn trình bày, không đổi dữ liệu ký).
#[test]
fn st1245_doc_std_generator_5_ngu_mot_nguon() {
    let d = tmp_dir("docstd5");
    let api = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../agent/API-STD.txt"),
    )
    .expect("API-STD.txt");
    let sigs: Vec<String> = api
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (name, sig) = l.split_once('\t').expect("dòng API-STD có TAB");
            format!("{name}{sig}")
        })
        .collect();
    assert_eq!(sigs.len(), 469, "API-STD phải có 469 hàm (ST-1373)");

    let nhan = [
        ("vi", "API std ViScript", "Tổng: 469 hàm / 31 module"),
        (
            "en",
            "ViScript std API",
            "Total: 469 functions / 31 modules",
        ),
        (
            "ja",
            "ViScript 標準ライブラリ API",
            "合計: 469 関数 / 31 モジュール",
        ),
        ("zh", "ViScript 标准库 API", "共 469 个函数 / 31 个模块"),
        (
            "ko",
            "ViScript 표준 라이브러리 API",
            "총 469개 함수 / 31개 모듈",
        ),
    ];
    let mut json_chuan: Option<String> = None;
    for (lang, tieu_de, mo_ta) in nhan {
        let (c, o, e) = vis(&d, &["doc", "--std", "--lang", lang]);
        assert_eq!(c, 0, "{lang} md stderr: {e}");
        assert!(
            o.contains(&format!("# {tieu_de}")),
            "{lang} thiếu tiêu đề: {o}"
        );
        assert!(o.contains(mo_ta), "{lang} thiếu mô tả `{mo_ta}`: {o}");
        assert_eq!(o.matches("\n### ").count(), 469, "{lang} thiếu chữ ký md");
        for sig in &sigs {
            assert!(
                o.contains(&format!("### {sig}\n")),
                "{lang} md thiếu chữ ký `{sig}`"
            );
        }

        let (c, o, e) = vis(&d, &["doc", "--std", "--lang", lang, "--format", "html"]);
        assert_eq!(c, 0, "{lang} html stderr: {e}");
        assert!(
            o.contains(&format!("<html lang=\"{lang}\">")),
            "{lang} thiếu lang HTML"
        );
        assert!(
            o.contains(&format!("<h1>{tieu_de}</h1>")),
            "{lang} thiếu h1 HTML: {o}"
        );
        assert_eq!(
            o.matches("<h3><code>").count(),
            469,
            "{lang} thiếu chữ ký HTML"
        );

        let (c, o, e) = vis(&d, &["doc", "--std", "--lang", lang, "--format", "json"]);
        assert_eq!(c, 0, "{lang} json stderr: {e}");
        assert!(o.contains("\"total\":469"), "{lang} json thiếu total: {o}");
        assert!(
            o.contains("\"module_count\":31"),
            "{lang} json thiếu module_count: {o}"
        );
        match &json_chuan {
            None => json_chuan = Some(o),
            Some(dau) => assert_eq!(dau, &o, "{lang} json phải giống nhau (trung lập ngôn ngữ)"),
        }
    }

    // VIS_LANG là mặc định cho --std; --lang thắng env.
    let (c, o, e) = vis_env(&d, &["doc", "--std"], &[("VIS_LANG", "ja")]);
    assert_eq!(c, 0, "VIS_LANG stderr: {e}");
    assert!(
        o.contains("# ViScript 標準ライブラリ API"),
        "VIS_LANG ja: {o}"
    );
    let (c, o, e) = vis_env(&d, &["doc", "--std", "--lang", "en"], &[("VIS_LANG", "ja")]);
    assert_eq!(c, 0, "--lang thắng env stderr: {e}");
    assert!(
        o.contains("# ViScript std API"),
        "--lang phải thắng VIS_LANG: {o}"
    );

    let (c, _o, e) = vis(&d, &["doc", "--std", "--lang", "fr"]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 2, "ngôn ngữ lạ phải exit 2");
    assert!(e.contains("vi|en|ja|zh|ko"), "stderr: {e}");
}

/// **ST-740a (VD-774)** — `vis doc --std --module <tên>`: lọc một module, từ chối tên lạ/cặp sai.
#[test]
fn doc_std_module_loc_va_tu_choi() {
    let d = tmp_dir("docstdmod");
    let (c, o, e) = vis(&d, &["doc", "--std", "--module", "http"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("## std/http"), "thiếu std/http: {o}");
    assert!(o.contains("http.serve"), "thiếu http.serve: {o}");
    assert!(!o.contains("## std/str"), "không được lẫn module khác: {o}");
    let (c2, _o2, e2) = vis(&d, &["doc", "--std", "--module", "khong_co"]);
    assert_eq!(c2, 2, "module lạ phải exit 2");
    assert!(e2.contains("không có module"), "stderr: {e2}");
    let (c3, _o3, e3) = vis(&d, &["doc", "x.vis", "--module", "http"]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c3, 2, "`--module` không có `--std` phải exit 2");
    assert!(e3.contains("--std"), "stderr: {e3}");
}

/// **ST-802** — `fmt` không phá nội suy có chuỗi lồng/escape lồng: byte-identical, idempotent,
/// bản in ra vẫn `check` xanh (khoá ST-786/795/797 ở tầng định dạng).
#[test]
fn fmt_giu_noi_suy_chuoi_long_va_escape_long() {
    let d = tmp_dir("interp");
    let src = r#"fn f(s: str) -> str:
    s + "!"

fn main():
    print("a:{f("x}y")}")
    print("b:{f(\"x}y\")}")
    print("c:{f(\"a\\\"b\")}")
    print("d:{if true: \"y\" else: \"n\"}")
    print("e:{3.14159:.2}")
"#;
    let (c, o, e) = vis_stdin(&d, &["fmt", "--stdin"], src);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, src, "fmt mặc định phải byte-identical");
    let (c2, o2, e2) = vis_stdin(&d, &["fmt", "--stdin"], &o);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert_eq!(o2, o, "idempotent");
    let f = d.join("interp.vis");
    std::fs::write(&f, &o2).unwrap();
    let (c3, o3, e3) = vis(&d, &["check", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c3, 0, "bản đã fmt phải check xanh:\n{o3}{e3}");
}

/// **ST-1048** — `vis doc --out` từ chối ghi xuyên symlink đích, nạn nhân nguyên vẹn.
#[cfg(unix)]
#[test]
fn doc_out_tu_choi_symlink_dich() {
    let d = tmp_dir("doclink");
    let out = d.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let victim = d.join("victim.txt");
    std::fs::write(&victim, "VICTIM-ORIGINAL").unwrap();
    std::os::unix::fs::symlink(&victim, out.join("index.html")).unwrap();
    let (c, _o, e) = vis(&d, &["doc", "--std", "--format", "html", "--out", "out"]);
    assert_eq!(c, 2, "phải lỗi exit 2, stderr: {e}");
    assert!(e.contains("symlink"), "stderr phải nêu symlink: {e}");
    assert_eq!(
        std::fs::read_to_string(&victim).unwrap(),
        "VICTIM-ORIGINAL",
        "nạn nhân không được ghi đè"
    );
    assert!(
        std::fs::symlink_metadata(out.join("index.html"))
            .unwrap()
            .file_type()
            .is_symlink(),
        "symlink giữ nguyên"
    );
    let _ = std::fs::remove_dir_all(&d);
}

// ---------------------------------------------------------------------------
// **ST-1218** — `vis doc --lang` cho chẩn đoán parse; khung HTML vẫn tiếng Việt.
// ---------------------------------------------------------------------------

#[test]
fn st1218_doc_lang_chan_doan_parse_va_du_an() {
    let d = tmp_dir("doclang");
    std::fs::write(d.join("bad.vis"), "fn a(\n").unwrap();
    let (c, _o, e) = vis(&d, &["doc", "bad.vis", "--lang", "en"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("syntax error"), "--lang en: {e}");
    assert!(!e.contains("lỗi cú pháp"), "--lang en: {e}");
    assert!(!e.contains("không parse được"), "footer Anh: {e}");
    // Mặc định Vi byte-identical (câu parser gốc tiếng Việt).
    let (c, _o, e) = vis(&d, &["doc", "bad.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(
        e.contains("mong định danh") && !e.contains("syntax error"),
        "{e}"
    );
    let (c, _o, e) = vis_env(&d, &["doc", "bad.vis"], &[("VIS_LANG", "en")]);
    assert_eq!(c, 2, "{e}");
    assert!(
        e.contains("syntax error") && !e.contains("lỗi cú pháp"),
        "{e}"
    );
    let (c, _o, e) = vis(&d, &["doc", "bad.vis", "--lang", "xx"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("--lang") && e.contains("vi|en|ja|zh|ko"), "{e}");

    // Không truyền path trong dự án có vis.toml: `--lang en` không bị coi là path.
    let d2 = tmp_dir("doclang-toml");
    std::fs::write(
        d2.join("vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[diagnostics]\nlang = \"en\"\n",
    )
    .unwrap();
    std::fs::write(d2.join("ok.vis"), "pub fn a() -> int:\n    1\n").unwrap();
    let (c, o, e) = vis(&d2, &["doc", "--lang", "en", "--format", "json"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("ok.vis"), "{o}");
    // Cùng dự án với tệp lỗi: vis.toml en được áp khi không có CLI/env.
    std::fs::write(d2.join("bad.vis"), "fn a(\n").unwrap();
    let (c, _o, e) = vis(&d2, &["doc", "bad.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("syntax error"), "vis.toml en: {e}");
    let (c, _o, e) = vis(&d2, &["doc", "bad.vis", "--lang", "vi"]);
    assert_eq!(c, 2, "{e}");
    assert!(
        e.contains("mong định danh") && !e.contains("syntax error"),
        "CLI vi thắng toml: {e}"
    );
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::remove_dir_all(&d2);
}

// ---------------------------------------------------------------------------
// **ST-1220** — `vis fmt --lang` / `VIS_LANG` / `[diagnostics] lang`.
// ---------------------------------------------------------------------------

#[test]
fn st1220_fmt_lang_file_stdin_json_va_toml() {
    let d = tmp_dir("fmtlang");
    std::fs::write(d.join("bad.vis"), "fn a(\n").unwrap();
    // Mặc định Vi giữ nguyên văn parser.
    let (c, _o, e) = vis(&d, &["fmt", "bad.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0201"), "{e}");
    let (c, _o, e) = vis(&d, &["fmt", "--lang", "en", "bad.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("syntax error"), "--lang en: {e}");
    assert!(!e.contains("mong định danh"), "--lang en: {e}");
    let (c, _o, e) = vis_env(&d, &["fmt", "bad.vis"], &[("VIS_LANG", "en")]);
    assert_eq!(c, 2, "{e}");
    assert!(
        e.contains("syntax error") && !e.contains("mong định danh"),
        "{e}"
    );
    let (c, _o, e) = vis(&d, &["fmt", "--lang", "xx", "bad.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("--lang") && e.contains("vi|en|ja|zh|ko"), "{e}");
    // JSON dùng cùng câu đã dịch.
    let (c, o, _e) = vis(&d, &["fmt", "--check", "--json", "--lang", "en", "bad.vis"]);
    assert_eq!(c, 2, "{o}");
    assert!(o.contains("syntax error"), "{o}");
    assert!(!o.contains("mong định danh"), "{o}");
    // stdin: --lang en dịch, --lang=xx exit 2.
    let (c, _o, e) = vis_stdin(&d, &["fmt", "--stdin", "--lang", "en"], "fn a(\n");
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("syntax error"), "stdin en: {e}");
    let (c, _o, e) = vis_stdin(&d, &["fmt", "--stdin", "--lang=xx"], "fn a():\n    1\n");
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("--lang"), "{e}");
    // --stat: dòng đếm stdout giữ nguyên tiếng Việt (định dạng máy VD-270), chi tiết stderr dịch.
    let (c, o, e) = vis(&d, &["fmt", "--check", "--stat", "--lang", "en", "bad.vis"]);
    assert_eq!(c, 2, "{o}{e}");
    assert!(o.contains("fmt-check:"), "{o}");
    assert!(e.contains("syntax error"), "stat stderr en: {e}");
    let (c, _o, e) = vis(&d, &["fmt", "--check", "--list", "--lang", "en", "bad.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("syntax error"), "list stderr en: {e}");
    // vis.toml lang=en; CLI --lang vi thắng.
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[diagnostics]\nlang = \"en\"\n",
    )
    .unwrap();
    let (c, _o, e) = vis(&d, &["fmt", "bad.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("syntax error"), "toml en: {e}");
    let (c, _o, e) = vis(&d, &["fmt", "--lang", "vi", "bad.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("mong định danh"), "CLI vi thắng: {e}");
    // Không path trong dự án: `--lang en` được nhận giá trị, không bị coi là tệp.
    std::fs::write(d.join("ok.vis"), "pub fn a() -> int:\n    1\n").unwrap();
    let (c, o, e) = vis(&d, &["fmt", "--check", "--lang", "en"]);
    assert_eq!(c, 2, "stderr: {e}");
    assert!(e.contains("syntax error"), "dịch khi không path: {e}");
    assert!(!o.contains("không đọc được"), "{o}{e}");
    assert!(
        !e.contains("không đọc được: en") && !e.contains("/en:"),
        "không coi `en` là tệp: {e}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1294** — `vis fmt --lang` dùng catalog `MsgId` 5 ngữ (có chi tiết + tham số),
/// không chỉ còn fallback câu ngắn của mã; mặc định `vi` giữ nguyên văn theo catalog.
#[test]
fn st1294_fmt_lang_catalog_du_nam_ngu_va_vi_byte_identical() {
    let d = tmp_dir("fmtcat");
    std::fs::write(d.join("bad.vis"), "fn a(1):\n    1\n").unwrap();
    // Mặc định `vi`: câu catalog đầy đủ kèm token gặp (`1`), byte-identical với trước.
    let (c, _o, e) = vis(&d, &["fmt", "bad.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("mong định danh, thật `1`"), "{e}");
    assert!(e.contains("VS0201"), "{e}");
    let (c, _o, e_vi) = vis(&d, &["fmt", "--lang", "vi", "bad.vis"]);
    assert_eq!(c, 2, "{e_vi}");
    assert_eq!(e, e_vi, "mặc định vi phải trùng --lang vi");
    // Bốn ngữ còn lại: câu catalog chi tiết (không rơi về câu ngắn "syntax error...").
    let cases = [
        ("en", "syntax error: expected an identifier, found `1`"),
        ("ja", "構文エラー: 識別子を期待しましたが `1` でした"),
        ("zh", "语法错误：期望标识符，实际为 `1`"),
        ("ko", "구문 오류: 식별자 예상, 발견: `1`"),
    ];
    for (lang, mong) in cases {
        let (c, _o, e) = vis(&d, &["fmt", "--lang", lang, "bad.vis"]);
        assert_eq!(c, 2, "[{lang}] {e}");
        assert!(e.contains(mong), "[{lang}] thiếu câu catalog chi tiết: {e}");
        assert!(
            !e.contains("mong định danh"),
            "[{lang}] còn tiếng Việt: {e}"
        );
        // `--json` dùng đúng câu đã dịch theo catalog.
        let (c, o, _e) = vis(&d, &["fmt", "--check", "--json", "--lang", lang, "bad.vis"]);
        assert_eq!(c, 2, "[{lang}] {o}");
        assert!(o.contains(mong), "[{lang}] json thiếu câu catalog: {o}");
    }
    // `--stdin` cũng đi cùng đường `cau_loi_fmt`.
    let (c, _o, e) = vis_stdin(&d, &["fmt", "--stdin", "--lang", "en"], "fn a(1):\n    1\n");
    assert_eq!(c, 2, "{e}");
    assert!(
        e.contains("syntax error: expected an identifier, found `1`"),
        "stdin en: {e}"
    );
    // Chẩn đoán từ vựng không có mẫu catalog vẫn ra câu ngắn đủ 5 ngữ (không rơi tiếng Việt).
    for (lang, mong) in [
        ("en", "unterminated string"),
        ("ja", "文字列が閉じられていません"),
        ("zh", "字符串未终止"),
        ("ko", "닫히지 않은 문자열"),
    ] {
        let (c, _o, e) = vis_stdin(&d, &["fmt", "--stdin", "--lang", lang], "let s = \"abc\n");
        assert_eq!(c, 2, "[{lang}] {e}");
        assert!(e.contains(mong), "[{lang}] {e}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1238** — lỗi đọc tệp của `fmt` dịch qua `IoReadError` khi `--lang en`.
#[test]
fn st1238_fmt_doc_loi_lang() {
    let d = tmp_dir("fmtdocloi");
    let (c, _o, e) = vis(&d, &["fmt", "khong-co.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("không đọc được"), "Vi mặc định: {e}");
    let (c, _o, e) = vis(&d, &["fmt", "--lang", "en", "khong-co.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("cannot read file"), "en: {e}");
    assert!(!e.contains("không đọc được"), "en còn Việt: {e}");
    let (c, o, _e) = vis(
        &d,
        &["fmt", "--check", "--json", "--lang", "en", "khong-co.vis"],
    );
    assert_eq!(c, 2, "{o}");
    assert!(o.contains("cannot read file"), "json en: {o}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1308 (VD-953)** — `vis doc --std --search <từ khoá>`: lọc theo tên đầy đủ hoặc chữ ký
/// (không phân biệt hoa/thường), kết hợp được `--module`, giữ md/json/html và tổng đã lọc;
/// không khớp ⇒ cấu trúc rỗng hợp lệ exit 0; thiếu `--std`/từ khoá rỗng ⇒ exit 2.
#[test]
fn st1308_doc_std_search_loc_ten_chu_ky_va_dinh_dang() {
    let d = tmp_dir("docstdsearch");
    let (c, o, e) = vis(&d, &["doc", "--std", "--search", "path.join"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("Tổng: 2 hàm / 1 module"), "tổng lọc: {o}");
    assert!(
        o.contains("### path.join(str | path, str | path) -> str"),
        "{o}"
    );
    assert!(
        o.contains("### path.join_all(list[str | path]) -> str"),
        "{o}"
    );
    assert!(!o.contains("str.trim"), "lọt hàm khác: {o}");
    assert!(!o.contains("## std/fs"), "lọt module khác: {o}");

    let (c2, o2, e2) = vis(&d, &["doc", "--std", "--search", "JSON.ENCODE"]);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert!(o2.contains("json.encode"), "thiếu json.encode: {o2}");
    assert!(
        o2.contains("json.encode_pretty"),
        "thiếu json.encode_pretty: {o2}"
    );
    assert!(!o2.contains("json.decode"), "lọt json.decode: {o2}");

    let (c3, o3, e3) = vis(&d, &["doc", "--std", "--search", "str | path"]);
    assert_eq!(c3, 0, "stderr: {e3}");
    assert!(o3.contains("## std/path"), "thiếu std/path: {o3}");
    assert!(o3.contains("## std/fs"), "thiếu std/fs: {o3}");
    assert!(
        o3.contains("## std/sqlite"),
        "thiếu std/sqlite (ST-1306): {o3}"
    );
    assert!(o3.contains("csv.stream"), "thiếu csv.stream: {o3}");
    assert!(!o3.contains("str.trim"), "lọt str.trim: {o3}");

    let (c4, o4, e4) = vis(
        &d,
        &["doc", "--std", "--module", "path", "--search", "BASENAME"],
    );
    assert_eq!(c4, 0, "stderr: {e4}");
    assert!(o4.contains("path.basename"), "thiếu path.basename: {o4}");
    assert!(!o4.contains("path.join"), "lọt path.join: {o4}");

    let (c5, o5, e5) = vis(
        &d,
        &["doc", "--std", "--format", "json", "--search", "path.join"],
    );
    assert_eq!(c5, 0, "stderr: {e5}");
    assert!(o5.contains(r#""total":2,"module_count":1"#), "{o5}");
    assert!(o5.contains(r#""name":"path.join""#), "{o5}");
    assert!(!o5.contains("str.trim"), "lọt json: {o5}");

    let (c6, o6, e6) = vis(
        &d,
        &[
            "doc",
            "--std",
            "--format",
            "json",
            "--search",
            "zzzz-khong-co",
        ],
    );
    assert_eq!(c6, 0, "stderr: {e6}");
    assert_eq!(o6.trim(), r#"{"total":0,"module_count":0,"modules":[]}"#);

    let (c7, o7, e7) = vis(
        &d,
        &["doc", "--std", "--format", "html", "--search", "path.join"],
    );
    assert_eq!(c7, 0, "stderr: {e7}");
    assert!(o7.contains("path.join"), "html thiếu path.join: {o7}");
    assert!(!o7.contains("str.trim"), "lọt html: {o7}");

    // **ST-1317 (VD-958)**: nhiều từ khoá cách nhau bởi khoảng trắng là AND.
    let (cm, om, em) = vis(&d, &["doc", "--std", "--search", "path join"]);
    assert_eq!(cm, 0, "stderr: {em}");
    assert!(om.contains("Tổng: 2 hàm / 1 module"), "AND path join: {om}");
    assert!(om.contains("path.join"), "{om}");
    assert!(om.contains("path.join_all"), "{om}");
    assert!(!om.contains("std/str"), "lọt module khác: {om}");
    let (cm2, om2, _em2) = vis(
        &d,
        &[
            "doc",
            "--std",
            "--format",
            "json",
            "--search",
            "path zzzz-khong-co",
        ],
    );
    assert_eq!(cm2, 0);
    assert_eq!(om2.trim(), r#"{"total":0,"module_count":0,"modules":[]}"#);
    let (cm3, om3, em3) = vis(&d, &["doc", "--std", "--search", "  path   basename  "]);
    assert_eq!(cm3, 0, "stderr: {em3}");
    assert!(om3.contains("path.basename"), "{om3}");
    assert!(
        !om3.contains("path.join"),
        "bỏ khoảng trắng thừa/AND: {om3}"
    );

    for args in [
        &["doc", "--std", "--search"][..],
        &["doc", "--std", "--search", ""][..],
        &["doc", "--std", "--search", "-x"][..],
        &["doc", "--search", "path"][..],
    ] {
        let (cc, _oo, ee) = vis(&d, args);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(cc, 2, "args {args:?} phải exit 2, stderr: {ee}");
        assert!(
            ee.contains("--search"),
            "args {args:?} thiếu thông báo --search: {ee}"
        );
        // tạo lại thư mục cho vòng sau nếu cần
        std::fs::create_dir_all(&d).ok();
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1321 (VD-961)** — `vis doc --std --methods`: xuất 85 phương thức lõi từ
/// `builtin_method::METHODS` + `SHOW_UNIVERSAL` (md/json/html), lọc `--search` (AND), 5 ngữ tiêu đề,
/// từ chối thiếu `--std`.
#[test]
fn st1321_doc_std_methods_md_json_html_search() {
    let d = tmp_dir("docmethods");
    let (c, o, e) = vis(&d, &["doc", "--std", "--methods"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("# Phương thức lõi ViScript"), "{o}");
    assert!(
        o.contains("Tổng: 85 phương thức / 11 nhóm receiver"),
        "đếm động: {o}"
    );
    assert!(o.contains("### list.len(list[T]) -> int"), "{o}");
    assert!(o.contains("### map.entries"), "{o}");
    assert!(o.contains("### *.show() -> str"), "{o}");
    assert!(
        !o.contains("### str.trim(str) -> str"),
        "lẫn std funcs: {o}"
    );

    let (cj, oj, ej) = vis(&d, &["doc", "--std", "--methods", "--format", "json"]);
    assert_eq!(cj, 0, "stderr: {ej}");
    assert!(
        oj.starts_with("{\"total\":85,\"group_count\":11,\"groups\":["),
        "{oj}"
    );
    assert!(oj.contains(r#""group":"list""#), "{oj}");
    assert!(oj.contains(r#""name":"list.len""#), "{oj}");
    assert!(!oj.contains("str.trim"), "lẫn std funcs JSON: {oj}");

    let (ch, oh, eh) = vis(&d, &["doc", "--std", "--methods", "--format", "html"]);
    assert_eq!(ch, 0, "stderr: {eh}");
    assert!(oh.starts_with("<!doctype html>"), "{oh}");
    assert!(oh.contains("id=\"method-list\""), "{oh}");
    assert!(oh.contains("list.len(list[T]) -&gt; int"), "{oh}");

    let (cs, os, es) = vis(&d, &["doc", "--std", "--methods", "--search", "list len"]);
    assert_eq!(cs, 0, "stderr: {es}");
    assert!(os.contains("Tổng: 1 phương thức / 1 nhóm receiver"), "{os}");
    assert!(os.contains("list.len"), "{os}");
    assert!(!os.contains("str.upper"), "lọt phương thức khác: {os}");

    let (cen, oen, een) = vis(&d, &["doc", "--std", "--methods", "--lang", "en"]);
    assert_eq!(cen, 0, "stderr: {een}");
    assert!(oen.contains("# ViScript core methods"), "{oen}");
    assert!(
        oen.contains("Total: 85 methods / 11 receiver groups"),
        "{oen}"
    );

    let (c1, _o1, e1) = vis(&d, &["doc", "--methods"]);
    assert_eq!(c1, 2, "thiếu --std phải exit 2: {e1}");
    assert!(e1.contains("--methods"), "{e1}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1322 (VD-962)** — `vis doc --std --methods --module <receiver>` lọc đúng một nhóm
/// receiver (không phân biệt hoa/thường; `*` cho `show` phổ quát), giữ md/json/html, kết hợp
/// `--search`; receiver lạ ⇒ exit 2.
#[test]
fn st1322_doc_std_methods_loc_module_receiver() {
    let d = tmp_dir("docmethodsmod");
    let (c, o, e) = vis(&d, &["doc", "--std", "--methods", "--module", "list"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("## list"), "{o}");
    assert!(o.contains("list.len"), "{o}");
    assert!(!o.contains("map.entries"), "lọt receiver khác: {o}");
    assert!(!o.contains("*.show"), "lọt receiver *: {o}");

    let (cj, oj, ej) = vis(
        &d,
        &[
            "doc",
            "--std",
            "--methods",
            "--module",
            "LIST",
            "--format",
            "json",
        ],
    );
    assert_eq!(cj, 0, "không phân biệt hoa/thường: {ej}");
    assert!(oj.starts_with(r#"{"total":"#), "{oj}");
    assert!(
        oj.contains(r#""group_count":1,"groups":[{"group":"list""#),
        "{oj}"
    );
    assert!(!oj.contains(r#""group":"map""#), "{oj}");

    let (ch, oh, eh) = vis(
        &d,
        &[
            "doc",
            "--std",
            "--methods",
            "--module",
            "Error",
            "--format",
            "html",
        ],
    );
    assert_eq!(ch, 0, "stderr: {eh}");
    assert!(oh.contains(r#"id="method-Error""#), "{oh}");
    assert!(!oh.contains(r#"id="method-list""#), "{oh}");

    let (cs, os, es) = vis(
        &d,
        &[
            "doc",
            "--std",
            "--methods",
            "--module",
            "list",
            "--search",
            "len",
        ],
    );
    assert_eq!(cs, 0, "stderr: {es}");
    assert!(os.contains("Tổng: 1 phương thức / 1 nhóm receiver"), "{os}");
    assert!(os.contains("list.len"), "{os}");
    assert!(!os.contains("list.push"), "lọc search trong receiver: {os}");

    let (ct, ot, et) = vis(
        &d,
        &[
            "doc",
            "--std",
            "--methods",
            "--module",
            "*",
            "--format",
            "json",
        ],
    );
    assert_eq!(ct, 0, "stderr: {et}");
    assert!(ot.contains(r#""group":"*""#), "{ot}");
    assert!(ot.contains(r#""name":"*.show""#), "{ot}");
    assert!(!ot.contains(r#""group":"list""#), "{ot}");

    let (cx, _ox, ex) = vis(&d, &["doc", "--std", "--methods", "--module", "khong_co"]);
    assert_eq!(cx, 2, "receiver lạ phải exit 2: {ex}");
    assert!(ex.contains("receiver") && ex.contains("khong_co"), "{ex}");
    assert!(ex.contains("--methods"), "{ex}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1347 (VD-986)** — `vis doc <path> --search <từ khoá>` lọc item tài liệu nguồn: không phân
/// biệt hoa/thường, nhiều từ khoảng trắng AND trên path + chữ ký + chú thích `##`; md/json/html.
#[test]
fn st1347_doc_nguon_search_loc_item_va_dinh_dang() {
    let d = tmp_dir("docnguonsearch");
    let src = "## Tạo người dùng\nfn tao_nguoi(x: int) -> int:\n    x\n\n## Xoá người dùng\nfn xoa_nguoi(x: int) -> int:\n    x\n";
    std::fs::write(d.join("a.vis"), src).expect("a.vis");

    let (c, o, e) = vis(&d, &["doc", "a.vis", "--search", "người dùng TAO"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("tao_nguoi"), "{o}");
    assert!(!o.contains("xoa_nguoi"), "lọt xoa_nguoi: {o}");
    assert!(o.contains("Tạo người dùng"), "{o}");

    let (cj, oj, ej) = vis(
        &d,
        &[
            "doc",
            "a.vis",
            "--format",
            "json",
            "--search",
            "NGƯỜI dùng xoa",
        ],
    );
    assert_eq!(cj, 0, "stderr: {ej}");
    assert!(oj.contains("xoa_nguoi"), "{oj}");
    assert!(!oj.contains("tao_nguoi"), "lọt tao_nguoi JSON: {oj}");

    let (ch, oh, eh) = vis(
        &d,
        &["doc", "a.vis", "--format", "html", "--search", "tao_nguoi"],
    );
    assert_eq!(ch, 0, "stderr: {eh}");
    assert!(oh.contains("tao_nguoi"), "{oh}");
    assert!(!oh.contains("xoa_nguoi"), "lọt xoa_nguoi HTML: {oh}");

    let (cn, _on, en) = vis(&d, &["doc", "--search", "path"]);
    assert_eq!(cn, 2, "thiếu path/--std phải exit 2: {en}");
    assert!(en.contains("--search"), "{en}");
    let _ = std::fs::remove_dir_all(&d);
}
