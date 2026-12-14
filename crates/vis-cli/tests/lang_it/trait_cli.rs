// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-29 — **trait + derives qua binary**: dispatch **tĩnh** (cùng HIR) ⇒ interp và VM **khớp nhau**;
//! `derives Eq/Show/Json` chạy bằng ngữ nghĩa có sẵn; lỗi phương thức dùng `VS0403` (nghĩa mở rộng).

use std::process::Command;

const S: &str = "# SPDX-License-Identifier: MIT OR Apache-2.0\n";

fn tam(ten: &str, body: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("vis-trait-{}-{}", ten, std::process::id()));
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    let p = d.join(format!("{ten}.vis"));
    std::fs::write(&p, format!("{S}{body}")).expect("ghi");
    p
}

fn chay(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy `vis`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

// **VD-222**: `Show` là trait dựng sẵn (`fn show(self) -> str`) — không khai lại (`VS0302`);
// chỉ cần `impl Show for Hop:` với đúng chữ ký builtin.
const TRAIT_SHOW: &str = "type Hop:\n    gia_tri: int\n\nimpl Show for Hop:\n    fn show(self) -> str:\n        \"hop\"\n\nfn main() -> ():\n    let h: Hop = {gia_tri: 1}\n    print(h.show())\n";

/// **Ca dispatch thật** (yêu cầu Agent 0): chạy **cả** interp và VM, in đúng, khớp nhau.
#[test]
fn dispatch_impl_show_chay_ca_hai_duong() {
    let p = tam("show", TRAIT_SHOW);
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "hop\n");
    assert_eq!(ov, oi, "hai đường phải khớp: {ev}");
}

#[test]
fn dispatch_inherent_hai_duong() {
    let p = tam(
        "inherent",
        "type Hop:\n    gia_tri: int\n\nimpl Hop:\n    fn gap(self) -> int:\n        self.gia_tri\n\nfn main() -> ():\n    let h: Hop = {gia_tri: 7}\n    print(h.gap())\n",
    );
    let (_, oi, _) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (_, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(oi, "7\n");
    assert_eq!(ov, oi, "vm: {ev}");
}

#[test]
fn derives_eq_show_json_chay_that() {
    let p = tam(
        "derives",
        "type Hop derives Eq, Show, Json:\n    gia_tri: int\n\nfn main() -> ():\n    let a: Hop = {gia_tri: 1}\n    let b: Hop = {gia_tri: 1}\n    print(a == b)\n    print(a)\n",
    );
    let (c, o, e) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "true\nHop(gia_tri: 1)\n");
    let (c2, o2, _) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(c2, 0);
    assert_eq!(o2, o);
}

#[test]
fn thieu_phuong_thuc_la_vs0403_va_noi_phuong_thuc() {
    let p = tam(
        "thieu",
        "type Hop:\n    gia_tri: int\n\nlet h: Hop = {gia_tri: 1}\nprint(h.khong_co())\n",
    );
    let (c, _, e) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_ne!(c, 0);
    assert!(e.contains("VS0403"), "stderr: {e}");
    assert!(
        e.contains("phương thức"),
        "thông điệp phải nói **phương thức** (nghĩa mở rộng ST-29): {e}"
    );
}

#[test]
fn impl_thieu_phuong_thuc_trait_la_vs0403() {
    let p = tam(
        "implthieu",
        "trait Show:\n    fn show(self) -> str\n\ntype Hop:\n    gia_tri: int\n\nimpl Show for Hop:\n    fn khac(self) -> str:\n        \"x\"\n",
    );
    let (c, _, e) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_ne!(c, 0);
    assert!(e.contains("VS0403"), "stderr: {e}");
    assert!(e.contains("show"), "phải nêu tên phương thức thiếu: {e}");
}

#[test]
fn derives_la_bao_vs0403() {
    let p = tam("derive-la", "type Hop derives La:\n    gia_tri: int\n");
    let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
    let tap = format!("{o}{e}");
    assert_ne!(c, 0);
    assert!(tap.contains("VS0403"), "TAP: {tap}");
}

