// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1326..ST-1346** — test LSP module/std hover, completion, signatureHelp, folding,
//! namespace alias (tách khỏi `lsp_extra.rs` để giữ R1 ≤ 1500 dòng).

use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use vis_core::value::Value;

fn khung(body: &str) -> String {
    format!("Content-Length: {}\r\n\r\n{body}", body.len())
}

fn chay(dau_vao: &str) -> (i32, String, String) {
    let mut con = Command::new(crate::common::vis_bin())
        .args(["lsp", "--stdio"])
        .env_remove("VIS_LANG")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn `vis lsp`");
    con.stdin
        .take()
        .expect("stdin")
        .write_all(dau_vao.as_bytes())
        .expect("bơm stdin");
    let han = Instant::now() + Duration::from_secs(5);
    loop {
        if con.try_wait().expect("try_wait").is_some() {
            break;
        }
        if Instant::now() > han {
            let _ = con.kill();
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let o = con.wait_with_output().expect("đọc output");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn s(x: &str) -> Value {
    Value::Str(x.to_string())
}
fn m(kv: Vec<(&str, Value)>) -> Value {
    Value::map(
        kv.into_iter()
            .map(|(k, v)| (Value::Str(k.to_string()), v))
            .collect(),
    )
}
fn so(v: &Value) -> String {
    let mut o = String::new();
    vis_core::json::json(v, false, &mut o);
    o
}
fn init() -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(1)),
        ("method", s("initialize")),
        ("params", m(vec![])),
    ]))
}
fn did_open(uri: &str, text: &str) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("method", s("textDocument/didOpen")),
        (
            "params",
            m(vec![(
                "textDocument",
                m(vec![
                    ("uri", s(uri)),
                    ("languageId", s("viscript")),
                    ("version", Value::Int(1)),
                    ("text", s(text)),
                ]),
            )]),
        ),
    ]))
}
fn pos(line: i64, ch: i64) -> Value {
    m(vec![
        ("line", Value::Int(line)),
        ("character", Value::Int(ch)),
    ])
}
fn req_vi_tri(id: i64, method: &str, uri: &str, line: i64, ch: i64) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(id)),
        ("method", s(method)),
        (
            "params",
            m(vec![
                ("textDocument", m(vec![("uri", s(uri))])),
                ("position", pos(line, ch)),
            ]),
        ),
    ]))
}
fn hover(id: i64, uri: &str, line: i64, ch: i64) -> String {
    req_vi_tri(id, "textDocument/hover", uri, line, ch)
}
fn completion(id: i64, uri: &str, line: i64, ch: i64) -> String {
    req_vi_tri(id, "textDocument/completion", uri, line, ch)
}
fn folding(id: i64, uri: &str) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(id)),
        ("method", s("textDocument/foldingRange")),
        (
            "params",
            m(vec![("textDocument", m(vec![("uri", s(uri))]))]),
        ),
    ]))
}
fn frame_cuoi(out: &str) -> String {
    let i = out.rfind("Content-Length: ").expect("có frame");
    let j = out[i..].find("\r\n\r\n").expect("header") + i + 4;
    out[j..].to_string()
}

const URI: &str = "file:///a.vis";

// ===== ST-1326 (VD-965): hover hàm std module =====

#[test]
fn lsp_hover_ham_std_module_va_5_ngu() {
    let text = "use std/str\nuse std/fs\n\nlet x = str.trim(\" a \")\nlet y = fs.read(\"a.txt\")\n";
    // Hover `trim` tại dòng 3 (`str.trim(`), cột 14.
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/hover", URI, 3, 14))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""value":"```vis\nstr.trim(str) -> str\n```\n\nhàm của module `std/str`""#),
        "hover std/str thiếu/sai: {body}"
    );

    // Hover `read` tại dòng 4 (`fs.read(`), cột 14; tiêu đề theo locale en.
    let init_en = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(1)),
        ("method", s("initialize")),
        (
            "params",
            m(vec![("initializationOptions", m(vec![("lang", s("en"))]))]),
        ),
    ]));
    let vao = format!(
        "{}{}{}",
        khung(&init_en),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/hover", URI, 4, 14))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains("```vis\\nfs.read(str | path) -> Result[str, Error]\\n```\\n\\nfunction of module `std/fs`"),
        "hover std/fs en thiếu/sai: {body}"
    );
}

