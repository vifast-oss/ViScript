// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-399a/b/c** (Sóng 89, Track v1.3) — references/rename phạm vi + xuyên workspace, codeAction quickfix.

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use vis_core::value::Value;

static DEM: AtomicU32 = AtomicU32::new(0);

fn khung(body: &str) -> String {
    format!("Content-Length: {}\r\n\r\n{body}", body.len())
}

fn chay(dau_vao: &str) -> (i32, String, String) {
    let mut con = Command::new(crate::common::vis_bin())
        .args(["lsp", "--stdio"])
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
    let han = Instant::now() + Duration::from_secs(8);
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

fn init_root(uri: &str) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(1)),
        ("method", s("initialize")),
        ("params", m(vec![("rootUri", s(uri))])),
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

fn pos(line: i64, character: i64) -> Value {
    m(vec![
        ("line", Value::Int(line)),
        ("character", Value::Int(character)),
    ])
}

fn refs_req(id: i64, uri: &str, line: i64, ch: i64) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(id)),
        ("method", s("textDocument/references")),
        (
            "params",
            m(vec![
                ("textDocument", m(vec![("uri", s(uri))])),
                ("position", pos(line, ch)),
                (
                    "context",
                    m(vec![("includeDeclaration", Value::Bool(true))]),
                ),
            ]),
        ),
    ]))
}

fn rename_req(id: i64, uri: &str, line: i64, ch: i64, new_name: &str) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(id)),
        ("method", s("textDocument/rename")),
        (
            "params",
            m(vec![
                ("textDocument", m(vec![("uri", s(uri))])),
                ("position", pos(line, ch)),
                ("newName", s(new_name)),
            ]),
        ),
    ]))
}

fn code_action_req(id: i64, uri: &str, only: Option<Vec<&str>>) -> String {
    let mut ctx = vec![("diagnostics", Value::list(vec![]))];
    if let Some(o) = only {
        ctx.push(("only", Value::list(o.into_iter().map(s).collect())));
    }
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(id)),
        ("method", s("textDocument/codeAction")),
        (
            "params",
            m(vec![
                ("textDocument", m(vec![("uri", s(uri))])),
                ("range", m(vec![("start", pos(0, 0)), ("end", pos(0, 0))])),
                ("context", m(ctx)),
            ]),
        ),
    ]))
}

fn tat_ca_frames(out: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut rest = out;
    while let Some(i) = rest.find("Content-Length: ") {
        let after = &rest[i..];
        let Some(hend) = after.find("\r\n\r\n") else {
            break;
        };
        let header = &after[..hend];
        let len: usize = header
            .split(':')
            .nth(1)
            .unwrap_or("0")
            .trim()
            .parse()
            .unwrap_or(0);
        let body_start_in_after = hend + 4;
        let body_end_in_after = body_start_in_after + len;
        if body_end_in_after > after.len() {
            break;
        }
        v.push(after[body_start_in_after..body_end_in_after].to_string());
        rest = &after[body_end_in_after..];
    }
    v
}

fn frame_id(out: &str, id: i64) -> String {
    let needle = format!("\"id\":{id}");
    tat_ca_frames(out)
        .into_iter()
        .find(|f| f.contains(&needle))
        .unwrap_or_else(|| panic!("không thấy frame id {id}: {out}"))
}

fn uri_file(p: &std::path::Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/");
    if s.starts_with('/') {
        format!("file://{s}")
    } else {
        format!("file:///{s}")
    }
}

fn tmp(tag: &str) -> std::path::PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lsp-v2-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

#[test]
fn references_xuyen_hai_tep_workspace() {
    let d = tmp("refs-ws");
    let util = d.join("util.vis");
    let main = d.join("main.vis");
    std::fs::write(&util, "pub fn cong(a: int) -> int:\n    tra a\n").unwrap();
    std::fs::write(
        &main,
        "from ./util use cong\n\nfn main():\n    print(cong(1))\n",
    )
    .unwrap();
    let util_uri = uri_file(&util);
    let main_uri = uri_file(&main);
    let root_uri = uri_file(&d);
    let util_text = std::fs::read_to_string(&util).unwrap();
    let vao = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&util_uri, &util_text)),
        khung(&refs_req(2, &util_uri, 0, 7)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(body.contains(&util_uri), "thiếu util: {body}");
    assert!(
        body.contains(&main_uri),
        "thiếu main: {body}\nstderr: {err}"
    );
}