#[test]
fn check_va_run_cung_ket_luan_phuong_thuc() {
    let p = tam(
        "cungketluan",
        "type Hop:\n    gia_tri: int\n\nlet h: Hop = {gia_tri: 1}\nprint(h.khong_co())\n",
    );
    let (c1, o1, _) = chay(&["check", p.to_str().unwrap()]);
    let (c2, _, e2) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_ne!(c1, 0, "check phải bắt: {o1}");
    assert_ne!(c2, 0, "run phải bắt: {e2}");
    assert!(o1.contains("VS0403"), "check: {o1}");
    assert!(e2.contains("VS0403"), "run: {e2}");
}

/// **Sóng 161 (VD-559)** — `async` trên `type`/`enum`/`trait`/`const` phải là `VS0415` (SPEC
/// §"async sai chỗ"); trước vá parser nhận modifier rồi lowering bỏ qua ⇒ exit 0 im lặng.
#[test]
fn async_sai_cho_tren_khai_bao_la_vs0415() {
    let ca = [
        ("type", "async type A:\n    x: int\n"),
        ("enum", "async enum E:\n    A\n"),
        ("trait", "async trait T:\n    fn m(self) -> int\n"),
        ("const", "async const X: int = 1\n"),
        ("use", "async use std.fs\n"),
        ("impl", "async impl P:\n    fn f(self) -> int:\n        1\n"),
    ];
    for (ten, body) in ca {
        let p = tam(ten, body);
        let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
        let tap = format!("{o}{e}");
        assert_ne!(c, 0, "[{ten}] phải exit ≠ 0; TAP: {tap}");
        assert!(tap.contains("VS0415"), "[{ten}] thiếu VS0415: TAP: {tap}");
    }
    // `async fn` cấp tệp vẫn hợp lệ — không hồi quy.
    let p = tam(
        "asyncfn",
        "async fn f() -> int:\n    1\n\nfn main() -> ():\n    print(f())\n",
    );
    let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
    assert_eq!(c, 0, "async fn cấp tệp không được báo: {o}{e}");
}

/// **ST-516 S5 (#231)** — thân mặc định gọi `self.b()` của trait `B` mà kiểu
/// chưa cài `B` (không khai siêu trait) ⇒ `VS0403` *tĩnh tại `impl`*, không
/// còn xanh ở `check` rồi trap `VS0501` lúc chạy.
#[test]
fn than_mac_dinh_goi_trait_khac_thieu_impl_la_vs0403() {
    let p = tam(
        "s5thieu",
        "trait B:\n    fn b(self) -> str\ntrait A:\n    fn x(self) -> int\n    fn a(self) -> str:\n        self.b()\ntype T:\n    n: int\nimpl A for T:\n    fn x(self) -> int:\n        self.n\nfn main():\n    let t: T = T(n: 1)\n    print(t.a())\n",
    );
    let (c, o, _) = chay(&["check", p.to_str().unwrap()]);
    assert_ne!(c, 0, "check phải bắt tĩnh: {o}");
    assert!(o.contains("VS0403"), "thiếu VS0403: {o}");
    assert!(
        o.contains("thân mặc định"),
        "thông điệp phải nêu thân mặc định: {o}"
    );
    assert!(o.contains("self.b"), "thông điệp phải nêu lời gọi: {o}");
    assert!(o.contains("`B`"), "thông điệp phải nêu trait thiếu: {o}");
    let (c2, _, e2) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_ne!(c2, 0);
    assert!(e2.contains("VS0403"), "run phải dừng ở lỗi tĩnh: {e2}");
    assert!(
        !e2.contains("VS0501"),
        "không được còn trap runtime VS0501: {e2}"
    );
}

