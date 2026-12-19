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

/// **ST-1420** — `RwLock` closure-scoped (`read`/`write`, tái nhập cùng thread ⇒ `Err`) và
/// `Once` (`once_with` chạy một lần, lỗi reset để thử lại); parity interp≡VM.
#[test]
fn sync_rwlock_va_once_parity() {
    let src = r#"use std/sync
fn main():
    let r: RwLock = sync.rwlock_new()
    let doc = fn() -> Result[int, Error]: Ok(1)
    match sync.rwlock_read(r, doc):
        Ok(v): print("rd={v}")
        Err(e): print("rderr=" + e.message)
    let ghi = fn() -> Result[int, Error]: Ok(2)
    match sync.rwlock_write(r, ghi):
        Ok(v): print("wr={v}")
        Err(e): print("wrerr=" + e.message)
    let trong = fn() -> Result[int, Error]:
        match sync.rwlock_read(r, doc):
            Ok(v): print("bad={v}")
            Err(e): print("re=" + e.kind + "|" + e.code)
        Ok(3)
    match sync.rwlock_read(r, trong):
        Ok(v): print("ngoai={v}")
        Err(e): print("ngoai-err=" + e.message)
    let trongw = fn() -> Result[int, Error]:
        match sync.rwlock_write(r, doc):
            Ok(v): print("badw={v}")
            Err(e): print("rew=" + e.kind + "|" + e.code)
        Ok(4)
    match sync.rwlock_write(r, trongw):
        Ok(v): print("ngoaiw={v}")
        Err(e): print("ngoaiw-err=" + e.message)
    print(str(r).contains("rwlock"))
    let o: Once = sync.once_new()
    let c = sync.atomic_int_new(0)
    let chay = fn() -> Result[(), Error]:
        let _ = sync.atomic_int_add(c, 1)
        Ok(())
    match sync.once_with(o, chay):
        Ok(v): print("once={v}")
        Err(e): print("once-err=" + e.message)
    match sync.once_with(o, chay):
        Ok(v): print("once2={v}")
        Err(e): print("once2-err=" + e.message)
    print(sync.atomic_int_load(c))
    let o2: Once = sync.once_new()
    let hong = fn() -> Result[(), Error]: Err(Error(message: "hong-once", source: None, span: None))
    match sync.once_with(o2, hong):
        Ok(v): print("bad={v}")
        Err(e): print("eo=" + e.message)
    match sync.once_with(o2, chay):
        Ok(v): print("retry={v}")
        Err(e): print("retry-err=" + e.message)
    print(sync.atomic_int_load(c))
    print(str(o).contains("once"))
"#;
    let (c, o, e) = hai_duong(src, "rwlock-once");
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    let mong = "rd=1\nwr=2\nre=sync|sync.rwlock_read\nngoai=3\nrew=sync|sync.rwlock_write\nngoaiw=4\ntrue\nonce=true\nonce2=false\n1\neo=hong-once\nretry=true\n2\ntrue\n";
    assert_eq!(o, mong);
}

/// **ST-1421** — `WaitGroup` closure-style đếm: `add`/`done` trả bộ đếm, `wait(timeout_ms)`
/// trả `Result[bool, Error]` (true khi 0, false hết hạn, không treo); lỗi âm/underflow/âm ms.
#[test]
fn sync_waitgroup_dem_va_timeout_parity() {
    let src = r#"use std/sync
fn main():
    let wg: WaitGroup = sync.waitgroup_new()
    match sync.waitgroup_add(wg, 2):
        Ok(v): print("a={v}")
        Err(e): print("ae=" + e.message)
    match sync.waitgroup_done(wg):
        Ok(v): print("d1={v}")
        Err(e): print("de=" + e.message)
    match sync.waitgroup_wait(wg, 0):
        Ok(v): print("w0={v}")
        Err(e): print("we=" + e.message)
    match sync.waitgroup_done(wg):
        Ok(v): print("d2={v}")
        Err(e): print("de2=" + e.message)
    match sync.waitgroup_wait(wg, 10):
        Ok(v): print("w1={v}")
        Err(e): print("we1=" + e.message)
    match sync.waitgroup_done(wg):
        Ok(v): print("bad={v}")
        Err(e): print("under=" + e.kind + "|" + e.code)
    match sync.waitgroup_add(wg, -1):
        Ok(v): print("badneg={v}")
        Err(e): print("neg=" + e.kind + "|" + e.code)
    match sync.waitgroup_wait(wg, 0 - 1):
        Ok(v): print("badms={v}")
        Err(e): print("ms=" + e.kind + "|" + e.code)
    print(str(wg).contains("waitgroup"))
"#;
    let (c, o, e) = hai_duong(src, "waitgroup");
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    let mong = "a=2\nd1=1\nw0=false\nd2=0\nw1=true\nunder=sync|sync.waitgroup_done\nneg=argument|sync.waitgroup_add\nms=argument|sync.waitgroup_wait\ntrue\n";
    assert_eq!(o, mong);
}