#[test]
fn references_cuc_bo_khong_lan_ham_khac() {
    let d = tmp("refs-local");
    let f = d.join("a.vis");
    let text = "fn a():\n    let x = 1\n    print(x)\n\nfn b():\n    let x = 2\n    print(x)\n";
    std::fs::write(&f, text).unwrap();
    let uri = uri_file(&f);
    let root_uri = uri_file(&d);
    // x in fn a is at line 2, char 10
    let vao = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&uri, text)),
        khung(&refs_req(2, &uri, 2, 10)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    // should have refs in fn a (lines 1,2 => "line":1 and "line":2) but NOT in fn b (lines 5,6)
    assert!(
        body.contains("\"line\":1") || body.contains("\"line\":2"),
        "thiếu ref fn a: {body}"
    );
    assert!(
        !body.contains("\"line\":5"),
        "lẫn fn b: {body}\nstderr: {err}"
    );
    assert!(
        !body.contains("\"line\":6"),
        "lẫn fn b: {body}\nstderr: {err}"
    );
}

#[test]
fn rename_cuc_bo_chi_doi_trong_ham_hien_tai() {
    let d = tmp("rename-local");
    let f = d.join("a.vis");
    let text = "fn a():\n    let x = 1\n    print(x)\n\nfn b():\n    let x = 2\n    print(x)\n";
    std::fs::write(&f, text).unwrap();
    let uri = uri_file(&f);
    let root_uri = uri_file(&d);
    // rename x in fn a (line 2, char 10) to y
    let vao = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&uri, text)),
        khung(&rename_req(2, &uri, 2, 10, "y")),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(body.contains("\"newText\":\"y\""), "thiếu edit: {body}");
    // should change line 1 and 2, not line 5 and 6
    assert!(
        body.contains("\"line\":1") || body.contains("\"line\":2"),
        "thiếu fn a: {body}"
    );
    assert!(!body.contains("\"line\":5"), "chạm fn b: {body}");
    assert!(!body.contains("\"line\":6"), "chạm fn b: {body}");
}

#[test]
fn rename_ky_hieu_cap_tep_da_tep_workspace() {
    let d = tmp("rename-ws");
    let util = d.join("util.vis");
    let main = d.join("main.vis");
    std::fs::write(&util, "pub fn tinh(n: int) -> int:\n    tra n\n").unwrap();
    std::fs::write(
        &main,
        "from ./util use tinh\n\nfn main():\n    print(tinh(3))\n",
    )
    .unwrap();
    let util_uri = uri_file(&util);
    let main_uri = uri_file(&main);
    let root_uri = uri_file(&d);
    let util_text = std::fs::read_to_string(&util).unwrap();
    let vao = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&util_uri, &util_text)),
        khung(&rename_req(2, &util_uri, 0, 7, "tinh_moi")),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(body.contains(&util_uri), "thiếu util: {body}");
    assert!(body.contains(&main_uri), "thiếu main: {body}");
    assert!(
        body.contains("\"newText\":\"tinh_moi\""),
        "thiếu newText: {body}"
    );
}

#[test]
fn code_action_quickfix_them_use_std_fs() {
    let d = tmp("ca-fs");
    let f = d.join("a.vis");
    let text = "# SPDX-License-Identifier: MIT OR Apache-2.0\nfn main():\n    fs.read(\"x\")\n";
    std::fs::write(&f, text).unwrap();
    let uri = uri_file(&f);
    let root_uri = uri_file(&d);
    let vao = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&uri, text)),
        khung(&code_action_req(2, &uri, None)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(
        body.contains("\"kind\":\"quickfix\""),
        "thiếu quickfix: {body}"
    );
    assert!(
        body.contains("\"newText\":\"use std/fs\\n\""),
        "thiếu chèn đúng dòng: {body}"
    );
    assert!(
        body.contains("\"start\":{\"line\":1,\"character\":0}"),
        "sai start: {body}"
    );
    assert!(
        body.contains("\"end\":{\"line\":1,\"character\":0}"),
        "sai end: {body}"
    );
}