/// **ST-516 S5 (#231)**: có cài `B` thì thân mặc định gọi qua vẫn chạy đúng.
#[test]
fn than_mac_dinh_goi_trait_khac_co_impl_van_chay() {
    let p = tam(
        "s5dub",
        "trait B:\n    fn b(self) -> str\ntrait A:\n    fn x(self) -> int\n    fn a(self) -> str:\n        self.b()\ntype T:\n    n: int\nimpl B for T:\n    fn b(self) -> str:\n        \"B!\"\nimpl A for T:\n    fn x(self) -> int:\n        self.n\nfn main():\n    let t: T = T(n: 1)\n    print(t.a())\n",
    );
    for extra in [&[][..], &["--vm"][..]] {
        let mut args = vec!["run", "--no-strict-caps", "--no-cache"];
        args.extend(extra);
        args.push(p.to_str().unwrap());
        let (c, o, e) = chay(&args);
        assert_eq!(c, 0, "phải chạy: {e}");
        assert_eq!(o, "B!\n");
    }
}

/// **ST-845 (ADR-023/VD-875)** — `async fn` trong trait: static + `dyn`, parity interp ≡ VM.
#[test]
fn async_trait_impl_parity_hai_duong() {
    let body = r#"trait Kho:
    async fn lay(self) -> int

type Hop:
    n: int

impl Kho for Hop:
    async fn lay(self) -> int:
        self.n + 1

fn qua_dyn(k: dyn Kho) -> int:
    await k.lay()

fn main() -> ():
    let h = Hop(n: 7)
    print(await h.lay())
    print(qua_dyn(h))
"#;
    let p = tam("async-trait", body);
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "8\n8\n");
    assert_eq!(ov, oi, "hai đường phải khớp");
}

/// **ST-845** — lệch `async` trait↔impl là `VS0412` cả hai chiều.
#[test]
fn async_trait_lech_bao_vs0412_hai_chieu() {
    let thieu = "trait Kho:\n    async fn lay(self) -> int\n\ntype Hop:\n    n: int\n\nimpl Kho for Hop:\n    fn lay(self) -> int:\n        self.n\n\nfn main():\n    print(1)\n";
    let thua = "trait Kho:\n    fn lay(self) -> int\n\ntype Hop:\n    n: int\n\nimpl Kho for Hop:\n    async fn lay(self) -> int:\n        self.n\n\nfn main():\n    print(1)\n";
    for (tag, body) in [("st845-thieu", thieu), ("st845-thua", thua)] {
        let p = tam(tag, body);
        let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
        let tap = format!("{o}{e}");
        assert_ne!(c, 0, "{tag}: phải đỏ; TAP: {tap}");
        assert!(tap.contains("VS0412"), "{tag}: {tap}");
    }
}

/// **ST-845** — default `async fn` + supertrait: gọi tĩnh và qua `dyn` đều đúng.
#[test]
fn async_trait_default_va_supertrait() {
    let body = r#"trait Goc:
    fn goc(self) -> int

trait Kho: Goc:
    fn ten(self) -> str
    async fn lay(self) -> int:
        self.goc() * 2

type Hop:
    n: int

impl Goc for Hop:
    fn goc(self) -> int:
        self.n

impl Kho for Hop:
    fn ten(self) -> str:
        "hop"

fn qua_dyn(k: dyn Kho) -> int:
    await k.lay()

fn main() -> ():
    let h = Hop(n: 5)
    print(await h.lay())
    print(qua_dyn(h))
"#;
    let p = tam("async-default", body);
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "10\n10\n");
    assert_eq!(ov, oi, "hai đường phải khớp");
}

/// **ST-845** — `async trait T:` vẫn là `VS0415` (không mở nhầm khai báo trait async).
#[test]
fn async_trait_khai_bao_van_vs0415() {
    let p = tam(
        "async-trait-decl",
        "async trait Kho:\n    fn lay(self) -> int\n\nfn main():\n    print(1)\n",
    );
    let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
    let tap = format!("{o}{e}");
    assert_ne!(c, 0, "TAP: {tap}");
    assert!(tap.contains("VS0415"), "{tap}");
}

