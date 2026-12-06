// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-402a..c (Sóng 92, Track v1.3, ADR-010)** — E2E v2-compat, dogfooding đa module, đóng gói .vsix.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

fn tmp_dir(tag: &str) -> PathBuf {
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-v13e2e-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn vis(cwd: &PathBuf, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn vis_stdin(cwd: &PathBuf, args: &[&str], stdin: &str) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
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
fn v2_compat_tap_stderr_khong_doi_exit() {
    let d = tmp_dir("v2tap");
    let f = d.join("a.vis");
    // V2-CAPS: dùng std.fs nhưng không khai cap[...] — tệp vẫn hợp lệ 1.x.
    std::fs::write(&f, "use std.fs\nfn main() -> int:\n    return 0\n").unwrap();
    let (c, o, e) = vis(&d, &["check", "--v2-compat", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "exit phải giữ 0: stdout={o} stderr={e}");
    assert!(o.contains("ok 1"), "TAP stdout phải giữ: {o}");
    assert!(e.contains("[v2-compat]"), "thiếu cảnh báo stderr: {e}");
    assert!(e.contains("V2-CAPS"), "thiếu rule V2-CAPS: {e}");
}

#[test]
fn v2_compat_json_co_truong_va_stderr_rong() {
    let d = tmp_dir("v2json");
    let f = d.join("a.vis");
    std::fs::write(&f, "use std.fs\nfn main() -> int:\n    return 0\n").unwrap();
    let (c, o, e) = vis(&d, &["check", "--json", "--v2-compat", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "exit phải giữ 0: stdout={o} stderr={e}");
    assert!(o.contains("\"v2_compat\""), "thiếu v2_compat: {o}");
    assert!(o.contains("\"V2-CAPS\""), "thiếu rule: {o}");
    assert!(e.trim().is_empty(), "json mode stderr phải rỗng: {e}");
}

#[test]
fn v2_compat_stdin() {
    let d = tmp_dir("v2stdin");
    let src = "use std.fs\nfn main() -> int:\n    return 0\n";
    let (c, o, e) = vis_stdin(&d, &["check", "--stdin", "--v2-compat"], src);
    let (c2, o2, e2) = vis_stdin(&d, &["check", "--stdin", "--json", "--v2-compat"], src);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "stdin tap exit: {o} {e}");
    assert!(o.contains("ok 1"), "stdin tap: {o}");
    assert!(e.contains("[v2-compat]"), "stdin tap stderr: {e}");
    assert_eq!(c2, 0, "stdin json exit: {o2} {e2}");
    assert!(o2.contains("\"v2_compat\""), "stdin json: {o2}");
    assert!(e2.trim().is_empty(), "stdin json stderr: {e2}");
}

#[test]
fn v2_compat_khong_bat_mac_dinh() {
    let d = tmp_dir("v2off");
    let f = d.join("a.vis");
    std::fs::write(&f, "use std.fs\nfn main() -> int:\n    return 0\n").unwrap();
    let (c, _o, e) = vis(&d, &["check", f.to_str().unwrap()]);
    let (c2, o2, e2) = vis(&d, &["check", "--json", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(
        !e.contains("[v2-compat]"),
        "mặc định không in v2-compat: {e}"
    );
    assert_eq!(c2, 0, "stderr: {e2}");
    assert!(
        !o2.contains("v2_compat"),
        "mặc định json không có v2_compat: {o2}"
    );
    assert!(e2.trim().is_empty(), "stderr: {e2}");
}

#[test]
fn v2_compat_khong_bao_nham_trong_chuoi_va_comment() {
    let d = tmp_dir("v2skip");
    let f = d.join("a.vis");
    // chan(0) và .span chỉ xuất hiện trong chuỗi/comment — không được báo.
    let src =
        "fn main() -> int:\n    let s = \"chan(0) e.span\"\n    # chan(0) .span\n    return 0\n";
    std::fs::write(&f, src).unwrap();
    let (c, o, e) = vis(&d, &["check", "--v2-compat", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "stderr: {e}\nstdout: {o}");
    assert!(!e.contains("V2-CHAN0"), "không được báo nhầm V2-CHAN0: {e}");
    assert!(
        !e.contains("V2-ERRSPAN"),
        "không được báo nhầm V2-ERRSPAN: {e}"
    );
}

fn viet_du_an_v13(d: &std::path::Path) {
    std::fs::create_dir_all(d.join("lib")).unwrap();
    std::fs::write(
        d.join("lib/auth.vis"),
        "use std.crypto\n\n## Ký thông điệp\npub fn ky(khoa: str, msg: str) -> str:\n    return crypto.hmac_sha256(khoa, msg)\n\npub fn khop(a: str, b: str) -> bool:\n    return crypto.ct_eq(a, b)\n\nfn bi_mat() -> int:\n    return 42\n",
    )
    .unwrap();
    std::fs::write(
        d.join("lib/clock.vis"),
        "use std.time\n\n## Định dạng mốc UTC\npub fn moc_chuan() -> str:\n    let ms = match time.parse_utc(\"2026-12-01T00:00:00.000Z\"):\n        Ok(v): v\n        Err(_): 0\n    let ms2 = match time.from_utc(2026, 12, 1, 0, 0, 0, 0):\n        Ok(v): v\n        Err(_): -1\n    if ms == ms2:\n        return match time.format_utc(ms):\n            Ok(s): s\n            Err(_): \"\"\n    return \"\"\n",
    )
    .unwrap();
    // Khoảng trắng lộn xộn để fmt --normalize-space sửa.
    std::fs::write(
        d.join("main.vis"),
        "use ./lib/auth\nuse ./lib/clock\n\n## Ký payload\ncmd sign(--msg: str = \"hi\"):\n    let  m  =  moc_chuan()\n    print(m)\n\nfn main():\n    let  m  =  moc_chuan()\n    let sig = ky(\"khoa\", \"hi\")\n    print(sig)\n    print(khop(sig, sig))\n    print(m)\n",
    )
    .unwrap();
}

#[test]
fn dogfood_du_an_da_module_v13_toan_chuoi() {
    let d = tmp_dir("dogfood");
    viet_du_an_v13(&d);
    let main = d.join("main.vis").to_str().unwrap().to_string();
    let dir = d.to_str().unwrap().to_string();

    // fmt --normalize-space
    let (c, _o, e) = vis(&d, &["fmt", "--normalize-space", "--check", &main]);
    assert_eq!(c, 1, "trước fmt check phải fail: {e}");
    let (c, _o, e) = vis(&d, &["fmt", "--normalize-space", "--write", &main]);
    assert_eq!(c, 0, "fmt write: {e}");
    let (c, _o, e) = vis(&d, &["fmt", "--normalize-space", "--check", &main]);
    assert_eq!(c, 0, "sau fmt check: {e}");

    // doc dir
    let (c, o, e) = vis(&d, &["doc", &dir, "--public-only"]);
    assert_eq!(c, 0, "doc md: {e}");
    assert!(o.contains("Mục lục"), "thiếu mục lục: {o}");
    assert!(o.contains("pub fn ky"), "thiếu ky: {o}");
    assert!(o.contains("pub fn moc_chuan"), "thiếu moc_chuan: {o}");
    assert!(o.contains("cmd sign"), "thiếu cmd sign: {o}");
    assert!(
        o.contains("./lib/auth") || o.contains("lib/auth"),
        "thiếu link auth: {o}"
    );
    assert!(
        o.contains("./lib/clock") || o.contains("lib/clock"),
        "thiếu link clock: {o}"
    );
    assert!(!o.contains("bi_mat"), "lộ hàm nội bộ: {o}");

    let (c, o, e) = vis(&d, &["doc", &dir, "--format", "json", "--public-only"]);
    assert_eq!(c, 0, "doc json: {e}");
    assert!(o.contains("\"files\""), "json files: {o}");
    assert!(o.contains("\"uses\""), "json uses: {o}");
    assert!(o.contains("./lib/auth"), "json use auth: {o}");

    // check --v2-compat
    let (c, o, e) = vis(&d, &["check", "--v2-compat", &main]);
    assert_eq!(c, 0, "v2-compat: stdout={o} stderr={e}");

    // run interp == vm
    let (c1, o1, e1) = vis(&d, &["run", "--no-strict-caps", &main]);
    let (c2, o2, e2) = vis(&d, &["run", "--no-strict-caps", "--vm", &main]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c1, 0, "run interp: {e1}\n{o1}");
    assert_eq!(c2, 0, "run vm: {e2}\n{o2}");
    assert_eq!(o1, o2, "interp!=vm\ninterp:\n{o1}\nvm:\n{o2}");
    assert!(
        o1.contains("0ea852e0866122397f5c62a33f012534d6fdca7e9fb348c1a518d8dab1ce78ac"),
        "thiếu hmac: {o1}"
    );
    assert!(o1.contains("true"), "thiếu khop: {o1}");
    assert!(
        o1.contains("2026-12-01T00:00:00.000Z"),
        "thiếu mốc UTC: {o1}"
    );
}

fn khung(body: &str) -> String {
    format!("Content-Length: {}\r\n\r\n{body}", body.len())
}

fn chay_lsp(dau_vao: &str) -> (i32, String, String) {
    let mut con = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["lsp", "--stdio"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn vis lsp");
    con.stdin
        .take()
        .expect("stdin")
        .write_all(dau_vao.as_bytes())
        .expect("bơm stdin");
    let han = std::time::Instant::now() + std::time::Duration::from_secs(8);
    loop {
        match con.try_wait() {
            Ok(Some(st)) => {
                let mut out = Vec::new();
                let mut err = Vec::new();
                if let Some(mut o) = con.stdout.take() {
                    use std::io::Read;
                    o.read_to_end(&mut out).ok();
                }
                if let Some(mut e) = con.stderr.take() {
                    use std::io::Read;
                    e.read_to_end(&mut err).ok();
                }
                return (
                    st.code().unwrap_or(-1),
                    String::from_utf8_lossy(&out).into_owned(),
                    String::from_utf8_lossy(&err).into_owned(),
                );
            }
            Ok(None) if std::time::Instant::now() < han => {
                std::thread::sleep(std::time::Duration::from_millis(20))
            }
            Ok(None) => {
                let _ = con.kill();
                let o = con.wait_with_output().expect("wait");
                return (
                    o.status.code().unwrap_or(-1),
                    String::from_utf8_lossy(&o.stdout).into_owned(),
                    String::from_utf8_lossy(&o.stderr).into_owned(),
                );
            }
            Err(e) => panic!("try_wait: {e}"),
        }
    }
}

#[test]
fn dogfood_lsp_tren_du_an_v13() {
    let d = tmp_dir("lspdog");
    viet_du_an_v13(&d);
    let auth = d.join("lib/auth.vis").canonicalize().unwrap();
    let main = d.join("main.vis").canonicalize().unwrap();
    let to_uri = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/");
        let s = s.strip_prefix("//?/").unwrap_or(&s);
        if s.as_bytes().get(1) == Some(&b':') {
            format!("file:///{s}")
        } else {
            format!("file:///{}", s.trim_start_matches('/'))
        }
    };
    let auth_uri = to_uri(&auth);
    let main_uri = to_uri(&main);

    let init =
        khung(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#);
    let inited = khung(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);
    let auth_text = std::fs::read_to_string(&auth)
        .unwrap()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    let main_text = std::fs::read_to_string(&main)
        .unwrap()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    let open_auth = khung(&format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"{auth_uri}","languageId":"viscript","version":1,"text":"{auth_text}"}}}}}}"#
    ));
    let open_main = khung(&format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"{main_uri}","languageId":"viscript","version":1,"text":"{main_text}"}}}}}}"#
    ));
    // "pub fn ky" ở auth.vis: line 3 (0-based), col 7 là 'k' trong ky
    let refs = khung(&format!(
        r#"{{"jsonrpc":"2.0","id":2,"method":"textDocument/references","params":{{"textDocument":{{"uri":"{auth_uri}"}},"position":{{"line":3,"character":7}},"context":{{"includeDeclaration":true}}}}}}"#
    ));
    let rename = khung(&format!(
        r#"{{"jsonrpc":"2.0","id":3,"method":"textDocument/rename","params":{{"textDocument":{{"uri":"{auth_uri}"}},"position":{{"line":3,"character":7}},"newName":"ky_moi"}}}}"#
    ));
    let shutdown = khung(r#"{"jsonrpc":"2.0","id":4,"method":"shutdown"}"#);
    let exit = khung(r#"{"jsonrpc":"2.0","method":"exit"}"#);
    let inp = [
        init, inited, open_auth, open_main, refs, rename, shutdown, exit,
    ]
    .join("");
    let (ma, out, err) = chay_lsp(&inp);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(ma, 0, "lsp thoát != 0: {err}\n{out}");
    assert!(
        out.contains(&auth_uri) && out.contains(&main_uri),
        "references phải có cả 2 URI: {out}"
    );
    assert!(out.contains("ky_moi"), "rename phải có ky_moi: {out}");
}

#[test]
fn vscode_pack_tai_lap_sha256() {
    let bash = "bash";
    // Trên Windows MINGW không có bash trong PATH thì bỏ qua sạch thay vì flake.
    if Command::new(bash).arg("--version").output().is_err() {
        eprintln!("skip vscode_pack_tai_lap_sha256: không có bash");
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = tmp_dir("vsix");
    let out1 = d.join("a.vsix");
    let out2 = d.join("b.vsix");
    let run = |out: &std::path::Path| {
        Command::new(bash)
            .current_dir(&root)
            .args([
                "bin/vis-vscode-pack",
                "--out",
                out.to_str().unwrap(),
                "--verify",
            ])
            .output()
            .expect("chạy vis-vscode-pack")
    };
    let o1 = run(&out1);
    let o2 = run(&out2);
    let s1 = String::from_utf8_lossy(&o1.stdout).to_string();
    let s2 = String::from_utf8_lossy(&o2.stdout).to_string();
    let e1 = String::from_utf8_lossy(&o1.stderr).to_string();
    let e2 = String::from_utf8_lossy(&o2.stderr).to_string();
    let c1 = o1.status.code().unwrap_or(-1);
    let c2 = o2.status.code().unwrap_or(-1);
    let b1 = std::fs::read(&out1).unwrap_or_default();
    let b2 = std::fs::read(&out2).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(
        c1, 0,
        "pack1: {e1}
{s1}"
    );
    assert_eq!(
        c2, 0,
        "pack2: {e2}
{s2}"
    );
    assert!(s1.contains("vis-vscode-pack: OK"), "out1: {s1}");
    assert!(s2.contains("vis-vscode-pack: OK"), "out2: {s2}");
    assert_eq!(b1, b2, "vsix không tái lập từng byte");
}