#[test]
fn code_action_ton_trong_context_only() {
    let d = tmp("ca-only");
    let f = d.join("a.vis");
    // has formatting issue (\t indent) and missing `use std/fs`
    let text = "fn main():\n\tfs.read(\"x\")\n";
    std::fs::write(&f, text).unwrap();
    let uri = uri_file(&f);
    let root_uri = uri_file(&d);
    // only quickfix
    let vao1 = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&uri, text)),
        khung(&code_action_req(2, &uri, Some(vec!["quickfix"]))),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao1);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(body.contains("\"quickfix\""), "thiếu quickfix: {body}");
    assert!(
        !body.contains("source.fixAll"),
        "lọc only quickfix thất bại: {body}"
    );

    // only source.fixAll
    let vao2 = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&uri, text)),
        khung(&code_action_req(2, &uri, Some(vec!["source.fixAll"]))),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao2);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(
        body.contains("source.fixAll"),
        "thiếu source.fixAll khi only=source.fixAll: {body}"
    );
    assert!(
        !body.contains("\"quickfix\""),
        "lọc only fixAll thất bại: {body}"
    );
}

#[test]
fn code_action_quickfix_them_use_std_crypto() {
    let d = tmp("ca-crypto");
    let f = d.join("a.vis");
    let text = "fn main():\n    crypto.sha256(\"abc\")\n";
    std::fs::write(&f, text).unwrap();
    let uri = uri_file(&f);
    let root_uri = uri_file(&d);
    let vao = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&uri, text)),
        khung(&code_action_req(2, &uri, None)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(
        body.contains("\"kind\":\"quickfix\""),
        "thiếu quickfix: {body}"
    );
    assert!(
        body.contains("\"newText\":\"use std/crypto\\n\""),
        "thiếu chèn use std/crypto: {body}"
    );
}

#[test]
fn code_action_quickfix_tep_chua_luu_virtual_uri() {
    let root_uri = "file:///tmp/vis-lsp-v2-virtual-root";
    let uri = "file:///khong-ton-tai-st399d.vis";
    let text = "fn main():\n    fs.read(\"x\")\n";
    let vao = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(uri, text)),
        khung(&code_action_req(2, uri, None)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(
        body.contains("\"kind\":\"quickfix\""),
        "thiếu quickfix: {body}"
    );
    assert!(
        body.contains("\"newText\":\"use std/fs\\n\""),
        "thiếu chèn use std/fs: {body}"
    );
}

#[test]
fn references_bo_qua_chuoi_va_chu_thich() {
    let d = tmp("refs-skip");
    let f = d.join("a.vis");
    let text = "pub fn cong() -> int:\n    tra 1\n\nfn main():\n    # cong\n    print(\"cong\")\n    print(cong())\n";
    std::fs::write(&f, text).unwrap();
    let uri = uri_file(&f);
    let root_uri = uri_file(&d);
    // cursor on cong declaration (line 0, char 7)
    let vao = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&uri, text)),
        khung(&refs_req(2, &uri, 0, 7)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    // should include decl line 0 and call line 6, not comment line 4, not string line 5
    assert!(body.contains("\"line\":0"), "thiếu khai báo: {body}");
    assert!(body.contains("\"line\":6"), "thiếu lời gọi: {body}");
    assert!(!body.contains("\"line\":4"), "lẫn chú thích: {body}");
    assert!(!body.contains("\"line\":5"), "lẫn chuỗi: {body}");
}

#[test]
fn references_va_rename_ten_ham_trung_tham_so() {
    let d = tmp("refs-fnparam");
    let util = d.join("util.vis");
    let main = d.join("main.vis");
    std::fs::write(&util, "pub fn dem(dem: int) -> int:\n    dem\n").unwrap();
    std::fs::write(
        &main,
        "from ./util use dem\n\nfn main():\n    print(dem(1))\n",
    )
    .unwrap();
    let util_uri = uri_file(&util);
    let main_uri = uri_file(&main);
    let root_uri = uri_file(&d);
    let util_text = std::fs::read_to_string(&util).unwrap();
    // references on function name dem (line 0, char 7)
    let vao_ref = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&util_uri, &util_text)),
        khung(&refs_req(2, &util_uri, 0, 7)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao_ref);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(body.contains(&util_uri), "thiếu util: {body}");
    assert!(body.contains(&main_uri), "thiếu main: {body}");
    // should not include param use in body (line 1) - only decl line 0 and main call line 3
    assert!(body.contains("\"line\":0"), "thiếu khai báo: {body}");
    assert!(
        !body.contains("\"line\":1"),
        "chạm tham số thân hàm: {body}"
    );

    // rename function name dem -> dem2
    let vao_ren = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&util_uri, &util_text)),
        khung(&rename_req(2, &util_uri, 0, 7, "dem2")),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao_ren);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(body.contains(&util_uri), "thiếu util: {body}");
    assert!(body.contains(&main_uri), "thiếu main: {body}");
    assert!(
        body.contains("\"newText\":\"dem2\""),
        "thiếu newText: {body}"
    );
    // must not rename param/body usage on line 1
    assert!(
        !body.contains("\"line\":1"),
        "chạm tham số/thân hàm: {body}"
    );
}

