// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880d (ADR-033/VD-909)** — `pub(pkg)` 3 mức tầm nhìn, `pub(pkg) use/from`, khoá cổng
//! `entry` (Phương án A), biên workspace & đồng bộ doc/fmt/LSP.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-st880d-{tag}-{}-{}",
        std::process::id(),
        DEM.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn ghi(p: &Path, s: &str) {
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).expect("mkdir");
    }
    std::fs::write(p, s).expect("ghi tệp");
}

fn chay(cwd: &Path, args: &[&str]) -> (i32, String, String) {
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

/// ADR-033 §5.1 + §5.4 + §5.7 (phần doc/fmt): `pub(pkg)` mọi loại item cùng gói (dự án có
/// `vis.toml`), facade `pub(pkg) use/from`, `test fn`/`bench fn`, parity interp≡VM, doc ẩn.
#[test]
fn st880d_pub_pkg_moi_loai_cung_goi_facade_test_bench_va_doc() {
    let d = tam("all");
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
    );
    ghi(
        &d.join("lib/sub/util.vis"),
        "pub(pkg) fn tu_util() -> int:\n    5\n",
    );
    ghi(
        &d.join("lib/sub/util2.vis"),
        "pub fn tu_util2() -> int:\n    6\n",
    );
    ghi(
        &d.join("lib/facade.vis"),
        "pub(pkg) use ./sub/util as u\npub(pkg) from ./sub/util use tu_util\npub use ./sub/util2 as cong_util\n",
    );
    ghi(
        &d.join("lib/all.vis"),
        r#"pub(pkg) fn ham(x: int) -> int:
    x + 1
pub(pkg) async fn ham_async(x: int) -> int:
    return x + 2
pub(pkg) cmd lenh(x: int) -> int:
    x * 2
pub(pkg) const SO: int = 10
pub(pkg) type Diem:
    x: int
    y: int
pub(pkg) type Ma = int
pub(pkg) type Email(str)
pub(pkg) enum Mau:
    Do
    Xanh(v: int)
pub(pkg) trait DacBiet:
    fn ten(self) -> str
pub fn cong_khai() -> int:
    99
"#,
    );
    ghi(
        &d.join("lib/space.vis"),
        "pub ( pkg ) fn am_space() -> int:\n    1\npub fn hien() -> int:\n    2\n",
    );
    ghi(
        &d.join("main.vis"),
        r#"use ./lib/all as a
use ./lib/facade as f
from ./lib/all use ham, ham_async, lenh, SO, Diem, Ma, Email, Mau, DacBiet

type M:
    x: int
impl a.DacBiet for M:
    fn ten(self) -> str:
        "m"

fn main():
    print(a.ham(1))
    print(ham(2))
    let t = a.ham_async(1)
    print(await t)
    let t2 = ham_async(2)
    print(await t2)
    print(a.lenh(4))
    print(lenh(5))
    print(a.SO + SO)
    let p: a.Diem = a.Diem(x: 1, y: 2)
    print(p.x + p.y)
    let q: Diem = Diem(x: 3, y: 4)
    print(q.x + q.y)
    let m: Ma = 4
    print(m)
    let e: a.Email = a.Email("a@b")
    let a.Email(s) = e
    print(s)
    let e2: Email = Email("c@d")
    let Email(s2) = e2
    print(s2)
    let mau: a.Mau = a.Mau.Xanh(v: 7)
    match mau:
        a.Mau.Do: print("do")
        a.Mau.Xanh(v): print(v)
    let mau2: Mau = Mau.Do
    match mau2:
        Mau.Do: print("do2")
        Mau.Xanh(v): print(v)
    let mm = M(x: 1)
    let dtra: dyn a.DacBiet = mm
    print(dtra.ten())
    print(f.u.tu_util() + f.tu_util() + f.cong_util.tu_util2())
"#,
    );
    let mp = d.join("main.vis");
    let (c, o, e) = chay(&d, &["check", mp.to_str().unwrap()]);
    assert_eq!(c, 0, "check: {o}\n{e}");
    let want = "2\n3\n3\n4\n8\n10\n20\n3\n7\n4\na@b\nc@d\n7\ndo2\nm\n16\n";
    let (ci, oi, ei) = chay(
        &d,
        &[
            "run",
            "--interp",
            "--no-cache",
            "--no-strict-caps",
            mp.to_str().unwrap(),
        ],
    );
    assert_eq!(ci, 0, "interp: {oi}\n{ei}");
    let (cv, ov, ev) = chay(
        &d,
        &[
            "run",
            "--no-cache",
            "--no-strict-caps",
            mp.to_str().unwrap(),
        ],
    );
    assert_eq!(cv, 0, "vm: {ov}\n{ev}");
    assert_eq!(oi, want, "stdout interp: {oi:?}");
    assert_eq!(oi, ov, "interp ≢ vm");

    // `test fn` trong tệp khác cùng gói.
    ghi(
        &d.join("tests/t.vis"),
        "use ../lib/all as a\nfrom ../lib/all use SO\ntest fn dung_pkg():\n    assert a.ham(1) == 2\n    assert SO == 10\n",
    );
    for engine in [None, Some("--interp")] {
        let mut args = vec!["test", "--no-strict-caps"];
        if let Some(en) = engine {
            args.push(en);
        }
        args.push("tests/t.vis");
        let (c, o, e) = chay(&d, &args);
        assert_eq!(c, 0, "{args:?}: {o}\n{e}");
        assert!(o.contains("ok 1 - dung_pkg"), "{args:?}: {o}");
    }

    // `bench fn` trong tệp khác cùng gói.
    ghi(
        &d.join("bench/b.vis"),
        "use ../lib/all as a\nbench fn nhanh():\n    assert a.ham(1) == 2\n    assert a.SO == 10\n",
    );
    let (c, o, e) = chay(
        &d,
        &[
            "bench",
            "--no-strict-caps",
            "--interp",
            "--iters",
            "1",
            "--samples",
            "1",
            "--warmup",
            "0",
            "bench/b.vis",
        ],
    );
    assert_eq!(c, 0, "bench: {o}\n{e}");
    assert!(o.contains("nhanh"), "{o}");

    // `vis doc --public-only`: ẩn hoàn toàn `pub(pkg)` kể cả `pub (pkg)` và `pub(pkg) use/from`.
    let (c, o, e) = chay(
        &d,
        &["doc", "--public-only", "--format", "json", "lib/all.vis"],
    );
    assert_eq!(c, 0, "doc all: {e}");
    assert!(o.contains("cong_khai"), "thiếu mục công khai: {o}");
    for an in [
        "ham",
        "ham_async",
        "lenh",
        "SO",
        "Diem",
        "Ma",
        "Email",
        "Mau",
        "DacBiet",
    ] {
        assert!(!o.contains(&format!("\"{an}\"")), "doc lộ `{an}`: {o}");
    }
    let (c, o, e) = chay(
        &d,
        &["doc", "--public-only", "--format", "json", "lib/facade.vis"],
    );
    assert_eq!(c, 0, "doc facade: {e}");
    assert!(o.contains("cong_util"), "thiếu facade công khai: {o}");
    assert!(!o.contains("tu_util\""), "doc lộ pub(pkg) from/use: {o}");
    assert!(!o.contains("pub(pkg)"), "doc lộ pub(pkg) use/from: {o}");
    let (c, o, e) = chay(
        &d,
        &["doc", "--public-only", "--format", "json", "lib/space.vis"],
    );
    assert_eq!(c, 0, "doc space: {e}");
    assert!(o.contains("hien"), "{o}");
    assert!(!o.contains("am_space"), "doc lộ `pub (pkg)`: {o}");
    let _ = std::fs::remove_dir_all(&d);
}