/// **ST-844 (ADR-022/VD-875)** — phase A: `task_all`, `task_race`, `t.await_timeout(0)`,
/// `t.cancel()`; parity interp ≡ VM (frame async chưa bật ở CLI nên timeout > 0 là nợ riêng).
#[test]
fn task_all_race_cancel_parity_hai_duong() {
    let body = r#"async fn gap(n: int) -> int:
    n * 2

fn main():
    let a = gap(1)
    let b = gap(2)
    print(task_all([a, b]))
    let c = gap(3)
    print(task_race([c]))
    let d = gap(4)
    print(d.await_timeout(0))
    let e = gap(5)
    print(e.cancel())
    print(e.cancel())
"#;
    let p = tam("st844-tasks", body);
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "[2, 4]\n6\nNone\ntrue\nfalse\n");
    assert_eq!(ov, oi, "hai đường phải khớp");
}

/// **ST-844 (ADR-022 §5/§6.6)** — named args cho `async fn` (kể cả `spawn`), default điền
/// đúng chỗ; parity interp ≡ VM. Sai tên/thiếu đối số vẫn lỗi tĩnh như hàm đồng bộ.
#[test]
fn async_named_args_parity_va_loi_tinh() {
    let body = r#"async fn f(a: int, --b: int = 2, --c: int = 3) -> int:
    a + b + c

fn main():
    print(await f(1, c: 9))
    print(await f(1, b: 5))
    let s = spawn f(1, c: 4)
    print(await s)
"#;
    let p = tam("st844-named-async", body);
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "12\n9\n7\n");
    assert_eq!(ov, oi, "hai đường phải khớp");

    let sai = "async fn f(a: int, --b: int = 2) -> int:\n    a + b\n\nfn main():\n    print(await f(1, x: 3))\n";
    let p = tam("st844-named-sai", sai);
    let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
    let tap = format!("{o}{e}");
    assert_ne!(c, 0, "sai tên phải đỏ; TAP: {tap}");
    assert!(
        tap.contains("VS0412") || tap.contains("VS0401") || tap.contains("VS0301"),
        "{tap}"
    );
}

/// **ST-845 (ADR-023)** — cache-hit: hậu tố `$async` trong `Func.name` sống qua encode/decode;
/// lần chạy thứ hai (không `--no-cache`) vẫn tạo `Task` cho `dyn` async, không chạy đồng bộ.
#[test]
fn async_trait_cache_hit_giu_task() {
    let d = std::env::temp_dir().join(format!("vis-trait-st845-cache-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
trait Kho:
    async fn lay(self) -> int

type Hop:
    n: int

impl Kho for Hop:
    async fn lay(self) -> int:
        self.n + 1

fn qua_dyn(k: dyn Kho) -> int:
    await k.lay()

fn main() -> ():
    let h = Hop(n: 7)
    print(qua_dyn(h))
"#,
    )
    .unwrap();
    let cache = d.join("cache");
    for lan in 1..=2 {
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("run")
            .arg("--no-strict-caps")
            .arg("--vm")
            .arg("main.vis")
            .env("VIS_CACHE_DIR", &cache)
            .current_dir(&d)
            .output()
            .expect("chạy vis");
        assert!(
            o.status.success(),
            "lần {lan} fail: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&o.stdout),
            "8\n",
            "lần {lan} phải 8 (không chạy sync)"
        );
    }
}

/// **ST-845b (ADR-023 §5)** — `spawn d.m()` trên `dyn Trait` (method async) và `spawn h.m()`
/// static: parity interp ≡ VM, kể cả default async và supertrait.
#[test]
fn spawn_dyn_method_parity_hai_duong() {
    let body = r#"trait Kho:
    async fn lay(self, n: int) -> int

trait Goc:
    fn goc(self) -> int

trait Ke: Goc:
    fn ten(self) -> str
    async fn cong(self, n: int) -> int:
        self.goc() + n

type Hop:
    n: int

impl Kho for Hop:
    async fn lay(self, n: int) -> int:
        self.n + n

impl Goc for Hop:
    fn goc(self) -> int:
        self.n

impl Ke for Hop:
    fn ten(self) -> str:
        "hop"

fn main():
    let h = Hop(n: 7)
    let k: dyn Kho = h
    print(await spawn k.lay(3))
    print(await spawn h.lay(4))
    let e: dyn Ke = h
    print(await spawn e.cong(5))
"#;
    let p = tam("st845b-spawn-dyn", body);
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "10\n11\n12\n");
    assert_eq!(ov, oi, "hai đường phải khớp");
}

