// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-514 lát B′ return (VD-597 Q5)**: literal bản ghi ở vị trí `return` (và thân
//! lambda) được tyck ghi ngược id đích qua `coerce_e_dest` + cổng chặt, nên ép
//! `dyn` sau đó dispatch đúng thay vì trap `VS0501`. Ca generic-symbolic trường
//! BinOp chạm `T` giữ trap (neo hành vi, gắn nợ #224).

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
    let d = std::env::temp_dir().join(format!("vis-dynret-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}
fn vis_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_vis"))
}
fn chay(args: &[&str], cwd: &PathBuf) -> std::process::Output {
    let mut cmd = Command::new(vis_bin());
    if args.first().copied() == Some("run") {
        cmd.arg("run").arg("--no-cache");
        for a in &args[1..] {
            cmd.arg(a);
        }
    } else {
        cmd.args(args);
    }
    cmd.current_dir(cwd).output().expect("chạy vis")
}
fn stdout(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn stderr(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

const HDR: &str = r#"
trait Hien:
    fn hien(self) -> str
type Hop[T]:
    v: T
impl Hien for Hop[int]:
    fn hien(self) -> str:
        "Hop {self.v}"
"#;

/// Chạy cả hai engine kỳ vọng cùng stdout đích (parity interp≡VM).
fn chay_hai_ok(tag: &str, src: &str, want: &str) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).unwrap();
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), want);
    assert_eq!(stdout(&b), want);
    let _ = std::fs::remove_dir_all(&d);
}

/// Return literal trường Lit → ép dyn tại điểm gọi: dispatch đúng cả hai engine.
#[test]
fn ret_lit_ep_dyn() {
    let src = format!(
        "{HDR}\nfn tao() -> Hop[int]:\n    return {{v: 2}}\nfn qua(v: dyn Hien) -> str:\n    v.hien()\nfn main():\n    print(qua(tao()))\n"
    );
    chay_hai_ok("retlit", &src, "Hop 2\n");
}

/// Return literal trường Var (tham số cụ thể và generic `T`): cổng chặt ghi id.
#[test]
fn ret_var_ep_dyn() {
    let src = format!(
        "{HDR}\nfn tao_var(x: int) -> Hop[int]:\n    return {{v: x}}\nfn tao_gen[T](x: T) -> Hop[T]:\n    return {{v: x}}\nfn qua(v: dyn Hien) -> str:\n    v.hien()\nfn main():\n    print(qua(tao_var(4)))\n    print(qua(tao_gen(3)))\n"
    );
    chay_hai_ok("retvar", &src, "Hop 4\nHop 3\n");
}

/// Return literal trường BinOp trên kiểu cụ thể (`Ten`): vt thật nên được cứu.
#[test]
fn ret_ten_binop_cu_the() {
    chay_hai_ok(
        "rettenbinop",
        r#"
trait Hien:
    fn hien(self) -> str
type Ten:
    diem: int
impl Hien for Ten:
    fn hien(self) -> str:
        "diem {self.diem}"
fn tao() -> Ten:
    return {diem: 1 + 2}
fn qua(v: dyn Hien) -> str:
    v.hien()
fn main():
    print(qua(tao()))
"#,
        "diem 3\n",
    );
}

/// `-> dyn Trait` trả literal trực tiếp: cùng quy tắc với tham số dyn (VD-597 Q5).
#[test]
fn ret_dyn_lit_truc_tiep() {
    chay_hai_ok(
        "retdynlit",
        r#"
trait Hien:
    fn hien(self) -> str
type Ten:
    ten: str
impl Hien for Ten:
    fn hien(self) -> str:
        self.ten
fn tao() -> dyn Hien:
    return {ten: "An"}
fn main():
    print(tao().hien())
"#,
        "An\n",
    );
}

/// Thân lambda trả literal vào `Hop[int]`: nối B′ ở site lambda.
#[test]
fn ret_lambda_lit_ep_dyn() {
    let src = format!(
        "{HDR}\nfn main():\n    let f: fn() -> Hop[int] = fn() -> Hop[int]: {{v: 5}}\n    let d: dyn Hien = f()\n    print(d.hien())\n"
    );
    chay_hai_ok("retlambda", &src, "Hop 5\n");
}