/// ADR-033 §5.1 (script rời) — thư mục không có `vis.toml` vẫn cùng `ChuSoHuu::Goc` nên
/// `pub(pkg)` dùng xanh giữa các tệp, parity interp≡VM.
#[test]
fn st880d_pub_pkg_script_roi_khong_vis_toml() {
    let d = tam("script");
    ghi(
        &d.join("lib/util.vis"),
        "pub(pkg) fn noi() -> int:\n    41\n",
    );
    ghi(
        &d.join("main.vis"),
        "use ./lib/util as u\nfrom ./lib/util use noi\nfn main():\n    print(u.noi() + noi() - 80)\n",
    );
    let mp = d.join("main.vis");
    let (ci, oi, ei) = chay(
        &d,
        &[
            "run",
            "--interp",
            "--no-cache",
            "--no-strict-caps",
            mp.to_str().unwrap(),
        ],
    );
    assert_eq!(ci, 0, "interp: {oi}\n{ei}");
    let (cv, ov, ev) = chay(
        &d,
        &[
            "run",
            "--no-cache",
            "--no-strict-caps",
            mp.to_str().unwrap(),
        ],
    );
    assert_eq!(cv, 0, "vm: {ov}\n{ev}");
    assert_eq!(oi.trim(), "2");
    assert_eq!(oi, ov);
    let _ = std::fs::remove_dir_all(&d);
}