/// **ST-845b** — `spawn d.m()` với method đồng bộ hoặc method lạ vẫn lỗi tĩnh rõ.
#[test]
fn spawn_dyn_method_dong_bo_bao_vs0412() {
    let body = r#"trait Kho:
    fn lay(self) -> int

type Hop:
    n: int

impl Kho for Hop:
    fn lay(self) -> int:
        self.n

fn main():
    let h = Hop(n: 7)
    let k: dyn Kho = h
    let t = spawn k.lay()
    print(await t)
"#;
    let p = tam("st845b-sync-err", body);
    let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
    let tap = format!("{o}{e}");
    assert_ne!(c, 0, "phải đỏ; TAP: {tap}");
    assert!(tap.contains("VS0412"), "{tap}");
}

/// **ST-844b (ADR-022 §3)** — `scope:` join theo thứ tự tạo khi ra bình thường, huỷ anh em
/// khi `return`/`break` xuyên khối, và giữ giá trị khối; parity interp ≡ VM.
#[test]
fn scope_join_huy_parity_hai_duong() {
    let body = r#"async fn noi(n: int) -> int:
    print(n)
    n

fn tra() -> int:
    scope:
        spawn noi(9)
        return 5

fn main():
    scope:
        spawn noi(1)
        spawn noi(2)
        print("trong")
    print(tra())
    for i in 0..2:
        scope:
            spawn noi(7)
            break
    print("xong")
"#;
    let p = tam("st844b-scope", body);
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "trong\n1\n2\n5\nxong\n");
    assert_eq!(ov, oi, "hai đường phải khớp");
}

/// **ST-844b** — khối giá trị `scope:`; con trap ⇒ trap `VS0506`, anh em còn sống bị huỷ,
/// không chạy tiếp phần sau scope; parity stdout/mã.
#[test]
fn scope_gia_tri_va_trap_parity() {
    let gia_tri = "fn f() -> int:\n    scope:\n        41\n\nfn main():\n    print(f() + 1)\n";
    let p = tam("st844b-scope-value", gia_tri);
    let (ci, oi, _) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, _) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!((ci, cv), (0, 0));
    assert_eq!(oi, "42\n");
    assert_eq!(ov, oi);

    let body = r#"async fn noi(n: int) -> int:
    print(n)
    n

async fn hong() -> int:
    let z = 0
    1 // z

fn main():
    scope:
        spawn noi(1)
        spawn hong()
    print("sau")
"#;
    let p = tam("st844b-scope-trap", body);
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_ne!(ci, 0, "interp phải trap: {ei}");
    assert_ne!(cv, 0, "vm phải trap: {ev}");
    assert!(format!("{oi}{ei}").contains("VS0506"), "{oi}{ei}");
    assert!(format!("{ov}{ev}").contains("VS0506"), "{ov}{ev}");
    assert!(
        !oi.contains("sau"),
        "phần sau scope không được chạy: {oi:?}"
    );
    assert_eq!(oi, ov, "stdout hai đường phải khớp");
}

/// **ST-844c2 (ADR-022 §4)** — `spawn <closure>` chỉ đọc capture: gán biến ngoài ⇒ `VS0413`;
/// biến khai trong closure vẫn gán được; đọc capture hợp lệ.
#[test]
fn spawn_closure_capture_chi_doc_vs0413() {
    let bad = "fn main():\n    var n = 0\n    let f = fn() -> int:\n        n = n + 1\n        n\n    let t = spawn f()\n    print(await t)\n";
    let p = tam("st844c2-capture-bad", bad);
    let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
    let tap = format!("{o}{e}");
    assert_ne!(c, 0, "phải đỏ; TAP: {tap}");
    assert!(tap.contains("VS0413"), "{tap}");
    assert!(tap.contains("capture"), "{tap}");

    let good = "fn main():\n    var n = 0\n    let f = fn() -> int:\n        var m = n\n        m = m + 1\n        m\n    let t = spawn f()\n    print(await t)\n    print(n)\n";
    let p = tam("st844c2-capture-good", good);
    let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
    let tap = format!("{o}{e}");
    assert_eq!(c, 0, "không được đỏ oan: {tap}");
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(oi, "1\n0\n");
}

