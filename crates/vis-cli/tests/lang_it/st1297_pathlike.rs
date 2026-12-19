// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1297 (VD-952, 0.12-5)** — `PathLike = str | path` cho đối số đường dẫn của
//! `std/path`/`std/fs`: parity interp ↔ VM cho `path(...)`, `p"..."` và `str` cũ; kiểm tĩnh
//! `VS0412` cho sai kiểu và chặn `path` lọt vào tham số chuỗi thường; API-STD vẫn 461 hàm.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st1297-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn ghi_tep(tag: &str, src: &str) -> (PathBuf, PathBuf) {
    let d = tam(tag);
    let p = d.join(format!("{tag}.vis"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp tạm");
    (d, p)
}

fn chay_tep(p: &Path, extra: &[&str]) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run")
        .arg("--no-strict-caps")
        .arg("--no-cache")
        .args(extra)
        .arg(p);
    let o = c.output().expect("chạy vis run");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Chạy interp + VM và đòi stdout/stderr/exit giống nhau **byte**.
fn chay_ca_hai(tag: &str, src: &str) -> [(i32, String, String); 2] {
    let (d, p) = ghi_tep(tag, src);
    let a = chay_tep(&p, &["--interp"]);
    let b = chay_tep(&p, &[]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(a.0, b.0, "{tag}: exit interp↔VM lệch");
    assert_eq!(a.1, b.1, "{tag}: stdout interp↔VM lệch");
    assert_eq!(a.2, b.2, "{tag}: stderr interp↔VM lệch");
    [a, b]
}

fn chay_duoc(tag: &str, src: &str, muon: &str) {
    let [a, b] = chay_ca_hai(tag, src);
    for (name, o) in [("interp", &a), ("vm", &b)] {
        assert_eq!(o.0, 0, "{name}: stderr sai\n{}", o.2);
        assert_eq!(o.1, muon, "{name}: stdout sai\nstderr: {}", o.2);
    }
}

fn check_src(tag: &str, src: &str) -> (i32, String, String) {
    let (d, p) = ghi_tep(tag, src);
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Chương trình sai phải đỏ `vis check` với mã `ma` và chứa `can`; cả hai engine `vis run`
/// từ chối tĩnh (exit 2) cùng mã.
fn tu_choi(tag: &str, src: &str, ma: &str, can: &str) {
    let (c, out, err) = check_src(tag, src);
    assert_ne!(
        c, 0,
        "{tag}: `vis check` phải đỏ\nstdout: {out}\nstderr: {err}"
    );
    let all = format!("{out}{err}");
    assert!(
        all.contains(ma),
        "{tag}: thiếu mã `{ma}`\nstdout: {out}\nstderr: {err}"
    );
    assert!(
        all.contains(can),
        "{tag}: thiếu `{can}`\nstdout: {out}\nstderr: {err}"
    );
    let (d, p) = ghi_tep(&format!("{tag}-run"), src);
    for (i, extra) in [&[][..], &["--interp"][..]].iter().enumerate() {
        let (code, so, se) = chay_tep(&p, extra);
        assert_eq!(
            code, 2,
            "{tag} engine={i}: phải từ chối tĩnh (exit 2), được {code}\nstdout: {so}\nstderr: {se}"
        );
        assert!(
            so.contains(ma) || se.contains(ma),
            "{tag} engine={i}: thiếu mã `{ma}`\nstdout: {so}\nstderr: {se}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pathlike_std_path_nhan_path_va_str_hai_engine() {
    chay_duoc(
        "pathlike-path",
        r#"use std/path

fn main():
    print(path.join(path("/a/"), "b"))
    print(path.join(p"/a/", p"b"))
    print(path.join(path("a"), "b") == path.join("a", "b"))
    print(path.basename(p"a/b"))
    print(path.basename(p"a/b.txt"))
    print(path.basename(path("a/b.txt")) == path.basename("a/b.txt"))
    print(path.dirname(p"a/b.txt") == path.dirname("a/b.txt"))
    print(path.ext(p"a/b.txt"))
    print(path.stem(path("a/b.txt")))
    print(path.normalize(path("a//b/../c/./d")))
    print(path.normalize("a//b/../c/./d"))
    print(path.is_absolute(p"/x") == path.is_absolute("/x"))
    print(path.is_relative(path("x/y")) == path.is_relative("x/y"))
    print(path.relative(path("/a/b"), p"/a/c/d"))
    print(path.strip_prefix(p"a/b/c", path("a")))
    print(path.with_extension(p"a/b.txt", "md") == path.with_extension("a/b.txt", "md"))
    print(path.with_file_name(path("a/b.txt"), "c") == path.with_file_name("a/b.txt", "c"))
    print(path.with_stem(p"a/b.txt", "c") == path.with_stem("a/b.txt", "c"))
    print(path.ancestors(p"/a/b") == ["/a/b", "/a", "/"])
    print(path.components(path("a/b")) == ["a", "b"])
    print(path.join_all(["a", "b"]) == path.join("a", "b"))
"#,
        "/a/b\n/a/b\ntrue\nb\nb.txt\ntrue\ntrue\ntxt\nb\na/c/d\na/c/d\ntrue\ntrue\n../c/d\nSome(b/c)\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\n",
    );
}

#[test]
fn pathlike_std_fs_nhan_path_va_str_hai_engine() {
    let d = tam("fs");
    let ds = d.display().to_string().replace('\\', "/");
    let src = format!(
        r#"use std/bytes
use std/fs
use std/path

fn main():
    let d = p"{ds}"
    let f = path.join(d, "tep.txt")
    match fs.mkdir_all(d):
        Ok(_): print("mkdir ok")
        Err(e): print("mkdir err: " + e.message)
    match fs.write(f, "xin chao"):
        Ok(_): print("write ok")
        Err(e): print("write err: " + e.message)
    print(fs.exists(f))
    print(fs.exists(p"{ds}/tep.txt"))
    match fs.read(path("{ds}/tep.txt")):
        Ok(s): print(s)
        Err(e): print("read err: " + e.message)
    match fs.read(f):
        Ok(s): print(s)
        Err(e): print("read path err: " + e.message)
    match fs.append(p"{ds}/tep.txt", "!"):
        Ok(_): print("append ok")
        Err(e): print("append err: " + e.message)
    match fs.read_lines(path("{ds}/tep.txt")):
        Ok(xs): print(xs)
        Err(e): print("lines err: " + e.message)
    print(fs.is_file(f))
    print(fs.is_dir(d))
    match fs.list(d):
        Ok(xs): print(xs)
        Err(e): print("list err: " + e.message)
    match fs.copy(f, path("{ds}/copy.txt")):
        Ok(_): print("copy ok")
        Err(e): print("copy err: " + e.message)
    match fs.rename(path("{ds}/copy.txt"), p"{ds}/renamed.txt"):
        Ok(_): print("rename ok")
        Err(e): print("rename err: " + e.message)
    match fs.write_json(p"{ds}/x.json", {{"a": 1}}):
        Ok(_): print("write_json ok")
        Err(e): print("write_json err: " + e.message)
    match fs.read_json(path("{ds}/x.json")):
        Ok(_): print("read_json ok")
        Err(e): print("read_json err: " + e.message)
    match fs.write_bytes(path("{ds}/bytes.bin"), [65, 66]):
        Ok(_): print("write_bytes ok")
        Err(e): print("write_bytes err: " + e.message)
    match fs.read_bytes(p"{ds}/bytes.bin"):
        Ok(xs): print(xs)
        Err(e): print("read_bytes err: " + e.message)
    match fs.write_raw(p"{ds}/raw.bin", bytes.from_str("hi")):
        Ok(_): print("write_raw ok")
        Err(e): print("write_raw err: " + e.message)
    match fs.read_raw(path("{ds}/raw.bin")):
        Ok(b): print(b == bytes.from_str("hi"))
        Err(e): print("read_raw err: " + e.message)
    match fs.modified(p"{ds}/tep.txt"):
        Ok(_): print("modified ok")
        Err(e): print("modified err: " + e.message)
    match fs.canonicalize(path("{ds}/tep.txt")):
        Ok(_): print("canonicalize ok")
        Err(e): print("canonicalize err: " + e.message)
    match fs.size(f):
        Ok(_): print("size ok")
        Err(e): print("size err: " + e.message)
    match fs.remove(p"{ds}/x.json"):
        Ok(_): print("remove ok")
        Err(e): print("remove err: " + e.message)
    match fs.remove_all(p"{ds}"):
        Ok(_): print("remove_all ok")
        Err(e): print("remove_all err: " + e.message)
    print(fs.exists(p"{ds}"))
    print(path.basename("a/b"))
"#
    );
    chay_duoc(
        "pathlike-fs",
        &src,
        "mkdir ok\nwrite ok\ntrue\ntrue\nxin chao\nxin chao\nappend ok\n\
         [xin chao!]\nOk(true)\nOk(true)\n[tep.txt]\ncopy ok\nrename ok\n\
         write_json ok\nread_json ok\nwrite_bytes ok\n[65, 66]\n\
         write_raw ok\ntrue\nmodified ok\ncanonicalize ok\nsize ok\n\
         remove ok\nremove_all ok\nfalse\nb\n",
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pathlike_sai_kieu_va_path_khong_lot_tham_so_str() {
    for (tag, src, can) in [
        (
            "fs-read-int",
            "use std/fs\nfn main():\n    let x = fs.read(1)\n    print(x)\n",
            "str | path",
        ),
        (
            "fs-exists-bool",
            "use std/fs\nfn main():\n    print(fs.exists(true))\n",
            "str | path",
        ),
        (
            "fs-write-int",
            "use std/fs\nfn main():\n    let x = fs.write(1, \"a\")\n    print(x)\n",
            "str | path",
        ),
        (
            "fs-write-content-path",
            "use std/fs\nfn main():\n    let x = fs.write(p\"/tmp/x\", p\"a\")\n    print(x)\n",
            "cần `str`",
        ),
        (
            "path-basename-int",
            "use std/path\nfn main():\n    print(path.basename(1))\n",
            "str | path",
        ),
        (
            "path-join-int",
            "use std/path\nfn main():\n    print(path.join(1, \"a\"))\n",
            "str | path",
        ),
        (
            "path-join-bool",
            "use std/path\nfn main():\n    print(path.join(\"a\", true))\n",
            "str | path",
        ),
        (
            "path-normalize-int",
            "use std/path\nfn main():\n    print(path.normalize(1))\n",
            "str | path",
        ),
        (
            "path-with-ext-path",
            "use std/path\nfn main():\n    print(path.with_extension(p\"a/b.txt\", p\"md\"))\n",
            "cần `str`",
        ),
        (
            "fs-glob-pattern-path",
            "use std/fs\nfn main():\n    let x = fs.glob(p\"/tmp\", p\"*.txt\")\n    print(x)\n",
            "cần `str`",
        ),
        (
            "str-upper-path",
            "use std/str\nfn main():\n    print(str.upper(path(\"a\")))\n",
            "cần `str`",
        ),
        (
            "path-join-all-path-elem",
            "use std/path\nfn main():\n    print(path.join_all([p\"a\", \"b\"]))\n",
            "VS0412",
        ),
        (
            "sqlite-open-int",
            "use std/sqlite\nfn main():\n    let r = sqlite.open(1)\n    print(r)\n",
            "str | path",
        ),
        (
            "proc-run-cmd-int",
            "use std/proc\nfn main():\n    let r = proc.run(1, [], \"\")\n    print(r)\n",
            "str | path",
        ),
        (
            "proc-spawn-cmd-bool",
            "use std/proc\nfn main():\n    let r = proc.spawn(true, [], \"\")\n    print(r)\n",
            "str | path",
        ),
        (
            "sqlite-open-with-bool",
            "use std/sqlite\nfn main():\n    let r = sqlite.open_with(true, true, 5000)\n    print(r)\n",
            "str | path",
        ),
        (
            "proc-run-with-cwd-int",
            "use std/proc\nfn main():\n    let r = proc.run_with(\"x\", [], \"\", 1, {})\n    print(r)\n",
            "str | path",
        ),
    ] {
        tu_choi(tag, src, "VS0412", can);
    }
}

#[test]
fn pathlike_stream_csv_json_nhan_path_va_str_hai_engine() {
    let d = tam("streams");
    let ds = d.display().to_string().replace('\\', "/");
    let src = format!(
        r#"use std/csv
use std/fs
use std/json
use std/path

fn main():
    let d = p"{ds}"
    match fs.mkdir_all(d):
        Ok(_): print("mkdir ok")
        Err(e): print("mkdir err: " + e.message)
    let f_csv = path.join(d, "a.csv")
    let f_json = path.join(d, "a.ndjson")
    match fs.write(f_csv, "x,y\n1,2\n"):
        Ok(_): print("csv write ok")
        Err(e): print("csv write err: " + e.message)
    match fs.write(p"{ds}/a.ndjson", r"""{{"a":1}}""" + "\n"):
        Ok(_): print("json write ok")
        Err(e): print("json write err: " + e.message)
    match csv.stream(f_csv):
        Ok(s): print(s.collect())
        Err(e): print("csv stream err: " + e.message)
    match json.decode_lines_stream(p"{ds}/a.ndjson"):
        Ok(s): print(s.collect().len())
        Err(e): print("json stream err: " + e.message)
    match fs.remove_all(d):
        Ok(_): print("cleanup ok")
        Err(e): print("cleanup err: " + e.message)
"#
    );
    chay_duoc(
        "pathlike-streams",
        &src,
        "mkdir ok\ncsv write ok\njson write ok\n[[x, y], [1, 2]]\n1\ncleanup ok\n",
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pathlike_join_all_nhan_list_str_va_list_path_hai_engine() {
    let sep = if cfg!(windows) { "\\" } else { "/" };
    let muon = format!("a{sep}b{sep}c\na{sep}b{sep}c\ntrue\n");
    chay_duoc(
        "join-all-pathlike",
        r#"use std/path

fn main():
    let ps: list[path] = [p"a", p"b", p"c"]
    let ss: list[str] = ["a", "b", "c"]
    print(path.join_all(ps))
    print(path.join_all(ss))
    print(path.join_all([]) == "")
"#,
        &muon,
    );
    let _ = ();
    let (d, p) = ghi_tep(
        "join-all-sai-kieu",
        "use std/path\nfn main():\n    print(path.join_all([1, 2]))\n",
    );
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("check");
    let cot = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let _ = std::fs::remove_dir_all(&d);
    assert_ne!(
        o.status.code().unwrap_or(-1),
        0,
        "list[int] phải bị chối: {cot}"
    );
    assert!(cot.contains("VS0412"), "thiếu VS0412: {cot}");
    assert!(cot.contains("list[str | path]"), "thiếu kiểu gợi ý: {cot}");
}

#[test]
fn pathlike_sqlite_open_nhan_path_va_str_hai_engine() {
    let d = tam("sqlite");
    let ds = d.display().to_string().replace('\\', "/");
    let src = format!(
        r#"use std/sqlite
use std/path

fn main():
    match sqlite.open(p"{ds}/a.db"):
        Ok(h):
            match sqlite.execute(h, "CREATE TABLE IF NOT EXISTS t (x INTEGER)", []):
                Ok(_): print("open path ok")
                Err(e): print("exec err: " + e.message)
            let _ = sqlite.close(h)
        Err(e): print("open path err: " + e.message)
    match sqlite.open_with(path("{ds}/b.db"), true, 5000):
        Ok(h):
            match sqlite.execute(h, "CREATE TABLE IF NOT EXISTS t (x INTEGER)", []):
                Ok(_): print("open_with path ok")
                Err(e): print("exec2 err: " + e.message)
            let _ = sqlite.close(h)
        Err(e): print("open_with path err: " + e.message)
    match sqlite.open("{ds}/c.db"):
        Ok(h):
            print("open str ok")
            let _ = sqlite.close(h)
        Err(e): print("open str err: " + e.message)
"#
    );
    chay_duoc(
        "pathlike-sqlite",
        &src,
        "open path ok\nopen_with path ok\nopen str ok\n",
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pathlike_proc_run_with_cwd_nhan_path_va_str_hai_engine() {
    let d = tam("proc-cwd");
    let ds = d.display().to_string().replace('\\', "/");
    let bin = env!("CARGO_BIN_EXE_vis").replace('\\', "/");
    let src = format!(
        r#"use std/proc

fn main():
    match proc.run_with("{bin}", ["--version"], "", p"{ds}", {{}}):
        Ok(m): print(m["ok"])
        Err(e): print("err: " + e.message)
    match proc.run_with_out("{bin}", ["--version"], "", path("{ds}"), {{}}):
        Ok(o): print(o.code)
        Err(e): print("err2: " + e.message)
"#
    );
    chay_duoc("pathlike-proc-cwd", &src, "true\n0\n");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pathlike_proc_cmd_nhan_path_va_str_hai_engine() {
    let d = tam("proc-cmd");
    let bin = env!("CARGO_BIN_EXE_vis").replace('\\', "/");
    let src = format!(
        r#"use std/proc

fn main():
    match proc.run("{bin}", ["--version"], ""):
        Ok(m): print(m["ok"])
        Err(e): print("err: " + e.message)
    match proc.run_out(path("{bin}"), ["--version"], ""):
        Ok(o): print(o.code)
        Err(e): print("err2: " + e.message)
    match proc.run_with(path("{bin}"), ["--version"], "", p"", {{}}):
        Ok(m): print(m["ok"])
        Err(e): print("err3: " + e.message)
    match proc.spawn(path("{bin}"), ["--version"], ""):
        Ok(s): print(s.collect().len())
        Err(e): print("err4: " + e.message)
"#
    );
    chay_duoc("pathlike-proc-cmd", &src, "true\n0\ntrue\n1\n");
    let _ = std::fs::remove_dir_all(&d);
}
