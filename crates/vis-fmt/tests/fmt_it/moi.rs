// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-77 (VD-108)** — `vis fmt` cho cú pháp mới (vòng 11): `cap[...]`, `async`/`spawn`/`await`,
//! `chan`, `use pkg.*`, `derives`/`trait`/`impl`. Mỗi mẫu kiểm **snapshot** + **idempotent**, và
//! một test **lossless token** trên fixture mới. `.vish` (chế độ lệnh) do
//! `crates/vis-cli/tests/fmt_moi.rs` kiểm qua binary (CmdCST không phát INDENT/DEDENT).

use std::path::{Path, PathBuf};
use vis_fmt::format;
use vis_syntax::{lex, Kind, Mode};

fn fmt_ok(src: &str) -> String {
    format(src).unwrap_or_else(|e| panic!("phải format được:\n{src}\n— lỗi: {e:?}"))
}

fn kiem(src: &str, muon: &str) {
    let ra = fmt_ok(src);
    assert_eq!(ra, muon, "snapshot lệch");
    assert_eq!(fmt_ok(&ra), ra, "phải idempotent");
}

#[test]
fn cap_nhieu_tham_so() {
    kiem(
        "use std/fs\nfn main(d: cap[Dir] @ p\"./x\", n: cap[Net] @ \"localhost\", f: cap[File] @ p\"a.txt\"):\n  print(fs.exists(\"a\"))\n",
        "use std/fs\nfn main(d: cap[Dir] @ p\"./x\", n: cap[Net] @ \"localhost\", f: cap[File] @ p\"a.txt\"):\n    print(fs.exists(\"a\"))\n",
    );
}

#[test]
fn cap_co_write_va_comment() {
    kiem(
        "fn main(d: cap[Dir] @ p\"./x\" (write)):  # thư mục ghi\n  print(1)\n",
        "fn main(d: cap[Dir] @ p\"./x\" (write)):  # thư mục ghi\n    print(1)\n",
    );
}

#[test]
fn cap_net_host() {
    kiem(
        "fn main(n: cap[Net] @ \"example.test\"):\n  print(1)\n",
        "fn main(n: cap[Net] @ \"example.test\"):\n    print(1)\n",
    );
}

#[test]
fn async_spawn_await() {
    kiem(
        "async fn f(x: int) -> int:\n  return x\nfn main():\n  let t = spawn f(1)\n  print(await t)\n",
        "async fn f(x: int) -> int:\n    return x\nfn main():\n    let t = spawn f(1)\n    print(await t)\n",
    );
}

#[test]
fn spawn_phuong_thuc_async() {
    // **ST-302b**: `spawn obj.m(args)` — receiver + lời gọi phương thức giữ nguyên hình dạng.
    kiem(
        "type P:\n  x: int\nimpl P:\n  async fn lay(self) -> int:\n    self.x\nfn main():\n  let p: P = {x: 1}\n  let t = spawn p.lay()\n  print(await t)\n",
        "type P:\n    x: int\nimpl P:\n    async fn lay(self) -> int:\n        self.x\nfn main():\n    let p: P = {x: 1}\n    let t = spawn p.lay()\n    print(await t)\n",
    );
}

#[test]
fn async_va_impl_cung_tep() {
    // Cú pháp hiện tại: `async` chỉ trên `fn` cấp tệp (không lồng trong `impl` — nợ ST-60 §5);
    // mẫu này kiểm `async fn` + `impl` cùng tệp và thân `impl` được thụt đúng.
    kiem(
        "type P:\n  x: int\nasync fn f() -> int:\n  1\nimpl P:\n  fn mo(self) -> int:\n    self.x\n",
        "type P:\n    x: int\nasync fn f() -> int:\n    1\nimpl P:\n    fn mo(self) -> int:\n        self.x\n",
    );
}

#[test]
fn chan_co_comment() {
    kiem(
        "fn main():\n  let c = chan[int](1)  # kênh\n  c.send(1)\n  print(c.recv())\n  c.close()\n",
        "fn main():\n    let c = chan[int](1)  # kênh\n    c.send(1)\n    print(c.recv())\n    c.close()\n",
    );
}

#[test]
fn use_pkg_canh_std() {
    kiem(
        "use std/fs\nuse pkg/math/mod\nfn main():\n  print(math.add(1, 2))\n",
        "use std/fs\nuse pkg/math/mod\nfn main():\n    print(math.add(1, 2))\n",
    );
}