/// **ST-844c2 (ADR-022 §4)** — `spawn (fn…)(…)` và `--tên` cho closure: chạy đúng cả
/// interp lẫn VM; sai tên/thiếu tham số là lỗi **tĩnh** `VS0412`.
#[test]
fn spawn_closure_ten_va_lambda_inline() {
    let good = "fn main():\n    let t = spawn (fn(y: int, x: int) -> int:\n        x * 10 + y\n    )(--x: 3, --y: 4)\n    print(await t)\n    let f = fn(y: int, x: int) -> int: x * 100 + y\n    let t2 = spawn f(--y: 5, --x: 6)\n    print(await t2)\n";
    let p = tam("st844c2-ten-good", good);
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "34\n605\n");
    assert_eq!(ov, oi, "hai engine phải khớp");

    for (bad, ten) in [
        (
            "fn main():\n    let f = fn(a: int, b: int) -> int: a + b\n    print(await spawn f(--c: 1, --a: 2))\n",
            "st844c2-ten-la",
        ),
        (
            "fn main():\n    let f = fn(a: int, b: int) -> int: a + b\n    print(await spawn f(--a: 2))\n",
            "st844c2-ten-thieu",
        ),
    ] {
        let p = tam(ten, bad);
        let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
        let tap = format!("{o}{e}");
        assert_ne!(c, 0, "phải đỏ; TAP: {tap}");
        assert!(tap.contains("VS0412"), "{tap}");
    }
}

/// **ST-844c3 (ADR-022 §4)** — parser: `spawn(...)` vẫn là lời gọi hàm tên `spawn`;
/// chỉ `spawn (…)(…)` mới là spawn lambda inline.
#[test]
fn spawn_call_khong_bi_nham_lambda_inline() {
    let src = "fn spawn(x: int) -> int:\n    x + 1\n\nfn main():\n    print(spawn(1))\n    print(spawn (2))\n    let f = spawn\n    print(f(3))\n";
    let p = tam("st844c3-spawn-call", src);
    for eng in [None, Some("--interp"), Some("--vm")] {
        let mut a = vec!["run", "--no-strict-caps"];
        if let Some(e) = eng {
            a.push(e);
        }
        a.push(p.to_str().unwrap());
        let (c, o, e) = chay(&a);
        assert_eq!(c, 0, "engine {eng:?}: {e}");
        assert_eq!(o, "2\n3\n4\n", "engine {eng:?}");
    }
}

/// **ST-844c3** — `VS0413` phải quét lambda inline dù không có `let f = fn`, closure cấp tệp
/// spawn trong hàm khác, và khối `let … else:`.
#[test]
fn spawn_closure_vs0413_traversal_day_du() {
    let cases = [
        (
            "st844c3-cap-inline",
            "fn main():\n    var x = 0\n    let t = spawn (fn(): x = 1)()\n    await t\n    print(x)\n",
        ),
        (
            "st844c3-cap-toplevel",
            "var x = 0\nlet f = fn() -> int:\n    x = 1\n    0\n\nfn main():\n    await spawn f()\n    print(x)\n",
        ),
        (
            "st844c3-cap-letelse",
            "fn main():\n    var x = 0\n    let f = fn() -> int:\n        let o: int? = None\n        let Some(v) = o else:\n            x = 1\n            return 0\n        v\n    await spawn f()\n    print(x)\n",
        ),
    ];
    for (ten, src) in cases {
        let p = tam(ten, src);
        let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
        let tap = format!("{o}{e}");
        assert_ne!(c, 0, "{ten}: phải đỏ; TAP: {tap}");
        assert!(tap.contains("VS0413"), "{ten}: {tap}");
    }
}
