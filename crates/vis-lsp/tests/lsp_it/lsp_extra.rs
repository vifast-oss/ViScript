// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-274/ST-275** — hover biến thể enum + `textDocument/foldingRange`.
//!
//! Tách khỏi `lsp.rs` để giữ R1 (≤1500 dòng/tệp); harness tối thiểu giống `lsp.rs`.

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
fn frame_cuoi(out: &str) -> String {
    let i = out.rfind("Content-Length: ").expect("có frame");
    let j = out[i..].find("\r\n\r\n").expect("header") + i + 4;
    out[j..].to_string()
}

const URI: &str = "file:///a.vis";

// ===== ST-274: hover biến thể enum =====

/// Ca 34 — hover `A` trong nhánh `match` ⇒ nêu biến thể của enum `E`.
#[test]
fn lsp_hover_bien_the_enum() {
    let text = "enum E:\n    A\n\nfn f(e: E) -> int:\n    match e:\n        A: 1\n\nfn main():\n    print(f(A))\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&hover(2, URI, 5, 9))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains("biến thể của"),
        "hover phải nêu biến thể enum: {body}"
    );
    assert!(body.contains("E"), "hover phải nêu enum E: {body}");
}

// ===== ST-275: foldingRange =====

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

/// Ca 35 — hai hàm nhiều dòng ⇒ ít nhất 2 vùng gấp bắt đầu dòng 0 và 3.
#[test]
fn lsp_folding_range_hai_ham() {
    let text = "fn add(a: int) -> int:\n    a\n\nfn main():\n    print(add(1))\n";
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
        body.starts_with(r#"{"jsonrpc":"2.0","id":2,"result":["#),
        "frame folding: {body}"
    );
    assert!(body.contains(r#""startLine":0"#), "thiếu fn add: {body}");
    assert!(body.contains(r#""startLine":3"#), "thiếu fn main: {body}");
}
// ===== ST-276: completion sau module std.* =====

/// Ca 36 — `fs.` ⇒ gợi ý hàm của `std.fs` (kể cả helper mới).
#[test]
fn lsp_completion_sau_module_fs() {
    let text = "use std/fs\n\nfs.";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(2, URI, 2, 3))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""label":"read_lines""#),
        "thiếu read_lines: {body}"
    );
    assert!(body.contains(r#""label":"append""#), "thiếu append: {body}");
}

/// Ca 37 — `sqlite.` ⇒ gợi ý `query_one`.
#[test]
fn lsp_completion_sau_module_sqlite() {
    let text = "use std/sqlite\n\nsqlite.";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(2, URI, 2, 7))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""label":"query_one""#),
        "thiếu query_one: {body}"
    );
}

/// **B5 (VD-764)** — `m.` gộp phương thức lõi `map.entries` (không có hàm `std/map.entries`).
#[test]
fn lsp_completion_map_entries_loi() {
    let text = "fn main():\n    let m: map[str, int] = {\"a\": 1}\n    m.\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(2, URI, 2, 6))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""label":"entries""#),
        "thiếu map.entries: {body}"
    );
    assert!(
        body.contains(r#""label":"len""#),
        "phải còn map.len từ FUNCS: {body}"
    );
}

fn completion(id: i64, uri: &str, line: i64, ch: i64) -> String {
    req_vi_tri(id, "textDocument/completion", uri, line, ch)
}

// ===== ST-280: prepareRename =====

fn prepare(id: i64, uri: &str, line: i64, ch: i64) -> String {
    req_vi_tri(id, "textDocument/prepareRename", uri, line, ch)
}

/// Ca — `add` là định danh hợp lệ ⇒ `{range, placeholder}`.
#[test]
fn lsp_prepare_rename_hop_le() {
    let text = "fn add(a: int) -> int:\n    a\n\nfn main():\n    add(1)\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&prepare(2, URI, 0, 4))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""placeholder":"add""#),
        "thiếu placeholder: {body}"
    );
    assert!(body.contains(r#""range""#), "thiếu range: {body}");
}

/// Ca — từ khoá `fn` ⇒ `result:null`.
#[test]
fn lsp_prepare_rename_tu_khoa_null() {
    let text = "fn main():\n    print(1)\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&prepare(2, URI, 0, 0))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(
        frame_cuoi(&out),
        r#"{"jsonrpc":"2.0","id":2,"result":null}"#
    );
}

// ===== ST-282: documentHighlight =====

fn highlight(id: i64, uri: &str, line: i64, ch: i64) -> String {
    req_vi_tri(id, "textDocument/documentHighlight", uri, line, ch)
}

/// Ca — `add` xuất hiện 2 lần ⇒ 2 highlight kind 1.
#[test]
fn lsp_document_highlight_dem_hai() {
    let text = "fn add(a: int) -> int:\n    a\n\nfn main():\n    print(add(1))\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&highlight(2, URI, 4, 10))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.starts_with(r#"{"jsonrpc":"2.0","id":2,"result":["#),
        "frame: {body}"
    );
    assert_eq!(
        body.matches(r#""kind":1"#).count(),
        2,
        "phải có 2 highlight: {body}"
    );
}

// ===== ST-305: completion `std.` (module) =====

/// Ca — `std.` ⇒ gợi ý module (`fs`, `str`, …), không chỉ hàm sau `fs.`.
#[test]
fn lsp_completion_sau_std_lieu_module() {
    let text = "use std/fs\n\nstd.";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&completion(2, URI, 2, 4))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains(r#""label":"fs""#), "thiếu module fs: {body}");
    assert!(
        body.contains(r#""label":"str""#),
        "thiếu module str: {body}"
    );
}

// ===== ST-913: params thiếu ⇒ -32602, shutdown, double initialize =====

#[test]
fn lsp_thieu_params_tra_32602_khong_treo() {
    let text = "fn add(a: int) -> int:\n    a\n\nfn main():\n    print(add(1))\n";
    let thieu_completion = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(42)),
        ("method", s("textDocument/completion")),
        (
            "params",
            m(vec![("textDocument", m(vec![("uri", s(URI))]))]),
        ),
    ]));
    let thieu_doc_symbol = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(44)),
        ("method", s("textDocument/documentSymbol")),
        ("params", m(vec![])),
    ]));
    let thieu_rename = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(45)),
        ("method", s("textDocument/rename")),
        (
            "params",
            m(vec![
                ("textDocument", m(vec![("uri", s(URI))])),
                ("position", pos(0, 4)),
            ]),
        ),
    ]));
    let thong_bao_thieu = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("method", s("textDocument/completion")),
        ("params", m(vec![])),
    ]));
    let sai_kieu = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(46)),
        ("method", s("textDocument/hover")),
        (
            "params",
            m(vec![
                ("textDocument", m(vec![("uri", s(URI))])),
                (
                    "position",
                    m(vec![("line", s("0")), ("character", Value::Int(4))]),
                ),
            ]),
        ),
    ]));
    let thieu_params = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(47)),
        ("method", s("textDocument/hover")),
    ]));
    let vao = format!(
        "{}{}{}{}{}{}{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&thieu_completion),
        khung(&thieu_doc_symbol),
        khung(&thieu_rename),
        khung(&thong_bao_thieu),
        khung(&sai_kieu),
        khung(&thieu_params),
        khung(&hover(43, URI, 0, 4))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    for id in [42, 44, 45, 46, 47] {
        let f = format!(
            r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32602,"message":"tham số không hợp lệ","data":null}}}}"#
        );
        assert!(out.contains(&f), "thiếu frame -32602 id {id}: {out}");
    }
    assert_eq!(
        out.matches(r#""code":-32602"#).count(),
        5,
        "notification không được sinh frame: {out}"
    );
    let body = frame_cuoi(&out);
    assert!(
        body.starts_with(r#"{"jsonrpc":"2.0","id":43,"result""#),
        "server phải còn sống sau lỗi params: {body}"
    );
}

#[test]
fn lsp_sau_shutdown_bi_chan() {
    let shutdown = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(90)),
        ("method", s("shutdown")),
        ("params", m(vec![])),
    ]));
    let exit = so(&m(vec![("jsonrpc", s("2.0")), ("method", s("exit"))]));
    let vao = format!(
        "{}{}{}{}{}",
        khung(&init()),
        khung(&shutdown),
        khung(&hover(91, URI, 0, 4)),
        khung(&did_open(URI, "fn main():\n    pass\n")),
        khung(&exit)
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "exit sau shutdown phải mã 0; stderr: {err}");
    assert!(
        out.contains(
            r#"{"jsonrpc":"2.0","id":91,"error":{"code":-32600,"message":"server đã shutdown","data":null}}"#
        ),
        "request sau shutdown phải nhận -32600: {out}"
    );
    assert!(
        !out.contains(r#""id":91,"result""#),
        "không được xử lý request sau shutdown: {out}"
    );
}