/// **ST-1418/ST-1420** — `Mutex` + `AtomicInt` chia sẻ xuyên worker (`--workers 2`): 2 task
/// cùng cập nhật bộ đếm dưới khoá; kết quả tất định 400 (không race), interp & VM.
#[test]
fn sync_mutex_xuyen_worker_w2() {
    let src = r#"use std/sync
async fn cong(a: AtomicInt, m: Mutex, n: int) -> int:
    var i = 0
    while i < n:
        let f = fn() -> Result[int, Error]:
            let _ = sync.atomic_int_add(a, 1)
            Ok(0)
        let _ = sync.mutex_with(m, f)
        i += 1
    n

fn main():
    let a = sync.atomic_int_new(0)
    let m = sync.mutex_new()
    let t1 = spawn cong(a, m, 200)
    let t2 = spawn cong(a, m, 200)
    let _ = await t1
    let _ = await t2
    print(sync.atomic_int_load(a))
"#;
    let d = TamDir::moi("vis-sync-worker-mutex");
    let p = d.0.join("wm.vis");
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
        assert_eq!(String::from_utf8_lossy(&o.stdout), "400\n", "{extra:?}");
    }
}

/// **ST-1424 (VD-1021)** — `Semaphore` closure-scoped: `semaphore_new` trả `Result`, permit RAII
/// nhả khi `Ok`/`Err`, tái nhập cùng thread ⇒ `Err` không treo, `timeout_ms=0` hết permit ⇒
/// `Err` timeout, `semaphore_available` phản ánh permit trống; parity interp≡VM.
#[test]
fn sync_semaphore_parity() {
    let src = r#"use std/sync
fn main():
    let s: Semaphore = match sync.semaphore_new(2):
        Ok(v): v
        Err(e): panic(e.message)
    print(sync.semaphore_available(s))
    let ham_ok = fn() -> Result[int, Error]: Ok(11)
    match sync.semaphore_with(s, 0, ham_ok):
        Ok(v): print("ok=" + str(v))
        Err(e): print("err=" + e.message)
    print(sync.semaphore_available(s))
    let ham_ngoai = fn() -> Result[int, Error]:
        let ham_trong = fn() -> Result[int, Error]: Ok(1)
        match sync.semaphore_with(s, 0, ham_trong):
            Ok(v): print("bad-inner=" + str(v))
            Err(e): print("inner=" + e.kind + "|" + e.code)
        Ok(22)
    match sync.semaphore_with(s, 0, ham_ngoai):
        Ok(v): print("ngoai=" + str(v))
        Err(e): print("re=" + e.kind + "|" + e.code)
    print(sync.semaphore_available(s))
    let ham_loi = fn() -> Result[int, Error]: Err(Error(message: "hong", source: None, span: None))
    match sync.semaphore_with(s, 0, ham_loi):
        Ok(v): print("bad=" + str(v))
        Err(e): print("err2=" + e.message)
    print(sync.semaphore_available(s))
    let z: Semaphore = match sync.semaphore_new(0):
        Ok(v): v
        Err(e): panic(e.message)
    match sync.semaphore_with(z, 5, ham_ok):
        Ok(v): print("badz=" + str(v))
        Err(e): print("to=" + e.kind + "|" + e.code)
    match sync.semaphore_new(-1):
        Ok(v): print("badneg")
        Err(e): print("neg=" + e.kind + "|" + e.code)
    match sync.semaphore_with(s, 0 - 1, ham_ok):
        Ok(v): print("badms")
        Err(e): print("ms=" + e.kind + "|" + e.code)
    print(str(s).contains("semaphore"))
"#;
    let (c, o, e) = hai_duong(src, "semaphore");
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    let mong = "2\nok=11\n2\ninner=sync|sync.semaphore_with\nngoai=22\n2\nerr2=hong\n2\nto=sync|sync.semaphore_with\nneg=argument|sync.semaphore_new\nms=argument|sync.semaphore_with\ntrue\n";
    assert_eq!(o, mong);
}

/// **ST-1424** — `Semaphore` + `AtomicInt` chia sẻ xuyên worker (`--workers 2`): semaphore 1
/// permit bảo vệ bộ đếm (each task 100 vòng, timeout 1000ms); kết quả tất định 200, parity.
#[test]
fn sync_semaphore_xuyen_worker_w2() {
    let src = r#"use std/sync
async fn cong(a: AtomicInt, s: Semaphore, n: int) -> int:
    var i = 0
    while i < n:
        let f = fn() -> Result[int, Error]:
            let _ = sync.atomic_int_add(a, 1)
            Ok(0)
        let _ = sync.semaphore_with(s, 1000, f)
        i += 1
    n

fn main():
    let a = sync.atomic_int_new(0)
    let s: Semaphore = match sync.semaphore_new(1):
        Ok(v): v
        Err(e): panic(e.message)
    let t1 = spawn cong(a, s, 100)
    let t2 = spawn cong(a, s, 100)
    let _ = await t1
    let _ = await t2
    print(sync.atomic_int_load(a))
"#;
    let d = TamDir::moi("vis-sync-semaphore-worker");
    let p = d.0.join("sw.vis");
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
        assert_eq!(String::from_utf8_lossy(&o.stdout), "200\n", "{extra:?}");
    }
}
