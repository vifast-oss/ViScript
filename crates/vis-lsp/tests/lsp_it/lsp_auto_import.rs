// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1374 (ADR-040)** — regression tests auto-import `use std/<module>`:
//! completion (`additionalTextEdits`) + codeAction quick-fix, vị trí sau pragma/comment,
//! không thêm trùng, tên module lạ không gợi ý.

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
fn completion(id: i64, uri: &str, line: i64, ch: i64) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(id)),
        ("method", s("textDocument/completion")),
        (
            "params",
            m(vec![
                ("textDocument", m(vec![("uri", s(uri))])),
                ("position", pos(line, ch)),
            ]),
        ),
    ]))
}
fn code_action(id: i64, uri: &str, ctx: Value) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(id)),
        ("method", s("textDocument/codeAction")),
        (
            "params",
            m(vec![
                ("textDocument", m(vec![("uri", s(uri))])),
                ("range", m(vec![("start", pos(0, 0)), ("end", pos(0, 0))])),
                ("context", ctx),
            ]),
        ),
    ]))
}
fn frame_cuoi(out: &str) -> &str {
    let i = out.rfind("Content-Length: ").expect("có frame");
    let j = out[i..].find("\r\n\r\n").expect("header") + i + 4;
    &out[j..]
}
fn lay<'a>(kv: &'a [(Value, Value)], khoa: &str) -> Option<&'a Value> {
    kv.iter().find_map(|(k, v)| match k {
        Value::Str(x) if x == khoa => Some(v),
        _ => None,
    })
}
fn ket_qua(body: &str) -> Vec<Value> {
    let v = vis_core::json::decode(body).expect("JSON hợp lệ");
    let Value::Map(kv) = &v else {
        panic!("frame phải là object: {body}");
    };
    match lay(kv, "result") {
        Some(Value::List(xs)) => xs.to_vec(),
        other => panic!("result phải là mảng: {other:?} / {body}"),
    }
}
fn truong_chuoi<'a>(kv: &'a [(Value, Value)], khoa: &str) -> &'a str {
    match lay(kv, khoa) {
        Some(Value::Str(x)) => x,
        _ => panic!("thiếu chuỗi `{khoa}`"),
    }
}
fn truong_int(kv: &[(Value, Value)], khoa: &str) -> i64 {
    match lay(kv, khoa) {
        Some(Value::Int(n)) => *n,
        _ => panic!("thiếu số `{khoa}`"),
    }
}
/// Edit auto-import của item: `(line_start, char_start, new_text)`.
fn edit_auto_import(item: &Value) -> Option<(i64, i64, String)> {
    let Value::Map(kv) = item else { return None };
    let edits = match lay(kv, "additionalTextEdits")? {
        Value::List(xs) => xs,
        _ => return None,
    };
    let e = edits.first()?;
    let Value::Map(ekv) = e else { return None };
    let range = match lay(ekv, "range")? {
        Value::Map(r) => r,
        _ => return None,
    };
    let start = match lay(range, "start")? {
        Value::Map(p) => p,
        _ => return None,
    };
    let end = match lay(range, "end")? {
        Value::Map(p) => p,
        _ => return None,
    };
    let line = truong_int(start, "line");
    let ch = truong_int(start, "character");
    assert_eq!(
        (truong_int(end, "line"), truong_int(end, "character")),
        (line, ch),
        "insertion range phải rỗng"
    );
    Some((line, ch, truong_chuoi(ekv, "newText").to_string()))
}

const URI: &str = "file:///a.vis";

/// Module chuẩn trần `fs` chưa `use`: completion gợi ý item kind 9 + `additionalTextEdits`
/// chèn `use std/fs` ngay sau SPDX/pragma đầu tệp (golden JSON-RPC).
#[test]
fn lsp_auto_import_completion_module_tran_them_use() {
    let text = "# SPDX-License-Identifier: MIT OR Apache-2.0\nfn main():\n    f\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(2, URI, 2, 5))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(
            r#"{"label":"fs","kind":9,"detail":"std/fs","additionalTextEdits":[{"range":{"start":{"line":1,"character":0},"end":{"line":1,"character":0}},"newText":"use std/fs\n"}]}"#
        ),
        "thiếu item module `fs` + additionalTextEdits đúng vị trí: {body}"
    );
    // Tên module lạ không bao giờ được gợi ý.
    assert!(!body.contains("khong_co"), "{body}");
}

/// Gọi `json.` chưa `use std/json`: item hàm mang additionalTextEdits chèn `use std/json`;
/// tương tự `time.now_ms` (`time.`).
#[test]
fn lsp_auto_import_completion_ham_theo_module() {
    let text = "# SPDX-License-Identifier: MIT OR Apache-2.0\nfn main():\n    json.d\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(2, URI, 2, 10))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let items = ket_qua(frame_cuoi(&out));
    let decode = items
        .iter()
        .find(|it| matches!(it, Value::Map(kv) if truong_chuoi(kv, "label") == "decode"))
        .unwrap_or_else(|| panic!("thiếu `decode`: {items:?}"));
    assert_eq!(
        edit_auto_import(decode),
        Some((1, 0, "use std/json\n".to_string())),
        "decode phải chèn use std/json sau SPDX"
    );

    let text_time = "fn main():\n    time.now\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text_time)),
        khung(&completion(3, URI, 1, 12))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let items = ket_qua(frame_cuoi(&out));
    let now = items
        .iter()
        .find(|it| matches!(it, Value::Map(kv) if truong_chuoi(kv, "label").starts_with("now")))
        .unwrap_or_else(|| panic!("thiếu now_ms: {items:?}"));
    assert_eq!(
        edit_auto_import(now),
        Some((0, 0, "use std/time\n".to_string()))
    );
}