/// Tạo gói path `web@0.1.0` có cổng `entry` (Phương án A) và gói dev.
fn dung_goi_web(d: &Path, entry_extra: &str) {
    ghi(
        &d.join("web/vis.toml"),
        "[package]\nname = \"web\"\nversion = \"0.1.0\"\nentry = \"src/lib.vis\"\n",
    );
    ghi(
        &d.join("web/src/lib.vis"),
        &format!(
            "pub use ./impl/router as router\npub(pkg) use ./util\npub(pkg) from ./util use bi_an as bi_an_noi\n{entry_extra}pub fn cong_khai() -> int:\n    100\npub(pkg) fn noi_bo_goc() -> int:\n    101\npub(pkg) const BI: int = 1\npub(pkg) type Bo:\n    x: int\npub(pkg) type Cam = int\npub(pkg) type Email(str)\npub(pkg) enum Rieng:\n    A\npub(pkg) trait DacBiet:\n    fn ten(self) -> str\npub(pkg) cmd lenh() -> int:\n    1\npub(pkg) async fn bat_dong() -> int:\n    return 1\n"
        ),
    );
    ghi(
        &d.join("web/src/impl/router.vis"),
        "pub use ./sub/trie as trie\npub fn route() -> int:\n    10\npub(pkg) fn noi_bo() -> int:\n    11\n",
    );
    ghi(
        &d.join("web/src/impl/sub/trie.vis"),
        "pub fn tim() -> int:\n    7\n",
    );
    ghi(
        &d.join("web/src/util.vis"),
        "pub fn bi_an() -> int:\n    99\n",
    );
    ghi(
        &d.join("app/vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nweb = { path = \"../web\" }\n",
    );
}

/// ADR-033 §5.2/§5.5 — Phương án A khoá cổng `entry`: `use pkg/web[/router[/trie]]` xanh,
/// deep-import/util/`pub(pkg) use`/`pub(pkg)` ngoài gói đều `VS0301`, kể cả `vis test`/`vis bench`.
#[test]
fn st880d_khoa_cong_entry_va_cam_ro_ri_xuyen_goi() {
    let d = tam("pkg");
    dung_goi_web(&d, "");
    let app = d.join("app");
    let (c, _o, e) = chay(&app, &["sync"]);
    assert_eq!(c, 0, "sync: {e}");

    ghi(
        &app.join("ok.vis"),
        "use pkg/web\nuse pkg/web/router\nuse pkg/web/router/trie as tr\nfrom pkg/web use cong_khai\nfrom pkg/web/router use route as r2\nfrom pkg/web/router/trie use tim\nfn main():\n    print(web.cong_khai())\n    print(router.route())\n    print(tr.tim())\n    print(cong_khai() + 1)\n    print(r2())\n    print(tim())\n",
    );
    let ok = app.join("ok.vis");
    let (ci, oi, ei) = chay(
        &app,
        &[
            "run",
            "--interp",
            "--no-cache",
            "--no-strict-caps",
            ok.to_str().unwrap(),
        ],
    );
    assert_eq!(ci, 0, "interp ok: {oi}\n{ei}");
    let (cv, ov, ev) = chay(
        &app,
        &[
            "run",
            "--no-cache",
            "--no-strict-caps",
            ok.to_str().unwrap(),
        ],
    );
    assert_eq!(cv, 0, "vm ok: {ov}\n{ev}");
    assert_eq!(oi, "100\n10\n7\n101\n10\n7\n");
    assert_eq!(oi, ov, "interp ≢ vm");

    // Deep-import, module nội bộ, `pub(pkg) use` qua namespace đều bị chặn.
    let cam = [
        (
            "deep.vis",
            "use pkg/web/impl/router\nfn main(): print(router.route())\n",
            "nội bộ của gói `web`",
        ),
        (
            "util.vis",
            "use pkg/web/util\nfn main(): print(util.bi_an())\n",
            "nội bộ của gói `web`",
        ),
        (
            "from_util.vis",
            "from pkg/web/util use bi_an\nfn main(): print(bi_an())\n",
            "nội bộ của gói `web`",
        ),
        (
            "from_deep.vis",
            "from pkg/web/impl/router use route\nfn main(): print(route())\n",
            "nội bộ của gói `web`",
        ),
        (
            "pub_pkg_from_other.vis",
            "pub(pkg) from pkg/web use noi_bo_goc\nfn main(): print(1)\n",
            "pub(pkg)",
        ),
        (
            "ns_util.vis",
            "use pkg/web\nfn main(): print(web.util.bi_an())\n",
            "mục `util` là `pub(pkg)` — chỉ dùng nội bộ trong cùng gói, không thấy từ ngoài gói",
        ),
        (
            "noi_bo.vis",
            "use pkg/web/router\nfn main(): print(router.noi_bo())\n",
            "mục `noi_bo` là `pub(pkg)` — chỉ dùng nội bộ trong cùng gói, không thấy từ ngoài gói",
        ),
        (
            "noi_bo_goc.vis",
            "use pkg/web\nfn main(): print(web.noi_bo_goc())\n",
            "mục `noi_bo_goc` là `pub(pkg)` — chỉ dùng nội bộ trong cùng gói, không thấy từ ngoài gói",
        ),
        (
            "from_noi.vis",
            "from pkg/web use noi_bo_goc\nfn main(): print(noi_bo_goc())\n",
            "pub(pkg)",
        ),
        (
            "from_bi_an.vis",
            "from pkg/web use bi_an_noi\nfn main(): print(bi_an_noi())\n",
            "pub(pkg)",
        ),
        (
            "hidden_bi.vis",
            "use pkg/web\nfn main(): print(web.BI)\n",
            "pub(pkg)",
        ),
        (
            "hidden_cam.vis",
            "use pkg/web\nfn main():\n    let x: web.Cam = 1\n    print(x)\n",
            "pub(pkg)",
        ),
        (
            "hidden_bo.vis",
            "use pkg/web\nfn main():\n    let x: web.Bo = web.Bo(x: 1)\n    print(x.x)\n",
            "pub(pkg)",
        ),
        (
            "hidden_email.vis",
            "use pkg/web\nfn main():\n    let x = web.Email(\"a\")\n    print(x)\n",
            "pub(pkg)",
        ),
        (
            "hidden_enum.vis",
            "use pkg/web\nfn main():\n    let x: web.Rieng = web.Rieng.A\n    print(1)\n",
            "pub(pkg)",
        ),
        (
            "hidden_trait.vis",
            "use pkg/web\ntype M:\n    x: int\nimpl web.DacBiet for M:\n    fn ten(self) -> str:\n        \"m\"\nfn main(): print(1)\n",
            "pub(pkg)",
        ),
        (
            "hidden_cmd.vis",
            "use pkg/web\nfn main(): print(web.lenh())\n",
            "pub(pkg)",
        ),
        (
            "hidden_async.vis",
            "use pkg/web\nfn main():\n    let t = web.bat_dong()\n    print(await t)\n",
            "pub(pkg)",
        ),
        (
            "hidden_bound.vis",
            "use pkg/web\nfn f[T: web.DacBiet](x: T) -> str:\n    return x.ten()\nfn main(): print(1)\n",
            "pub(pkg)",
        ),
        (
            "hidden_from_all.vis",
            "from pkg/web use BI, Cam, Rieng, DacBiet\nfn main(): print(BI)\n",
            "pub(pkg)",
        ),
    ];
    for (ten, src, can) in cam {
        ghi(&app.join(ten), src);
        let (c, o, e) = chay(&app, &["check", ten]);
        let all = format!("{o}\n{e}");
        assert_ne!(c, 0, "{ten} phải bị chặn: {all}");
        assert!(all.contains("VS0301"), "{ten} thiếu VS0301: {all}");
        assert!(all.contains(can), "{ten} thiếu `{can}`: {all}");
    }

    // `vis test` và `vis bench` vẫn tuyệt đối ẩn `pub(pkg)` xuyên gói.
    ghi(
        &app.join("t_bad.vis"),
        "from pkg/web use noi_bo_goc\ntest fn thu():\n    assert noi_bo_goc() == 101\n",
    );
    let (c, o, e) = chay(&app, &["test", "--no-strict-caps", "--interp", "t_bad.vis"]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "vis test phải chặn: {all}");
    assert!(all.contains("VS0301") && all.contains("pub(pkg)"), "{all}");
    ghi(
        &app.join("b_bad.vis"),
        "use pkg/web\nbench fn thu():\n    assert web.noi_bo_goc() == 101\n",
    );
    let (c, o, e) = chay(
        &app,
        &[
            "bench",
            "--no-strict-caps",
            "--interp",
            "--iters",
            "1",
            "--samples",
            "1",
            "--warmup",
            "0",
            "b_bad.vis",
        ],
    );
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "vis bench phải chặn: {all}");
    assert!(all.contains("VS0301") && all.contains("pub(pkg)"), "{all}");
    let _ = std::fs::remove_dir_all(&d);
}