#[test]
fn lsp_selection_range_thieu_params_tra_32602() {
    let text = "fn main():\n    let x = 1\n";
    let thieu = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(48)),
        ("method", s("textDocument/selectionRange")),
        (
            "params",
            m(vec![("textDocument", m(vec![("uri", s(URI))]))]),
        ),
    ]));
    let vao = format!(
        "{}{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&thieu),
        khung(&hover(49, URI, 0, 3))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(
        out.contains(
            r#"{"jsonrpc":"2.0","id":48,"error":{"code":-32602,"message":"tham số không hợp lệ","data":null}}"#
        ),
        "selectionRange thiếu positions phải nhận -32602: {out}"
    );
    assert!(
        frame_cuoi(&out).starts_with(r#"{"jsonrpc":"2.0","id":49,"result""#),
        "server phải còn sống: {out}"
    );
}

#[test]
fn lsp_content_length_trung_khac_gia_tri_thoat_1() {
    let body = r#"{"jsonrpc":"2.0","id":2,"method":"shutdown","params":{}}"#;
    let bad = format!(
        "Content-Length: {}\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body.len() + 1,
        body
    );
    let vao = format!("{}{}", khung(&init()), bad);
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 1, "frame hỏng phải thoát lỗi: stderr={err}");
    assert!(
        err.contains("trùng khác giá trị"),
        "stderr phải nêu trùng khác giá trị: {err}"
    );
    assert!(
        !out.contains("\"id\":2"),
        "không được trả lời frame hỏng: {out}"
    );
}