/// **ST-515 lát E (E-b)**: return `Hop[T]` trường BinOp chạm `T` vào dyn nay
/// chạy đúng cả hai engine (`Hop 4`) — trước E-b thân generic bị xoá kiểu
/// làm mất id đích ghi ngược nên dispatch trap `VS0501` exit 101 (neo cũ
/// `ret_gen_binop_giu_trap`, nay lật thành kỳ vọng chạy đúng). Bản tĩnh cùng
/// thân in `Hop(v: 4)` (tên kiểu được giữ nhờ `T` không còn bị xoá).
#[test]
fn ret_gen_binop_dyn_chay() {
    let src_dyn = format!(
        "{HDR}\nfn tao_genbin[T](x: T) -> Hop[T]:\n    return {{v: x + 1}}\nfn main():\n    let g = tao_genbin(3)\n    let d: dyn Hien = g\n    print(d.hien())\n"
    );
    chay_hai_ok("retgenbinop", &src_dyn, "Hop 4\n");

    let src_tinh = format!(
        "{HDR}\nfn tao_genbin[T](x: T) -> Hop[T]:\n    return {{v: x + 1}}\nfn main():\n    let g = tao_genbin(3)\n    print(g)\n"
    );
    chay_hai_ok("retgenbinstatic", &src_tinh, "Hop(v: 4)\n");
}