#[test]
fn rename_tham_so_trung_ten_ham_khong_cham_ten_ham() {
    let d = tmp("ren-fnparam");
    let util = d.join("util.vis");
    let main = d.join("main.vis");
    std::fs::write(&util, "pub fn dem(dem: int) -> int:\n    dem\n").unwrap();
    std::fs::write(
        &main,
        "from ./util use dem\n\nfn main():\n    print(dem(1))\n",
    )
    .unwrap();
    let util_uri = uri_file(&util);
    let main_uri = uri_file(&main);
    let root_uri = uri_file(&d);
    let util_text = std::fs::read_to_string(&util).unwrap();
    // con trỏ trên tham số `dem` trong thân hàm (dòng 1, cột 4)
    let vao = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&util_uri, &util_text)),
        khung(&rename_req(2, &util_uri, 1, 4, "x")),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(3)),
            ("method", s("shutdown"))
        ]))),
        khung(&so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]))),
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(body.contains(&util_uri), "thiếu util: {body}");
    assert!(!body.contains(&main_uri), "chạm main.vis: {body}");
    assert!(body.contains("\"newText\":\"x\""), "thiếu newText: {body}");
    // đổi tham số dòng 0 (cột >= 11) và thân dòng 1, không đổi tên hàm dòng 0 cột 7
    assert!(body.contains("\"line\":1"), "thiếu đổi thân hàm: {body}");
    assert!(
        body.contains("\"line\":0,\"character\":11")
            || body.contains("\"line\":0, \"character\":11"),
        "thiếu đổi tham số: {body}"
    );
    assert!(
        !body.contains("\"line\":0,\"character\":7")
            && !body.contains("\"line\":0, \"character\":7"),
        "đổi nhầm tên hàm: {body}"
    );
}

/// **ST-880d**: references xuyên tệp cho hàm `pub(pkg)` cùng gói vẫn tìm thấy khai báo + lời gọi.
#[test]
fn references_xuyen_hai_tep_pub_pkg() {
    let d = tmp("refs-pubtest");
    let util = d.join("util.vis");
    let main = d.join("main.vis");
    std::fs::write(&util, "pub(pkg) fn noi_bo(a: int) -> int:\n    a\n").unwrap();
    std::fs::write(
        &main,
        "use ./util\n\ntest fn kiem():\n    print(util.noi_bo(1))\n",
    )
    .unwrap();
    let util_uri = uri_file(&util);
    let main_uri = uri_file(&main);
    let root_uri = uri_file(&d);
    let util_text = std::fs::read_to_string(&util).unwrap();
    let vao = format!(
        "{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&util_uri, &util_text)),
        khung(&refs_req(2, &util_uri, 0, 14))
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_id(&out, 2);
    assert!(body.contains(&util_uri), "thiếu util: {body}");
    assert!(body.contains(&main_uri), "thiếu main: {body}");
}

/// **ST-1257** — rename/references phạm vi cục bộ không đổi tên trường sau dấu `.` (`p.x`).
#[test]
fn st1257_rename_references_khong_cham_truong_thanh_vien() {
    let d = tmp("rename-field");
    let f = d.join("a.vis");
    let text = "type P:\n    x: int\n\nfn f(p: P):\n    let x = 1\n    print(p.x)\n    print(x)\n";
    std::fs::write(&f, text).unwrap();
    let uri = uri_file(&f);
    let root_uri = uri_file(&d);
    let vao = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&uri, text)),
        khung(&rename_req(2, &uri, 4, 8, "y")),
        khung(&refs_req(3, &uri, 4, 8)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(4)),
            ("method", s("shutdown"))
        ]))),
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let ren = frame_id(&out, 2);
    assert!(
        ren.contains("\"line\":4") && ren.contains("\"line\":6"),
        "thiếu edit local: {ren}"
    );
    assert!(!ren.contains("\"line\":5"), "đã đổi p.x: {ren}");
    assert!(!ren.contains("\"line\":1"), "đã đổi trường khai báo: {ren}");
    let refs = frame_id(&out, 3);
    assert!(
        refs.contains("\"line\":4") && refs.contains("\"line\":6"),
        "thiếu reference local: {refs}"
    );
    assert!(!refs.contains("\"line\":5"), "references chạm p.x: {refs}");
    assert!(
        !refs.contains("\"line\":1"),
        "references chạm trường khai báo: {refs}"
    );
}

