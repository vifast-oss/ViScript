// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-25 — **module đa tệp**: `use ./util`, cấm vòng, `pub`, chẩn đoán đúng tên tệp, hash closure.
//!
//! Chạy **qua binary** `vis` (đỏ trước theo D2-05). Fixture: `test/modules/**`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn goc() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../")
}

fn tep(rel: &str) -> String {
    goc()
        .join("test/modules")
        .join(rel)
        .to_string_lossy()
        .to_string()
}

struct Kq {
    code: i32,
    out: String,
    err: String,
}

fn chay(args: &[&str], extra_env: &[(&str, &str)]) -> Kq {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(args);
    for (k, v) in extra_env {
        c.env(k, v);
    }
    let o = c.output().expect("chạy được `vis`");
    Kq {
        code: o.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&o.stdout).to_string(),
        err: String::from_utf8_lossy(&o.stderr).to_string(),
    }
}

fn run(rel: &str) -> Kq {
    let p = tep(rel);
    chay(&["run", "--no-strict-caps", &p], &[])
}

#[test]
fn co_ban_pub_fn_va_pub_type() {
    let k = run("co-ban/main.vis");
    assert_eq!(k.code, 0, "stderr: {}", k.err);
    assert_eq!(k.out, "3\n");
}

#[test]
fn hai_tang_noi_dung_dung() {
    let k = run("hai-tang/main.vis");
    assert_eq!(k.code, 0, "stderr: {}", k.err);
    assert_eq!(k.out, "2\n");
}

#[test]
fn vm_va_interp_cung_ket_qua() {
    let p = tep("co-ban/main.vis");
    let a = chay(&["run", "--no-strict-caps", "--interp", &p], &[]);
    // **ST-1011**: thư mục cache tạm riêng theo pid thay đường dẫn `/tmp/...` cứng
    // (đúng dấu phân cách và không đua giữa các lần chạy song song trên Windows).
    let cache = std::env::temp_dir().join(format!("vis-mod-cache-vm-{}", std::process::id()));
    let cache_s = cache.to_string_lossy().to_string();
    let b = chay(
        &["run", "--no-strict-caps", &p],
        &[("XDG_CACHE_HOME", &cache_s)],
    );
    let _ = std::fs::remove_dir_all(&cache);
    assert_eq!(a.out, b.out);
    assert_eq!(a.code, b.code);
}

#[test]
fn thieu_tep_la_vs0701() {
    let k = run("thieu/main.vis");
    assert_eq!(k.code, 2);
    assert!(k.err.contains("VS0701"), "stderr: {}", k.err);
    assert!(
        k.err.contains("main.vis:2:5"),
        "phải nêu đúng vị trí: {}",
        k.err
    );
}

