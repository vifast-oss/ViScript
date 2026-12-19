// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1387 (ADR-039 / 0.13-5c)** — cưỡng chế `cap[Env]` và `cap[Term]`.
//!
//! Chính sách được khoá ở đây:
//! - `cap[Env]` trần hoặc `cap[Env] @ "*"`: cho phép mọi biến; `cap[Env] @ "NAME"`: đúng tên
//!   `NAME` (khớp chính xác); nhiều tham số `cap[Env]` hợp thành allowlist.
//! - `env.get`/`has`/`get_or`/`require` kiểm theo tên biến; `env.vars` chỉ trả biến trong
//!   allowlist (không rò biến khác); `env.os`/`arch` cần một `cap[Env]` bất kỳ;
//!   `env.home_dir`/`temp_dir` cần `cap[Env]` toàn quyền hoặc allowlist khớp `HOME`/`USERPROFILE`
//!   hay `TMPDIR`/`TMP`/`TEMP`; `env.parse` thuần nên không cần cap.
//! - `cap[Term]`: mọi `term.*`, `io.is_tty`, `io.read_line`, `io.read_stdin`; `io.eprint`/
//!   `io.eprintln` (stderr chẩn đoán/log) không đòi cap.
//! - Dưới chế độ quyền (`--strict-caps` mặc định hoặc có khai `cap`), thiếu quyền ⇒ trap
//!   `VS0604` (exit 2), thông điệp chỉ nêu tên biến, không nêu giá trị; `--no-strict-caps`
//!   không khai cap giữ hành vi cũ. Mọi ca CLI chạy **cả interp lẫn VM** và so byte.

use std::path::{Path, PathBuf};
use std::process::Command;

use vis_core::host::{EnvHost, IoHost};
use vis_host_native::quyen::{tao, CapKhai, EnvGuard, IoGuard, Quyen, QuyenCap};

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-envterm-{tag}-{}-{}",
        std::process::id(),
        DEM.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn ghi(d: &Path, ten: &str, src: &str) {
    std::fs::write(d.join(ten), src).expect("ghi tệp");
}