#[test]
fn derives_trait_impl() {
    kiem(
        "type P derives Show, Eq:\n  x: int\ntrait A:\n  fn mo(self) -> int\ntrait B: A:\n  fn hai(self) -> int\nimpl B for P:\n  fn hai(self) -> int:\n    self.x + 1\n",
        "type P derives Show, Eq:\n    x: int\ntrait A:\n    fn mo(self) -> int\ntrait B: A:\n    fn hai(self) -> int\nimpl B for P:\n    fn hai(self) -> int:\n        self.x + 1\n",
    );
}

/// **Lossless token**: trên mọi fixture mới hợp lệ, `fmt` không đổi token (kind + text).
#[test]
fn lossless_token_fixture_moi() {
    let goc = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test/sem");
    let mut so = 0usize;
    for nhom in ["cap", "async", "kenh", "trait"] {
        let d = goc.join(nhom);
        let Ok(ds) = std::fs::read_dir(&d) else {
            continue;
        };
        let mut files: Vec<PathBuf> = ds
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().map(|x| x == "vis").unwrap_or(false))
            .collect();
        files.sort();
        for p in files {
            // Bỏ ca âm cố ý (có sibling `.err`).
            if p.with_extension("err").exists() {
                continue;
            }
            let src = std::fs::read_to_string(&p).expect("đọc fixture");
            let ra = match format(&src) {
                Ok(v) => v,
                Err(e) => panic!("{}: không format được: {e:?}", p.display()),
            };
            let a = lex(&src, Mode::Script);
            let b = lex(&ra, Mode::Script);
            let ta: Vec<(Kind, &str)> =
                a.tokens.iter().map(|t| (t.kind, t.text.as_str())).collect();
            let tb: Vec<(Kind, &str)> =
                b.tokens.iter().map(|t| (t.kind, t.text.as_str())).collect();
            assert_eq!(ta, tb, "{}: token đổi sau fmt", p.display());
            assert_eq!(
                format(&ra).expect("format lại"),
                ra,
                "{}: không idempotent",
                p.display()
            );
            so += 1;
        }
    }
    assert!(
        so >= 30,
        "phải kiểm ≥30 tệp fixture mới (đo được 35), thật {so}"
    );
    let _ = Path::new("");
}

#[test]
fn none_thanh_none_hoa() {
    // **R2 (VD-178)**: từ khoá `none` đã bỏ — `vis fmt` sửa thành `None` (kèm `VS0203` lúc kiểm).
    kiem(
        "fn main():\n  let x: int? = none\n  print(x)\n",
        "fn main():\n    let x: int? = None\n    print(x)\n",
    );
}

#[test]
fn some_ok_err_ngoai_pattern_giu_nguyen_ten() {
    // **ST-783**: `fn some` / `h.ok()` là tên hợp lệ — fmt chỉ viết hoa trong **pattern** (VD-212).
    kiem(
        "fn some(x: int) -> int:\n  x + 1\n\nfn main():\n  print(some(1))\n",
        "fn some(x: int) -> int:\n    x + 1\n\nfn main():\n    print(some(1))\n",
    );
    // Trong pattern vẫn sửa `some(` → `Some(` như VD-212.
    kiem(
        "fn main():\n  let o: int? = Some(1)\n  match o:\n    some(v):\n      print(v)\n    None:\n      print(0)\n",
        "fn main():\n    let o: int? = Some(1)\n    match o:\n        Some(v):\n            print(v)\n        None:\n            print(0)\n",
    );
}

#[test]
fn none_trong_pattern_thanh_none_hoa() {
    kiem(
        "fn main():\n  let x: int? = None\n  match x:\n    some(v):\n      print(v)\n    none:\n      print(0)\n",
        "fn main():\n    let x: int? = None\n    match x:\n        Some(v):\n            print(v)\n        None:\n            print(0)\n",
    );
}

// ---------------------------------------------------------------------------
// **ST-868b (VD-894)** — định dạng idempotent Module v2: 3 dạng `use` + `from ... use` + `as`.
// ---------------------------------------------------------------------------

#[test]
fn use_danh_sach_phang_as_va_tuong_doi() {
    kiem(
        "use std/fs, std/str as s, ./math, ../lib/auth as a\nfn main():\n  print(1)\n",
        "use std/fs, std/str as s, ./math, ../lib/auth as a\nfn main():\n    print(1)\n",
    );
}