#[test]
fn std_fs_bao_st27() {
    // **SỬA KÈM LÝ DO (ST-33/VD-515)**: `std.fs` và `std.io` **đã có** (qua `Host`) ⇒ fixture
    // `std/main.vis` và `use std/io` nay hợp lệ, chương trình chạy được (exit 0).
    let k = run("std/main.vis");
    assert_eq!(k.code, 0, "stderr: {}", k.err);
    let d = std::env::temp_dir().join(format!("vis-std-io-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&d);
    let p = d.join("io.vis");
    std::fs::write(
        &p,
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nuse std/io\nprint(1)\n",
    )
    .expect("ghi");
    let k2 = chay(&["run", "--no-strict-caps", p.to_str().unwrap()], &[]);
    assert_eq!(k2.code, 0, "stderr: {}", k2.err);
    let _ = std::fs::remove_dir_all(&d);
}

// **SỬA KÈM LÝ DO (ST-71, VD-101 (5))**: `use pkg.*` **không còn hoãn** — đây là hành vi đổi có
// chủ đích. Không có `vis.lock`/gói ⇒ `VS0706` (R9: tách khỏi `VS0701`) nêu tên gói + gợi ý
// `vis pkg add`. Ca cũ khoá thông điệp "hoãn/VS2" nên cập nhật kỳ vọng; **không** xoá ca.
#[test]
fn pkg_chua_cai_bao_vs0706() {
    let k = run("pkg/main.vis");
    assert_eq!(k.code, 2);
    assert!(k.err.contains("VS0706"), "stderr: {}", k.err);
    assert!(k.err.contains("phụ thuộc `http`"), "stderr: {}", k.err);
    assert!(k.err.contains("vis add http"), "stderr: {}", k.err);
}

#[test]
fn use_trung_hai_duong_dan_la_vs0703() {
    let k = run("trung/main.vis");
    assert_eq!(k.code, 2);
    assert!(k.err.contains("VS0703"), "stderr: {}", k.err);
}

#[test]
fn vong_hai_tep_la_vs0702() {
    let k = run("vong-2/main.vis");
    assert_eq!(k.code, 2);
    assert!(k.err.contains("VS0702"), "stderr: {}", k.err);
}

#[test]
fn vong_ba_tep_la_vs0702() {
    let k = run("vong-3/main.vis");
    assert_eq!(k.code, 2);
    assert!(k.err.contains("VS0702"), "stderr: {}", k.err);
    assert!(k.err.contains("c.vis"), "phải nêu tệp đóng vòng: {}", k.err);
}

#[test]
fn loi_trong_tep_phu_bao_dung_ten_tep() {
    let k = run("loi-phu/main.vis");
    assert_eq!(k.code, 2);
    assert!(
        k.err.contains("util.vis:3:18"),
        "chẩn đoán phải trỏ tệp phụ + dòng:cột thật: {}",
        k.err
    );
    assert!(k.err.contains("VS0412"), "stderr: {}", k.err);
}

#[test]
fn khong_pub_thi_khong_thay() {
    let k = run("khong-pub/main.vis");
    assert_eq!(k.code, 2);
    assert!(k.err.contains("VS0301"), "stderr: {}", k.err);
    assert!(k.err.contains("bi_mat"), "phải nêu tên: {}", k.err);
    assert!(k.err.contains("util.vis"), "phải nêu module: {}", k.err);
}

#[test]
fn check_bao_dung_tep_va_dong_cot() {
    let p = tep("loi-phu/main.vis");
    let k = chay(&["check", &p], &[]);
    assert_eq!(k.code, 1, "stderr: {}", k.err);
    assert!(k.out.contains("not ok 1"), "TAP: {}", k.out);
    assert!(
        k.out.contains("util.vis:3:18"),
        "TAP phải nêu tệp phụ: {}",
        k.out
    );
}

#[test]
fn dump_deps_in_cay() {
    let p = tep("hai-tang/main.vis");
    let k = chay(&["run", "--no-strict-caps", "--dump-deps", &p], &[]);
    assert_eq!(k.code, 0, "stderr: {}", k.err);
    assert!(k.err.contains("main.vis -> a.vis"), "cây: {}", k.err);
    assert!(k.err.contains("a.vis -> b.vis"), "cây: {}", k.err);
}

#[test]
fn tep_chinh_khong_ton_tai() {
    let k = chay(
        &["run", "--no-strict-caps", "/tmp/khong-co-tep-nay.vis"],
        &[],
    );
    assert_eq!(k.code, 2);
    assert!(
        k.err.contains("không phải tệp") || k.err.contains("không đọc được"),
        "stderr: {}",
        k.err
    );
}

/// ST-25 mục 4: sửa **tệp phụ thuộc** ⇒ khoá cache **đổi** (chạy lại phải biên dịch lại, không trúng).
#[test]
fn cache_doi_khi_sua_phu_thuoc() {
    let tmp = std::env::temp_dir().join(format!("vis-mod-cache-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::create_dir_all(&tmp);
    let main = tmp.join("main.vis");
    let util = tmp.join("util.vis");
    std::fs::write(&main, "use ./util\nprint(util.g())\n").expect("ghi main");
    std::fs::write(&util, "pub fn g() -> int:\n    10\n").expect("ghi util");
    let cache = tmp.join("cache");
    let env = [("XDG_CACHE_HOME", cache.to_str().unwrap())];
    let m = main.to_string_lossy().to_string();
    let a1 = chay(&["run", "--no-strict-caps", &m], &env);
    assert_eq!(a1.out, "10\n", "stderr: {}", a1.err);
    // Lần 2 **trúng** cache (vẫn 10).
    let a2 = chay(&["run", "--no-strict-caps", &m], &env);
    assert_eq!(a2.out, "10\n");
    // Sửa phụ thuộc ⇒ khoá đổi ⇒ phải thấy 11.
    std::fs::write(&util, "pub fn g() -> int:\n    11\n").expect("sửa util");
    let a3 = chay(&["run", "--no-strict-caps", &m], &env);
    assert_eq!(
        a3.out, "11\n",
        "hash closure không gồm phụ thuộc? stderr: {}",
        a3.err
    );
    // Đếm tệp `.vbc`: phải có **2** (khoá cũ + khoá mới) ⇒ chứng minh khoá đổi.
    let mut n = 0;
    fn dem(p: &Path, n: &mut usize) {
        if let Ok(ds) = std::fs::read_dir(p) {
            for e in ds.flatten() {
                let q = e.path();
                if q.is_dir() {
                    dem(&q, n);
                } else if q.extension().map(|x| x == "vbc").unwrap_or(false) {
                    *n += 1;
                }
            }
        }
    }
    dem(&cache, &mut n);
    assert_eq!(
        n, 2,
        "phải có 2 khoá cache (trước/sau khi sửa phụ thuộc), thật {n}"
    );
    let _ = std::fs::remove_dir_all(&tmp);
}

/// Cache **không** được làm sai kết quả khi bytecode trên đĩa bị hỏng (luôn qua `load_verified`).
#[test]
fn cache_hong_thi_bien_dich_lai() {
    let tmp = std::env::temp_dir().join(format!("vis-mod-hong-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::create_dir_all(&tmp);
    let main = tmp.join("main.vis");
    std::fs::write(&main, "print(1 + 1)\n").expect("ghi");
    let cache = tmp.join("cache");
    let env = [("XDG_CACHE_HOME", cache.to_str().unwrap())];
    let m = main.to_string_lossy().to_string();
    assert_eq!(chay(&["run", "--no-strict-caps", &m], &env).out, "2\n");
    // Phá mọi tệp `.vbc`.
    fn pha(p: &Path) {
        if let Ok(ds) = std::fs::read_dir(p) {
            for e in ds.flatten() {
                let q = e.path();
                if q.is_dir() {
                    pha(&q);
                } else if q.extension().map(|x| x == "vbc").unwrap_or(false) {
                    let _ = std::fs::write(&q, b"VBC1 rac");
                }
            }
        }
    }
    pha(&cache);
    let k = chay(&["run", "--no-strict-caps", &m], &env);
    assert_eq!(k.code, 0, "phải biên dịch lại rồi chạy: {}", k.err);
    assert_eq!(k.out, "2\n");
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn mo_coi_trait_module_va_kieu_noi_tep() {
    // **ST-57 (VD-98)**: trait ở module `pub`, kiểu **nội tệp**, `impl` ở main ⇒ **hợp lệ**
    // (mồ côi chỉ khi **cả** trait lẫn kiểu đều ngoài tệp).
    let k = run("mo-coi/main.vis");
    assert_eq!(k.code, 0, "stderr: {}", k.err);
    assert_eq!(k.out, "3\n");
}

#[test]
fn mo_coi_that_bao_vs0403() {
    // Trait `a.vis` + kiểu `b.vis` đều **nhập** ⇒ mồ côi **thật** ⇒ `VS0403` + thông điệp riêng.
    let k = run("mo-coi-that/main.vis");
    assert_eq!(k.code, 2, "stderr: {}", k.err);
    assert!(k.err.contains("VS0403"), "stderr: {}", k.err);
    assert!(
        k.err.contains("mồ côi"),
        "phải nêu rõ **mồ côi**: {}",
        k.err
    );
}

/// **ST-367a (VD-396, nợ #99)** — trap runtime trong module phải báo **đúng tệp** ở cả hai góc đã
/// đo đỏ: (1) hai module trùng byte-span (ST-353a: VM `main.vis:4:5`, interp `util.vis:3:5`),
/// (2) tệp chính đủ dài che byte-span trap (ST-362a: VM `main.vis:1:23`, interp `util.vis:1:23`).
/// Trước fix, bytecode `Span` chỉ có `{start,end}` ⇒ VM gán `file=0` ⇒ heuristic `vi_tri_runtime`
/// bỏ cuộc. Sau fix `file_id` đi cùng span ⇒ VM và interp phải cùng tên tệp.
#[test]
fn vm_trap_module_trung_byte_span_bao_dung_tep() {
    const MAIN_HAI: &str =
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nuse ./util\nuse ./khac\nprint(util.snap())\n";
    const UTIL_HAI: &str =
        "# SPDX-License-Identifier: MIT OR Apache-2.0\npub fn snap() -> int:\n    5 % 0\n";
    const KHAC_HAI: &str = "# SPDX-License-Identifier: MIT OR Apache-2.0\npub fn khac() -> int:\n    # du 40+ byte de che cung khoang byte voi util.vis\n    let x: int = 123456789\n    x + 1\n";
    const MAIN_COVER: &str = "# SPDX-License-Identifier: MIT OR Apache-2.0\n# day comment de main.vis du dai che khoang byte cua trap trong util.vis\n# 0123456789 0123456789 0123456789 0123456789 0123456789\nuse ./util\nprint(util.snap())\n";
    const UTIL_COVER: &str = "pub fn snap() -> int: 5 % 0\n";

    fn mot_case(ten: &str, files: &[(&str, &str)], mong: &str) {
        let d = std::env::temp_dir().join(format!("vis-st367a-{ten}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("tạo thư mục ca");
        for (name, text) in files {
            std::fs::write(d.join(name), text).expect("ghi fixture");
        }
        let main = d.join("main.vis").to_string_lossy().to_string();
        let vm = chay(&["run", "--no-strict-caps", "--no-cache", &main], &[]);
        let ip = chay(&["run", "--no-strict-caps", "--interp", &main], &[]);
        assert_eq!(vm.code, 101, "{ten}: VM phải trap VS0502 — {}", vm.err);
        assert_eq!(ip.code, 101, "{ten}: interp phải trap VS0502 — {}", ip.err);
        assert!(
            vm.err.contains(mong) && !vm.err.contains("main.vis:"),
            "{ten}: VM phải báo `{mong}`, thật: {}",
            vm.err
        );
        assert!(
            ip.err.contains(mong),
            "{ten}: interp phải báo `{mong}`, thật: {}",
            ip.err
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    mot_case(
        "hai-module",
        &[
            ("main.vis", MAIN_HAI),
            ("util.vis", UTIL_HAI),
            ("khac.vis", KHAC_HAI),
        ],
        "util.vis:3:5",
    );
    mot_case(
        "covered",
        &[("main.vis", MAIN_COVER), ("util.vis", UTIL_COVER)],
        "util.vis:1:23",
    );
}

// ---------------------------------------------------------------------------
// ST-868 (VD-894) — Hệ thống Module v2
// ---------------------------------------------------------------------------

fn thu_muc_v2(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-m2-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm v2");
    d
}

fn viet_v2(d: &Path, rel: &str, text: &str) -> PathBuf {
    let p = d.join(rel);
    if let Some(par) = p.parent() {
        let _ = std::fs::create_dir_all(par);
    }
    std::fs::write(&p, text).expect("ghi tệp v2");
    p
}

fn chay_v2(p: &Path, interp: bool, no_cache: bool) -> Kq {
    let s = p.to_string_lossy().to_string();
    let mut args = vec!["run", "--no-strict-caps"];
    if interp {
        args.push("--interp");
    }
    if no_cache {
        args.push("--no-cache");
    }
    args.push(&s);
    chay(&args, &[])
}

#[test]
fn module_v2_namespace_mac_dinh_va_bare_call_bi_chan() {
    let d = thu_muc_v2("ns");
    viet_v2(
        &d,
        "math.vis",
        "pub fn abc(x: int) -> int:\n    x + 1\npub const PI: float = 3.14\npub type Vector:\n    x: int\n    y: int\npub enum Shape:\n    Circle(r: int)\n    Empty\npub trait Area:\n    fn area(self) -> int\nimpl Area for Vector:\n    fn area(self) -> int:\n        self.x + self.y\n",
    );
    let main = viet_v2(
        &d,
        "main.vis",
        "use ./math\nfn main():\n    let v: math.Vector = math.Vector(x: 1, y: 2)\n    let s: math.Shape = math.Shape.Circle(r: 3)\n    print(math.abc(v.x))\n    print(math.PI)\n    print(v.area())\n    match s:\n        math.Shape.Circle(r): print(r)\n        math.Shape.Empty: print(0)\n    let d: dyn math.Area = v\n    print(d.area())\n",
    );
    let v = chay_v2(&main, false, true);
    let i = chay_v2(&main, true, true);
    assert_eq!(v.code, 0, "vm: {}\n{}", v.out, v.err);
    assert_eq!(i.code, 0, "interp: {}\n{}", i.out, i.err);
    assert_eq!(v.out, "2\n3.14\n3\n3\n3\n");
    assert_eq!(v.out, i.out);

    // Gọi trần khi chưa `from ./math use abc` ⇒ VS0301.
    let xau = viet_v2(&d, "bare.vis", "use ./math\nfn main():\n    print(abc())\n");
    let k = chay(&["check", xau.to_str().unwrap()], &[]);
    assert_ne!(k.code, 0);
    assert!(k.out.contains("VS0301"), "out={}\nerr={}", k.out, k.err);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn module_v2_from_use_nhom_as_va_vish() {
    let d = thu_muc_v2("group");
    viet_v2(
        &d,
        "lib/math.vis",
        "pub fn abc(x: int) -> int:\n    x + 1\npub const PI: float = 3.14\npub type Vector:\n    x: int\n    y: int\npub enum Shape:\n    Circle(r: int)\n    Empty\npub trait Area:\n    fn area(self) -> int\nimpl Area for Vector:\n    fn area(self) -> int:\n        self.x + self.y\n",
    );
    viet_v2(&d, "lib/db.vis", "pub fn connect() -> str:\n    \"db\"\n");
    let main = viet_v2(
        &d,
        "main.vis",
        "use ./lib/math as m, ./lib/db as d\nfrom ./lib/math use:\n    abc as my_abc, Vector, Shape, Area, PI as P\nfn main():\n    let v: Vector = Vector(x: 2, y: 3)\n    print(my_abc(v.x))\n    print(P)\n    print(d.connect())\n    print(m.abc(4))\n    let s: Shape = Shape.Circle(r: 9)\n    match s:\n        Shape.Circle(r): print(r)\n        Shape.Empty: print(0)\n    let dy: dyn Area = v\n    print(dy.area())\n",
    );
    let v = chay_v2(&main, false, true);
    let i = chay_v2(&main, true, true);
    assert_eq!(v.code, 0, "vm: {}\n{}", v.out, v.err);
    assert_eq!(i.code, 0, "interp: {}\n{}", i.out, i.err);
    assert_eq!(v.out, "3\n3.14\ndb\n5\n9\n5\n");
    assert_eq!(v.out, i.out);

    // Dạng nhóm `:` một dòng + khối INDENT + `from std` ở `.vish`.
    let vsh = viet_v2(
        &d,
        "run.vish",
        "use std:\n    fs, math\n    env\nuse ./lib:\n    db as database\nfrom std/math use sin as ss\nfrom ./lib/math use abc as inc\nprint(ss(0.0))\nprint(math.floor(2.9))\nprint(database.connect())\nprint(inc(1))\n",
    );
    let k = chay(
        &[
            "run",
            "--no-strict-caps",
            "--no-cache",
            vsh.to_str().unwrap(),
        ],
        &[],
    );
    assert_eq!(k.code, 0, "vish vm: {}\n{}", k.out, k.err);
    assert_eq!(k.out, "0\n2\ndb\n2\n");
    let ki = chay(
        &[
            "run",
            "--no-strict-caps",
            "--interp",
            "--no-cache",
            vsh.to_str().unwrap(),
        ],
        &[],
    );
    assert_eq!(ki.out, k.out);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn module_v2_co_lap_trung_ten_va_dyn_parity() {
    let d = thu_muc_v2("iso");
    let mau = |ten: &str, gt: &str, cfg: &str, st: &str, lim: &str| {
        format!(
            "fn helper() -> int:\n    {gt}\npub fn parse() -> int:\n    helper()\npub type Config:\n    x: int\nimpl Show for Config:\n    fn show(self) -> str:\n        \"{ten}.config\"\npub enum Status:\n    Ok\n    Bad\npub const LIMIT: int = {lim}\npub fn main():\n    print(\"{st} {cfg}\")\n"
        )
    };
    viet_v2(&d, "a.vis", &mau("A", "1", "", "SAI-MAIN-A", "10"));
    viet_v2(&d, "b.vis", &mau("B", "2", "", "SAI-MAIN-B", "20"));
    let main = viet_v2(
        &d,
        "main.vis",
        "use ./a\nuse ./b\nfn main():\n    let ca: a.Config = a.Config(x: 3)\n    let cb: b.Config = b.Config(x: 4)\n    let sa: a.Status = a.Status.Ok\n    let sb: b.Status = b.Status.Bad\n    print(a.parse())\n    print(b.parse())\n    let da: dyn Show = ca\n    let db: dyn Show = cb\n    print(da.show())\n    print(db.show())\n    print(ca.show())\n    print(cb.show())\n    print(ca)\n    print(cb)\n    print(a.LIMIT + b.LIMIT)\n    print(sa)\n    print(sb)\n",
    );
    let v = chay_v2(&main, false, true);
    let i = chay_v2(&main, true, true);
    assert_eq!(v.code, 0, "vm: {}\n{}", v.out, v.err);
    assert_eq!(i.code, 0, "interp: {}\n{}", i.out, i.err);
    assert_eq!(
        v.out,
        "1\n2\nA.config\nB.config\nA.config\nB.config\nConfig(x: 3)\nConfig(x: 4)\n30\nOk\nBad\n"
    );
    assert_eq!(v.out, i.out, "interp ≡ VM phải khớp 100%");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn module_v2_cha_va_thu_muc_co_dau_cham() {
    let d = thu_muc_v2("parent");
    viet_v2(&d, "a/auth.vis", "pub fn verify() -> str:\n    \"a\"\n");
    viet_v2(&d, "b/auth.vis", "pub fn verify() -> str:\n    \"b\"\n");
    viet_v2(&d, "v1.2/util.vis", "pub fn id() -> int:\n    7\n");
    let tests = viet_v2(
        &d,
        "tests/main.vis",
        "use ../a/auth as aa\nuse ../b/auth as bb\nuse ../v1.2/util\nfrom ../a/auth use verify as va\nfrom ../b/auth use verify as vb\nprint(aa.verify() + bb.verify() + va() + vb() + str(util.id()))\n",
    );
    let k = chay_v2(&tests, false, true);
    assert_eq!(k.code, 0, "{}\n{}", k.out, k.err);
    assert_eq!(k.out, "abab7\n");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn module_v2_am_tinh_ma_chan_doan() {
    let d = thu_muc_v2("neg");
    viet_v2(
        &d,
        "sub/a.vis",
        "pub fn x() -> int:\n    1\nfn rieng() -> int:\n    2\n",
    );
    viet_v2(&d, "sub/b.vis", "pub fn x() -> int:\n    3\n");
    viet_v2(&d, "m.vis", "pub fn abc() -> int:\n    1\n");
    let ca: &[(&str, &str, &str)] = &[
        ("w1", "use std.*\nfn main(): print(1)\n", "VS0201"),
        ("w2", "use ./m/*\nfn main(): print(1)\n", "VS0201"),
        ("w3", "from ./m use *\nfn main(): print(1)\n", "VS0201"),
        ("w4", "use std.{fs, math}\nfn main(): print(1)\n", "VS0201"),
        ("w5", "from ./m use {abc}\nfn main(): print(1)\n", "VS0201"),
        ("w6", "use std:\nfn main(): print(1)\n", "VS0201"),
        ("w7", "use std: ./u\nfn main(): print(1)\n", "VS0201"),
        ("w8", "use ./m, std: fs\nfn main(): print(1)\n", "VS0201"),
        ("w9", "pub(test) use ./m\nfn main(): print(1)\n", "VS0201"),
        (
            "w10",
            "use ./sub/a\nuse ./sub/b as b\nuse ./sub/b\nfn main(): print(1)\n",
            "VS0703",
        ),
        (
            "w11",
            "from ./sub/a use x\nfrom ./sub/b use x\nfn main(): print(1)\n",
            "VS0302",
        ),
        (
            "w12",
            "from ./sub/a use rieng\nfn main(): print(1)\n",
            "VS0301",
        ),
        (
            "w13",
            "use ./m\nfn main():\n    let m = 1\n    print(m)\n",
            "VS0211",
        ),
        (
            "w14",
            "use ../../../../../../etc/passwd\nfn main(): print(1)\n",
            "VS0701",
        ),
        ("w15", "use ./m\nfn main(): print(abc())\n", "VS0301"),
        ("w16", "use ./m.vis\nfn main(): print(1)\n", "VS0201"),
        (
            "w17",
            "from ./sub/a import x\nfn main(): print(1)\n",
            "VS0201",
        ),
    ];
    for (ten, src, ma) in ca {
        let p = viet_v2(&d, &format!("{ten}.vis"), src);
        let k = chay(&["check", p.to_str().unwrap()], &[]);
        let all = format!("{}\n{}", k.out, k.err);
        assert!(all.contains(ma), "{ten}: mong {ma}, thuc: {all}");
        if *ma != "VS0211" {
            assert_ne!(k.code, 0, "{ten}: phải lỗi, out={all}");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}