fn init_voi_params(params: Value) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(1)),
        ("method", s("initialize")),
        ("params", params),
    ]))
}

#[test]
fn lsp_locale_en_dich_publish_diagnostics() {
    let text = "fn main():\n    let x: int = \"a\"\n";
    let init_en = init_voi_params(m(vec![("locale", s("en-US"))]));
    let vao = format!("{}{}", khung(&init_en), khung(&did_open(URI, text)));
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("expected `int`"), "thiếu bản dịch en: {out}");
    assert!(!out.contains("khai báo"), "còn tiếng Việt: {out}");
}

#[test]
fn lsp_khong_locale_giu_tieng_viet() {
    let text = "fn main():\n    let x: int = \"a\"\n";
    let vao = format!("{}{}", khung(&init()), khung(&did_open(URI, text)));
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(
        out.contains("khai báo"),
        "mặc định phải giữ tiếng Việt: {out}"
    );
    assert!(out.contains("VS0412"), "thiếu mã VS0412: {out}");
}

/// **ST-984** — `ja_JP` được chuẩn hoá tại lớp LSP và dịch diagnostic (st973-T2).
#[test]
fn lsp_locale_ja_jp_dich_publish_diagnostics() {
    let text = "fn main():\n    let x: int = \"a\"\n";
    let init_ja = init_voi_params(m(vec![("locale", s("ja_JP"))]));
    let vao = format!("{}{}", khung(&init_ja), khung(&did_open(URI, text)));
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("型の不一致"), "thiếu bản dịch ja: {out}");
    assert!(out.contains("VS0412"), "thiếu mã VS0412: {out}");
    assert!(!out.contains("khai báo"), "còn tiếng Việt: {out}");
}

/// **ST-984** — locale lạ rơi xuống mặc định Vi thay vì lỗi/rỗng (st973-T2).
#[test]
fn lsp_locale_la_roi_xuong_mac_dinh_vi() {
    let text = "fn main():\n    let x: int = \"a\"\n";
    let init_la = init_voi_params(m(vec![("locale", s("xx"))]));
    let vao = format!("{}{}", khung(&init_la), khung(&did_open(URI, text)));
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("khai báo"), "locale lạ phải rơi về Vi: {out}");
    assert!(out.contains("VS0412"), "thiếu mã VS0412: {out}");
}