#[test]
fn use_nhom_colon_mot_dong() {
    kiem(
        "use std: bytes, crypto as c, env, fs, http, io\nuse ./lib: db as database, i18n, headers, util\nuse ../lib: auth, cfg\nfn main():\n  print(1)\n",
        "use std: bytes, crypto as c, env, fs, http, io\nuse ./lib: db as database, i18n, headers, util\nuse ../lib: auth, cfg\nfn main():\n    print(1)\n",
    );
}

#[test]
fn use_nhom_khoi_thut_le_va_comment() {
    kiem(
        "use ./lib:\n  db as database, i18n\n  headers, util\nuse std:\n    bytes, crypto as c, env  # c\n    fs, http, io\nfn main():\n  print(1)\n",
        "use ./lib:\n    db as database, i18n\n    headers, util\nuse std:\n    bytes, crypto as c, env  # c\n    fs, http, io\nfn main():\n    print(1)\n",
    );
}

#[test]
fn from_use_phang_va_khoi_indent() {
    kiem(
        "from std/math use sin, cos, sqrt, PI\nfrom ./math use abc, Vector, PI as MATH_PI\nfrom ../lib/shapes use:\n  Point, Shape\n  Area, area\nfn main():\n  print(1)\n",
        "from std/math use sin, cos, sqrt, PI\nfrom ./math use abc, Vector, PI as MATH_PI\nfrom ../lib/shapes use:\n    Point, Shape\n    Area, area\nfn main():\n    print(1)\n",
    );
}

#[test]
fn use_from_cam_ngoac_va_wildcard() {
    for src in [
        "from ./m use {a}\n",
        "use std.{a, b}\n",
        "use std.*\n",
        "from ./m use *\n",
        "use std:\n",
    ] {
        assert!(format(src).is_err(), "phải từ chối cú pháp cấm: {src:?}");
    }
}

#[test]
fn normalize_space_from_use_as_colon() {
    let src = "use std:  fs , math\nfrom  ./m use  a  as  b\nfn main():\n    print(1)\n";
    let opts = vis_fmt::FmtOptions {
        normalize_space: true,
        ..Default::default()
    };
    let ra = vis_fmt::format_mode_opts(src, Mode::Script, opts).expect("format");
    assert!(ra.contains("use std: fs, math"), "colon normalize: {ra:?}");
    assert!(
        ra.contains("from ./m use a as b"),
        "from/as normalize: {ra:?}"
    );
    let lan2 = vis_fmt::format_mode_opts(&ra, Mode::Script, opts).expect("format lại");
    assert_eq!(lan2, ra, "phải idempotent");
}

// ---------------------------------------------------------------------------
// **ST-879/ST-880d** — `--normalize-use`: chuẩn hoá/gom `use`/`from`/`pub use`/`pub from`/
// `pub(pkg) use`/`pub(pkg) from`; `pub(pkg)` chuẩn hoá khoảng trắng.
// ---------------------------------------------------------------------------

fn fmt_use(src: &str) -> String {
    let opts = vis_fmt::FmtOptions {
        normalize_use: true,
        ..Default::default()
    };
    vis_fmt::format_mode_opts(src, Mode::Script, opts).expect("format normalize-use")
}

#[test]
fn normalize_use_gom_theo_tien_to_va_sap_muc() {
    let src = "\
use std/str as s
use std/io
use std/fs
pub use ./router
pub use ./middleware as mw
pub(pkg) use ./router
pub(pkg) use ./middleware as mw
pub(pkg) use ./a/x
pub(pkg) use ./a/y
use ./lib/util
use ./lib/db
from ./m use c as cc
from ./m use b, a
pub from ./http use Response
pub from ./http use Request
pub(pkg) from ./http use Response
pub(pkg) from ./http use Request
pub(pkg) use ./c/x
pub(pkg) use ./c/y
fn main():
  print(1)
";
    let muon = "\
use std: fs, io, str as s
pub use ./router
pub use ./middleware as mw
pub(pkg) use ./router
pub(pkg) use ./middleware as mw
pub(pkg) use ./a: x, y
use ./lib: db, util
from ./m use a, b, c as cc
pub from ./http use Request, Response
pub(pkg) from ./http use Request, Response
pub(pkg) use ./c: x, y
fn main():
    print(1)
";
    let ra = fmt_use(src);
    assert_eq!(ra, muon, "snapshot normalize-use");
    assert_eq!(fmt_use(&ra), ra, "phải idempotent");
}

