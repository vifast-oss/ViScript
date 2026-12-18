// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1307 (VD-953)** — `textDocument/documentLink`: liên kết đường dẫn module địa phương
//! trong `use`/`from` tới tệp `.vis`/`.vish` có thật; bỏ qua `std`, `pkg`, tệp thiếu.
//!
//! Snapshot từng phần kiểm: capability `documentLinkProvider`, range đúng token đường dẫn
//! (0-based UTF-16), target URI tuyệt đối, thứ tự nguồn; URI chưa mở ⇒ `[]`; thiếu params ⇒
//! `-32602`. **Đỏ-trước** trước khi thêm handler: method rơi vào nhánh lạ ⇒ `-32601`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use vis_core::value::Value;

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-lsp-link-{tag}-{}-{}",
        std::process::id(),
        DEM.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn uri(d: &Path, ten: &str) -> String {
    let p = d.join(ten).to_string_lossy().to_string();
    if std::env::consts::OS == "windows" {
        format!("file:///{}", p.replace('\\', "/"))
    } else {
        format!("file://{p}")
    }
}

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

fn did_open(u: &str, text: &str) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("method", s("textDocument/didOpen")),
        (
            "params",
            m(vec![(
                "textDocument",
                m(vec![
                    ("uri", s(u)),
                    ("languageId", s("viscript")),
                    ("version", Value::Int(1)),
                    ("text", s(text)),
                ]),
            )]),
        ),
    ]))
}

fn doc_link(id: i64, u: &str) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(id)),
        ("method", s("textDocument/documentLink")),
        ("params", m(vec![("textDocument", m(vec![("uri", s(u))]))])),
    ]))
}

fn frame_cuoi(out: &str) -> String {
    let i = out.rfind("Content-Length: ").expect("có frame");
    let j = out[i..].find("\r\n\r\n").expect("header") + i + 4;
    out[j..].to_string()
}

fn range(l0: i64, c0: i64, l1: i64, c1: i64) -> Value {
    m(vec![
        (
            "start",
            m(vec![
                ("line", Value::Int(l0)),
                ("character", Value::Int(c0)),
            ]),
        ),
        (
            "end",
            m(vec![
                ("line", Value::Int(l1)),
                ("character", Value::Int(c1)),
            ]),
        ),
    ])
}

#[test]
fn lsp_document_link_module_dia_phuong() {
    let d = tam("local");
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::create_dir_all(d.join("lib")).unwrap();
    std::fs::write(d.join("util.vis"), "pub fn tinh() -> int:\n    1\n").unwrap();
    std::fs::write(d.join("sub/helper.vish"), "pub fn giup() -> int:\n    2\n").unwrap();
    std::fs::write(d.join("lib/db.vis"), "pub fn mo() -> int:\n    3\n").unwrap();
    let text =
        "use ./util\nfrom ./sub/helper use giup\nuse std/fs\nuse ./khong_ton_tai\nuse ./lib: db\n";
    let u = uri(&d, "main.vis");
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(&u, text)),
        khung(&doc_link(2, &u))
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(err, "");
    assert!(
        out.contains(r#""documentLinkProvider":{"resolveProvider":false}"#),
        "thiếu capability documentLinkProvider: {out}"
    );
    let tra = Value::list(vec![
        m(vec![
            ("range", range(0, 4, 0, 10)),
            ("target", s(&uri(&d, "util.vis"))),
        ]),
        m(vec![
            ("range", range(1, 5, 1, 17)),
            ("target", s(&uri(&d, "sub/helper.vish"))),
        ]),
        m(vec![
            ("range", range(4, 11, 4, 13)),
            ("target", s(&uri(&d, "lib/db.vis"))),
        ]),
    ]);
    let muon = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(2)),
        ("result", tra),
    ]));
    assert_eq!(frame_cuoi(&out), muon);
}

#[test]
fn lsp_document_link_chua_mo_va_thieu_params() {
    let u = "file:///khong-mo.vis";
    let vao = format!("{}{}", khung(&init()), khung(&doc_link(2, u)));
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(frame_cuoi(&out), r#"{"jsonrpc":"2.0","id":2,"result":[]}"#);

    let thieu = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(3)),
        ("method", s("textDocument/documentLink")),
        ("params", m(vec![])),
    ]));
    let vao2 = format!("{}{}", khung(&init()), khung(&thieu));
    let (code2, out2, err2) = chay(&vao2);
    assert_eq!(code2, 0, "stderr: {err2}");
    assert_eq!(
        frame_cuoi(&out2),
        r#"{"jsonrpc":"2.0","id":3,"error":{"code":-32602,"message":"tham số không hợp lệ","data":null}}"#
    );
}

/// **ST-1314 (VD-958)** — `documentLink` cũng trả URL `http(s)` trong chú thích/chuỗi, cắt dấu
/// câu cuối URL; giữ thứ tự nguồn và không đụng liên kết module.
#[test]
fn lsp_document_link_url_trong_chu_thich_va_chuoi() {
    let text = "# xem https://example.com/a?b=1.\nfn main():\n    let u = \"http://localhost:8080/health\"\n";
    let uri = "file:///a.vis";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(uri, text)),
        khung(&doc_link(2, uri))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(err, "");
    let tra = Value::list(vec![
        m(vec![
            ("range", range(0, 6, 0, 31)),
            ("target", s("https://example.com/a?b=1")),
        ]),
        m(vec![
            ("range", range(2, 13, 2, 41)),
            ("target", s("http://localhost:8080/health")),
        ]),
    ]);
    let muon = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(2)),
        ("result", tra),
    ]));
    assert_eq!(frame_cuoi(&out), muon);
}