fn chay_che_do(
    d: &Path,
    interp: bool,
    flags: &[&str],
    env: &[(&str, &str)],
) -> (i32, String, String) {
    let mut c = Command::new(crate::common::vis_bin());
    c.current_dir(d).args(["run", "--no-cache"]);
    if interp {
        c.arg("--interp");
    }
    c.args(flags).arg("f.vis");
    for (k, v) in env {
        c.env(k, v);
    }
    let o = c.output().expect("chạy `vis`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Chạy **cả interp và VM**, đòi exit/stdout/stderr byte-khớp; trả kết quả chung.
fn hai_duong(d: &Path, flags: &[&str], env: &[(&str, &str)]) -> (i32, String, String) {
    let a = chay_che_do(d, true, flags, env);
    let b = chay_che_do(d, false, flags, env);
    assert_eq!(
        a, b,
        "interp ≠ VM (exit/stdout/stderr)\n  interp: {a:?}\n  vm: {b:?}"
    );
    a
}

fn quyen_env(roots: &[&str]) -> Quyen {
    Quyen {
        moc: roots
            .iter()
            .enumerate()
            .map(|(i, root)| QuyenCap {
                pos: i as u32,
                kind: "Env".to_string(),
                root: (*root).to_string(),
                write: false,
                allow: Vec::new(),
            })
            .collect(),
        bat: true,
        siet: true,
        audit: false,
        goc: PathBuf::new(),
        allow_proc: None,
    }
}

fn quyen_term() -> Quyen {
    Quyen {
        moc: vec![QuyenCap {
            pos: 0,
            kind: "Term".to_string(),
            root: String::new(),
            write: false,
            allow: Vec::new(),
        }],
        bat: true,
        siet: true,
        audit: false,
        goc: PathBuf::new(),
        allow_proc: None,
    }
}

fn quyen_tat() -> Quyen {
    Quyen {
        moc: Vec::new(),
        bat: false,
        siet: false,
        audit: false,
        goc: PathBuf::new(),
        allow_proc: None,
    }
}

// ---------------------------------------------------------------------------
// Đơn vị: Quyen + guard (không cần tiến trình CLI)
// ---------------------------------------------------------------------------

#[test]
fn quyen_env_allowlist_wildcard_va_meta() {
    use vis_core::host::DAU_QUYEN;

    let q = quyen_env(&["VIS_CAP_A"]);
    assert!(q.kiem_env("VIS_CAP_A").is_ok());
    let e = q
        .kiem_env("VIS_CAP_B")
        .expect_err("biến ngoài allowlist phải bị chặn");
    assert!(e.starts_with(DAU_QUYEN), "{e}");
    assert!(
        e.contains("VS0604") && e.contains("cap[Env]") && e.contains("VIS_CAP_B"),
        "{e}"
    );
    assert!(!e.contains("sup3r-bi-mat"), "không được lộ giá trị: {e}");
    assert!(q.env_cho_phep("VIS_CAP_A"));
    assert!(!q.env_cho_phep("VIS_CAP_B"));
    assert!(q.kiem_env_vars().is_ok());
    // Metadata: os/arch cần một cap[Env] bất kỳ; home_dir/temp_dir cần toàn quyền hoặc biến nền tảng.
    assert!(q.kiem_env_meta("os").is_ok());
    assert!(q.kiem_env_meta("arch").is_ok());
    assert!(q.kiem_env_meta("home_dir").is_err());
    assert!(q.kiem_env_meta("temp_dir").is_err());

    for root in ["", "*"] {
        let q = quyen_env(&[root]);
        assert!(q.kiem_env("BAT_KY").is_ok(), "root={root:?}");
        assert!(q.env_cho_phep("BAT_KY"), "root={root:?}");
        assert!(q.kiem_env_meta("home_dir").is_ok(), "root={root:?}");
        assert!(q.kiem_env_meta("temp_dir").is_ok(), "root={root:?}");
    }
    assert!(quyen_env(&["HOME"]).kiem_env_meta("home_dir").is_ok());
    assert!(quyen_env(&["USERPROFILE"])
        .kiem_env_meta("home_dir")
        .is_ok());
    assert!(quyen_env(&["TMPDIR"]).kiem_env_meta("temp_dir").is_ok());
    assert!(quyen_env(&["TMP"]).kiem_env_meta("temp_dir").is_ok());
    assert!(quyen_env(&["TEMP"]).kiem_env_meta("temp_dir").is_ok());

    // Nhiều cap[Env] hợp allowlist.
    let q = quyen_env(&["VIS_CAP_A", "VIS_CAP_B"]);
    assert!(q.kiem_env("VIS_CAP_A").is_ok());
    assert!(q.kiem_env("VIS_CAP_B").is_ok());
    assert!(q.kiem_env("VIS_CAP_C").is_err());
}

#[test]
fn quyen_env_term_thieu_cap_va_bat_tat() {
    use vis_core::host::DAU_QUYEN;

    let q = Quyen {
        moc: Vec::new(),
        bat: true,
        siet: true,
        audit: false,
        goc: PathBuf::new(),
        allow_proc: None,
    };
    let e = q.kiem_env("X").expect_err("strict không cap ⇒ chặn");
    assert!(
        e.starts_with(DAU_QUYEN) && e.contains("cần khai `cap[Env]`"),
        "{e}"
    );
    let e = q.kiem_env_vars().expect_err("strict không cap ⇒ chặn vars");
    assert!(
        e.starts_with(DAU_QUYEN) && e.contains("cần khai `cap[Env]`"),
        "{e}"
    );
    let e = q.kiem_term().expect_err("strict không cap ⇒ chặn term");
    assert!(
        e.starts_with(DAU_QUYEN) && e.contains("cần khai `cap[Term]`"),
        "{e}"
    );

    // bat=true, siet=false nhưng có cap khác ⇒ vẫn thiếu cap chuyên biệt (nhất quán kiem_net).
    let mut q2 = quyen_env(&[]);
    q2.siet = false;
    q2.moc = vec![QuyenCap {
        pos: 0,
        kind: "Dir".to_string(),
        root: "/".to_string(),
        write: false,
        allow: Vec::new(),
    }];
    let e = q2.kiem_env("X").unwrap_err();
    assert!(
        e.starts_with(DAU_QUYEN) && e.contains("thiếu `cap[Env]`"),
        "{e}"
    );
    let e = q2.kiem_term().unwrap_err();
    assert!(
        e.starts_with(DAU_QUYEN) && e.contains("thiếu `cap[Term]`"),
        "{e}"
    );

    // bat=false (--no-strict-caps, không cap) ⇒ hành vi cũ, cho phép.
    let q3 = quyen_tat();
    assert!(q3.kiem_env("X").is_ok());
    assert!(q3.kiem_env_vars().is_ok());
    assert!(q3.kiem_env_meta("home_dir").is_ok());
    assert!(q3.kiem_term().is_ok());
    assert!(q3.env_cho_phep("X"));
}

#[test]
fn quyen_tao_va_grant_env_term() {
    let ds = vec![
        CapKhai {
            name: "e".to_string(),
            kind: "Env".to_string(),
            path: "VIS_CAP_A".to_string(),
            write: false,
            pos: 0,
        },
        CapKhai {
            name: "t".to_string(),
            kind: "Term".to_string(),
            path: String::new(),
            write: false,
            pos: 1,
        },
    ];
    let q = tao(&ds, &[], Path::new("."), true).expect("tao");
    assert!(q.kiem_env("VIS_CAP_A").is_ok());
    assert!(q.kiem_env("VIS_CAP_B").is_err());
    assert!(q.kiem_term().is_ok());

    // `--grant e=VIS_CAP_B` thay root của cap[Env] đã khai.
    let q = tao(
        &ds,
        &[("e".to_string(), "VIS_CAP_B".to_string())],
        Path::new("."),
        true,
    )
    .expect("tao grant");
    assert!(q.kiem_env("VIS_CAP_B").is_ok());
    assert!(q.kiem_env("VIS_CAP_A").is_err());
    assert!(q.kiem_term().is_ok());

    // Grant tên không khai ⇒ lỗi dùng (giữ luật cũ, không thêm quyền mới).
    let e = tao(
        &ds,
        &[("khong".to_string(), "x".to_string())],
        Path::new("."),
        true,
    )
    .expect_err("grant lạ phải bị từ chối");
    assert!(e.contains("không khai"), "{e}");
}

struct EnvGia(Vec<(String, String)>);

impl EnvHost for EnvGia {
    fn get(&mut self, name: &str) -> Option<String> {
        self.0
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    }
    fn has(&mut self, name: &str) -> bool {
        self.0.iter().any(|(k, _)| k == name)
    }
    fn vars(&mut self) -> Vec<(String, String)> {
        self.0.clone()
    }
    fn os(&mut self) -> String {
        "linux".to_string()
    }
    fn arch(&mut self) -> String {
        "x86_64".to_string()
    }
    fn home_dir(&mut self) -> Option<String> {
        Some("/home/secret".to_string())
    }
    fn temp_dir(&mut self) -> Result<String, String> {
        Ok("/tmp".to_string())
    }
}

struct IoGia;

impl IoHost for IoGia {
    fn eprint(&mut self, _s: &str) -> Result<(), String> {
        Ok(())
    }
    fn eprintln(&mut self, _s: &str) -> Result<(), String> {
        Ok(())
    }
    fn is_tty(&mut self) -> bool {
        true
    }
    fn read_stdin(&mut self) -> Result<String, String> {
        Ok("stdin".to_string())
    }
    fn read_line(&mut self) -> Result<String, String> {
        Ok("dong".to_string())
    }
}

#[test]
fn guard_env_loc_allowlist_va_guard_io_term() {
    let q = quyen_env(&["VIS_CAP_A"]);
    let mut trong = EnvGia(vec![
        ("VIS_CAP_A".to_string(), "aaa".to_string()),
        ("VIS_CAP_SECRET".to_string(), "sup3r-bi-mat".to_string()),
    ]);
    {
        let mut g = EnvGuard {
            trong: &mut trong,
            quyen: &q,
        };
        assert!(g.kiem_quyen_env("VIS_CAP_A").is_ok());
        assert!(g.kiem_quyen_env("VIS_CAP_SECRET").is_err());
        assert_eq!(g.get("VIS_CAP_A").as_deref(), Some("aaa"));
        assert_eq!(g.get("VIS_CAP_SECRET"), None);
        assert!(g.has("VIS_CAP_A"));
        assert!(!g.has("VIS_CAP_SECRET"));
        let vars = g.vars();
        assert_eq!(vars, vec![("VIS_CAP_A".to_string(), "aaa".to_string())]);
        assert_eq!(g.os(), "linux");
        assert_eq!(g.arch(), "x86_64");
        assert_eq!(g.home_dir(), None);
        assert!(g.temp_dir().is_err());
        assert!(g.kiem_quyen_term().is_err());
    }

    // IoGuard: chưa có cap[Term] ⇒ phòng thủ theo chiều sâu (false/Err); có cap ⇒ chạy.
    let qt = quyen_term();
    let mut io = IoGia;
    {
        let mut g = IoGuard {
            trong: &mut io,
            quyen: &q,
        };
        assert!(!g.is_tty());
        assert!(g.read_stdin().is_err());
        assert!(g.read_line().is_err());
        assert!(g.kiem_quyen_term().is_err());
        assert!(g.eprint("E").is_ok());
    }
    {
        let mut g = IoGuard {
            trong: &mut io,
            quyen: &qt,
        };
        assert!(g.kiem_quyen_term().is_ok());
        assert!(g.is_tty());
        assert_eq!(g.read_stdin().unwrap(), "stdin");
        assert_eq!(g.read_line().unwrap(), "dong");
    }
}

// ---------------------------------------------------------------------------
// CLI e2e: cap[Env]
// ---------------------------------------------------------------------------

#[test]
fn env_duong_allowlist_va_wildcard() {
    let d = tam("env-duong");
    ghi(
        &d,
        "f.vis",
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/env
fn main(e: cap[Env] @ "VIS_CAP_TEST"):
    print(env.get("VIS_CAP_TEST"))
    print(env.has("VIS_CAP_TEST"))
    print(env.get_or("VIS_CAP_TEST", "?"))
    match env.require("VIS_CAP_TEST"):
        Ok(v): print("req=" + v)
        Err(e): print("req-err")
"#,
    );
    let (c, o, e) = hai_duong(&d, &[], &[("VIS_CAP_TEST", "bi-mat")]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "Some(bi-mat)\ntrue\nbi-mat\nreq=bi-mat\n");
    assert!(!e.contains("bi-mat"), "stderr không được lộ giá trị: {e}");

    // cap[Env] trần và @ "*" đều cho đọc mọi biến.
    ghi(
        &d,
        "f.vis",
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/env
fn main(e: cap[Env]):
    print(env.get("VIS_CAP_TEST"))
    print(env.has("VIS_CAP_KHAC"))
"#,
    );
    let (c, o, e) = hai_duong(&d, &[], &[("VIS_CAP_TEST", "x"), ("VIS_CAP_KHAC", "y")]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "Some(x)\ntrue\n");

    ghi(
        &d,
        "f.vis",
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/env
fn main(e: cap[Env] @ "*"):
    print(env.get("VIS_CAP_TEST"))
    let m = env.vars()
    print(m.contains_key("VIS_CAP_TEST"))
    print(m.contains_key("VIS_CAP_KHAC"))
    print(env.os().len() > 0)
    print(env.arch().len() > 0)
    match env.home_dir():
        Some(h): print("home=" + (if h.len() >= 0: "ok" else: "?"))
        None: print("home=ok")
    match env.temp_dir():
        Ok(_): print("temp=ok")
        Err(e): print("temp=err")
"#,
    );
    let (c, o, e) = hai_duong(&d, &[], &[("VIS_CAP_TEST", "x"), ("VIS_CAP_KHAC", "y")]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(
        o, "Some(x)\ntrue\ntrue\ntrue\ntrue\nhome=ok\ntemp=ok\n",
        "stdout: {o:?}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn env_am_thieu_cap_trap_vs0604_va_khong_lo_gia_tri() {
    let d = tam("env-am");
    let calls = [
        ("get", "print(env.get(\"VIS_CAP_SECRET\"))"),
        ("has", "print(env.has(\"VIS_CAP_SECRET\"))"),
        ("vars", "print(env.vars().contains_key(\"VIS_CAP_SECRET\"))"),
        (
            "get_or",
            "print(env.get_or(\"VIS_CAP_SECRET\", \"mac-dinh\"))",
        ),
        (
            "require",
            "match env.require(\"VIS_CAP_SECRET\"):\n        Ok(v): print(v)\n        Err(e): print(\"err\")",
        ),
        ("home_dir", "print(env.home_dir())"),
        (
            "temp_dir",
            "match env.temp_dir():\n        Ok(t): print(t)\n        Err(e): print(\"err\")",
        ),
        ("os", "print(env.os())"),
        ("arch", "print(env.arch())"),
    ];
    for (ten, than) in calls {
        ghi(
            &d,
            "f.vis",
            &format!(
                "# SPDX-License-Identifier: MIT OR Apache-2.0\nuse std/env\nfn main():\n    {than}\n"
            ),
        );
        let (c, o, e) = hai_duong(&d, &[], &[("VIS_CAP_SECRET", "sup3r-bi-mat")]);
        assert_eq!(c, 2, "env.{ten}: phải trap exit 2; stderr={e}");
        assert_eq!(o, "", "env.{ten}: không được in kết quả");
        assert!(
            e.contains("VS0604") && e.contains("cap[Env]"),
            "env.{ten}: thiếu VS0604/cap[Env]: {e}"
        );
        assert!(
            !e.contains("sup3r-bi-mat"),
            "env.{ten}: lộ giá trị secret trong thông điệp: {e}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn env_allowlist_chan_bien_khac_va_vars_loc_dung_bien() {
    let d = tam("env-allow");
    for (ten, goi) in [
        ("get", "print(env.get(\"VIS_CAP_B\"))"),
        ("has", "print(env.has(\"VIS_CAP_B\"))"),
        (
            "get_or",
            "print(env.get_or(\"VIS_CAP_B\", \"mac-dinh\"))",
        ),
        (
            "require",
            "match env.require(\"VIS_CAP_B\"):\n        Ok(v): print(v)\n        Err(e): print(\"err\")",
        ),
    ] {
        ghi(
            &d,
            "f.vis",
            &format!(
                "# SPDX-License-Identifier: MIT OR Apache-2.0\nuse std/env\nfn main(e: cap[Env] @ \"VIS_CAP_A\"):\n    {goi}\n"
            ),
        );
        let env = [
            ("VIS_CAP_A", "aaa"),
            ("VIS_CAP_B", "bbb-bi-mat"),
            ("VIS_CAP_SECRET", "sup3r-bi-mat"),
        ];
        let (c, o, e) = hai_duong(&d, &[], &env);
        assert_eq!(c, 2, "env.{ten}: phải trap; stderr={e}");
        assert_eq!(o, "");
        assert!(
            e.contains("VS0604") && e.contains("cap[Env]") && e.contains("VIS_CAP_B"),
            "env.{ten}: {e}"
        );
        assert!(!e.contains("bbb-bi-mat") && !e.contains("sup3r-bi-mat"), "{e}");
    }

    // env.vars với allowlist: chỉ trả biến được phép, không rò các biến khác.
    ghi(
        &d,
        "f.vis",
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/env
fn main(e: cap[Env] @ "VIS_CAP_A"):
    let m = env.vars()
    print(m.contains_key("VIS_CAP_A"))
    print(m.contains_key("VIS_CAP_B"))
    print(m.contains_key("VIS_CAP_SECRET"))
"#,
    );
    let env = [
        ("VIS_CAP_A", "aaa"),
        ("VIS_CAP_B", "bbb-bi-mat"),
        ("VIS_CAP_SECRET", "sup3r-bi-mat"),
    ];
    let (c, o, e) = hai_duong(&d, &[], &env);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(
        o, "true\nfalse\nfalse\n",
        "vars allowlist lộ biến khác: {o:?}"
    );
    assert!(
        !o.contains("sup3r-bi-mat") && !o.contains("bbb-bi-mat"),
        "{o}"
    );

    // Nhiều tham số cap[Env] hợp allowlist.
    ghi(
        &d,
        "f.vis",
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/env
fn main(a: cap[Env] @ "VIS_CAP_A", b: cap[Env] @ "VIS_CAP_B"):
    print(env.get("VIS_CAP_A"))
    print(env.get("VIS_CAP_B"))
    let m = env.vars()
    print(m.contains_key("VIS_CAP_A"))
    print(m.contains_key("VIS_CAP_B"))
    print(m.contains_key("VIS_CAP_SECRET"))
"#,
    );
    let (c, o, e) = hai_duong(&d, &[], &env);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "Some(aaa)\nSome(bbb-bi-mat)\ntrue\ntrue\nfalse\n");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn env_metadata_allowlist_va_parse_thuan() {
    let d = tam("env-meta");
    // Allowlist không khớp HOME/TMPDIR ⇒ home_dir/temp_dir trap; os/arch vẫn được.
    for (ten, goi) in [
        ("home_dir", "print(env.home_dir())"),
        (
            "temp_dir",
            "match env.temp_dir():\n        Ok(t): print(t)\n        Err(e): print(\"err\")",
        ),
    ] {
        ghi(
            &d,
            "f.vis",
            &format!(
                "# SPDX-License-Identifier: MIT OR Apache-2.0\nuse std/env\nfn main(e: cap[Env] @ \"VIS_CAP_A\"):\n    {goi}\n"
            ),
        );
        let (c, o, e) = hai_duong(&d, &[], &[("VIS_CAP_A", "aaa")]);
        assert_eq!(c, 2, "env.{ten}: phải trap; stderr={e}");
        assert_eq!(o, "");
        assert!(e.contains("VS0604") && e.contains("cap[Env]"), "{e}");
    }

    // env.parse là hàm thuần: strict không cap vẫn chạy.
    ghi(
        &d,
        "f.vis",
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/env
use std/map
fn main():
    match env.parse("APP_MUC=debug\nAPP_SO=3\n"):
        Ok(m): print(map.get_or(m, "APP_MUC", "?"))
        Err(e): print("err")
"#,
    );
    let (c, o, e) = hai_duong(&d, &[], &[]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "debug\n");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn env_no_strict_caps_va_grant_van_hoat_dong() {
    let d = tam("env-legacy");
    ghi(
        &d,
        "f.vis",
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nuse std/env\nfn main():\n    print(env.get(\"VIS_CAP_TEST\"))\n",
    );
    let (c, o, e) = hai_duong(&d, &["--no-strict-caps"], &[("VIS_CAP_TEST", "x")]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "Some(x)\n");

    // `--grant e=VIS_CAP_GRANT` thay root của cap[Env] đã khai.
    ghi(
        &d,
        "f.vis",
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nuse std/env\nfn main(e: cap[Env] @ \"VIS_KHONG\"):\n    print(env.get(\"VIS_CAP_GRANT\"))\n",
    );
    let (c, o, e) = hai_duong(&d, &[], &[("VIS_CAP_GRANT", "qua")]);
    assert_eq!(c, 2, "thiếu grant phải trap: {e}");
    assert_eq!(o, "");
    let (c, o, e) = hai_duong(
        &d,
        &["--grant", "e=VIS_CAP_GRANT"],
        &[("VIS_CAP_GRANT", "qua")],
    );
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "Some(qua)\n");
    let _ = std::fs::remove_dir_all(&d);
}

// ---------------------------------------------------------------------------
// CLI e2e: cap[Term] + io
// ---------------------------------------------------------------------------

#[test]
fn term_duong_va_am_thieu_cap() {
    let d = tam("term");
    ghi(
        &d,
        "f.vis",
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/term
use std/io
fn main(t: cap[Term]):
    print(term.width("Việt"))
    print(io.is_tty())
    print(term.table(["a"], [["b"]]).len() > 0)
"#,
    );
    let (c, o, e) = hai_duong(&d, &[], &[]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "4\nfalse\ntrue\n", "stdout: {o:?}");

    let cases = [
        ("supports_color", "use std/term", "print(term.supports_color())"),
        ("width", "use std/term", "print(term.width(\"x\"))"),
        (
            "paint",
            "use std/term",
            "match term.paint(\"x\", \"red\"):\n        Ok(_): print(\"ok\")\n        Err(e): print(\"err\")",
        ),
        (
            "table",
            "use std/term",
            "print(term.table([\"a\"], [[\"b\"]]))",
        ),
        ("is_tty", "use std/io", "print(io.is_tty())"),
        (
            "read_line",
            "use std/io",
            "match io.read_line():\n        Ok(_): print(\"ok\")\n        Err(e): print(\"err\")",
        ),
        (
            "read_stdin",
            "use std/io",
            "match io.read_stdin():\n        Ok(_): print(\"ok\")\n        Err(e): print(\"err\")",
        ),
    ];
    for (ten, dung, than) in cases {
        ghi(
            &d,
            "f.vis",
            &format!(
                "# SPDX-License-Identifier: MIT OR Apache-2.0\n{dung}\nfn main():\n    {than}\n"
            ),
        );
        let (c, o, e) = hai_duong(&d, &[], &[]);
        assert_eq!(c, 2, "{ten}: phải trap exit 2; stderr={e}");
        assert_eq!(o, "", "{ten}: không được in kết quả");
        assert!(
            e.contains("VS0604") && e.contains("cap[Term]"),
            "{ten}: thiếu VS0604/cap[Term]: {e}"
        );
        // --no-strict-caps vẫn giữ hành vi cũ (không chặn).
        if ten == "width" || ten == "is_tty" {
            let (c2, _, e2) = hai_duong(&d, &["--no-strict-caps"], &[]);
            assert_eq!(c2, 0, "{ten} no-strict: {e2}");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn term_supports_color_dung_cap_term_va_khong_mo_quyen_env() {
    let d = tam("term-color");
    ghi(
        &d,
        "f.vis",
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nuse std/term\nfn main(t: cap[Term]):\n    print(term.supports_color())\n",
    );
    let chay = |interp: bool| -> (i32, String, String) {
        let mut c = Command::new(crate::common::vis_bin());
        c.current_dir(&d).args(["run", "--no-cache"]);
        if interp {
            c.arg("--interp");
        }
        c.arg("f.vis")
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("COLORTERM")
            .env("TERM", "xterm-256color");
        let o = c.output().expect("chạy `vis`");
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    let a = chay(true);
    let b = chay(false);
    assert_eq!(a, b, "interp ≠ VM");
    assert_eq!(a.0, 0, "stderr: {}", a.2);
    assert_eq!(a.1, "true\n", "TERM=xterm-256color phải bật màu: {:?}", a.1);

    // Bỏ qua cấu hình nội bộ không mở quyền đọc TERM cho chương trình.
    ghi(
        &d,
        "f.vis",
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nuse std/env\nfn main(t: cap[Term]):\n    print(env.get(\"TERM\"))\n",
    );
    let (c, o, e) = hai_duong(&d, &[], &[("TERM", "xterm-256color")]);
    assert_eq!(c, 2, "env.get TERM vẫn cần cap[Env]: {e}");
    assert_eq!(o, "");
    assert!(e.contains("VS0604") && e.contains("cap[Env]"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn io_eprint_khong_can_cap_term() {
    let d = tam("io-eprint");
    ghi(
        &d,
        "f.vis",
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/io
fn main():
    let _ = io.eprint("E1")
    let _ = io.eprintln("E2")
    print("out")
"#,
    );
    let (c, o, e) = hai_duong(&d, &[], &[]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "out\n");
    assert!(e.starts_with("E1E2\n"), "stderr: {e:?}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn cap_env_term_kiem_cu_phap_at() {
    let d = tam("syntax");
    for (ten, khai) in [
        ("term-at", "t: cap[Term] @ \"x\""),
        ("env-path", "e: cap[Env] @ p\"VIS_CAP_A\""),
    ] {
        ghi(
            &d,
            "f.vis",
            &format!(
                "# SPDX-License-Identifier: MIT OR Apache-2.0\nfn main({khai}):\n    print(1)\n"
            ),
        );
        let (c, o, e) = hai_duong(&d, &[], &[]);
        assert_eq!(c, 2, "{ten}: sai cú pháp cap phải exit 2; stderr={e}");
        assert_eq!(o, "");
        assert!(e.contains("VS0412"), "{ten}: thiếu VS0412: {e}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