/// ADR-033 §5.2 — thành viên workspace khác: `use ../other_member/...` ⇒ `VS0701`; `pub(pkg)`
/// của member kia ẩn qua `pkg/...`; cùng member `pub(pkg)` xanh.
#[test]
fn st880d_bien_workspace_va_pub_pkg_thanh_vien() {
    let d = tam("ws");
    ghi(
        &d.join("vis.toml"),
        "[workspace]\nmembers = [\"app\", \"other\"]\n",
    );
    ghi(
        &d.join("other/vis.toml"),
        "[package]\nname = \"other\"\nversion = \"0.1.0\"\nentry = \"lib.vis\"\n",
    );
    ghi(
        &d.join("other/lib.vis"),
        "pub fn so() -> int:\n    42\npub(pkg) fn bi() -> int:\n    7\n",
    );
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"main.vis\"\n\n[dependencies]\nother = { path = \"../other\" }\n",
    );
    ghi(&app.join("util.vis"), "pub(pkg) fn noi() -> int:\n    7\n");
    ghi(
        &app.join("main.vis"),
        "use ../other/lib\nfn main():\n    print(1)\n",
    );
    ghi(
        &app.join("bad_pkg.vis"),
        "use pkg/other as o\nfn main():\n    print(o.bi())\n",
    );
    ghi(
        &app.join("bad_from.vis"),
        "from pkg/other use bi\nfn main():\n    print(bi())\n",
    );
    ghi(
        &app.join("ok_member.vis"),
        "use ./util as u\nuse pkg/other as o\nfn main():\n    print(u.noi() + o.so())\n",
    );
    ghi(
        &app.join("tests/t.vis"),
        "from ../util use noi\ntest fn cung_thanh_vien():\n    assert noi() == 7\n",
    );
    let (c, _o, e) = chay(&d, &["sync"]);
    assert_eq!(c, 0, "sync ws: {e}");

    let (c, o, e) = chay(&app, &["check", "main.vis"]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "thoát biên member phải chặn: {all}");
    assert!(all.contains("VS0701"), "{all}");

    for ten in ["bad_pkg.vis", "bad_from.vis"] {
        let (c, o, e) = chay(&app, &["check", ten]);
        let all = format!("{o}\n{e}");
        assert_ne!(c, 0, "{ten}: {all}");
        assert!(
            all.contains("VS0301") && all.contains("pub(pkg)"),
            "{ten}: {all}"
        );
    }

    let (ci, oi, ei) = chay(
        &app,
        &[
            "run",
            "--interp",
            "--no-cache",
            "--no-strict-caps",
            "ok_member.vis",
        ],
    );
    assert_eq!(ci, 0, "interp ok_member: {oi}\n{ei}");
    let (cv, ov, ev) = chay(
        &app,
        &["run", "--no-cache", "--no-strict-caps", "ok_member.vis"],
    );
    assert_eq!(cv, 0, "vm ok_member: {ov}\n{ev}");
    assert_eq!(oi.trim(), "49");
    assert_eq!(oi, ov);

    let (c, o, e) = chay(
        &app,
        &["test", "--no-strict-caps", "--interp", "tests/t.vis"],
    );
    assert_eq!(c, 0, "test member: {o}\n{e}");
    assert!(o.contains("ok 1 - cung_thanh_vien"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}