#[test]
fn normalize_use_giu_chu_thich_va_dong_trong_lam_ranh_gioi() {
    let src = "\
use std/io
use std/fs  # giữ chú thích
use std/time

use std/str
use std/env
";
    let muon = "\
use std/io
use std/fs  # giữ chú thích
use std/time

use std: env, str
";
    let ra = fmt_use(src);
    assert_eq!(ra, muon, "chú thích/dòng trống là rào gom");
    assert_eq!(fmt_use(&ra), ra);
}

#[test]
fn normalize_use_chuan_hoa_don_le_va_danh_sach_phang() {
    // Một mục cùng tiền tố ⇒ dạng đường đầy đủ; một mục alias cũng vậy.
    assert_eq!(fmt_use("use std: fs\n"), "use std/fs\n");
    assert_eq!(fmt_use("use std: io as i\n"), "use std/io as i\n");
    // Danh sách phẳng khác tiền tố: sắp theo đường đầy đủ, không bịa nhóm.
    assert_eq!(
        fmt_use("use std/fs, pkg/foo/a, ./x\n"),
        "use ./x, pkg/foo/a, std/fs\n"
    );
    // Khối `from ... use:` nhiều dòng gom về một dòng đã sắp.
    assert_eq!(
        fmt_use("from ./m use:\n    b, a\n    c as cc\n"),
        "from ./m use a, b, c as cc\n"
    );
}

#[test]
fn normalize_use_khong_dung_pub_test_use_bi_parser_tu_choi() {
    // `pub(test) use`/`from` bị parser từ chối ⇒ fmt báo lỗi, không sửa.
    assert!(vis_fmt::format("pub(test) use ./a\n").is_err());
    assert!(vis_fmt::format("pub(test) from ./a use x\n").is_err());
}

#[test]
fn pub_pkg_duoc_dinh_dang_va_chuan_hoa_khoang() {
    let src = "\
pub ( pkg ) fn f() -> int:
  return 1
pub(pkg) const X: int = 2
pub(pkg) type T:
  y: int
pub(pkg) enum E:
  A
  B
pub(pkg) trait H:
  fn h(self) -> int
pub ( pkg ) use ./a
pub ( pkg ) from ./b use x
";
    let muon = "\
pub(pkg) fn f() -> int:
    return 1
pub(pkg) const X: int = 2
pub(pkg) type T:
    y: int
pub(pkg) enum E:
    A
    B
pub(pkg) trait H:
    fn h(self) -> int
pub(pkg) use ./a
pub(pkg) from ./b use x
";
    assert_eq!(fmt_ok(src), muon, "fmt mặc định chuẩn hoá pub(pkg)");
    let opts = vis_fmt::FmtOptions {
        normalize_space: true,
        normalize_use: true,
        ..Default::default()
    };
    let ra = vis_fmt::format_mode_opts(src, Mode::Script, opts).expect("format");
    assert_eq!(
        ra, muon,
        "normalize-space/normalize-use thu `pub ( pkg )` về `pub(pkg)`"
    );
    let lan2 = vis_fmt::format_mode_opts(&ra, Mode::Script, opts).expect("format lại");
    assert_eq!(lan2, ra, "idempotent");
    // `pub(test)` đã bỏ: parser từ chối ⇒ fmt báo lỗi.
    assert!(vis_fmt::format("pub(test) fn f() -> int:\n    1\n").is_err());
}

#[test]
fn pub_use_pub_from_va_duong_dan_slash_idempotent() {
    let src = "pub use ./router\npub use ./middleware as mw\npub from ./http use Request, Response, Status as HttpStatus\nuse pkg/web: router, auth\nuse ./lib:\n    db as database, util\nfn main():\n    print(1)\n";
    let ra = vis_fmt::format(src).expect("format facade");
    assert_eq!(ra, src, "idempotent");
    let lan2 = vis_fmt::format(&ra).expect("format lại");
    assert_eq!(lan2, ra);
    for old in [
        "use std.fs\n",
        "use pkg.web.router\n",
        "from std.math use sin\n",
        "use std.fs, std.str as s\n",
    ] {
        let e = vis_fmt::format(old).expect_err("phải từ chối dấu chấm cũ");
        assert_eq!(e.code, "VS0201", "{old}: {e:?}");
        assert!(e.message.contains("dùng dấu `/`"), "{old}: {e:?}");
    }
}
