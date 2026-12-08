// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-412d (ADR-014 Pha 3C, VD-484): `vis migrate`.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tag_sach(t: &str) -> String {
    t.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}
fn tam(tag: &str) -> PathBuf {
    let tag = tag_sach(tag);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-migrate-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}
fn vis_bin() -> PathBuf {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if let Some(ws) = p.parent().and_then(|x| x.parent()) {
        let cand = ws.join("target/debug/vis");
        if cand.exists() {
            return cand;
        }
    }
    PathBuf::from(env!("CARGO_BIN_EXE_vis"))
}
fn chay(args: &[&str], cwd: &PathBuf) -> std::process::Output {
    Command::new(vis_bin())
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("chạy vis")
}
fn stdout(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn stderr(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

#[test]
fn dry_run_text_va_json_khong_sua_file() {
    let d = tam("dry");
    let f = d.join("main.vis");
    let src = r#"use std.fs

fn main() -> ():
    let s = "e.span"
    let c = chan(0)
    print(c)
"#;
    std::fs::write(&f, src).unwrap();
    let o = chay(&["migrate", "--dry-run", "."], &d);
    assert!(o.status.success(), "fail: {}", stderr(&o));
    let out = stdout(&o);
    assert!(out.contains("V2-CAPS"));
    assert!(out.contains("V2-CHAN0"));
    assert_eq!(std::fs::read_to_string(&f).unwrap(), src);

    let j = chay(&["migrate", "--dry-run", "--json", "."], &d);
    assert!(j.status.success(), "json fail: {}", stderr(&j));
    let js = stdout(&j);
    assert!(js.contains("\"V2-CAPS\""));
    assert!(js.contains("\"V2-CHAN0\""));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn write_sua_span_chen_cap_idempotent() {
    let d = tam("write");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"use std.fs

fn main() -> ():
    let e = err()
    let s = "e.span"
    print(e.span)
"#,
    )
    .unwrap();
    let o = chay(&["migrate", "--write", "."], &d);
    assert!(o.status.success(), "fail: {}", stderr(&o));
    let s1 = std::fs::read_to_string(&f).unwrap();
    assert!(s1.contains("e.span?.to_str()"));
    assert!(s1.contains("# TODO(vis-migrate): thêm cap[...] cho main"));
    assert!(s1.contains("\"e.span\""));

    let o2 = chay(&["migrate", "--write", "."], &d);
    assert!(o2.status.success(), "fail2: {}", stderr(&o2));
    let s2 = std::fs::read_to_string(&f).unwrap();
    assert_eq!(s1, s2, "idempotent");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn write_span_truoc_main_khong_lech_offset() {
    let d = tam("offset");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        "use std.fs\n\nfn helper(e):\n    print(e.span)\n\nfn main():\n    print(\"ok\")\n",
    )
    .unwrap();
    let o = chay(&["migrate", "--write", "."], &d);
    assert!(o.status.success(), "fail: {} {}", stdout(&o), stderr(&o));
    let s = std::fs::read_to_string(&f).unwrap();
    assert!(s.contains("print(e.span?.to_str())"), "lech offset: {s}");
    assert!(!s.contains("span?.# TODO"), "chen vao giua span: {s}");
    let want =
        "# TODO(vis-migrate): thêm cap[...] cho main (v2.0 bật --strict-caps mặc định)\nfn main():";
    assert!(s.contains(want), "TODO cap sai vi tri: {s}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn write_di_tru_lock_v2_sang_v3() {
    let d = tam("lock");
    let sha = "0".repeat(64);
    std::fs::write(
        d.join("vis.lock"),
        format!(
            "{{\n  \"lock\": 2,\n  \"packages\": [\n    {{\n      \"name\": \"foo\",\n      \"version\": \"0.1.0\",\n      \"resolved\": \"https://example.invalid/foo-0.1.0.tar\",\n      \"sha256\": \"{sha}\",\n      \"deps\": []\n    }}\n  ]\n}}\n"
        ),
    )
    .unwrap();
    let o = chay(&["migrate", "--dry-run", "."], &d);
    assert!(
        o.status.success(),
        "dry fail: {} {}",
        stdout(&o),
        stderr(&o)
    );
    assert!(stdout(&o).contains("V2-LOCK"));

    let o = chay(&["migrate", "--write", "."], &d);
    assert!(o.status.success(), "fail: {} {}", stdout(&o), stderr(&o));
    let lock = std::fs::read_to_string(d.join("vis.lock")).unwrap();
    assert!(lock.contains("\"lock\": 3") || lock.contains("\"lock\":3"));
    let toml = std::fs::read_to_string(d.join("vis.toml")).unwrap();
    assert!(toml.contains("[package]") || toml.contains("foo"));

    let o2 = chay(&["migrate", "--write", "."], &d);
    assert!(
        o2.status.success(),
        "fail2: {} {}",
        stdout(&o2),
        stderr(&o2)
    );
    let lock2 = std::fs::read_to_string(d.join("vis.lock")).unwrap();
    assert_eq!(lock, lock2, "idempotent lock");
    let _ = std::fs::remove_dir_all(&d);
}
