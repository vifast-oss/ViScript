// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-414b (VD-488): E2E liên chuỗi v2.0 (migrate + multi-feature + fmt/doc + pkg lock/verify).

use std::fs;
use std::path::{Path, PathBuf};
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
    let d = std::env::temp_dir().join(format!("vis-v20e2e-{tag}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}
fn vis_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_vis"))
}
fn chay(args: &[&str], cwd: &Path) -> std::process::Output {
    let mut cmd = Command::new(vis_bin());
    cmd.args(args).current_dir(cwd);
    if args.first().copied() == Some("run") {
        // chèn --no-cache sau "run"
        let mut cmd2 = Command::new(vis_bin());
        cmd2.arg("run").arg("--no-cache");
        for a in &args[1..] {
            cmd2.arg(a);
        }
        cmd2.current_dir(cwd);
        return cmd2.output().expect("chạy vis");
    }
    cmd.output().expect("chạy vis")
}
fn stdout(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn stderr(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}
fn ok(o: &std::process::Output) -> bool {
    o.status.success()
}

/// Case 1: di trú v1 -> v2 hoàn chỉnh (dry-run json -> write -> dry-run idempotent -> chạy sạch).
#[test]
fn migrate_v1_to_v2_end_to_end() {
    let d = tam("migrate");
    // dự án v1.4.1: lock v2 + .vis dùng e.span & std.fs.read thiếu cap[Dir] & set{}
    let sha = "0".repeat(64);
    fs::write(
        d.join("vis.lock"),
        format!(
            "{{\n  \"lock\": 2,\n  \"packages\": [\n    {{\n      \"name\": \"foo\",\n      \"version\": \"0.1.0\",\n      \"resolved\": \"https://example.invalid/foo-0.1.0.tar\",\n      \"sha256\": \"{sha}\",\n      \"deps\": []\n    }}\n  ]\n}}\n"
        ),
    )
    .unwrap();
    // tệp v1: có .span, có set{}, có dùng std.fs (thiếu cap)
    fs::write(
        d.join("main.vis"),
        "use std.fs\n\nfn main():\n    let s = set{1, 2}\n    let e = err()\n    print(e.span)\n",
    )
    .unwrap();

    let o = chay(&["migrate", "--dry-run", "--json", "."], &d);
    assert!(ok(&o), "dry-run fail: {} {}", stdout(&o), stderr(&o));
    let js = stdout(&o);
    assert!(js.contains("\"V2-ERRSPAN\""), "thiếu V2-ERRSPAN: {js}");
    assert!(js.contains("\"V2-CAPS\""), "thiếu V2-CAPS: {js}");
    assert!(js.contains("\"V2-LOCK\""), "thiếu V2-LOCK: {js}");

    let o = chay(&["migrate", "--write", "."], &d);
    assert!(ok(&o), "write fail: {} {}", stdout(&o), stderr(&o));

    let o = chay(&["migrate", "--dry-run", "."], &d);
    assert!(ok(&o), "dry-run2 fail: {} {}", stdout(&o), stderr(&o));
    let out = stdout(&o);
    assert!(
        out.contains("0 tệp sẽ/đã sửa") || !out.contains("V2-ERRSPAN"),
        "không idempotent: {out}"
    );

    let lock = fs::read_to_string(d.join("vis.lock")).unwrap();
    assert!(
        lock.contains("\"lock\": 3") || lock.contains("\"lock\":3"),
        "lock chưa v3: {lock}"
    );
    let toml = fs::read_to_string(d.join("vis.toml")).unwrap();
    assert!(toml.contains("[package]"), "thiếu vis.toml: {toml}");

    // Sau di trú: thay bằng chương trình chạy sạch (strict-caps mặc định, không dùng API nhạy cảm).
    fs::write(
        d.join("main.vis"),
        "fn main() -> ():\n    let xs = [1, 2, 3]\n    print(xs.len())\n",
    )
    .unwrap();
    let o1 = chay(&["run", "main.vis"], &d);
    let o2 = chay(&["run", "--vm", "main.vis"], &d);
    assert!(ok(&o1), "run interp fail: {} {}", stdout(&o1), stderr(&o1));
    assert!(ok(&o2), "run vm fail: {} {}", stdout(&o2), stderr(&o2));
    assert_eq!(stdout(&o1), stdout(&o2), "interp!=vm");
    assert_eq!(stdout(&o1).trim(), "3");
    let _ = fs::remove_dir_all(&d);
}

/// Case 2: tổng hợp đa tính năng v2.0 (interp == vm, từng byte stdout).
#[test]
fn v20_multi_feature_interp_eq_vm() {
    let d = tam("multi");
    let src = r#"trait Area:
    fn area(self) -> int

type Rect:
    w: int
    h: int

type Square:
    s: int

impl Area for Rect:
    fn area(self) -> int:
        return self.w * self.h

impl Area for Square:
    fn area(self) -> int:
        return self.s * self.s

fn tong(xs: list[dyn Area]) -> int:
    var acc = 0
    for x in xs:
        acc = acc + x.area()
    return acc

fn show_span(r: Result[int, Error]) -> str:
    match r:
        Ok(_v): return "ok"
        Err(e):
            let s = e.span?.to_str()
            match s:
                Some(x): return x
                None: return "<none>"

async fn gui(c: chan[int]) -> ():
    c.send(7)

fn main() -> ():
    # set[T]
    let a: set[int] = set{1, 2, 3}
    let b = a.add(4)
    let c: set[int] = set{3, 4, 5}
    let u = b.union(c)
    let i = b.intersect(c)
    print(u.len())
    print(i.len())

    # stream
    let xs = [1, 2, 3, 4, 5, 6]
    let got = xs.stream().filter(fn(x: int) -> bool: x % 2 == 0).map(fn(x: int) -> int: x * 10).take(2).collect()
    print(got.len())
    print(got.get(0)?)
    print(got.get(1)?)

    # dyn Trait + list[dyn Trait]
    let items: list[dyn Area] = [Rect(w: 2, h: 3), Square(s: 4)]
    print(tong(items))

    # Error.span?.to_str() (API chạm được, chạy nhánh Ok)
    print(show_span(Ok(9)))

    # spawn + chan(0) rendezvous
    let ch = chan[int](0)
    let _t = spawn gui(ch)
    let v = ch.recv()?
    print(v)

    print("ok")
"#;
    fs::write(d.join("main.vis"), src).unwrap();

    let mut cmd1 = Command::new(vis_bin());
    cmd1.arg("run")
        .arg("--no-cache")
        .arg("main.vis")
        .current_dir(&d)
        .env("VIS_WORKERS", "4");
    let o1 = cmd1.output().expect("run interp");
    let mut cmd2 = Command::new(vis_bin());
    cmd2.arg("run")
        .arg("--no-cache")
        .arg("--vm")
        .arg("main.vis")
        .current_dir(&d)
        .env("VIS_WORKERS", "4");
    let o2 = cmd2.output().expect("run vm");

    assert!(ok(&o1), "interp fail: {} {}", stdout(&o1), stderr(&o1));
    assert!(ok(&o2), "vm fail: {} {}", stdout(&o2), stderr(&o2));
    assert_eq!(
        stdout(&o1),
        stdout(&o2),
        "interp!=vm\ninterp={}\nvm={}",
        stdout(&o1),
        stdout(&o2)
    );
    let out = stdout(&o1);
    // set: union {1,2,3,4,5} len 5, intersect {3,4} len 2
    assert!(out.contains("5\n2\n"), "set sai: {out}");
    // stream collect => [20,40]
    assert!(out.contains("2\n20\n40\n"), "stream sai: {out}");
    // dyn area 6+16=22
    assert!(out.contains("\n22\n"), "dyn area sai: {out}");
    // show_span Ok(9) => "ok" rồi chan rendezvous => 7 rồi "ok"
    assert!(out.trim_end().ends_with("ok\n7\nok"), "đuôi sai: {out}");
    let _ = fs::remove_dir_all(&d);
}

/// Hồi quy VD-489: interp + VIS_WORKERS>=2 + SharedChan không được deadlock.
#[test]
fn v20_shared_chan_interp_vm_workers4() {
    let d = tam("chan-w4");
    let src = r#"async fn gui0(c: chan[int]) -> ():
    c.send(7)

async fn gui1(c: chan[int]) -> ():
    c.send(1)
    c.send(2)

fn main() -> ():
    let c0 = chan[int](0)
    let _t0 = spawn gui0(c0)
    let v0 = c0.recv()?
    print(v0)

    let c1 = chan[int](1)
    let _t1 = spawn gui1(c1)
    let a = c1.recv()?
    let b = c1.recv()?
    print(a)
    print(b)
    print("ok")
"#;
    fs::write(d.join("main.vis"), src).unwrap();

    let mut cmd1 = Command::new(vis_bin());
    cmd1.arg("run")
        .arg("--no-cache")
        .arg("main.vis")
        .current_dir(&d)
        .env("VIS_WORKERS", "4");
    let o1 = cmd1.output().expect("run interp");

    let mut cmd2 = Command::new(vis_bin());
    cmd2.arg("run")
        .arg("--no-cache")
        .arg("--vm")
        .arg("main.vis")
        .current_dir(&d)
        .env("VIS_WORKERS", "4");
    let o2 = cmd2.output().expect("run vm");

    assert!(ok(&o1), "interp fail: {} {}", stdout(&o1), stderr(&o1));
    assert!(ok(&o2), "vm fail: {} {}", stdout(&o2), stderr(&o2));
    assert_eq!(
        stdout(&o1),
        stdout(&o2),
        "interp!=vm\ninterp={}\nvm={}",
        stdout(&o1),
        stdout(&o2)
    );
    assert_eq!(stdout(&o1).replace("\r\n", "\n"), "7\n1\n2\nok\n");
    let _ = fs::remove_dir_all(&d);
}

/// Case 3: vis fmt & vis doc trên cú pháp v2.0.
#[test]
fn v20_fmt_doc_syntax() {
    let d = tam("fmtdoc");
    let src = "## Trait hien thi
trait Hien:
    fn hien(self) -> str

type Hop:
    v: int

impl Hien for Hop:
    fn hien(self) -> str:
        return \"B\"

## Nhan dong
fn nhan(x: dyn Hien) -> str:
    return x.hien()

## Lay tu stream
fn lay(xs: stream[int]) -> list[int]:
    return xs.collect()

## Dem tap
fn dem(s: set[int]) -> int:
    return s.len()

fn main() -> ():
    let s: set[int] = set{1, 2}
    let b = Hop(v: 1)
    print(nhan(b))
    print(dem(s))
    print(lay([1, 2].stream()).len())
";
    let f = d.join("main.vis");
    fs::write(&f, src).unwrap();

    // fmt idempotent
    let o1 = chay(&["fmt", "main.vis"], &d);
    assert!(ok(&o1), "fmt1 fail: {} {}", stdout(&o1), stderr(&o1));
    let f1 = stdout(&o1);
    fs::write(&f, &f1).unwrap();
    let o2 = chay(&["fmt", "main.vis"], &d);
    assert!(ok(&o2), "fmt2 fail: {} {}", stdout(&o2), stderr(&o2));
    let f2 = stdout(&o2);
    assert_eq!(f1, f2, "fmt không idempotent");

    // vẫn check PASS
    let o = chay(&["check", "main.vis"], &d);
    assert!(ok(&o), "check sau fmt fail: {} {}", stdout(&o), stderr(&o));

    // doc sinh tài liệu có dyn/set/stream
    let o = chay(&["doc", "main.vis"], &d);
    assert!(ok(&o), "doc fail: {} {}", stdout(&o), stderr(&o));
    let doc = stdout(&o);
    assert!(doc.to_lowercase().contains("dyn"), "doc thiếu dyn: {doc}");
    assert!(doc.contains("set[int]"), "doc thiếu set: {doc}");
    assert!(doc.contains("stream[int]"), "doc thiếu stream: {doc}");
    let _ = fs::remove_dir_all(&d);
}

/// Case 4: vis.toml + vis pkg lock/verify v3 và từ chối giả mạo (fail-closed).
/// (Ed25519/SumDB fail-closed có mock HTTP trong net_pkg_it/pkg_v20_migrate.rs — ST-412a.)
#[test]
fn v20_pkg_lock_verify_v3_tamper() {
    let d = tam("pkg");
    // dự án v3 tối giản (không phụ thuộc) để lock/verify chạy được
    fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nentry = \"main.vis\"\n\n[dependencies]\n",
    )
    .unwrap();
    fs::write(d.join("main.vis"), "fn main() -> ():\n    print(1)\n").unwrap();

    let o = chay(&["pkg", "lock"], &d);
    assert!(ok(&o), "pkg lock fail: {} {}", stdout(&o), stderr(&o));
    let lock = fs::read_to_string(d.join("vis.lock")).unwrap();
    assert!(
        lock.contains("\"lock\": 3") || lock.contains("\"lock\":3"),
        "lock không phải v3: {lock}"
    );

    let o = chay(&["pkg", "verify"], &d);
    assert!(ok(&o), "pkg verify fail: {} {}", stdout(&o), stderr(&o));

    // giả mạo: đổi lock version về giá trị sai => verify phải từ chối (fail-closed)
    let tampered =
        lock.replacen("\"lock\": 3", "\"lock\": 999", 1)
            .replacen("\"lock\":3", "\"lock\":999", 1);
    fs::write(d.join("vis.lock"), &tampered).unwrap();
    let o = chay(&["pkg", "verify"], &d);
    assert!(
        !ok(&o),
        "verify phải từ chối lock bị giả mạo: {} {}",
        stdout(&o),
        stderr(&o)
    );

    // giả mạo: nội dung rác => fail-closed
    fs::write(d.join("vis.lock"), "{not json").unwrap();
    let o = chay(&["pkg", "verify"], &d);
    assert!(
        !ok(&o),
        "verify phải từ chối lock hỏng: {} {}",
        stdout(&o),
        stderr(&o)
    );

    // giả mạo: lock v3 có gói nhưng content_sha256 sai => fail-closed
    let bad = r#"{
  "lock": 3,
  "packages": [
    {
      "name": "math",
      "version": "1.0.0",
      "resolved": "https://example.invalid/math-1.0.0.tar",
      "sha256": "0000000000000000000000000000000000000000000000000000000000000000",
      "content_sha256": "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
      "sig": "",
      "checksum_db": "",
      "deps": []
    }
  ]
}
"#;
    fs::write(d.join("vis.lock"), bad).unwrap();
    let o = chay(&["pkg", "verify"], &d);
    assert!(
        !ok(&o),
        "verify phải từ chối hash giả mạo: {} {}",
        stdout(&o),
        stderr(&o)
    );

    let _ = fs::remove_dir_all(&d);
}
