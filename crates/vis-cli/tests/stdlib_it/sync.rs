// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1418 (0.15-2B)** — `std/sync` MVP: `AtomicInt`/`AtomicBool`/`Mutex` closure-scoped;
//! parity interp≡VM, lock nhả khi callback trả `Err`, tái nhập trả `Err` thay vì treo.

use std::process::Command;

use super::TamDir;

fn chay_tep(src: &str, engine: &str, tag: &str) -> (i32, String, String) {
    let d = TamDir::moi(&format!("vis-sync-{tag}-{engine}"));
    let p = d.0.join("sync.vis");
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg("--no-strict-caps")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(&p)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn hai_duong(src: &str, tag: &str) -> (i32, String, String) {
    let a = chay_tep(src, "--interp", tag);
    let b = chay_tep(src, "--vm", tag);
    assert_eq!(
        (a.0, &a.1, &a.2),
        (b.0, &b.1, &b.2),
        "{tag}: interp ≠ VM\n  interp: {a:?}\n  vm: {b:?}"
    );
    a
}

#[test]
fn sync_atomic_va_mutex_parity() {
    let src = r#"use std/sync
fn main():
    let ai = sync.atomic_int_new(5)
    print(sync.atomic_int_load(ai))
    print(sync.atomic_int_add(ai, 7))
    print(sync.atomic_int_load(ai))
    print(sync.atomic_int_sub(ai, 2))
    print(sync.atomic_int_load(ai))
    print(sync.atomic_int_add(ai, 1))
    print(sync.atomic_int_swap(ai, 9))
    print(sync.atomic_int_load(ai))
    print(sync.atomic_int_cas(ai, 9, 10))
    print(sync.atomic_int_cas(ai, 9, 11))
    print(sync.atomic_int_load(ai))
    sync.atomic_int_store(ai, 42)
    print(sync.atomic_int_load(ai))
    let ab = sync.atomic_bool_new(false)
    print(sync.atomic_bool_load(ab))
    print(sync.atomic_bool_swap(ab, true))
    print(sync.atomic_bool_load(ab))
    print(sync.atomic_bool_cas(ab, true, false))
    print(sync.atomic_bool_cas(ab, true, true))
    print(sync.atomic_bool_load(ab))
    sync.atomic_bool_store(ab, true)
    print(sync.atomic_bool_load(ab))
    print(str(ai).contains("atomic_int"))
    print(str(ab).contains("atomic_bool"))
    let m: Mutex = sync.mutex_new()
    let ham_ok = fn() -> Result[int, Error]: Ok(7)
    match sync.mutex_with(m, ham_ok):
        Ok(v): print("ok={v}")
        Err(e): print("err=" + e.message)
    let ham_loi = fn() -> Result[int, Error]: Err(Error(message: "hong", source: None, span: None))
    match sync.mutex_with(m, ham_loi):
        Ok(v): print("bad={v}")
        Err(e): print("err2=" + e.message)
    let ham_ngoai = fn() -> Result[int, Error]:
        let ham_trong = fn() -> Result[int, Error]: Ok(1)
        match sync.mutex_with(m, ham_trong):
            Ok(v): print("bad-inner={v}")
            Err(e): print("inner-err=" + e.kind + "|" + e.code)
        Ok(99)
    match sync.mutex_with(m, ham_ngoai):
        Ok(v): print("ngoai={v}")
        Err(e): print("re=" + e.kind + "|" + e.code)
    # sau lỗi/tái nhập, mutex vẫn khoá lại được
    match sync.mutex_with(m, ham_ok):
        Ok(v): print("lai={v}")
        Err(e): print("lai-err=" + e.message)
"#;
    let (c, o, e) = hai_duong(src, "atomic-mutex");
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    let mong = "5\n5\n12\n12\n10\n10\n11\n9\ntrue\nfalse\n10\n42\nfalse\nfalse\ntrue\ntrue\nfalse\nfalse\ntrue\ntrue\ntrue\nok=7\nerr2=hong\ninner-err=sync|sync.mutex_with\nngoai=99\nlai=7\n";
    assert_eq!(o, mong);
}

#[test]
fn sync_chan_doan_tinh_va_handle_khong_khoa_map() {
    let d = TamDir::moi("vis-sync-check");
    let p = d.0.join("m.vis");
    std::fs::write(
        &p,
        "use std/sync\nfn main():\n    let x: AtomicInt = \"sai\"\n    print(x)\n",
    )
    .expect("ghi");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("vis check");
    assert!(o.status.code().unwrap_or(-1) != 0);
    let s = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(s.contains("VS0412"), "phải VS0412: {s}");

    let p2 = d.0.join("k.vis");
    std::fs::write(
        &p2,
        "use std/sync\nfn main():\n    let x: AtomicInt = sync.atomic_int_new(0)\n    let m: map[AtomicInt, int] = {x: 1}\n    print(m)\n",
    )
    .expect("ghi");
    let o2 = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p2)
        .output()
        .expect("vis check");
    let s2 = format!(
        "{}{}",
        String::from_utf8_lossy(&o2.stdout),
        String::from_utf8_lossy(&o2.stderr)
    );
    assert!(
        o2.status.code().unwrap_or(-1) != 0,
        "map key sync phải bị từ chối: {s2}"
    );
    assert!(s2.contains("VS0412") || s2.contains("VS0325"), "{s2}");
}

/// **ST-1418** — `AtomicInt` chia sẻ thật xuyên worker OS thread (`--workers 2`):
/// `SendValue::Sync(Arc<SyncHandle>)` giữ danh tính, 2 task song song cộng 1000 lần mỗi bên.
#[test]
fn sync_atomic_xuyen_worker_w2() {
    let src = r#"use std/sync
async fn cong(a: AtomicInt, n: int) -> int:
    var i = 0
    while i < n:
        sync.atomic_int_add(a, 1)
        i += 1
    n

fn main():
    let a = sync.atomic_int_new(0)
    let t1 = spawn cong(a, 1000)
    let t2 = spawn cong(a, 1000)
    let _ = await t1
    let _ = await t2
    print(sync.atomic_int_load(a))
"#;
    let d = TamDir::moi("vis-sync-worker");
    let p = d.0.join("w.vis");
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi");
    for extra in [
        vec!["--workers", "2", "--interp"],
        vec!["--workers", "2", "--no-cache"],
    ] {
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("run")
            .arg("--no-strict-caps")
            .args(&extra)
            .arg(&p)
            .output()
            .expect("chạy worker");
        assert_eq!(
            o.status.code(),
            Some(0),
            "{extra:?} stderr: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&o.stdout), "2000\n", "{extra:?}");
    }
}
