// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1369 (ADR-035 hướng A)** — `ref[T]`/`weak[T]` thật: ô nhớ heap `Rc<RefCell<Value>>`,
//! `get/set/replace/weak/upgrade/is_alive`, `ref(x)` thay identity cũ, `weak(x)` + `r.weak()`,
//! `Show`/`==` theo danh tính, vòng đời weak, parity interp ↔ VM (kể cả frame async).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st1369-{tag}-{}-{n}", std::process::id()));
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
    c.arg("run").arg("--no-strict-caps").arg("--no-cache");
    c.args(extra);
    c.arg(p);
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
        assert_eq!(o.0, 0, "{name}: {:?}", o.2);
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

fn tu_choi_static(tag: &str, src: &str, ma: &str, sub: &str) {
    let (c, out, err) = check_src(tag, src);
    let all = format!("{out}{err}");
    assert_ne!(c, 0, "{tag}: `vis check` phải đỏ\n{all}");
    assert!(all.contains(ma), "{tag}: thiếu mã `{ma}`\n{all}");
    assert!(all.contains(sub), "{tag}: thiếu `{sub}`\n{all}");
    let (d, p) = ghi_tep(&format!("{tag}-run"), src);
    for (i, extra) in [&[][..], &["--interp"][..]].iter().enumerate() {
        let (code, so, se) = chay_tep(&p, extra);
        assert_eq!(code, 2, "{tag} engine={i}: phải từ chối tĩnh\n{so}{se}");
        let all = format!("{so}{se}");
        assert!(all.contains(ma), "{tag} engine={i}: thiếu mã `{ma}`\n{all}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn ref_o_nho_that_get_set_replace_qua_clone() {
    let src = r#"fn main():
    var r = ref(1)
    let r2 = r
    r2.set(5)
    print(r.get())
    print(r2.get())
    print(r.replace(9))
    print(r.get())
    print(r2.get())
    print(r2.replace(11))
    print(r.get())
"#;
    chay_duoc("ref-cell", src, "5\n5\n5\n9\n9\n9\n11\n");
}

#[test]
fn ref_show_va_eq_danh_tinh() {
    let src = r#"fn main():
    let a = ref(1)
    let b = a
    let c = ref(1)
    print(a)
    print(a.weak())
    print(str(a))
    print(str(a.weak()))
    print(a == b)
    print(a != b)
    print(a == c)
    print(a.weak() == b.weak())
    print(a.weak() == c.weak())
"#;
    chay_duoc(
        "ref-show-eq",
        src,
        "<ref>\n<weak>\n<ref>\n<weak>\ntrue\nfalse\nfalse\ntrue\nfalse\n",
    );
}

#[test]
fn weak_upgrade_some_none_va_weak_global() {
    let src = r#"fn tao_weak() -> weak[int]:
    let r = ref(7)
    return r.weak()

fn tang_qua_weak(w: weak[int]):
    match w.upgrade():
        Some(x):
            x.set(2)
            print(x.get())
        None:
            print("none")

fn main():
    var r = ref(1)
    let w = r.weak()
    print(w.is_alive())
    tang_qua_weak(w)
    print(r.get())
    r = ref(3)
    print(w.is_alive())
    match w.upgrade():
        Some(_):
            print("song")
        None:
            print("nua")
    let w2 = weak(r)
    print(w2.upgrade() != None)
    let dead = tao_weak()
    print(dead.is_alive())
    print(dead.upgrade() == None)
"#;
    chay_duoc(
        "weak-life",
        src,
        "true\n2\n2\nfalse\nnua\ntrue\nfalse\ntrue\n",
    );
}

#[test]
fn ref_weak_frame_async_hai_engine() {
    let src = r#"async fn cong(a: int, b: int) -> int:
    a + b

fn doc_qua(w: weak[int]) -> int:
    match w.upgrade():
        Some(q):
            return q.get()
        None:
            return -1

fn main():
    let t = spawn cong(1, 2)
    print(await t)
    var r = ref(10)
    r.set(r.get() + 5)
    print(r.get())
    let w = r.weak()
    print(doc_qua(w))
    r = ref(0)
    match w.upgrade():
        Some(_):
            print("song")
        None:
            print("nua")
"#;
    chay_duoc("frame-ref-weak", src, "3\n15\n15\nnua\n");
}

#[test]
fn generic_ref_va_weak_nhat_quan() {
    let src = r#"fn lay[T](r: ref[T]) -> T:
    return r.get()

fn ghi[T](r: ref[T], v: T):
    r.set(v)

fn main():
    let r: ref[int] = ref(1)
    ghi(r, 7)
    print(lay(r))
    let s: ref[str] = ref("x")
    print(lay(s))
    let w: weak[int] = weak(r)
    let u = w.upgrade()
    match u:
        Some(q):
            print(q.get())
        None:
            print("none")
"#;
    chay_duoc("generic-ref", src, "7\nx\n7\n");
}

#[test]
fn chan_doan_kieu_va_phuong_thuc_ref_weak() {
    // Kiểu `ref[T]`/`weak[T]` hợp lệ không còn `VS0303` / "chưa hỗ trợ".
    let (c, out, err) = check_src(
        "types-ok",
        "fn f(r: ref[int], w: weak[int]) -> weak[int]:\n    w\nfn main():\n    print(1)\n",
    );
    let all = format!("{out}{err}");
    assert_eq!(c, 0, "check phải xanh: {all}");
    assert!(!all.contains("VS0303"), "{all}");

    tu_choi_static(
        "let-sai-kieu",
        "fn main():\n    let r: ref[int] = ref(\"x\")\n    print(r.get())\n",
        "VS0412",
        "cần `ref[int]`",
    );
    tu_choi_static(
        "set-sai-kieu",
        "fn main():\n    let r = ref(1)\n    r.set(\"x\")\n",
        "VS0412",
        "cần `int`",
    );
    tu_choi_static(
        "get-sai-so",
        "fn main():\n    let r = ref(1)\n    print(r.get(1))\n",
        "VS0401",
        "`get` cần 0 đối số",
    );
    tu_choi_static(
        "weak-arg-sai-kieu",
        "fn main():\n    print(weak(1))\n",
        "VS0412",
        "`weak` cần `ref[T]`",
    );
    tu_choi_static(
        "weak-sai-arity-call",
        "fn main():\n    print(weak(1, 2))\n",
        "VS0401",
        "`weak` cần 1 đối số",
    );
    tu_choi_static(
        "weak-thieu-tham-so-kieu",
        "fn main():\n    let w: weak = 1\n",
        "VS0401",
        "1 tham số kiểu",
    );
    let (c, out, err) = check_src(
        "weak-thieu-tham-so-kieu-khong-unsupported",
        "fn main():\n    let w: weak = 1\n",
    );
    let all = format!("{out}{err}");
    assert_ne!(c, 0);
    assert!(
        !all.contains("VS0303") && !all.contains("chưa hỗ trợ"),
        "không được báo VS0303/chưa hỗ trợ cho `weak`: {all}"
    );
    tu_choi_static(
        "method-la",
        "fn main():\n    let r = ref(1)\n    print(r.khong_co())\n",
        "VS0403",
        "`ref[int]` không có phương thức `khong_co`",
    );
}
