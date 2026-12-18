// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-277** — `workspace/symbol` qua `initialize.rootUri`.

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
    // Windows debug quét tệp biên 16 MiB chậm hơn 5 s; nới hạn chờ cho ca này (không đổi LSP).
    let han = Instant::now() + Duration::from_secs(30);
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

fn init_params(id: i64, params: Value) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(id)),
        ("method", s("initialize")),
        ("params", params),
    ]))
}

fn symbol(id: i64, query: &str) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(id)),
        ("method", s("workspace/symbol")),
        ("params", m(vec![("query", s(query))])),
    ]))
}

fn frame_cuoi(out: &str) -> String {
    let i = out.rfind("Content-Length: ").expect("có frame");
    let j = out[i..].find("\r\n\r\n").expect("header") + i + 4;
    out[j..].to_string()
}

#[test]
fn workspace_symbol_loc_theo_root() {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lsp-ws-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("sub")).expect("tmp");
    std::fs::write(d.join("a.vis"), "fn alpha():\n    print(1)\n").expect("a");
    std::fs::write(d.join("sub/b.vis"), "fn beta():\n    print(2)\n").expect("b");
    let uri = format!("file://{}", d.display());
    let vao = format!("{}{}", khung(&init_root(&uri)), khung(&symbol(2, "alph")));
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(!frame_cuoi(&out).is_empty());
    assert!(
        frame_cuoi(&out).starts_with(r#"{"jsonrpc":"2.0","id":2,"result":["#),
        "frame: {}",
        frame_cuoi(&out)
    );
    let body = frame_cuoi(&out);
    assert!(body.contains(r#""name":"alpha""#), "thiếu alpha: {body}");
    assert!(body.contains("a.vis"), "thiếu uri a.vis: {body}");
    assert!(
        !body.contains(r#""name":"beta""#),
        "không được có beta: {body}"
    );
}

#[test]
fn workspace_symbol_khong_root_rong() {
    let vao = format!(
        "{}{}",
        khung(&so(&m(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(1)),
            ("method", s("initialize")),
            ("params", m(vec![])),
        ]))),
        khung(&symbol(2, ""))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert_eq!(
        body, r#"{"jsonrpc":"2.0","id":2,"result":[]}"#,
        "không root ⇒ rỗng"
    );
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

fn definition(id: i64, uri: &str, line: i64, ch: i64) -> String {
    so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(id)),
        ("method", s("textDocument/definition")),
        (
            "params",
            m(vec![
                ("textDocument", m(vec![("uri", s(uri))])),
                (
                    "position",
                    m(vec![
                        ("line", Value::Int(line)),
                        ("character", Value::Int(ch)),
                    ]),
                ),
            ]),
        ),
    ]))
}