/// `let y: T = v` trong thân generic: đã bị chối tĩnh `VS0303` từ trước (neo).
#[test]
fn ret_let_t_vs0303() {
    let d = tam("retlett");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        "fn f[T](v: T) -> int:\n    let y: T = v\n    1\nfn main():\n    print(f(3))\n",
    )
    .unwrap();
    let o = chay(&["check", "main.vis"], &d);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(!o.status.success(), "let y: T phải bị chối: {s}");
    assert!(s.contains("VS0303"), "cần VS0303, got: {s}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **Pre-merge F1**: container chứa `Err`/`Ok` trong hai nhánh if — phantom
/// đệ quy theo container/đuôi nên cổng không bắn oan.
#[test]
fn ret_if_list_err_ok() {
    chay_hai_ok(
        "retiflist",
        r#"
fn f(b: bool) -> list[Result[int, str]]:
    if b:
        [Err("x")]
    else:
        [Ok(1)]
fn main():
    print(f(true))
    print(f(false))
"#,
        "[Err(x)]\n[Ok(1)]\n",
    );
}

/// Chạy cả hai engine kỳ vọng cùng bị chối `ma` (stderr interp≡VM chứa mã).
fn chay_hai_loi(tag: &str, src: &str, ma: &str) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).unwrap();
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
    for (ten, o) in [("interp", &a), ("vm", &b)] {
        assert_eq!(
            o.status.code(),
            Some(2),
            "{tag} [{ten}]: phải exit 2\nstderr: {}",
            stderr(o)
        );
        assert!(
            stderr(o).contains(ma),
            "{tag} [{ten}]: thiếu {ma}: {}",
            stderr(o)
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-514m (#223)**: nhánh trộn constructor + biến cụ thể (stmt-if/match/let-annot/
/// phần tử if-expr/elif/call) không còn bị cổng bắn oan.
#[test]
fn ret_mixed_branches_ok() {
    chay_hai_ok(
        "mixedstmt",
        r#"
fn f(b: bool, r: Result[int, str]) -> list[Result[int, str]]:
    if b:
        [Ok(1)]
    else:
        [r]
fn main():
    let r: Result[int, str] = Err("e")
    print(f(true, r))
    print(f(false, r))
"#,
        "[Ok(1)]\n[Err(e)]\n",
    );
    chay_hai_ok(
        "mixedlet",
        r#"
fn main():
    let r: Result[int, str] = Ok(7)
    var b = true
    let v: list[Result[int, str]] = if b: [Ok(1)] else: [r]
    print(v)
"#,
        "[Ok(1)]\n",
    );
    chay_hai_ok(
        "mixedmatch",
        r#"
fn f(n: int, r: Result[int, str]) -> list[Result[int, str]]:
    match n:
        1:
            [Ok(1)]
        _:
            [r]
fn main():
    let r: Result[int, str] = Err("e")
    print(f(1, r))
    print(f(2, r))
"#,
        "[Ok(1)]\n[Err(e)]\n",
    );
    chay_hai_ok(
        "mixedelem",
        r#"
fn f(b: bool, r: Result[int, str]) -> list[Result[int, str]]:
    [if b: Ok(1) else: r]
fn main():
    let r: Result[int, str] = Err("e")
    print(f(true, r))
    print(f(false, r))
"#,
        "[Ok(1)]\n[Err(e)]\n",
    );
    chay_hai_ok(
        "mixedcall",
        r#"
fn mkr() -> Result[int, str]:
    Err("e")
fn f(b: bool) -> list[Result[int, str]]:
    if b:
        [Ok(1)]
    else:
        [mkr()]
fn main():
    print(f(true))
    print(f(false))
"#,
        "[Ok(1)]\n[Err(e)]\n",
    );
}

/// **ST-514m (#223)**: map/tuple hỗn hợp phần tử thường + constructor trong nhánh.
#[test]
fn ret_map_tuple_mixed_if_ok() {
    chay_hai_ok(
        "mapif",
        r#"
fn f(b: bool) -> map[str, Result[int, str]]:
    if b:
        {"a": Err("x")}
    else:
        {"a": Ok(1)}
fn main():
    print(f(true))
    print(f(false))
"#,
        "{\"a\": Err(x)}\n{\"a\": Ok(1)}\n",
    );
    chay_hai_ok(
        "tupif",
        r#"
fn f(b: bool) -> tuple[Result[int, str], int]:
    if b:
        (Err("x"), 3)
    else:
        (Ok(1), 4)
fn main():
    print(f(true))
    print(f(false))
"#,
        "[Err(x), 3]\n[Ok(1), 4]\n",
    );
}

/// **ST-514m (#223)**: phần tử/ruột/trường chưa suy thật vẫn bị cổng chối
/// (không lọt qua phần tử sạch kề bên, ruột constructor hay trường record).
#[test]
fn ret_undet_elements_rejected() {
    chay_hai_loi(
        "undetpair",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let v: list[Result[int, str]] = [Ok(1), h("s")]
    print(v)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "undetinner",
        r#"
fn main():
    let h = fn(x): x
    let v: list[Result[int, str]] = [Ok(h("s"))]
    print(v)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "undetrecord",
        r#"
type R:
    v: Result[int, str]
fn main():
    let h = fn(x): Ok(x)
    let r: R = {v: h("s")}
    print(r)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "undetmap",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let v: map[str, Result[int, str]] = {"a": Ok(1), "b": h("s")}
    print(v)
"#,
        "VS0412",
    );
}

/// **ST-514n (#223)**: săn phá tiền-hợp-nhất bắt ba đường lọt/bắn-oan của bản
/// ST-514m — Var hoà-hợp bịt cả hai ô, trường `With` theo cặp khai báo, và
/// `await` lời-gọi async fn trong bản ghi.
#[test]
fn ret_var_undet_va_with_await() {
    // F-1: `h("s")` qua biến vẫn bị chối như gọi trực tiếp.
    chay_hai_loi(
        "varundet",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let v = h("s")
    let xs: list[Result[int, str]] = [v]
    print(xs)
"#,
        "VS0412",
    );
    // F-1 đối chứng: biến từ constructor thật vẫn qua.
    chay_hai_ok(
        "varctor",
        r#"
fn main():
    let v = Err("e")
    let xs: list[Result[int, str]] = [v]
    print(xs)
"#,
        "[Err(e)]\n",
    );
    // F-2: trường `with` chưa-suy bị chối; constructor thật qua.
    chay_hai_loi(
        "withundet",
        r#"
type R:
    v: Result[int, str]
    n: int
fn main():
    let h = fn(x): Ok(x)
    let r: R = {v: Ok(1), n: 1}
    let r2: R = r with v: h("s")
    print(r2)
"#,
        "VS0412",
    );
    chay_hai_ok(
        "withvalid",
        r#"
type R:
    v: Result[int, str]
    n: int
fn main():
    let r: R = {v: Ok(1), n: 1}
    let r2: R = r with v: Err("y")
    print(r2)
"#,
        "R(v: Err(y), n: 1)\n",
    );
    // F-3: `await` lời-gọi async fn trong trường bản ghi chạy đúng.
    chay_hai_ok(
        "awaitrec",
        r#"
type R:
    v: Result[int, str]
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let r: R = {v: await tao()}
    print(r)
"#,
        "R(v: Err(e))\n",
    );
}

/// **ST-514n (mở rộng)**: lá `Var` bẩn-thật bị cổng chối tại chú thích trần;
/// trường `with` bẩn bị chối tại điểm cập nhật trường; đuôi thân không
/// `return` cũng qua cổng (không chỉ `return` tường minh).
#[test]
fn ret_bare_var_va_with_tail() {
    chay_hai_loi(
        "barevar",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let v = h("s")
    let w: Result[int, str] = v
    print(w)
"#,
        "VS0412",
    );
    chay_hai_ok(
        "barevarok",
        r#"
fn main():
    let v = Err("e")
    let w: Result[int, str] = v
    print(w)
"#,
        "Err(e)\n",
    );
    chay_hai_loi(
        "withtail",
        r#"
type R:
    v: Result[int, str]
    n: int
fn lay(r: R) -> R:
    let h = fn(x): Ok(x)
    r with v: h("s")
fn main():
    let r: R = {v: Ok(1), n: 1}
    print(lay(r))
"#,
        "VS0412",
    );
}

/// **ST-515b đóng lõi #242**: biến trích `{error}` trần từ pattern chưa suy
/// mang cờ `pat_err_sym` — cổng kiểu-cuối đọc cờ ở vế trần (waive `truc` có
/// provenance) nên `let w: int = x` bị `VS0412` tại biên, thay vì chạy lặng
/// in `s`. Đối chứng bọc `[x]` vào `list[int]` giữ bị chối. Phần sót đã biết
/// (đuôi match/if arm-local bị `gom_nhanh` rửa, alias qua container) ghi nợ
/// trong VD-602, không thuộc lát này.
#[test]
fn ret_destructure_tran_242() {
    chay_hai_loi(
        "destr242tran",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let w: int = x
    print(w)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "destr242iflet",
        r#"
fn main():
    let h = fn(x): Ok(x)
    if let Ok(x) = h("s"):
        let w: int = x
        print(w)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "destr242ctor",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let r: Result[int, str] = Ok(x)
    print(r)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "destr242assign",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    var w: int = 0
    w = x
    print(w)
"#,
        "VS0412",
    );
    chay_hai_ok(
        "destr242typed",
        r#"
fn h(x: str) -> Result[str, str]:
    Ok(x)
fn main():
    let Ok(x) = h("s") else e:
        print(e)
        return
    let w: str = x
    print(w)
"#,
        "s\n",
    );
    chay_hai_loi(
        "destr242alias",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let y = x
    let w: int = y
    print(w)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "destr242letelse",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let x = h("s") else e:
        print(e)
        return
    let w: int = x
    print(w)
"#,
        "VS0412",
    );
    chay_hai_ok(
        "destr242free",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    print(x)
    print(x.upper())
"#,
        "s\nS\n",
    );
    chay_hai_loi(
        "destr242list",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let xs: list[int] = [x]
    print(xs)
"#,
        "VS0412",
    );
}

/// **ST-515a đóng #243**: `await` lồng qua container trong bản ghi ngoài
/// (`Outer{xs: [{v: await tao()}]}`) chạy đúng — gốc hai lớp: lower học
/// `static_ty`/`type_of` cho `Await` nên bản ghi trong giữ tên `Inner`, và
/// `record_co_error_long` đệ quy phantom vào literal container (guard rỗng
/// giữ cứu hộ rỗng). Hệ quả phụ: phần tử bẩn thật trong container tại
/// trường bản ghi (`R{xs: [h("s")]}`) bị chối như đường let trực tiếp.
#[test]
fn ret_await_long_243() {
    chay_hai_ok(
        "awaitlong243",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    xs: list[Inner]
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let o: Outer = {xs: [{v: await tao()}]}
    print(o)
"#,
        "Outer(xs: [Inner(v: Err(e))])\n",
    );
    chay_hai_ok(
        "awaitmap243",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    m: map[str, Inner]
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let o: Outer = {m: {"k": {v: await tao()}}}
    print(o)
"#,
        "Outer(m: {\"k\": Inner(v: Err(e))})\n",
    );
    chay_hai_ok(
        "awaitsib243",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    xs: list[Inner]
    inner: Inner
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let o: Outer = {xs: [], inner: {v: await tao()}}
    print(o)
"#,
        "Outer(xs: [], inner: Inner(v: Err(e)))\n",
    );
    chay_hai_loi(
        "awaitdirty243",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    xs: list[Inner]
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let h = fn(x): Ok(x)
    let o: Outer = {xs: [{v: await tao()}, {v: h("s")}]}
    print(o)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "leafh243",
        r#"
type R:
    xs: list[Result[int, str]]
fn main():
    let h = fn(x): Ok(x)
    let o: R = {xs: [h("s")]}
    print(o)
"#,
        "VS0412",
    );
    chay_hai_ok(
        "awaitrec243",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    inner: Inner
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let o: Outer = {inner: {v: await tao()}}
    print(o)
"#,
        "Outer(inner: Inner(v: Err(e)))\n",
    );
    chay_hai_ok(
        "awaitlongerr243",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    xs: list[Inner]
fn main():
    let o: Outer = {xs: [{v: Err("e")}]}
    print(o)
"#,
        "Outer(xs: [Inner(v: Err(e))])\n",
    );
}

/// **ST-515c đóng #244**: `await spawn …` trong bản ghi lồng qua container giữ
/// tên bản ghi như `await` trực tiếp (lower học arm `Spawn` gương `Call` bọc
/// `Task[ret]`, peel `Task`/`task`); spawn sai kiểu trong list bị chối đúng
/// kiểu cụ thể thay vì qua lặng.
#[test]
fn ret_spawn_long_244() {
    chay_hai_ok(
        "spawnlong244",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    xs: list[Inner]
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let o: Outer = {xs: [{v: await spawn tao()}]}
    print(o)
"#,
        "Outer(xs: [Inner(v: Err(e))])\n",
    );
    chay_hai_ok(
        "spawnopt244",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    xs: list[Inner]?
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let o: Outer = {xs: Some([{v: await spawn tao()}])}
    print(o)
"#,
        "Outer(xs: Some([Inner(v: Err(e))]))\n",
    );
    chay_hai_ok(
        "spawnmap244",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    m: map[str, Inner]
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let o: Outer = {m: {"k": {v: await spawn tao()}}}
    print(o)
"#,
        "Outer(m: {\"k\": Inner(v: Err(e))})\n",
    );
    chay_hai_ok(
        "spawntasklower244",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    xs: list[Inner]
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let t: task[Result[int, str]] = tao()
    let o: Outer = {xs: [{v: await t}]}
    print(o)
"#,
        "Outer(xs: [Inner(v: Err(e))])\n",
    );
    chay_hai_loi(
        "spawnwrong244",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    xs: list[Inner]
async fn sai() -> Result[str, str]:
    Ok("s")
fn main():
    let o: Outer = {xs: [{v: await spawn sai()}]}
    print(o)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "spawnwrongopt244",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    xs: list[Inner]?
async fn sai() -> Result[str, str]:
    Ok("s")
fn main():
    let o: Outer = {xs: Some([{v: await spawn sai()}])}
    print(o)
"#,
        "VS0412",
    );
    chay_hai_ok(
        "spawnnoawait244",
        r#"
type Outer:
    t: Task[Result[int, str]]
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let o: Outer = {t: spawn tao()}
    print(await o.t)
"#,
        "Err(e)\n",
    );
    chay_hai_loi(
        "spawnsync244",
        r#"
type Inner:
    v: Result[int, str]
type Outer:
    xs: list[Inner]
fn sync() -> Result[int, str]:
    Err("e")
fn main():
    let o: Outer = {xs: [{v: await spawn sync()}]}
    print(o)
"#,
        "VS0412",
    );
}

/// **ST-515e C3 (S2a)**: trần `{chua-suy}` (Unknown) ở biên annot bị cổng
/// kiểu-cuối bắt như `{error}` lồng — biến tham-số-lambda chưa suy chảy vào
/// `let w: int = x` bị `VS0412`; dùng không-biên (in thẳng) vẫn chạy.
#[test]
fn ret_unknown_tran_c3() {
    chay_hai_loi(
        "unktran",
        r#"
fn main():
    let f = fn(x):
        let w: int = x
        print(w)
    f("s")
"#,
        "VS0412",
    );
    chay_hai_loi(
        "unkcall",
        r#"
fn main():
    let f = fn(x): x
    let w: int = f("s")
    print(w)
"#,
        "VS0412",
    );
    // **#248 lát A**: method trên biến `Unknown` (`x.upper()`) giữ `Unknown`
    // ở dispatcher (không rửa thành `{error}`) ⇒ cổng bắt ở biên let/return.
    chay_hai_loi(
        "unkmethlet",
        r#"
fn main():
    let f = fn(x):
        let w: int = x.upper()
        print(w)
    f("s")
"#,
        "VS0412",
    );
    chay_hai_loi(
        "unkmethret",
        r#"
fn main():
    let f = fn(x) -> int:
        x.upper()
    let w: int = f("s")
    print(w)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "unkvarcall",
        r#"
fn main():
    let f = fn(g):
        let w: int = g(1)
        print(w)
    f(fn(n): "s")
"#,
        "VS0412",
    );
    // **ST-526a (VD-620)**: `?.` trên base `Unknown` trả `Opt[Unknown]` thay vì
    // `VS0412` oan ("cần base Option[U]") — args vẫn được kiểm.
    chay_hai_ok(
        "unkoptsome",
        r#"
fn main():
    let f = fn(x):
        print(x?.upper() ?? "none")
    f(Some("s"))
"#,
        "S\n",
    );
    chay_hai_ok(
        "unkoptfield",
        r#"
fn main():
    let f = fn(x):
        print(x?.v ?? -1)
    f(Some({v: 7}))
"#,
        "7\n",
    );
    chay_hai_loi(
        "unkoptconcrete",
        r#"
fn main():
    let x: int = 1
    print(x?.upper())
"#,
        "VS0412",
    );
    chay_hai_ok(
        "unkmethfree",
        r#"
fn main():
    let f = fn(x):
        print(x.upper())
    f("s")
"#,
        "S\n",
    );
    chay_hai_ok(
        "unkfree",
        r#"
fn main():
    let f = fn(x):
        print(x)
    f("s")
"#,
        "s\n",
    );
}

/// **ST-517 #248 lát B**: container chứa `Unknown` đi qua Call/Method
/// không-trực-tiếp bị cổng kiểu-cuối bắt; phương thức giữ-rỗng trên base
/// rỗng vẫn được miễn để không chặn oan.
#[test]
fn container_unknown_qua_call_248b() {
    chay_hai_loi(
        "u248b_call_list",
        r#"
fn main():
    let f = fn(x): [x.upper()]
    let xs: list[str] = f(123)
    print(xs)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "u248b_map_method",
        r#"
fn main():
    let f = fn(x):
        let ys = [x]
        let xs: list[int] = ys.map(fn(v): v)
        print(xs)
    f("s")
"#,
        "VS0412",
    );
    // Opt không được tha: `ys.get(0)` từ list[Unknown] là lỗi thật.
    chay_hai_loi(
        "u248b_get_opt",
        r#"
fn main():
    let f = fn(x):
        let ys = [x]
        let w: int? = ys.get(0)
        print(w)
    f("s")
"#,
        "VS0412",
    );
    chay_hai_loi(
        "u248b_result_ctor",
        r#"
fn main():
    let f = fn(x) -> Result[int, str]: Ok(x)
    let w: Result[int, str] = f("s")
    print(w)
"#,
        "VS0412",
    );
    // Ca âm: rỗng qua phương thức giữ-rỗng phải xanh cả hai engine.
    chay_hai_ok(
        "u248b_empty_map_ok",
        r#"
fn main():
    let xs: list[int] = [].map(fn(v): v)
    print(xs)
"#,
        "[]\n",
    );
    chay_hai_ok(
        "u248b_stored_empty_get_ok",
        r#"
fn main():
    let ys = []
    let w: int? = ys.get(0)
    print(w)
"#,
        "None\n",
    );
}

/// **ST-517 #250**: concrete → `dyn` trong container (Opt/map/Result/tuple/
/// lồng hai lớp) qua cửa `dyn_upcast_ok`; nâng `Opt` vẫn đúng một lớp,
/// generic record/enum (Tier B) hoãn vì nghịch biến.
#[test]
fn dyn_trong_container_250() {
    chay_hai_ok(
        "d250_opt",
        r#"
trait Base:
    fn b(self) -> int
type N:
    v: int
impl Base for N:
    fn b(self) -> int: self.v
fn main():
    let o: dyn Base? = Some(N(v: 5))
    match o:
        Some(v): print(v.b())
        None: print("none")
    let m: map[str, dyn Base] = {"a": N(v: 7)}
    print(m["a"].b())
    let r: Result[dyn Base, str] = Ok(N(v: 9))
    match r:
        Ok(v): print(v.b())
        Err(e): print(e)
"#,
        "5
7
9
",
    );
    chay_hai_ok(
        "d250_tuple_nested",
        r#"
trait Base:
    fn b(self) -> int
type N:
    v: int
impl Base for N:
    fn b(self) -> int: self.v
fn main():
    let t: (dyn Base, int) = (N(v: 1), 2)
    match t:
        (a, n):
            print(a.b())
            print(n)
    let xs: list[dyn Base?] = [Some(N(v: 3)), None]
    match xs[0]:
        Some(v): print(v.b())
        None: print("none")
"#,
        "1
2
3
",
    );
    // Âm: nâng hai lớp Opt vẫn chối (`int -> int??`, `N -> dyn Base??`).
    chay_hai_loi(
        "d250_int_opt2",
        r#"
fn main():
    let x: int?? = 1
    print(x)
"#,
        "VS0412",
    );
    chay_hai_loi(
        "d250_dyn_opt2",
        r#"
trait Base:
    fn b(self) -> int
type N:
    v: int
impl Base for N:
    fn b(self) -> int: self.v
fn main():
    let o: dyn Base?? = N(v: 5)
    print(o)
"#,
        "VS0412",
    );
}

/// **ST-516 (#247)**: trường kiểu `task[...]` chữ thường được chuẩn hoá ở
/// lowering nên `await` trên trường chạy đúng cả hai engine (trước đây bị
/// chối oan `cần Task[T], được task[...]`).
#[test]
fn ret_field_task_lower_247() {
    chay_hai_ok(
        "tasklower247",
        r#"
type Holder:
    t: task[Result[int, str]]
async fn tao() -> Result[int, str]:
    Err("e")
fn main():
    let h: Holder = {t: spawn tao()}
    print(await h.t)
"#,
        "Err(e)\n",
    );
}

/// **ST-516 (#229, S3)**: `impl Dai for str` qua `dyn Dai` chạy qua fallback
/// host ở cuối handler lõi (`thu_host`) cả hai engine; sugar `std.*` vẫn
/// thắng impl người dùng trùng tên.
#[test]
fn builtin_upcast_str_dyn_229_s3() {
    chay_hai_ok(
        "dyn229",
        r#"
trait Dai:
    fn dai(self) -> int
impl Dai for str:
    fn dai(self) -> int:
        99
fn nhan(x: dyn Dai) -> int:
    x.dai()
fn main():
    print(nhan("hello"))
"#,
        "99\n",
    );
    chay_hai_ok(
        "sugar229",
        r#"
trait Cat:
    fn trim(self) -> str
impl Cat for str:
    fn trim(self) -> str:
        "USER-TRIM"
fn main():
    print(" hi ".trim())
"#,
        "hi\n",
    );
}

/// **ST-516 S4 (#230)**: gọi tĩnh phương thức trait người dùng trên nguyên
/// thủy chạy cả hai engine; `show()` tĩnh trên nguyên thủy qua cổng
/// `co_show`; sugar vẫn thắng impl trùng tên.
#[test]
fn builtin_prim_tinh_230_s4() {
    chay_hai_ok(
        "prim230a",
        r#"
trait Dai:
    fn dai(self) -> int
impl Dai for str:
    fn dai(self) -> int:
        99
impl Dai for int:
    fn dai(self) -> int:
        self
fn main():
    let s = "hello"
    print(s.dai())
    let n = 7
    print(n.dai())
"#,
        "99\n7\n",
    );
    chay_hai_ok(
        "prim230show",
        r#"
fn main():
    print("hi".show())
    print(3.show())
"#,
        "hi\n3\n",
    );
    chay_hai_ok(
        "prim230sugar",
        r#"
trait Cat:
    fn trim(self) -> str
impl Cat for str:
    fn trim(self) -> str:
        "USER-TRIM"
fn main():
    print(" hi ".trim())
"#,
        "hi\n",
    );
    // Đường `?.`: sugar vẫn thắng user ở cả hai engine (hậu-audit AJ), còn
    // method trait người dùng không có lõi/sugar tương ứng thì chạy.
    chay_hai_ok(
        "prim230usershow",
        r#"
trait Hien:
    fn show(self) -> str
impl Hien for str:
    fn show(self) -> str:
        "custom:" + self
fn main():
    let s = "hi"
    print(s.show())
"#,
        "custom:hi\n",
    );
    chay_hai_ok(
        "prim230opt",
        r#"
trait Cat:
    fn trim(self) -> str
trait Dai:
    fn dai(self) -> int
impl Cat for str:
    fn trim(self) -> str:
        "USER-TRIM"
impl Dai for str:
    fn dai(self) -> int:
        99
fn main():
    let s: str? = " hi "
    print(s?.trim())
    print(s?.dai())
    print(s?.show())
"#,
        "Some(hi)\nSome(99)\nSome( hi )\n",
    );
}

/// **ST-517b (S3b)**: ép `dyn` cho container (`list`/`map`/`set`/`stream`)
/// qua tên trần chạy cả hai engine; không cài impl vẫn `VS0412`.
#[test]
fn dyn_container_s3b_517() {
    let d = tam("dynconts3b");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Dai:
    fn dai(self) -> int
impl Dai for list[int]:
    fn dai(self) -> int:
        7
impl Dai for map[str, int]:
    fn dai(self) -> int:
        8
impl Dai for set[int]:
    fn dai(self) -> int:
        4
impl Dai for stream[int]:
    fn dai(self) -> int:
        6
fn nhan(x: dyn Dai) -> int:
    x.dai()
fn main():
    print(nhan([1, 2]))
    let m: map[str, int] = {"a": 1}
    print(nhan(m))
    let s: set[int] = set{}
    print(nhan(s.add(1)))
    print(nhan([1, 2].stream()))
"#,
    )
    .unwrap();
    for vm in [false, true] {
        let args: &[&str] = if vm {
            &["run", "--vm", "main.vis"]
        } else {
            &["run", "main.vis"]
        };
        let o = chay(args, &d);
        assert!(o.status.success(), "vm={vm}: {}", stderr(&o));
        assert_eq!(stdout(&o), "7\n8\n4\n6\n", "vm={vm}");
    }
    // Âm: list không cài trait vẫn bị chối tĩnh VS0412.
    let g = d.join("khong_impl.vis");
    std::fs::write(
        &g,
        r#"
trait Dai:
    fn dai(self) -> int
fn nhan(x: dyn Dai) -> int:
    x.dai()
fn main():
    print(nhan([1, 2]))
"#,
    )
    .unwrap();
    for vm in [false, true] {
        let args: &[&str] = if vm {
            &["run", "--vm", "khong_impl.vis"]
        } else {
            &["run", "khong_impl.vis"]
        };
        let o = chay(args, &d);
        assert!(!o.status.success(), "không impl phải bị chối (vm={vm})");
        assert!(
            stderr(&o).contains("VS0412"),
            "vm={vm}: cần VS0412, got: {}",
            stderr(&o)
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-517f (#245 R1)**: cờ `pat_err` arm-local của if/match bị `tra_env`
/// rửa trước khi biên đọc — tích lũy cờ trước restore + gom_nhanh giữ bẩn
/// (H1/H2) ⇒ đuôi nhánh destructure `{error}` vào biên annot bị `VS0412`
/// thay vì in giá trị sai kiểu.
#[test]
fn ret_pat_err_arm_tich_luy_245r1() {
    // match-stmt đuôi vào `-> int`.
    chay_hai_loi(
        "r1a_match_stmt",
        r#"
fn f() -> int:
    let h = fn(x): Ok(x)
    let v = h("s")
    match v:
        Ok(x): x
        Err(e): 0
fn main(): print(f())
"#,
        "VS0412",
    );
    // match-expr vào annot `let w: int = …`.
    chay_hai_loi(
        "r1b_match_expr_let",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let v = h("s")
    let w: int = match v:
        Ok(x): x
        Err(e): 0
    print(w)
"#,
        "VS0412",
    );
    // lambda-tail `-> int`.
    chay_hai_loi(
        "r1d_lambda_tail",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let v = h("s")
    let g = fn() -> int:
        match v:
            Ok(x): x
            Err(e): 0
    print(g())
"#,
        "VS0412",
    );
    // lưu-rồi-annot: `let v = match …; let w: int = v` — provenance phải sống
    // qua binding (p9 của đợt đối chiếu SubQ).
    chay_hai_loi(
        "r1f_store_then_annot",
        r#"
fn main():
    let h = fn(x): Ok(x)
    let v = match h("s"):
        Ok(x): x
        Err(e): 0
    let w: int = v
    print(w)
"#,
        "VS0412",
    );
    // Ca hợp lệ giữ xanh: match trên Result cụ thể, if-let int, ctor Err/Ok.
    chay_hai_ok(
        "r1_ok_match_int",
        r#"
fn f() -> int:
    let v: Result[int, str] = Ok(1)
    match v:
        Ok(x): x
        Err(e): 0
fn main(): print(f())
"#,
        "1\n",
    );
    chay_hai_ok(
        "r1_ok_iflet_int",
        r#"
fn main():
    let v: Result[int, str] = Ok(1)
    let w: int = if true: 1 else: 0
    print(w)
"#,
        "1\n",
    );
}

/// **ST-529a (VD-623)** — hai trait cùng tên nhưng khác instantiation
/// (`Hop[T]` vs `Hop[int]`) phải `VS0302`, không lọt check rồi in sai/VM crash.
#[test]
fn generic_impl_khac_trait_trung_ten_vs0302() {
    chay_hai_loi(
        "dyn-gen-dup",
        r#"
trait A:
    fn m(self) -> str
trait B:
    fn m(self) -> str
type Hop[T]:
    gia_tri: T
impl A for Hop[T]:
    fn m(self) -> str:
        "A-gen"
impl B for Hop[int]:
    fn m(self) -> str:
        "B-int"
fn main():
    let h: Hop[int] = Hop(gia_tri: 2)
    print(h.m())
"#,
        "VS0302",
    );
}

/// **ST-529a (VD-623)** — một trait generic vẫn chạy đúng sau khi `lower_fn`
/// so full `Type` (không hồi quy ca sạch).
#[test]
fn generic_impl_mot_trait_chay_dung() {
    chay_hai_ok(
        "dyn-gen-one",
        r#"
trait A:
    fn m(self) -> str
type Hop[T]:
    gia_tri: T
impl A for Hop[T]:
    fn m(self) -> str:
        "A-gen"
fn main():
    let h: Hop[int] = Hop(gia_tri: 2)
    print(h.m())
"#,
        "A-gen\n",
    );
}