// ===== ST-1333 (VD-972): hover tên module chuẩn =====

#[test]
fn lsp_hover_ten_module_std_va_locale() {
    let text = "use std/str\nuse std/fs\n\nlet x = str.trim(\" a \")\nlet y = fs.read(\"a.txt\")\n";
    for (line, ch, needle) in [
        (
            0,
            9,
            "module chuẩn, 61 hàm (xem `vis doc --std --module str`)",
        ),
        (
            3,
            9,
            "module chuẩn, 61 hàm (xem `vis doc --std --module str`)",
        ),
    ] {
        let vao = format!(
            "{}{}{}",
            khung(&init()),
            khung(&did_open(URI, text)),
            khung(&req_vi_tri(2, "textDocument/hover", URI, line, ch))
        );
        let (code, out, err) = chay(&vao);
        assert_eq!(code, 0, "stderr: {err}");
        let body = frame_cuoi(&out);
        assert!(
            body.contains(needle),
            "dòng {line} thiếu hover module ({needle}): {body}"
        );
    }

    let init_en = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(1)),
        ("method", s("initialize")),
        (
            "params",
            m(vec![("initializationOptions", m(vec![("lang", s("en"))]))]),
        ),
    ]));
    let vao = format!(
        "{}{}{}",
        khung(&init_en),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/hover", URI, 1, 9))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#"standard module, "#) && body.contains("`std/fs`"),
        "hover en thiếu mô tả module: {body}"
    );
}

// ===== ST-1334 (VD-973): hover thành viên namespace module địa phương =====

#[test]
fn lsp_hover_thanh_vien_namespace_module() {
    let d = std::env::temp_dir().join(format!("vis-lsp-nshover-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(
        d.join("util.vis"),
        "pub fn tinh(x: int) -> int:\n    return x + 1\n",
    )
    .expect("util");
    let text = "use ./util as u\n\nfn main():\n    print(u.tinh(1))\n";
    let main = d.join("main.vis");
    std::fs::write(&main, text).expect("main");
    let uri = format!("file://{}", main.display());
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(&uri, text)),
        khung(&hover(2, &uri, 3, 14))
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(
            r#"```vis\nfn tinh(x: int) -> int\n```\n\nthành viên của namespace `u` (nguồn `util`)"#
        ),
        "hover thiếu thành viên namespace: {body}"
    );
}

// ===== ST-1335 (VD-974): signatureHelp hàm nhập từ module =====