/// Vị trí chèn sau **nhiều** dòng comment/pragma liền đầu tệp (trước dòng trống).
#[test]
fn lsp_auto_import_vi_tri_sau_nhieu_comment() {
    let text = "# SPDX-License-Identifier: MIT OR Apache-2.0\n# ghi chu\n\nfn main():\n    f\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(2, URI, 4, 5))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""newText":"use std/fs\n""#)
            && body.contains(r#""start":{"line":2,"character":0}"#),
        "phải chèn tại dòng 2 (sau 2 comment, trước dòng trống): {body}"
    );
}

/// Đã có `use std/json` ⇒ không thêm trùng (không có `additionalTextEdits` cho module đó).
#[test]
fn lsp_auto_import_khong_them_khi_da_co() {
    let text = "use std/json\n\nfn main():\n    json.d\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(2, URI, 3, 10))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    let items = ket_qua(body);
    assert!(
        items
            .iter()
            .any(|it| matches!(it, Value::Map(kv) if truong_chuoi(kv, "label") == "decode")),
        "thiếu decode: {body}"
    );
    for it in &items {
        assert_eq!(
            edit_auto_import(it),
            None,
            "không được thêm import trùng: {body}"
        );
    }
    assert!(!body.contains("additionalTextEdits"), "{body}");
}

/// Tên module lạ (`khong_co`) không được gợi ý module, không chèn `use std/khong_co`.
#[test]
fn lsp_auto_import_ten_module_la_khong_goi_y() {
    for text in ["fn main():\n    khong_co\n", "fn main():\n    khong_co.\n"] {
        let (line, ch) = if text.contains("khong_co.") {
            (1, 13)
        } else {
            (1, 12)
        };
        let vao = format!(
            "{}{}{}",
            khung(&init()),
            khung(&did_open(URI, text)),
            khung(&completion(2, URI, line, ch))
        );
        let (code, out, err) = chay(&vao);
        assert_eq!(code, 0, "stderr: {err}");
        let body = frame_cuoi(&out);
        assert!(!body.contains("khong_co"), "lọt tên module lạ: {body}");
        assert!(!body.contains("use std/khong_co"), "{body}");
    }
}

/// `codeAction` thêm `use std/<module>` cho `json.decode`/`time.now_ms`/`fs.read` chưa `use`,
/// chèn sau pragma/comment, không nhân đôi khi module đã `use`.
#[test]
fn lsp_auto_import_code_action_nhieu_module() {
    let text = "# SPDX-License-Identifier: MIT OR Apache-2.0\nfn main():\n    let a = json.decode(\"1\")\n    let b = time.now_ms()\n    let c = fs.read(\"x\")\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&code_action(
            2,
            URI,
            m(vec![("diagnostics", Value::list(vec![]))])
        ))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    for module in ["json", "time", "fs"] {
        let needle = format!(r#""newText":"use std/{module}\n""#);
        assert_eq!(
            body.matches(&needle).count(),
            1,
            "phải có đúng một quickfix `use std/{module}`: {body}"
        );
    }
    assert!(
        body.contains(r#""start":{"line":1,"character":0}"#),
        "phải chèn sau dòng SPDX (dòng 1): {body}"
    );

    let text2 =
        "use std/fs\n\nfn main():\n    let a = fs.read(\"x\")\n    let b = json.decode(\"1\")\n";
    let vao2 = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text2)),
        khung(&code_action(
            3,
            URI,
            m(vec![("diagnostics", Value::list(vec![]))])
        ))
    );
    let (code, out, err) = chay(&vao2);
    assert_eq!(code, 0, "stderr: {err}");
    let body2 = frame_cuoi(&out);
    assert!(
        body2.contains(r#""newText":"use std/json\n""#),
        "thiếu quickfix json: {body2}"
    );
    assert!(
        !body2.contains(r#""newText":"use std/fs\n""#),
        "không được thêm trùng use std/fs: {body2}"
    );
}

/// Quick-fix từ `context.diagnostics` (`VS0301` báo thiếu `use std/<module>`).
#[test]
fn lsp_auto_import_code_action_tu_chan_doan_vs0301() {
    let text = "fn main():\n    print(1)\n";
    let diag = m(vec![
        ("range", m(vec![("start", pos(0, 0)), ("end", pos(0, 0))])),
        ("severity", Value::Int(1)),
        ("code", s("VS0301")),
        (
            "message",
            s("không thấy tên `json`: module `std/json` chưa được `use`"),
        ),
    ]);
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&code_action(
            2,
            URI,
            m(vec![("diagnostics", Value::list(vec![diag]))])
        ))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""newText":"use std/json\n""#)
            && body.contains(r#""start":{"line":0,"character":0}"#),
        "thiếu quickfix từ VS0301: {body}"
    );
}

/// Module lạ trong code: không sinh quickfix `use std/khong_co`.
#[test]
fn lsp_auto_import_code_action_module_la_khong_goi_y() {
    let text = "fn main():\n    khong_co.read(\"x\")\n    let m = khong_co\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&code_action(
            2,
            URI,
            m(vec![("diagnostics", Value::list(vec![]))])
        ))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        !body.contains("use std/khong_co"),
        "không được gợi ý module lạ: {body}"
    );
}