/// **ST-1257 fix** — comment kết thúc bằng `.` ở dòng trước không được làm biến trần dòng sau
/// bị coi là truy cập thành viên.
#[test]
fn st1257_comment_cham_dong_truoc_khong_loc_bien_cuc_bo() {
    let d = tmp("rename-comment-dot");
    let f = d.join("a.vis");
    let text = "fn f():\n    let x = 1\n    # comment.\n    x + 1\n    print(x)\n";
    std::fs::write(&f, text).unwrap();
    let uri = uri_file(&f);
    let root_uri = uri_file(&d);
    let vao = format!(
        "{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&uri, text)),
        khung(&rename_req(2, &uri, 1, 8, "y")),
        khung(&refs_req(3, &uri, 1, 8)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(4)),
            ("method", s("shutdown"))
        ]))),
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let ren = frame_id(&out, 2);
    for line in [1, 3, 4] {
        assert!(
            ren.contains(&format!("\"line\":{line}")),
            "thiếu dòng {line}: {ren}"
        );
    }
    let refs = frame_id(&out, 3);
    for line in [1, 3, 4] {
        assert!(
            refs.contains(&format!("\"line\":{line}")),
            "thiếu ref dòng {line}: {refs}"
        );
    }
}

/// **ST-1295** — references/rename trên `let` cấp kịch bản chỉ chạm biến thật, không lẫn khai báo
/// trường `type P: x: int`, nhãn record `P{x: 1}` hay truy cập thành viên `p.x`; không lan tệp khác.
#[test]
fn st1295_bien_cap_kich_ban_khong_lan_truong_thanh_vien_va_tep_khac() {
    let d = tmp("st1295-script-binding");
    let a = d.join("a.vis");
    let b = d.join("b.vis");
    let text = "type P:\n    x: int\n\nlet p = P{x: 1}\nlet x = 2\nprint(p.x)\nprint(x)\n";
    let khac = "let x = 9\nprint(x)\n";
    std::fs::write(&a, text).unwrap();
    std::fs::write(&b, khac).unwrap();
    let a_uri = uri_file(&a);
    let b_uri = uri_file(&b);
    let root_uri = uri_file(&d);
    let vao = format!(
        "{}{}{}{}{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("initialized")),
            ("params", m(vec![]))
        ]))),
        khung(&did_open(&a_uri, text)),
        khung(&did_open(&b_uri, khac)),
        khung(&refs_req(2, &a_uri, 4, 4)),
        khung(&rename_req(3, &a_uri, 6, 6, "y")),
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(4)),
            ("method", s("shutdown"))
        ]))),
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let refs = frame_id(&out, 2);
    assert!(
        refs.contains("\"line\":4") && refs.contains("\"line\":6"),
        "thiếu tham chiếu biến cấp kịch bản: {refs}"
    );
    for line in [1, 3, 5] {
        assert!(
            !refs.contains(&format!("\"line\":{line}")),
            "references lấn dòng {line}: {refs}"
        );
    }
    assert!(!refs.contains(&b_uri), "references lan tệp khác: {refs}");
    let ren = frame_id(&out, 3);
    assert_eq!(
        ren.matches("\"newText\":\"y\"").count(),
        2,
        "rename phải đúng 2 edit: {ren}"
    );
    assert!(
        ren.contains("\"line\":4") && ren.contains("\"line\":6"),
        "thiếu edit biến cấp kịch bản: {ren}"
    );
    for line in [1, 3, 5] {
        assert!(
            !ren.contains(&format!("\"line\":{line}")),
            "rename lấn dòng {line}: {ren}"
        );
    }
    assert!(!ren.contains(&b_uri), "rename lan tệp khác: {ren}");
}