#[test]
fn lsp_initialize_lan_hai_bi_chan() {
    let init2 = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(2)),
        ("method", s("initialize")),
        ("params", m(vec![])),
    ]));
    let vao = format!(
        "{}{}{}{}",
        khung(&init()),
        khung(&init2),
        khung(&did_open(URI, "fn main():\n    pass\n")),
        khung(&hover(3, URI, 0, 4))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(
        out.contains(
            r#"{"jsonrpc":"2.0","id":2,"error":{"code":-32600,"message":"đã initialize","data":null}}"#
        ),
        "initialize lần hai phải nhận -32600: {out}"
    );
    assert!(
        frame_cuoi(&out).starts_with(r#"{"jsonrpc":"2.0","id":3,"result""#),
        "phiên đầu phải còn sống: {out}"
    );
}

/// **ST-1194** — documentHighlight tôn trọng phạm vi cục bộ như rename/references.
#[test]
fn st1194_document_highlight_chi_trong_pham_vi_ham() {
    let nguon = "fn a():\n    let x = 1\n    print(x)\n\nfn b():\n    let x = 2\n    print(x)\n";
    let hl = format!(
        r#"{{"jsonrpc":"2.0","id":2,"method":"textDocument/documentHighlight","params":{{"textDocument":{{"uri":"{URI}"}},"position":{{"line":2,"character":10}}}}}}"#
    );
    let vao = format!(
        "{}{}{}{}",
        khung(&init()),
        khung(&did_open(URI, nguon)),
        khung(&hl),
        ""
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let cuoi = frame_cuoi(&out);
    assert_eq!(
        cuoi.matches("\"kind\":1").count(),
        2,
        "chỉ 2 highlight: {cuoi}"
    );
    assert!(!cuoi.contains("\"line\":5"), "không chạm fn b: {cuoi}");
    assert!(!cuoi.contains("\"line\":6"), "không chạm fn b: {cuoi}");
}

/// **ST-1196** — `prepareRename` từ chối định danh discard `_`.
#[test]
fn st1196_prepare_rename_discard_underscore_null() {
    let text = "fn main():\n    let _ = 1\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&prepare(2, URI, 1, 8))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(
        frame_cuoi(&out),
        r#"{"jsonrpc":"2.0","id":2,"result":null}"#
    );
}

/// **ST-1257** — `prepareRename` từ chối từ nằm trong chuỗi/chú thích (đồng bộ với rename).
#[test]
fn st1257_prepare_rename_chuoi_va_chu_thich_null() {
    let text = "fn main():\n    print(\"hello\")\n    # hello\n";
    for (line, ch) in [(1, 12), (2, 7)] {
        let vao = format!(
            "{}{}{}",
            khung(&init()),
            khung(&did_open(URI, text)),
            khung(&prepare(2, URI, line, ch))
        );
        let (code, out, err) = chay(&vao);
        assert_eq!(code, 0, "stderr: {err}");
        assert_eq!(
            frame_cuoi(&out),
            r#"{"jsonrpc":"2.0","id":2,"result":null}"#,
            "line {line} ch {ch} không phải Ident"
        );
    }
}

/// **ST-1257** — documentHighlight phạm vi cục bộ không chạm trường `.x` trong `p.x`.
#[test]
fn st1257_highlight_khong_cham_truong_thanh_vien() {
    let nguon = "type P:\n    x: int\n\nfn f(p: P):\n    let x = 1\n    print(p.x)\n    print(x)\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, nguon)),
        khung(&highlight(2, URI, 4, 8))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let cuoi = frame_cuoi(&out);
    assert_eq!(
        cuoi.matches("\"kind\":1").count(),
        2,
        "chỉ 2 highlight: {cuoi}"
    );
    assert!(!cuoi.contains("\"line\":5"), "highlight chạm p.x: {cuoi}");
    assert!(
        !cuoi.contains("\"line\":1"),
        "highlight chạm trường: {cuoi}"
    );
}

/// **ST-1261** — hover dịch nhãn (trường, phương thức lõi, từ khoá) theo locale `initialize`.
#[test]
fn st1261_hover_nhan_theo_locale() {
    let text =
        "type P:\n    x: int\n\nfn f(p: P, xs: list[int]):\n    print(p.x)\n    print(xs.get(0))\n";
    let init_en = init_voi_params(m(vec![("locale", s("en-US"))]));
    let vao = format!(
        "{}{}{}{}",
        khung(&init_en),
        khung(&did_open(URI, text)),
        khung(&hover(2, URI, 4, 12)),
        khung(&hover(3, URI, 5, 15))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("field of `P`"), "thiếu nhãn trường en: {out}");
    assert!(
        out.contains("core method of `list`"),
        "thiếu nhãn phương thức lõi en: {out}"
    );
    assert!(
        !out.contains("trường của") && !out.contains("phương thức lõi"),
        "còn tiếng Việt: {out}"
    );

    let vao_vi = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&hover(2, URI, 4, 12))
    );
    let (code, out, err) = chay(&vao_vi);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("trường của `P`"), "mặc định vi: {out}");
}