/// Ca xuyên tệp: `main.vis` gọi `alpha` khai trong `lib.vis` ⇒ definition trả vị trí lib.vis.
#[test]
fn definition_xuyen_tep_qua_root() {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lsp-def-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    let lib = d.join("lib.vis");
    let main = d.join("main.vis");
    std::fs::write(&lib, "pub fn alpha():\n    print(1)\n").expect("lib");
    let text = "from ./lib use alpha\n\nfn main():\n    alpha()\n";
    std::fs::write(&main, text).expect("main");
    let root_uri = format!("file://{}", d.display());
    let main_uri = format!("file://{}", main.display());
    let vao = format!(
        "{}{}{}",
        khung(&init_root(&root_uri)),
        khung(&did_open(&main_uri, text)),
        khung(&definition(2, &main_uri, 3, 5))
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains("lib.vis"), "phải trỏ lib.vis: {body}");
    assert!(
        body.contains(r#""line":0"#),
        "phải trỏ dòng khai báo: {body}"
    );
}

/// **ST-826** — goto xuyên gói **không cần `rootUri`**: `use ./lib` đã nạp module ⇒ trả đúng
/// `lib.vis` + dòng khai báo, thay vì `null` như fallback quét workspace.
#[test]
fn definition_xuyen_tep_khong_can_root() {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lsp-def2-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    let lib = d.join("lib.vis");
    let main = d.join("main.vis");
    std::fs::write(&lib, "pub fn alpha():\n    print(1)\n").expect("lib");
    let text = "from ./lib use alpha\n\nfn main():\n    alpha()\n";
    std::fs::write(&main, text).expect("main");
    let main_uri = format!("file://{}", main.display());
    let init = so(&m(vec![
        ("jsonrpc", s("2.0")),
        ("id", Value::Int(1)),
        ("method", s("initialize")),
        ("params", m(vec![])),
    ]));
    let vao = format!(
        "{}{}{}",
        khung(&init),
        khung(&did_open(&main_uri, text)),
        khung(&definition(2, &main_uri, 3, 5))
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains("lib.vis"), "phải trỏ lib.vis: {body}");
    assert!(
        body.contains(r#""line":0"#) && body.contains(r#""character":7"#),
        "phải trỏ đúng tên `alpha` (0:7): {body}"
    );
}

// ===== ST-913: fallback workspaceFolders/rootPath, ưu tiên rootUri, double-init, trần 16 MiB =====

#[test]
fn workspace_symbol_qua_workspace_folders_va_root_path() {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lsp-wsf-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(d.join("a.vis"), "fn alpha():\n    print(1)\n").expect("a");
    let uri = format!("file://{}", d.display());

    let p_ws = m(vec![
        ("rootUri", Value::none()),
        (
            "workspaceFolders",
            Value::list(vec![m(vec![("uri", s(&uri)), ("name", s("ws"))])]),
        ),
    ]);
    let vao = format!(
        "{}{}",
        khung(&init_params(1, p_ws)),
        khung(&symbol(2, "alph"))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""name":"alpha""#),
        "workspaceFolders phải được dùng: {body}"
    );

    let p_root = m(vec![("rootPath", s(&d.to_string_lossy()))]);
    let vao = format!(
        "{}{}",
        khung(&init_params(1, p_root)),
        khung(&symbol(2, "alph"))
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""name":"alpha""#),
        "rootPath phải được dùng: {body}"
    );
}

#[test]
fn workspace_symbol_uu_tien_root_uri_va_khong_reset_khi_initialize_lai() {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let a = std::env::temp_dir().join(format!("vis-lsp-wsa-{}-{n}", std::process::id()));
    let b = std::env::temp_dir().join(format!("vis-lsp-wsb-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&a);
    let _ = std::fs::remove_dir_all(&b);
    std::fs::create_dir_all(&a).expect("a");
    std::fs::create_dir_all(&b).expect("b");
    std::fs::write(a.join("a.vis"), "fn alpha():\n    print(1)\n").expect("a");
    std::fs::write(b.join("b.vis"), "fn beta():\n    print(2)\n").expect("b");
    let ua = format!("file://{}", a.display());
    let ub = format!("file://{}", b.display());

    let p_uu_tien = m(vec![
        ("rootUri", s(&ua)),
        (
            "workspaceFolders",
            Value::list(vec![m(vec![("uri", s(&ub)), ("name", s("b"))])]),
        ),
    ]);
    let vao = format!(
        "{}{}",
        khung(&init_params(1, p_uu_tien)),
        khung(&symbol(2, ""))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""name":"alpha""#) && !body.contains(r#""name":"beta""#),
        "rootUri phải thắng workspaceFolders: {body}"
    );

    let vao = format!(
        "{}{}{}",
        khung(&init_params(1, m(vec![("rootUri", s(&ua))]))),
        khung(&init_params(2, m(vec![("rootUri", s(&ub))]))),
        khung(&symbol(3, ""))
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&a);
    let _ = std::fs::remove_dir_all(&b);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(
        out.contains(
            r#"{"jsonrpc":"2.0","id":2,"error":{"code":-32600,"message":"đã initialize","data":null}}"#
        ),
        "initialize lần hai phải lỗi: {out}"
    );
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""name":"alpha""#) && !body.contains(r#""name":"beta""#),
        "root phiên đầu phải giữ nguyên: {body}"
    );
}

#[test]
fn workspace_symbol_bo_tep_qua_16_mib() {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lsp-wsbig-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(d.join("a.vis"), "fn alpha():\n    print(1)\n").expect("a");
    let mut lon = String::with_capacity(16 * 1024 * 1024 + 128);
    while lon.len() <= 16 * 1024 * 1024 {
        lon.push_str("# pad\n");
    }
    lon.push_str("fn khung_lon():\n    print(1)\n");
    std::fs::write(d.join("zzz_khung_lon.vis"), &lon).expect("lon");
    let uri = format!("file://{}", d.display());
    let vao = format!("{}{}", khung(&init_root(&uri)), khung(&symbol(2, "")));
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains(r#""name":"alpha""#), "thiếu alpha: {body}");
    assert!(
        !body.contains("khung_lon"),
        "tệp >16 MiB phải bị bỏ qua: {body}"
    );
}

#[test]
fn workspace_symbol_nhan_tep_dung_16_mib() {
    const MAX: usize = 16 * 1024 * 1024;
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lsp-wsedges-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    let ham = "fn khung_dung312():\n    print(1)\n";
    let can = MAX - ham.len();
    let mut lon = "#".repeat(can - 1);
    lon.push('\n');
    lon.push_str(ham);
    assert_eq!(lon.len(), MAX);
    std::fs::write(d.join("edge.vis"), &lon).expect("edge");
    let uri = format!("file://{}", d.display());
    let vao = format!("{}{}", khung(&init_root(&uri)), khung(&symbol(2, "")));
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""name":"khung_dung312""#),
        "tệp đúng 16 MiB (biên bao hàm) phải được quét: {body}"
    );
}

/// **ST-1323 (VD-962)** — `workspace/symbol`: lọc query không phân biệt hoa/thường và nhiều từ
/// cách nhau bởi khoảng trắng là AND; query toàn khoảng trắng coi như rỗng.
#[test]
fn workspace_symbol_query_khong_phan_biet_hoa_thuong_va_nhieu_tu() {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lsp-wsq-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(
        d.join("a.vis"),
        "fn alpha_beta():\n    print(1)\n\nfn alpha_gamma():\n    print(2)\n\nfn beta_delta():\n    print(3)\n",
    )
    .expect("a");
    let uri = format!("file://{}", d.display());

    let vao = format!("{}{}", khung(&init_root(&uri)), khung(&symbol(2, "ALPHA")));
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains(r#""name":"alpha_beta""#), "{body}");
    assert!(body.contains(r#""name":"alpha_gamma""#), "{body}");
    assert!(!body.contains(r#""name":"beta_delta""#), "{body}");

    let vao = format!(
        "{}{}",
        khung(&init_root(&uri)),
        khung(&symbol(2, "  BETA   alpha "))
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""name":"alpha_beta""#),
        "AND nhiều từ: {body}"
    );
    assert!(
        !body.contains(r#""name":"alpha_gamma""#),
        "thiếu beta: {body}"
    );
    assert!(
        !body.contains(r#""name":"beta_delta""#),
        "thiếu alpha: {body}"
    );
}

/// **ST-1328 (VD-967)** — `definition` trên đường dẫn module địa phương (`use ./lib`,
/// `use ./lib: db`) trả `Location` tới tệp module (0:0); URL/không có tệp giữ fallback cũ.
#[test]
fn definition_tren_duong_dan_module_dia_phuong() {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lsp-defmod-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("lib")).expect("tmp");
    std::fs::write(d.join("lib.vis"), "fn alpha():\n    print(1)\n").expect("lib.vis");
    std::fs::write(d.join("lib/db.vis"), "fn beta():\n    print(2)\n").expect("lib/db.vis");

    let main_uri = format!("file://{}/main.vis", d.display());
    let text = "use ./lib\n\nfn main():\n    print(1)\n";
    let vao = format!(
        "{}{}{}",
        khung(&init_root(&format!("file://{}", d.display()))),
        khung(&did_open(&main_uri, text)),
        khung(&definition(2, &main_uri, 0, 8))
    );
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains("lib.vis"), "thiếu đích lib.vis: {body}");
    assert!(
        body.contains(r#""start":{"line":0,"character":0}"#),
        "vị trí module phải 0:0: {body}"
    );

    let text2 = "use ./lib: db\n\nfn main():\n    print(1)\n";
    let vao = format!(
        "{}{}{}",
        khung(&init_root(&format!("file://{}", d.display()))),
        khung(&did_open(&main_uri, text2)),
        khung(&definition(2, &main_uri, 0, 12))
    );
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(body.contains("lib/db.vis"), "thiếu đích lib/db.vis: {body}");
}

/// **ST-1342 (VD-981)** — `workspace/symbol` trả cả ký hiệu lồng (trường/variant/phương thức trait),
/// không chỉ danh sách cấp cao nhất; query lọc theo tên con.
#[test]
fn workspace_symbol_ky_hieu_long_truong_bien_the_phuong_thuc() {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lsp-wschild-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(
        d.join("a.vis"),
        "type Diem:\n    x: int\n    y: int\n\nenum Mau:\n    Do\n    Xanh(v: int)\n\ntrait Hien:\n    fn hien(self) -> str\n",
    )
    .expect("a");
    let uri = format!("file://{}", d.display());

    let vao = format!("{}{}", khung(&init_root(&uri)), khung(&symbol(2, "x")));
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""name":"x""#) && body.contains(r#""kind":8"#),
        "thiếu trường lồng x: {body}"
    );
    assert!(body.contains("a.vis"), "thiếu uri: {body}");

    let vao = format!("{}{}", khung(&init_root(&uri)), khung(&symbol(3, "Hien")));
    let (code, out, err) = chay(&vao);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, 0, "stderr: {err}");
    let body = frame_cuoi(&out);
    assert!(
        body.contains(r#""name":"Hien""#) && body.contains(r#""kind":6"#),
        "thiếu trait/method lồng: {body}"
    );
}