#[test]
fn lsp_signature_help_ham_nhap_tu_module() {
    let d = std::env::temp_dir().join(format!("vis-lsp-sigimp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(
        d.join("util.vis"),
        "pub fn cong(a: int, b: int) -> int:\n    return a + b\n",
    )
    .expect("util");
    let text = "from ./util use cong\nuse ./util as u\n\nfn main():\n    print(cong(1, 2))\n    print(u.cong(3, 4))\n";
    let main = d.join("main.vis");
    std::fs::write(&main, text).expect("main");
    let uri = format!("file://{}", main.display());

    for (line, ch) in [(4, 18), (5, 20)] {
        let vao = format!(
            "{}{}{}",
            khung(&init()),
            khung(&did_open(&uri, text)),
            khung(&req_vi_tri(2, "textDocument/signatureHelp", &uri, line, ch))
        );
        let (code, out, err) = chay(&vao);
        assert_eq!(code, 0, "stderr: {err}");
        let body = frame_cuoi(&out);
        assert!(
            body.contains(r#""label":"fn cong(a: int, b: int) -> int""#),
            "dòng {line} thiếu chữ ký nhập module: {body}"
        );
        assert!(
            body.contains(r#""parameters":[{"label":"a: int"},{"label":"b: int"}]"#),
            "dòng {line} thiếu tham số: {body}"
        );
        assert!(
            body.contains(r#""activeParameter":1"#),
            "dòng {line} activeParameter phải 1: {body}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1336 (VD-975)** — `foldingRange` thêm khối điều khiển nhiều dòng (`if`/`for`/`while`/
/// `match`) từ CST, kể cả khi lồng; không sinh vùng cho khối một dòng.
#[test]
fn lsp_folding_range_khoi_dieu_khien() {
    let text = "fn main():\n    if true:\n        print(1)\n        print(2)\n    else:\n        print(3)\n\n    for i in 0..3:\n        print(i)\n        print(i)\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&folding(2, URI))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#"{"startLine":1,"endLine":5}"#),
        "thiếu vùng if/else: {body}"
    );
    assert!(
        body.contains(r#"{"startLine":7,"endLine":9}"#),
        "thiếu vùng for: {body}"
    );
    assert!(
        !body.contains(r#"{"startLine":0,"endLine":0"#),
        "không tạo vùng khối một dòng: {body}"
    );
}

// ===== ST-1338 (VD-977): completion tên hàm sau `from std/<module> use` =====

#[test]
fn lsp_completion_from_std_item() {
    let text = "from std/str use upp\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(2, URI, 0, 19))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains(r#""label":"upper""#), "thiếu upper: {body}");
    assert!(
        body.contains(r#""detail":"str.upper(str) -> str""#),
        "thiếu detail upper: {body}"
    );
    assert!(!body.contains(r#""label":"trim""#), "lọt trim: {body}");

    // Prefix rỗng + nhiều item sau dấu phẩy (lấy đoạn sau dấu phẩy cuối).
    let text2 = "from std/str use trim, upp\n";
    let vao2 = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text2)),
        khung(&completion(2, URI, 0, 26))
    );
    let (code2, out2, err2) = chay(&vao2);
    assert_eq!(code2, 0, "stderr: {err2}");
    let body2 = frame_cuoi(&out2);
    assert!(body2.contains(r#""label":"upper""#), "{body2}");
    assert!(!body2.contains(r#""label":"trim""#), "{body2}");
}

// ===== ST-1339 (VD-978): completion tên item sau `from ./util use` =====

#[test]
fn lsp_completion_from_local_item() {
    let d = std::env::temp_dir().join(format!("vis-lsp-fromlocal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(
        d.join("util.vis"),
        "pub fn cong(a: int, b: int) -> int:\n    a + b\n\nfn bi_mat() -> int:\n    1\n\npub type Diem:\n    x: int\n",
    )
    .expect("util");
    let text = "from ./util use co\n";
    let main = d.join("main.vis");
    std::fs::write(&main, text).expect("main");
    let uri = format!("file://{}", main.display());
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(&uri, text)),
        khung(&completion(2, &uri, 0, 18))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains(r#""label":"cong""#), "{body}");
    assert!(
        body.contains(r#""detail":"./util: fn cong(a: int, b: int) -> int""#),
        "{body}"
    );
    assert!(
        !body.contains(r#""label":"bi_mat""#),
        "lọt item private: {body}"
    );

    let text2 = "from ./util use Di\n";
    std::fs::write(&main, text2).expect("main2");
    let vao2 = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(&uri, text2)),
        khung(&completion(2, &uri, 0, 18))
    );
    let (code2, out2, err2) = chay(&vao2);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code2, 0, "stderr: {err2}");
    let body2 = frame_cuoi(&out2);
    assert!(body2.contains(r#""label":"Diem""#), "{body2}");
    assert!(body2.contains(r#""detail":"./util: type Diem""#), "{body2}");
}

// ===== ST-1340 (VD-979): hover + signatureHelp builtin panic =====

#[test]
fn lsp_hover_va_signature_panic_builtin() {
    let text = "fn main():\n    panic(\"x\")\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&hover(2, URI, 1, 5))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains("panic(str) -> never"), "hover panic: {body}");
    assert!(body.contains("hàm dựng sẵn"), "mô tả panic: {body}");

    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/signatureHelp", URI, 1, 10))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains(r#""label":"panic(str) -> never""#), "{body}");
    assert!(body.contains(r#""parameters":[{"label":"str"}]"#), "{body}");
    assert!(body.contains(r#""activeParameter":0"#), "{body}");
}

// ===== ST-1341 (VD-980): hover tên module địa phương trong use/from =====

#[test]
fn lsp_hover_ten_module_dia_phuong() {
    let d = std::env::temp_dir().join(format!("vis-lsp-modhover-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(
        d.join("util.vis"),
        "pub fn cong(a: int, b: int) -> int:\n    a + b\n",
    )
    .expect("util");
    let text = "use ./util\n\nfn main():\n    print(1)\n";
    let main = d.join("main.vis");
    std::fs::write(&main, text).expect("main");
    let uri = format!("file://{}", main.display());
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(&uri, text)),
        khung(&hover(2, &uri, 0, 8))
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains("module địa phương"), "{body}");
    assert!(body.contains("util.vis"), "{body}");
    assert!(body.contains("`./util`"), "{body}");
}

/// **ST-1343 (VD-982)** — `foldingRange` thêm nhánh `elif`/`else` và `match arm` nhiều dòng.
#[test]
fn lsp_folding_range_nhan_elif_else_match() {
    let text = "fn main():\n    if true:\n        print(1)\n    elif false:\n        print(2)\n        print(3)\n    else:\n        print(4)\n        print(5)\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&folding(2, URI))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#"{"startLine":3,"endLine":5}"#),
        "thiếu nhánh elif nhiều dòng: {body}"
    );
    assert!(
        body.contains(r#"{"startLine":6,"endLine":8}"#),
        "thiếu nhánh else nhiều dòng: {body}"
    );

    let text2 = "fn main():\n    let x = 1\n    match x:\n        1:\n            print(1)\n            print(2)\n        _:\n            print(3)\n            print(4)\n";
    let vao2 = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text2)),
        khung(&folding(2, URI))
    );
    let (code2, out2, err2) = chay(&vao2);
    assert_eq!(code2, 0, "stderr: {err2}");
    let body2 = frame_cuoi(&out2);
    assert!(
        body2.contains(r#"{"startLine":3,"endLine":5}"#),
        "thiếu match arm 1: {body2}"
    );
    assert!(
        body2.contains(r#"{"startLine":6,"endLine":8}"#),
        "thiếu match arm _: {body2}"
    );
}

// ===== ST-1344 (VD-983): hover item nhập từ module =====

#[test]
fn lsp_hover_item_nhap_tu_module() {
    let d = std::env::temp_dir().join(format!("vis-lsp-imphover-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(
        d.join("util.vis"),
        "pub fn cong(a: int, b: int) -> int:\n    a + b\n",
    )
    .expect("util");
    let text = "from ./util use cong\n\nfn main():\n    print(cong(1, 2))\n";
    let main = d.join("main.vis");
    std::fs::write(&main, text).expect("main");
    let uri = format!("file://{}", main.display());
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(&uri, text)),
        khung(&hover(2, &uri, 3, 12))
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(
            "```vis\\nfn cong(a: int, b: int) -> int\\n```\\n\\nthành viên của module `util`"
        ),
        "hover item nhập module: {body}"
    );
}

// ===== ST-1345 (VD-984): hover namespace alias =====

#[test]
fn lsp_hover_namespace_alias() {
    let d = std::env::temp_dir().join(format!("vis-lsp-nsalias-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(
        d.join("util.vis"),
        "pub fn tinh(x: int) -> int:\n    x + 1\n",
    )
    .expect("util");
    let text = "use ./util as u\nuse std/str as s\n\nfn main():\n    print(u.tinh(1))\n";
    let main = d.join("main.vis");
    std::fs::write(&main, text).expect("main");
    let uri = format!("file://{}", main.display());
    for (line, ch, needle) in [
        (0, 14, "**`u`** — namespace của module `./util`"),
        (1, 15, "**`s`** — namespace của module `std/str`"),
    ] {
        let vao = format!(
            "{}{}{}",
            khung(&init()),
            khung(&did_open(&uri, text)),
            khung(&hover(2, &uri, line, ch))
        );
        let (code, out, err) = chay(&vao);
        assert_eq!(code, 0, "stderr: {err}");
        let body = frame_cuoi(&out);
        assert!(body.contains(needle), "dòng {line}: {body}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

// ===== ST-1346 (VD-985): hover/signatureHelp giữ đúng cmd/async =====

#[test]
fn lsp_hover_va_signature_cmd_async() {
    let text = "cmd build(x: int, y: int) -> int:\n    x + y\n\nasync fn tai(x: int) -> int:\n    return x\n\nfn main():\n    print(build(1, 2))\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&hover(2, URI, 0, 6))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains("cmd build(x: int, y: int) -> int"), "{body}");

    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&hover(3, URI, 3, 10))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains("async fn tai(x: int) -> int"), "{body}");

    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/signatureHelp", URI, 7, 19))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""label":"cmd build(x: int, y: int) -> int""#),
        "{body}"
    );
    assert!(
        body.contains(r#""parameters":[{"label":"x: int"},{"label":"y: int"}]"#),
        "{body}"
    );
    assert!(body.contains(r#""activeParameter":1"#), "{body}");
}

/// **ST-1348 (VD-987)** — completion sau `TenEnum.` gợi ý các biến thể enum (kind 20 EnumMember,
/// detail `Enum.Variant`), lọc theo tiền tố tại con trỏ, giữ thứ tự khai.
#[test]
fn lsp_completion_bien_the_enum() {
    let text = "enum Mau:\n    Do\n    Xanh\n    Cap(r: int, g: int, b: int)\n\nfn main():\n    let m = Mau.Do\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(2, URI, 6, 16))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    for ten in ["Do", "Xanh", "Cap"] {
        assert!(
            body.contains(&format!(r#""label":"{ten}""#)),
            "thiếu {ten}: {body}"
        );
        assert!(
            body.contains(&format!(r#""detail":"Mau.{ten}""#)),
            "thiếu detail {ten}: {body}"
        );
    }
    assert!(
        body.contains(r#""kind":20"#),
        "không phải EnumMember: {body}"
    );

    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(3, URI, 6, 17))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains(r#""label":"Do""#), "lọc tiền tố D: {body}");
    assert!(!body.contains(r#""label":"Xanh""#), "lọt Xanh: {body}");
    assert!(!body.contains(r#""label":"Cap""#), "lọt Cap: {body}");
}

/// **ST-1349 (VD-988)** — hover/signatureHelp cho `extern cmd`: detail/hover giữ đủ
/// `extern cmd g(sub: str, --oneline: bool, ...rest: str)` (khôi phục `--`, `...`, bỏ list của variadic),
/// signatureHelp có parameter + activeParameter.
#[test]
fn lsp_hover_va_signature_extern_cmd() {
    let text = "extern cmd git(sub: str, --oneline: bool, ...rest: str)\n\nfn main():\n    git(\"status\", true, \"x\")\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&hover(2, URI, 0, 12))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains("extern cmd git(sub: str, --oneline: bool, ...rest: str)"),
        "hover extern cmd: {body}"
    );

    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(3, "textDocument/signatureHelp", URI, 3, 18))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""label":"extern cmd git(sub: str, --oneline: bool, ...rest: str)""#),
        "signature extern cmd: {body}"
    );
    assert!(
        body.contains(r#""parameters":[{"label":"sub: str"},{"label":"--oneline: bool"},{"label":"...rest: str"}]"#),
        "parameters extern cmd: {body}"
    );
    assert!(body.contains(r#""activeParameter":1"#), "{body}");
}

/// **ST-1352 (VD-991)** — hover/signatureHelp giữ `--tên` cho tham số có tên và `...rest: T`
/// cho variadic (không in `list[T]` của HIR), kể cả `activeParameter`.
#[test]
fn lsp_hover_va_signature_named_variadic() {
    let text = "cmd build(x: int, --verbose: bool, ...rest: str) -> int:\n    x\n\nfn main():\n    build(1, true, \"a\")\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&hover(2, URI, 0, 8))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains("cmd build(x: int, --verbose: bool, ...rest: str) -> int"),
        "hover named/variadic: {body}"
    );

    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(3, "textDocument/signatureHelp", URI, 4, 13))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""label":"cmd build(x: int, --verbose: bool, ...rest: str) -> int""#),
        "signature named/variadic: {body}"
    );
    assert!(
        body.contains(r#""parameters":[{"label":"x: int"},{"label":"--verbose: bool"},{"label":"...rest: str"}]"#),
        "parameters named/variadic: {body}"
    );
    assert!(body.contains(r#""activeParameter":1"#), "{body}");
}

/// **ST-1354 (VD-993)** — completion trường bản ghi trong literal `Diem { ...`: kind 5 Field,
/// detail `x: int`; lọc theo tiền tố tên trường; ở vị trí giá trị sau `:` trả gợi ý thường,
/// không ép thành trường bản ghi.
#[test]
fn lsp_completion_truong_literal_ban_ghi() {
    let text =
        "type Diem:\n    x: int\n    y: int\n\nfn main():\n    let d = Diem { x: 1, y: 2 }\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(2, URI, 5, 19))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains(r#""label":"x""#), "thiếu x: {body}");
    assert!(body.contains(r#""label":"y""#), "thiếu y: {body}");
    assert!(body.contains(r#""kind":5"#), "kind Field: {body}");
    assert!(body.contains(r#""detail":"x: int""#), "detail x: {body}");

    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(3, URI, 5, 26))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains(r#""label":"y""#), "lọc tiền tố y: {body}");
    assert!(!body.contains(r#""label":"x""#), "lọt x: {body}");

    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(4, URI, 5, 22))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        !body.contains(r#""kind":5"#),
        "sau `:` không được ép thành trường bản ghi: {body}"
    );
}

/// **ST-1355 (VD-994)** — hover trường bản ghi trong literal `Diem { x: 1 }` xác định đúng chủ
/// bản ghi ngay cả khi bản ghi khác (Vec2) cũng có trường `x`; hiện kiểu + `trường của Diem`.
#[test]
fn lsp_hover_truong_literal_ban_ghi() {
    let text = "type Diem:\n    x: int\n    y: int\n\ntype Vec2:\n    x: float\n    y: float\n\nfn main():\n    let d = Diem { x: 1, y: 2 }\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&hover(2, URI, 9, 19))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains("**x**: int"), "thiếu kiểu int: {body}");
    assert!(body.contains("trường của `Diem`"), "thiếu chủ Diem: {body}");
    assert!(!body.contains("float"), "lẫn Vec2: {body}");
}

/// **ST-1356 (VD-995)** — `definition` trên nhãn trường trong literal `Diem { x: 1 }` nhảy đúng
/// khai báo trường `x` của `Diem` (dòng 1), không lẫn trường `x` của `Vec2` (dòng 5).
#[test]
fn lsp_definition_truong_literal_ban_ghi() {
    let text = "type Diem:\n    x: int\n    y: int\n\ntype Vec2:\n    x: float\n    y: float\n\nfn main():\n    let d = Diem { x: 1, y: 2 }\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/definition", URI, 9, 19))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""start":{"line":1,"character":4}"#),
        "phải tới trường x của Diem: {body}"
    );
    assert!(
        !body.contains(r#""start":{"line":5,"character":4}"#),
        "không được lẫn trường x của Vec2: {body}"
    );
}

/// **ST-1357 (VD-996)** — `signatureHelp` cho hàm dựng biến thể enum có trường `Mau.Cap(`:
/// label `Mau.Cap(r: int, g: int, b: int)`, parameters theo trường, activeParameter đúng.
#[test]
fn lsp_signature_help_bien_the_enum() {
    let text = "enum Mau:\n    Do\n    Cap(r: int, g: int, b: int)\n\nfn main():\n    let c = Mau.Cap(1, 2, 3)\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/signatureHelp", URI, 5, 23))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""label":"Mau.Cap(r: int, g: int, b: int)""#),
        "signature biến thể enum: {body}"
    );
    assert!(
        body.contains(r#""parameters":[{"label":"r: int"},{"label":"g: int"},{"label":"b: int"}]"#),
        "parameters biến thể enum: {body}"
    );
    assert!(body.contains(r#""activeParameter":1"#), "{body}");
}

/// **ST-1358 (VD-997)** — hover `Cap` trong `Mau.Cap(1, 2, 3)` hiện chữ ký đầy đủ trường
/// `Mau.Cap(r: int, g: int, b: int)` + mô tả biến thể của `Mau` (5 ngôn ngữ theo locale).
#[test]
fn lsp_hover_bien_the_enum_co_truong() {
    let text = "enum Mau:\n    Do\n    Cap(r: int, g: int, b: int)\n\nfn main():\n    let c = Mau.Cap(1, 2, 3)\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&hover(2, URI, 5, 17))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains("Mau.Cap(r: int, g: int, b: int)"),
        "hover biến thể enum: {body}"
    );
    assert!(body.contains("biến thể của `Mau`"), "{body}");
}

/// **ST-1359 (VD-998)** — `definition` trên `Mau.Cap(...)` nhảy đúng biến thể `Cap` của enum `Mau`
/// (dòng 2), không lẫn `Cap` của enum `Khac` (dòng 4).
#[test]
fn lsp_definition_bien_the_enum() {
    let text = "enum Mau:\n    Do\n    Cap(r: int)\n\nenum Khac:\n    Cap(x: int)\n\nfn main():\n    let a = Mau.Cap(1)\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/definition", URI, 8, 17))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""start":{"line":2,"character":4}"#),
        "phải tới Cap của Mau: {body}"
    );
    assert!(
        !body.contains(r#""start":{"line":5,"character":4}"#),
        "không lẫn Cap của Khac: {body}"
    );
}