/// **ST-1295** — documentHighlight trên biến cấp kịch bản không chạm trường/nhãn record/thành viên.
#[test]
fn st1295_highlight_bien_cap_kich_ban_khong_lan_thanh_vien() {
    let nguon = "type P:\n    x: int\n\nlet p = P{x: 1}\nlet x = 2\nprint(p.x)\nprint(x)\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, nguon)),
        khung(&highlight(2, URI, 6, 6))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let cuoi = frame_cuoi(&out);
    assert_eq!(
        cuoi.matches("\"kind\":1").count(),
        2,
        "chỉ 2 highlight: {cuoi}"
    );
    for line in [1, 3, 5] {
        assert!(
            !cuoi.contains(&format!("\"line\":{line}")),
            "highlight lấn dòng {line}: {cuoi}"
        );
    }
}

// ===== ST-1313 (VD-957): signatureHelp cho phương thức impl/trait =====

/// Gọi `p.cong(2` ⇒ chữ ký phương thức `fn cong(self, y: int) -> int`, activeParameter=1.
#[test]
fn lsp_signature_help_phuong_thuc_impl() {
    let text = "type P:\n    x: int\n\nimpl P:\n    fn cong(self, y: int) -> int:\n        self.x + y\n\nfn main():\n    let p = P(x: 1)\n    print(p.cong(2))\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/signatureHelp", URI, 9, 18))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""label":"fn cong(self, y: int) -> int""#),
        "thiếu chữ ký phương thức: {body}"
    );
    assert!(
        body.contains(r#""parameters":[{"label":"self"},{"label":"y: int"}]"#),
        "thiếu tham số phương thức: {body}"
    );
    assert!(
        body.contains(r#""activeParameter":1"#),
        "activeParameter phải là 1: {body}"
    );
}

// ===== ST-1320 (VD-960): completion đường dẫn module trong use/from =====

#[test]
fn lsp_completion_use_std_va_tuong_doi() {
    // std/ ⇒ danh sách module; std/sq ⇒ lọc còn sqlite.
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, "use std/\n")),
        khung(&completion(2, URI, 0, 8))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    for m in ["fs", "str", "sqlite"] {
        assert!(
            body.contains(&format!("\"label\":\"{m}\"")),
            "thiếu module `{m}`: {body}"
        );
    }
    assert!(body.contains(r#""detail":"std/fs""#), "{body}");

    let vao2 = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, "use std/sq\n")),
        khung(&completion(2, URI, 0, 10))
    );
    let (code2, out2, err2) = chay(&vao2);
    assert_eq!(code2, 0, "stderr: {err2}");
    let body2 = frame_cuoi(&out2);
    assert!(body2.contains(r#""label":"sqlite""#), "{body2}");
    assert!(
        !body2.contains(r#""label":"fs""#),
        "lọt module khác: {body2}"
    );

    // Đường dẫn tương đối: thư mục `sub/`, file `.vis`/`.vish` bỏ đuôi, bỏ file khác.
    let d = std::env::temp_dir().join(format!("vis-lsp-usecomp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("lib/sub")).unwrap();
    std::fs::write(d.join("lib/util.vis"), "pub fn f() -> int:\n    1\n").unwrap();
    std::fs::write(d.join("lib/sub/aux.vish"), "pub fn g() -> int:\n    2\n").unwrap();
    std::fs::write(d.join("lib/note.txt"), "x").unwrap();
    let u = if cfg!(windows) {
        format!(
            "file:///{}",
            d.join("main.vis").display().to_string().replace('\\', "/")
        )
    } else {
        format!("file://{}/main.vis", d.display())
    };
    let src = "use ./lib/\n";
    let vao3 = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(&u, src)),
        khung(&completion(2, &u, 0, 10))
    );
    let (code3, out3, err3) = chay(&vao3);
    let body3 = frame_cuoi(&out3);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code3, 0, "stderr: {err3}");
    assert!(
        body3.contains(r#""label":"sub/""#),
        "thiếu thư mục: {body3}"
    );
    assert!(body3.contains(r#""label":"util""#), "thiếu util: {body3}");
    assert!(!body3.contains("note"), "lọt file .txt: {body3}");

    // `from ./lib/su` ⇒ đúng đoạn cuối; `use ./lib/ut` ⇒ đúng file `.vis`.
    let d2 = std::env::temp_dir().join(format!("vis-lsp-usecomp2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d2);
    std::fs::create_dir_all(d2.join("lib/sub")).unwrap();
    std::fs::write(d2.join("lib/util.vis"), "pub fn f() -> int:\n    1\n").unwrap();
    let u2 = if cfg!(windows) {
        format!(
            "file:///{}",
            d2.join("main.vis").display().to_string().replace('\\', "/")
        )
    } else {
        format!("file://{}/main.vis", d2.display())
    };
    let vao4 = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(&u2, "from ./lib/su\n")),
        khung(&completion(2, &u2, 0, 13))
    );
    let (code4, out4, err4) = chay(&vao4);
    let body4 = frame_cuoi(&out4);
    assert_eq!(code4, 0, "stderr: {err4}");
    assert!(body4.contains(r#""label":"sub/""#), "{body4}");
    assert!(!body4.contains(r#""label":"util""#), "{body4}");
    let vao5 = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(&u2, "use ./lib/ut\n")),
        khung(&completion(2, &u2, 0, 12))
    );
    let (code5, out5, err5) = chay(&vao5);
    let body5 = frame_cuoi(&out5);
    let _ = std::fs::remove_dir_all(&d2);
    assert_eq!(code5, 0, "stderr: {err5}");
    assert!(body5.contains(r#""label":"util""#), "{body5}");
    assert!(!body5.contains(r#""label":"sub/""#), "{body5}");
}

/// **ST-1324 (VD-963)** — `foldingRange` gộp cụm ≥2 dòng chú thích đứng riêng liên tiếp
/// (`kind: "comment"`), không gộp một dòng lẻ, không nhầm `#` trong chuỗi nhiều dòng.
#[test]
fn lsp_folding_range_khoi_chu_thich() {
    let text = "# dòng 1\n# dòng 2\n# dòng 3\n\nfn demo():\n    print(1)\n\nlet s = \"\"\"\n# không phải chú thích 1\n# không phải chú thích 2\n\"\"\"\n# lẻ\n";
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
        body.contains(r#"{"startLine":0,"endLine":2,"kind":"comment"}"#),
        "thiếu vùng chú thích: {body}"
    );
    assert!(
        body.contains(r#"{"startLine":4,"#),
        "thiếu vùng fn demo: {body}"
    );
    assert!(
        !body.contains(r#""startLine":8"#) && !body.contains(r#""startLine":9"#),
        "không được gộp # trong chuỗi nhiều dòng: {body}"
    );
    assert!(
        !body.contains(r#""startLine":11,"endLine":11"#),
        "một dòng chú thích lẻ không gộp: {body}"
    );
}

// ===== ST-1325 (VD-964): signatureHelp cho std module + phương thức lõi/sugar =====

#[test]
fn lsp_signature_help_std_va_phuong_loi() {
    let text = "use std/str\n\nlet s: str = \"abc\"\nlet x = str.trim(s)\nlet y = s.upper()\nlet z = s.center(5, \"*\")\n";
    // `str.trim(` (dòng 3, cột 17): chữ ký std module, activeParameter 0.
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/signatureHelp", URI, 3, 17))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains(r#""label":"str.trim(str) -> str""#), "{body}");
    assert!(body.contains(r#""parameters":[{"label":"str"}]"#), "{body}");
    assert!(body.contains(r#""activeParameter":0"#), "{body}");

    // `s.upper(` (dòng 4, cột 16): phương thức lõi trên biến kiểu str.
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/signatureHelp", URI, 4, 16))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""label":"str.upper(str) -> str""#),
        "{body}"
    );
    assert!(body.contains(r#""activeParameter":0"#), "{body}");

    // `s.center(5, ` (dòng 5, cột 20): sugar std/str, bù receiver ⇒ activeParameter 2.
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text)),
        khung(&req_vi_tri(2, "textDocument/signatureHelp", URI, 5, 20))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""label":"str.center(str, int, str) -> str""#),
        "{body}"
    );
    assert!(
        body.contains(r#""parameters":[{"label":"str"},{"label":"int"},{"label":"str"}]"#),
        "{body}"
    );
    assert!(body.contains(r#""activeParameter":2"#), "{body}");

    // `p.basename(` (dòng 6): sugar path trên biến kiểu path.
    let text2 = "let p: path = p\"/a/b\"\nlet n = p.basename()\n";
    let vao = format!(
        "{}{}{}",
        khung(&init()),
        khung(&did_open(URI, text2)),
        khung(&req_vi_tri(2, "textDocument/signatureHelp", URI, 1, 19))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""label":"path.basename(str | path) -> str""#),
        "{body}"
    );
}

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
