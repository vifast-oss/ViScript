// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-402a..c (Sóng 92, Track v1.3, ADR-010)** — E2E dogfooding đa module, đóng gói .vsix.
//! (đã gỡ nhánh `--v2-compat` ở ST-416a/VD-493, mốc v0.1.0.)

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

fn viet_du_an_v13(d: &std::path::Path) {
    std::fs::create_dir_all(d.join("lib")).unwrap();
    std::fs::write(
        d.join("lib/auth.vis"),
        "use std/crypto\n\n## Ký thông điệp\npub fn ky(khoa: str, msg: str) -> str:\n    return crypto.hmac_sha256(khoa, msg)\n\npub fn khop(a: str, b: str) -> bool:\n    return crypto.ct_eq(a, b)\n\nfn bi_mat() -> int:\n    return 42\n",
    )
    .unwrap();
    std::fs::write(
        d.join("lib/clock.vis"),
        "use std/time\n\n## Định dạng mốc UTC\npub fn moc_chuan() -> str:\n    let ms = match time.parse_utc(\"2026-12-01T00:00:00.000Z\"):\n        Ok(v): v\n        Err(_): 0\n    let ms2 = match time.from_utc(2026, 12, 1, 0, 0, 0, 0):\n        Ok(v): v\n        Err(_): -1\n    if ms == ms2:\n        return match time.format_utc(ms):\n            Ok(s): s\n            Err(_): \"\"\n    return \"\"\n",
    )
    .unwrap();
    // Khoảng trắng lộn xộn để fmt --normalize-space sửa.
    std::fs::write(
        d.join("main.vis"),
        "from ./lib/auth use ky, khop\nfrom ./lib/clock use moc_chuan\n\n## Ký payload\ncmd sign(--msg: str = \"hi\"):\n    let  m  =  moc_chuan()\n    print(m)\n\nfn main():\n    let  m  =  moc_chuan()\n    let sig = ky(\"khoa\", \"hi\")\n    print(sig)\n    print(khop(sig, sig))\n    print(m)\n",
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

    // run interp == vm
    let (c1, o1, e1) = vis(&d, &["run", "--no-strict-caps", "--interp", &main]);
    let (c2, o2, e2) = vis(&d, &["run", "--no-strict-caps", &main]);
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

/// Dọn `node_modules` giả lập khi test kết thúc kể cả panic (drop) — sót lại sẽ
/// khiến các lần pack sau PASS giả vì tưởng đã có client thật.
struct FakeNmGuard {
    nm: std::path::PathBuf,
    active: bool,
}

impl Drop for FakeNmGuard {
    fn drop(&mut self) {
        if self.active {
            let _ = std::fs::remove_dir_all(self.nm.join("vscode-languageclient"));
            let _ = std::fs::remove_dir_all(self.nm.join("fake-dep"));
            let _ = std::fs::remove_dir(&self.nm);
        }
    }
}

#[test]
fn vscode_pack_tai_lap_sha256() {
    let bash = {
        #[cfg(windows)]
        {
            let mut b = std::path::PathBuf::from("bash");
            for c in [
                "C:/Program Files/Git/bin/bash.exe",
                "C:/Program Files (x86)/Git/bin/bash.exe",
            ] {
                if std::path::Path::new(c).is_file() {
                    b = std::path::PathBuf::from(c);
                    break;
                }
            }
            b
        }
        #[cfg(not(windows))]
        {
            std::path::PathBuf::from("bash")
        }
    };
    // Trên Windows MINGW/WSL stub không có distro thì bỏ qua sạch thay vì flake.
    match Command::new(&bash).arg("--version").output() {
        Ok(o) if o.status.success() => {}
        _ => {
            eprintln!("skip vscode_pack_tai_lap_sha256: không có bash");
            return;
        }
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = tmp_dir("vsix");
    let out1 = d.join("a.vsix");
    let out2 = d.join("b.vsix");
    let run = |out: &std::path::Path| {
        Command::new(&bash)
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
    // Pack fail-closed khi thiếu client (bài học .vsix cũ không có vscode-languageclient):
    // chưa có node_modules thật ⇒ kiểm exit 2, rồi tạo closure giả tối thiểu + dọn sạch.
    let nm = root.join("editors/vscode/node_modules");
    let client_pkg = nm.join("vscode-languageclient/package.json");
    let mut guard = FakeNmGuard {
        nm: nm.clone(),
        active: false,
    };
    if !client_pkg.is_file() {
        let o0 = run(&d.join("fail.vsix"));
        assert_eq!(
            o0.status.code(),
            Some(2),
            "pack thiếu vscode-languageclient phải fail-closed: {}",
            String::from_utf8_lossy(&o0.stderr)
        );
        let lc = nm.join("vscode-languageclient");
        let fd = nm.join("fake-dep");
        guard.active = true; // bật dọn ngay: panic giữa các write cũng không sót rác
        std::fs::create_dir_all(&lc).expect("tạo node_modules giả");
        std::fs::create_dir_all(&fd).expect("tạo node_modules giả");
        std::fs::write(
            lc.join("package.json"),
            r#"{"name":"vscode-languageclient","version":"9.0.1","dependencies":{"fake-dep":"1.0.0"}}"#,
        )
        .expect("ghi package.json giả");
        std::fs::write(lc.join("index.js"), "module.exports={};\n").expect("ghi index.js giả");
        std::fs::write(
            fd.join("package.json"),
            r#"{"name":"fake-dep","version":"1.0.0"}"#,
        )
        .expect("ghi package.json giả");
        std::fs::write(fd.join("index.js"), "module.exports={};\n").expect("ghi index.js giả");
    }
    let o1 = run(&out1);
    let o2 = run(&out2);
    // guard.active=true tự dọn khi hàm thoát (kể cả assert bên dưới panic).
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
