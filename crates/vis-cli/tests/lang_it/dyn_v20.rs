// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-412c (ADR-014 Pha 3B, VD-484): `dyn Trait` đa hình động 0 unsafe.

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
    let d = std::env::temp_dir().join(format!("vis-dynv20-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}
fn vis_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_vis"))
}
fn chay(args: &[&str], cwd: &PathBuf) -> std::process::Output {
    let mut cmd = Command::new(vis_bin());
    // ST-412c/VD-484: tránh stale cache .visc giữa các lần chạy test.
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

const SRC_SHOW: &str = r#"
type Hcn:
    w: int
    h: int

impl Show for Hcn:
    fn show(self) -> str:
        "Hcn"

fn main() -> ():
    let a = Hcn(w: 2, h: 3)
    let b = Hcn(w: 4, h: 5)
    let ds: list[dyn Show] = [a, b, 3, "xin chao"]
    for x in ds:
        print(x.show())
"#;

const SRC_AREA: &str = r#"
trait Area:
    fn dien_tich(self) -> int

type Rect:
    w: int
    h: int

impl Area for Rect:
    fn dien_tich(self) -> int:
        self.w * self.h

type Square:
    side: int

impl Area for Square:
    fn dien_tich(self) -> int:
        self.side * self.side

fn tong(ds: list[dyn Area]) -> int:
    var s = 0
    for t in ds:
        s = s + t.dien_tich()
    s

fn main() -> ():
    let ds: list[dyn Area] = [Rect(w: 2, h: 3), Square(side: 4)]
    print(tong(ds))
"#;

#[test]
fn dyn_show_list_parity_interp_vm() {
    let d = tam("show");
    let f = d.join("main.vis");
    std::fs::write(&f, SRC_SHOW).unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}\nstdout={}",
        vis_bin().display(),
        stderr(&b),
        stdout(&b)
    );
    let out = stdout(&a);
    assert!(out.contains("Hcn"));
    assert!(out.contains("3"));
    assert!(out.contains("xin chao"));
    assert_eq!(out, stdout(&b));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dyn_area_tong_parity_interp_vm() {
    let d = tam("area");
    let f = d.join("main.vis");
    std::fs::write(&f, SRC_AREA).unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "22\n");
    assert_eq!(stdout(&a), stdout(&b));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dyn_area_async_spawn_parity() {
    let d = tam("async");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Area:
    fn dien_tich(self) -> int
type Rect:
    w: int
    h: int
impl Area for Rect:
    fn dien_tich(self) -> int:
        self.w * self.h
async fn tinh(x: dyn Area) -> int:
    x.dien_tich()
fn main() -> ():
    let t = spawn tinh(Rect(w: 3, h: 4))
    print(await t)
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "12\n");
    assert_eq!(stdout(&a), stdout(&b));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dyn_area_mismatch_vs0412() {
    let d = tam("mismatch");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Area:
    fn dien_tich(self) -> int
type Rect:
    w: int
    h: int
impl Area for Rect:
    fn dien_tich(self) -> int:
        self.w * self.h
type Foo:
    x: int
fn main() -> ():
    let ds: list[dyn Area] = [Foo(x: 1)]
    print("bad")
"#,
    )
    .unwrap();
    let o = chay(&["check", "main.vis"], &d);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(!o.status.success(), "phải lỗi type");
    assert!(s.contains("VS0412"), "cần VS0412, got: {s}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dyn_area_mismatch_list_hetero_vs0412() {
    let d = tam("mismatch2");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Area:
    fn dien_tich(self) -> int
type Rect:
    w: int
    h: int
impl Area for Rect:
    fn dien_tich(self) -> int:
        self.w * self.h
type Other:
    x: int
fn main() -> ():
    let ds: list[dyn Area] = [Rect(w: 1, h: 2), Other(x: 1)]
    print("bad")
"#,
    )
    .unwrap();
    let o = chay(&["check", "main.vis"], &d);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(!o.status.success(), "phải lỗi type");
    assert!(s.contains("VS0412"), "cần VS0412, got: {s}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Bản ghi literal `{...}` có annot kiểu tên (let/var/tham số/trả về) phải mang
/// tên kiểu lúc chạy như constructor, nếu không dispatch `dyn` tra theo tên rỗng
/// và trap VS0501 dù gọi trực tiếp trên biến typed vẫn chạy.
#[test]
fn dyn_record_literal_co_annot_kieu_ten() {
    let d = tam("litannot");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Hien:
    fn hien(self) -> str
type HocSinh:
    ten: str
    diem: int
impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten} được {self.diem} điểm"
fn nhan(x: dyn Hien) -> str:
    x.hien()
fn lam_hs() -> HocSinh:
    {ten: "Bình", diem: 7}
fn main() -> ():
    let hs: HocSinh = {ten: "An", diem: 9}
    print(hs.hien())
    print(nhan(hs))
    let ds: list[dyn Hien] = [hs, lam_hs()]
    for x in ds:
        print(x.hien())
    print(hs)
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    let want = "An được 9 điểm\nAn được 9 điểm\nAn được 9 điểm\nBình được 7 điểm\nHocSinh(ten: An, diem: 9)\n";
    assert_eq!(stdout(&a), want);
    assert_eq!(stdout(&b), want);
    let _ = std::fs::remove_dir_all(&d);
}

/// Lát A: trường nhận `[]`/`{}`/`None` phải giữ id có tên qua hậu kiểm theo
/// expect của trường; if/match/lambda/block và dựng lại sau match cũng vậy;
/// giá trị `Some(Some(4))` của `int??` ép dyn phải gọi được.
#[test]
fn dyn_record_literal_expect_va_duong_gia_tri() {
    let d = tam("litexpect");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Hien:
    fn hien(self) -> str
type HocSinh:
    ten: str
    diem: int
impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten} được {self.diem} điểm"
type CoList:
    ten: str
    xs: list[int]
impl Hien for CoList:
    fn hien(self) -> str:
        "{self.ten}:{self.xs.len()}"
type CoMap:
    ten: str
    m: map[str, int]
impl Hien for CoMap:
    fn hien(self) -> str:
        "{self.ten}:{self.m.len()}"
type CoOpt:
    ten: str
    x: int?
impl Hien for CoOpt:
    fn hien(self) -> str:
        match self.x:
            Some(v): "some {v}"
            None: "none"
type R:
    a: int??
impl Hien for R:
    fn hien(self) -> str:
        "R:{self.a}"
fn nhan(x: dyn Hien) -> str:
    x.hien()
fn lam_khoi() -> HocSinh:
    let x = 7
    {ten: "Khối", diem: x}
fn main():
    let a: CoList = {ten: "An", xs: []}
    print(nhan(a))
    let b: CoMap = {ten: "An", m: {}}
    print(nhan(b))
    let c: CoOpt = {ten: "An", x: None}
    print(nhan(c))
    let r: R = {a: Some(Some(4))}
    print(nhan(r))
    let hs: HocSinh = {ten: "An", diem: 9}
    match hs:
        {ten, diem}:
            let hs2: HocSinh = {ten: ten, diem: diem}
            print(nhan(hs2))
    let chon: HocSinh = if true:
        {ten: "Nếu", diem: 1}
    else:
        {ten: "Khác", diem: 2}
    print(nhan(chon))
    let theo_match: HocSinh = match 1:
        1: {ten: "Khớp", diem: 3}
        _: {ten: "Trượt", diem: 4}
    print(nhan(theo_match))
    let ham = fn() -> HocSinh:
        {ten: "Lambda", diem: 5}
    print(nhan(ham()))
    print(nhan(lam_khoi()))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    let want = "An:0\nAn:0\nnone\nR:Some(Some(4))\nAn được 9 điểm\nNếu được 1 điểm\nKhớp được 3 điểm\nLambda được 5 điểm\nKhối được 7 điểm\n";
    assert_eq!(stdout(&a), want);
    assert_eq!(stdout(&b), want);
    let _ = std::fs::remove_dir_all(&d);
}

/// Trường bản ghi khai kiểu `dyn Trait` và hàm trả `dyn Trait` đều dùng được
/// với giá trị từ biến có annot kiểu tên.
#[test]
fn dyn_truong_va_tra_ve_dyn() {
    let d = tam("fieldret");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Hien:
    fn hien(self) -> str
type HocSinh:
    ten: str
    diem: int
impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten} được {self.diem} điểm"
fn lam_dyn(h: HocSinh) -> dyn Hien:
    h
type Hop:
    v: dyn Hien
fn main():
    let hs: HocSinh = {ten: "An", diem: 9}
    print(lam_dyn(hs).hien())
    let hop: Hop = {v: hs}
    print(hop.v.hien())
    print(hop)
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    let want = "An được 9 điểm\nAn được 9 điểm\nHop(v: HocSinh(ten: An, diem: 9))\n";
    assert_eq!(stdout(&a), want);
    assert_eq!(stdout(&b), want);
    let _ = std::fs::remove_dir_all(&d);
}

/// Phương thức mặc định của trait: impl thiếu method có thân vẫn hợp lệ và gọi
/// tĩnh lẫn qua dyn đều dùng thân mặc định; ghi đè thắng ở cả hai đường. Thân
/// mặc định tự gọi method bắt buộc qua `self` phải dispatch ảo tới impl cụ thể.
#[test]
fn dyn_trait_default_method_qua_dyn_va_tinh() {
    let d = tam("defaultmethod");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Hien:
    fn hien(self) -> str
    fn loi_chao(self) -> str:
        "chào {self.hien()}"
type HocSinh:
    ten: str
    diem: int
impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten} được {self.diem} điểm"
type GiaoVien:
    ten: str
    mon: str
impl Hien for GiaoVien:
    fn hien(self) -> str:
        "{self.ten} dạy môn {self.mon}"
    fn loi_chao(self) -> str:
        "chào từ impl"
fn nhan(x: dyn Hien) -> str:
    x.loi_chao()
fn main():
    let hs: HocSinh = {ten: "An", diem: 9}
    print(hs.loi_chao())
    print(nhan(hs))
    let gv: GiaoVien = GiaoVien(ten: "Lan", mon: "Toán")
    print(nhan(gv))
    print(gv.loi_chao())
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    let want = "chào An được 9 điểm\nchào An được 9 điểm\nchào từ impl\nchào từ impl\n";
    assert_eq!(stdout(&a), want);
    assert_eq!(stdout(&b), want);
    let _ = std::fs::remove_dir_all(&d);
}

/// B′: literal đưa thẳng vào đích `dyn` với ứng viên duy nhất khớp cấu trúc được
/// tyck ghi ngược id đích nên chạy đúng ở cả hai engine; biến ẩn danh đã tạo thì
/// vẫn bị VS0412 không gợi ý (không có literal tại điểm ép để ghi).
#[test]
fn dyn_literal_thang_co_goi_y_vs0412() {
    let truc_tiep = tam("hintdirect");
    let f1 = truc_tiep.join("main.vis");
    std::fs::write(
        &f1,
        r#"
trait Hien:
    fn hien(self) -> str
type HocSinh:
    ten: str
    diem: int
impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten}"
fn nhan(x: dyn Hien) -> str:
    x.hien()
fn main():
    print(nhan({ten: "An", diem: 9}))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &truc_tiep);
    let b = chay(&["run", "main.vis"], &truc_tiep);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "An\n");
    assert_eq!(stdout(&b), "An\n");
    let _ = std::fs::remove_dir_all(&truc_tiep);

    let qua_bien = tam("hintvar");
    let f2 = qua_bien.join("main.vis");
    std::fs::write(
        &f2,
        r#"
trait Hien:
    fn hien(self) -> str
type HocSinh:
    ten: str
    diem: int
impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten}"
fn nhan(x: dyn Hien) -> str:
    x.hien()
fn main():
    let r = {ten: "An", diem: 9}
    print(nhan(r))
"#,
    )
    .unwrap();
    let o = chay(&["check", "main.vis"], &qua_bien);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(
        !o.status.success(),
        "biến ẩn danh vào dyn phải bị chối: {s}"
    );
    assert!(s.contains("VS0412"), "cần VS0412, got: {s}");
    assert!(
        !s.contains("gợi ý:"),
        "nguồn là biến thì không gợi ý cách dựng, got: {s}"
    );
    let _ = std::fs::remove_dir_all(&qua_bien);
}

/// Số nguyên literal vào trường `float` qua record literal được nhận như
/// constructor và biên let (`let x: float = 1`), kể cả khi ép dyn.
#[test]
fn dyn_int_literal_vao_float_chay_duoc() {
    let d = tam("floatlit");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Hien:
    fn hien(self) -> str
type HocSinh:
    ten: str
    x: float
impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten}:{self.x}"
fn nhan(v: dyn Hien) -> str:
    v.hien()
fn main():
    let h: HocSinh = {ten: "An", x: 1}
    print(nhan(h))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "An:1\n");
    assert_eq!(stdout(&b), "An:1\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// Chuẩn hoá tên dispatch: enum cài trait rồi ép dyn gọi được ở cả hai engine.
#[test]
fn dyn_enum_impl_trait() {
    let d = tam("dynenum");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Tinh:
    fn tinh(self) -> int
enum Hinh:
    Tron(r: int)
    Vuong(canh: int)
impl Tinh for Hinh:
    fn tinh(self) -> int:
        match self:
            Tron(r): r * 2
            Vuong(canh): canh * 4
fn lay(x: dyn Tinh) -> int:
    x.tinh()
fn main():
    print(lay(Tron(3)))
    print(lay(Vuong(5)))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "6\n20\n");
    assert_eq!(stdout(&b), "6\n20\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// Generic: cài trait cho instantiation cụ thể và cho mẫu generic đều gọi qua
/// dyn được ở cả hai engine (tên hàm VM suy từ tên gốc của bản ghi).
#[test]
fn dyn_generic_inst_va_impl() {
    let d = tam("dyngen");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Hien:
    fn hien(self) -> str
type Hop[T]:
    gia_tri: T
impl Hien for Hop[int]:
    fn hien(self) -> str:
        "Hop int!"
fn nhan(x: dyn Hien) -> str:
    x.hien()
fn main():
    let h: Hop[int] = Hop(gia_tri: 2)
    print(nhan(h))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "Hop int!\n");
    assert_eq!(stdout(&b), "Hop int!\n");
    let _ = std::fs::remove_dir_all(&d);

    let d2 = tam("dyngenimpl");
    let f2 = d2.join("main.vis");
    std::fs::write(
        &f2,
        r#"
trait Hien:
    fn hien(self) -> str
type Hop[T]:
    gia_tri: T
impl Hien for Hop[T]:
    fn hien(self) -> str:
        "Hop!"
fn nhan(x: dyn Hien) -> str:
    x.hien()
fn main():
    let h: Hop[int] = Hop(gia_tri: 2)
    print(nhan(h))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d2);
    let b = chay(&["run", "main.vis"], &d2);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "Hop!\n");
    assert_eq!(stdout(&b), "Hop!\n");
    let _ = std::fs::remove_dir_all(&d2);
}

/// Derives Show qua dyn gọi thân derive thật, không rơi về show mặc định của giá trị.
#[test]
fn dyn_derives_show_goi_than_derive() {
    let d = tam("dyndershow");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
type P derives Show:
    x: int
    ten: str
fn nhan(x: dyn Show) -> str:
    x.show()
fn main():
    let p: P = {x: 1, ten: "a"}
    print(p.show())
    print(nhan(p))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "P(x: 1, ten: a)\nP(x: 1, ten: a)\n");
    assert_eq!(stdout(&b), "P(x: 1, ten: a)\nP(x: 1, ten: a)\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// `impl Show for int` qua dyn: cả hai engine đều gọi thân impl tùy biến.
#[test]
fn dyn_prim_show_goi_impl() {
    let d = tam("dynprimshow");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
impl Show for int:
    fn show(self) -> str:
        "INT:{self}"
fn nhan(x: dyn Show) -> str:
    x.show()
fn main():
    print(nhan(3))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "INT:3\n");
    assert_eq!(stdout(&b), "INT:3\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// Chuỗi thân mặc định hai tầng chạm phương thức bắt buộc, ở cả đường tĩnh lẫn dyn.
#[test]
fn dyn_trait_default_chain_va_ghi_de() {
    let d = tam("defchain");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Hien:
    fn goc(self) -> str
    fn lop1(self) -> str:
        "1[{self.goc()}]"
    fn lop2(self) -> str:
        "2[{self.lop1()}]"
type The:
    ten: str
impl Hien for The:
    fn goc(self) -> str:
        "G:{self.ten}"
fn nhan(x: dyn Hien) -> str:
    x.lop2()
fn main():
    let t: The = The(ten: "An")
    print(t.lop2())
    print(t.lop1())
    print(nhan(t))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "2[1[G:An]]\n1[G:An]\n2[1[G:An]]\n");
    assert_eq!(stdout(&b), "2[1[G:An]]\n1[G:An]\n2[1[G:An]]\n");
    let _ = std::fs::remove_dir_all(&d);

    // Ghi đè tầng giữa phải thắng bên trong thân mặc định của tầng trên.
    let d2 = tam("defchainovr");
    let f2 = d2.join("main.vis");
    std::fs::write(
        &f2,
        r#"
trait Hien:
    fn goc(self) -> str
    fn lop1(self) -> str:
        "1[{self.goc()}]"
    fn lop2(self) -> str:
        "2[{self.lop1()}]"
type The:
    ten: str
impl Hien for The:
    fn goc(self) -> str:
        "G:{self.ten}"
    fn lop1(self) -> str:
        "OVR[{self.goc()}]"
fn nhan(x: dyn Hien) -> str:
    x.lop2()
fn main():
    let t: The = The(ten: "An")
    print(t.lop2())
    print(nhan(t))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d2);
    let b = chay(&["run", "main.vis"], &d2);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "2[OVR[G:An]]\n2[OVR[G:An]]\n");
    assert_eq!(stdout(&b), "2[OVR[G:An]]\n2[OVR[G:An]]\n");
    let _ = std::fs::remove_dir_all(&d2);
}

/// Thân mặc định trên impl cho enum, gọi qua dyn và đường tĩnh.
#[test]
fn dyn_trait_default_tren_enum() {
    let d = tam("defenum");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Tinh:
    fn tinh(self) -> int
    fn mo_ta(self) -> str:
        "tinh={self.tinh()}"
enum Hinh:
    Tron(r: int)
    Vuong(canh: int)
impl Tinh for Hinh:
    fn tinh(self) -> int:
        match self:
            Tron(r): r * 2
            Vuong(canh): canh * 4
fn lay(x: dyn Tinh) -> str:
    x.mo_ta()
fn main():
    print(lay(Tron(3)))
    print(lay(Vuong(5)))
    let h: Hinh = Vuong(5)
    print(h.mo_ta())
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "tinh=6\ntinh=20\ntinh=20\n");
    assert_eq!(stdout(&b), "tinh=6\ntinh=20\ntinh=20\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// Thân mặc định trên impl generic `Hop[T]`, gọi qua dyn từ `Hop[int]`.
#[test]
fn dyn_trait_default_tren_impl_generic() {
    let d = tam("defgen");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Hien:
    fn ten_goi(self) -> str
    fn gioi_thieu(self) -> str:
        "GT[{self.ten_goi()}]"
type Hop[T]:
    gia_tri: T
impl Hien for Hop[T]:
    fn ten_goi(self) -> str:
        "Hop:{self.gia_tri}"
fn nhan(x: dyn Hien) -> str:
    x.gioi_thieu()
fn main():
    let h: Hop[int] = Hop(gia_tri: 2)
    print(nhan(h))
    print(h.gioi_thieu())
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "GT[Hop:2]\nGT[Hop:2]\n");
    assert_eq!(stdout(&b), "GT[Hop:2]\nGT[Hop:2]\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// Thân mặc định có tham số phụ và trả chính `self` với kiểu dyn tường minh.
#[test]
fn dyn_trait_default_co_tham_so_va_tra_self_dyn() {
    let d = tam("defselfuse");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Vi:
    fn so(self) -> int
    fn so_cong(self, them: int) -> int:
        self.so() + them
    fn chinh_no(self) -> dyn Vi:
        self
type Tui:
    n: int
impl Vi for Tui:
    fn so(self) -> int:
        self.n
fn lay(x: dyn Vi) -> int:
    x.so_cong(100)
fn main():
    let t: Tui = Tui(n: 5)
    print(lay(t))
    print(t.so_cong(1))
    print(lay(t.chinh_no()))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "105\n6\n105\n");
    assert_eq!(stdout(&b), "105\n6\n105\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// Thân mặc định trên impl cho kiểu nguyên thủy `int` (trait người dùng), qua dyn.
#[test]
fn dyn_trait_default_tren_int() {
    let d = tam("defprim");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait DanhDau:
    fn nhan(self) -> str
    fn dai(self) -> str:
        "D[{self.nhan()}]"
impl DanhDau for int:
    fn nhan(self) -> str:
        "INT:{self}"
fn lay(x: dyn DanhDau) -> str:
    x.dai()
fn main():
    print(lay(3))
    print(lay(42))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "D[INT:3]\nD[INT:42]\n");
    assert_eq!(stdout(&b), "D[INT:3]\nD[INT:42]\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// B′: literal vào tham số generic được ghi ngược id instantiation tại điểm gọi,
/// nên ép dyn trong thân hàm generic dispatch đúng ở cả hai engine.
#[test]
fn dyn_generic_literal_ep_dyn_trong_than_ham() {
    let d = tam("dyngenlit");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Hien:
    fn hien(self) -> str
type Hop[T]:
    gia_tri: T
impl Hien for Hop[int]:
    fn hien(self) -> str:
        "Hop {self.gia_tri}"
fn lay_dyn[T](x: T, h: Hop[T]) -> str:
    let d: dyn Hien = h
    d.hien()
fn main():
    print(lay_dyn(1, {gia_tri: 2}))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "Hop 2\n");
    assert_eq!(stdout(&b), "Hop 2\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// ST-514 lát 1 (VD-597 Q1): đối số sai kiểu qua `dyn` bị chối tĩnh `VS0412`
/// (trước đây nhánh DynTrait chỉ kiểm arity nên lọt lặng exit 0); đúng kiểu
/// vẫn chạy parity hai engine; int-literal→float qua dyn vẫn được nhận
/// (tag runtime đổi ở lát #227, lát này không đụng).
#[test]
fn dyn_doi_so_sai_kieu_bi_choi() {
    let d = tam("dynargbad");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait F:
    fn lay(self, x: int) -> int
type HocSinh:
    ten: str
impl F for HocSinh:
    fn lay(self, x: int) -> int:
        x
fn qua(v: dyn F, s: str) -> int:
    v.lay(s)
fn main():
    let h: HocSinh = HocSinh(ten: "An")
    print(qua(h, "x"))
"#,
    )
    .unwrap();
    let o = chay(&["check", "main.vis"], &d);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(!o.status.success(), "sai kiểu qua dyn phải bị chối: {s}");
    assert!(s.contains("VS0412"), "cần VS0412, got: {s}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dyn_doi_so_dung_kieu_va_int_float() {
    let d = tam("dynargok");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait F:
    fn lay(self, x: int) -> int
trait G:
    fn layf(self, x: float) -> float
type HocSinh:
    ten: str
impl F for HocSinh:
    fn lay(self, x: int) -> int:
        x + 1
impl G for HocSinh:
    fn layf(self, x: float) -> float:
        x
fn qua(v: dyn F, n: int) -> int:
    v.lay(n)
fn qua_f(v: dyn G) -> float:
    v.layf(1)
fn main():
    let h: HocSinh = HocSinh(ten: "An")
    print(qua(h, 41))
    print(qua_f(h))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "42\n1\n");
    assert_eq!(stdout(&b), "42\n1\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// ST-514 flatten #228: `dyn Sub` gọi được method của siêu trait `Base`
/// (trước đây `VS0412` kể cả đúng kiểu); `dyn Hien: Show` gọi `show()` thừa hưởng.
#[test]
fn dyn_sub_goi_method_sieu_trait() {
    let d = tam("dynsuper");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Base:
    fn b(self) -> str:
        "B"
trait Sub: Base:
    fn s(self) -> str:
        "S"
trait Hien: Show:
    fn ten(self) -> str
type Ten:
    ten: str
impl Base for Ten:
    fn b(self) -> str:
        "B:"+self.ten
impl Sub for Ten:
    fn s(self) -> str:
        "S:"+self.ten
impl Show for Ten:
    fn show(self) -> str:
        "show:"+self.ten
impl Hien for Ten:
    fn ten(self) -> str:
        self.ten
fn qua_sub(v: dyn Sub) -> str:
    v.b()
fn qua_hien(v: dyn Hien) -> str:
    v.show()
fn main():
    let t: Ten = Ten(ten: "An")
    print(qua_sub(t))
    print(qua_hien(t))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "B:An\nshow:An\n");
    assert_eq!(stdout(&b), "B:An\nshow:An\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// ST-514 flatten #228: method thừa hưởng có tham số `float` qua `dyn Sub` —
/// literal được viết lại thành Float thật ở tầng hạ (reader expect BFS tổ tiên).
#[test]
fn dyn_sub_method_thua_huong_float() {
    let d = tam("dynsubfloat");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
use std/json
trait Base:
    fn bf(self, x: float) -> float:
        x
trait Sub: Base:
    fn s(self) -> str:
        "S"
type Ten:
    ten: str
impl Base for Ten:
    fn bf(self, x: float) -> float:
        x
impl Sub for Ten:
    fn s(self) -> str:
        "S"
fn qua(v: dyn Sub) -> float:
    v.bf(1)
fn main():
    let t: Ten = Ten(ten: "An")
    print(json.encode(qua(t)))
"#,
    )
    .unwrap();
    let a = chay(&["run", "--interp", "main.vis"], &d);
    let b = chay(&["run", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "Ok(1.0)\n");
    assert_eq!(stdout(&b), "Ok(1.0)\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// ST-514 lát 3 (VD-597 Q3): ca trộn mặc định/ghi-đè cùng tên method trên cùng
/// kiểu bị `VS0302` có hai tên trait thay vì lặng im trả thân trait kia.
#[test]
fn dyn_tron_mac_dinh_ghi_de_bi_vs0302() {
    let d = tam("dynmixed");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait A:
    fn a(self) -> str
    fn m(self) -> str:
        "A-default"
trait B:
    fn m(self) -> str
type HocSinh:
    ten: str
impl A for HocSinh:
    fn a(self) -> str:
        "a-id"
impl B for HocSinh:
    fn m(self) -> str:
        "B:{self.ten}"
fn main():
    print(1)
"#,
    )
    .unwrap();
    let o = chay(&["check", "main.vis"], &d);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(!o.status.success(), "ca trộn phải bị chối: {s}");
    assert!(s.contains("VS0302"), "cần VS0302, got: {s}");
    assert!(
        s.contains("`B`") && s.contains("`A`"),
        "cần hai tên trait, got: {s}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// ST-514 lát 3: hai thân mặc định cùng tên trên cùng kiểu cũng `VS0302`.
#[test]
fn dyn_hai_mac_dinh_bi_vs0302() {
    let d = tam("dyntwodefault");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait A:
    fn m(self) -> str:
        "A"
trait B:
    fn m(self) -> str:
        "B"
type HocSinh:
    ten: str
impl A for HocSinh:
    fn a(self) -> str:
        "a"
impl B for HocSinh:
    fn b(self) -> str:
        "b"
trait ChiA:
    fn a(self) -> str
trait ChiB:
    fn b(self) -> str
fn main():
    print(1)
"#,
    )
    .unwrap();
    let o = chay(&["check", "main.vis"], &d);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(!o.status.success(), "hai mặc định phải bị chối: {s}");
    assert!(s.contains("VS0302"), "cần VS0302, got: {s}");
    let _ = std::fs::remove_dir_all(&d);
}

/// ST-514 lát 3 điểm C: `derives Show` gặp trait thứ hai ghi đè `show` ⇒ `VS0302`
/// thay vì derives bị nuốt lặng và dyn trả thân trait kia.
#[test]
fn dyn_derives_show_gap_trait_thu_hai_vs0302() {
    let d = tam("dynderivesshow");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait MyShow:
    fn show(self) -> str
type HocSinh derives Show:
    ten: str
impl MyShow for HocSinh:
    fn show(self) -> str:
        "MYSHOW:{self.ten}"
fn main():
    print(1)
"#,
    )
    .unwrap();
    let o = chay(&["check", "main.vis"], &d);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(
        !o.status.success(),
        "derives gặp trait thứ hai phải bị chối: {s}"
    );
    assert!(s.contains("VS0302"), "cần VS0302, got: {s}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-516 (#238)**: upcast `dyn Sub → dyn Base` — truyền vào tham số
/// `dyn Base`, annot let và gọi method tổ tiên qua biến đã upcast đều chạy
/// đúng cả hai engine; chiều ngược (downcast) giữ `VS0412`.
#[test]
fn dyn_upcast_sub_base_238() {
    let d = tam("dynupcast");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Base:
    fn b(self) -> int
trait Sub: Base:
    fn s(self) -> int
type N:
    v: int
impl Base for N:
    fn b(self) -> int:
        self.v
impl Sub for N:
    fn s(self) -> int:
        self.v * 2
fn nhan_base(d: dyn Base) -> int:
    d.b()
fn main():
    let n: dyn Sub = N(v: 21)
    print(nhan_base(n))
    let m: dyn Base = n
    print(m.b())
    print(n.s())
"#,
    )
    .unwrap();
    for vm in [false, true] {
        let mut args: Vec<&str> = vec!["run", "main.vis"];
        if !vm {
            args.push("--interp");
        }
        let o = chay(&args, &d);
        assert!(o.status.success(), "vm={vm}: {}", stderr(&o));
        assert_eq!(stdout(&o), "21\n21\n42\n", "vm={vm}");
    }
    // Downcast phải bị chối tĩnh cả hai đường.
    let g = d.join("down.vis");
    std::fs::write(
        &g,
        r#"
trait Base:
    fn b(self) -> int
trait Sub: Base:
    fn s(self) -> int
type N:
    v: int
impl Base for N:
    fn b(self) -> int:
        self.v
impl Sub for N:
    fn s(self) -> int:
        self.v * 2
fn nhan_sub(d: dyn Sub) -> int:
    d.s()
fn main():
    let n: dyn Base = N(v: 21)
    print(nhan_sub(n))
"#,
    )
    .unwrap();
    for vm in [false, true] {
        let mut args: Vec<&str> = vec!["run", "down.vis"];
        if !vm {
            args.push("--interp");
        }
        let o = chay(&args, &d);
        assert!(!o.status.success(), "downcast phải bị chối (vm={vm})");
        assert!(
            stderr(&o).contains("VS0412"),
            "vm={vm}: cần VS0412, got: {}",
            stderr(&o)
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-516 (#238)**: upcast `dyn Sub → dyn Base` trong container (map/list)
/// và qua lớp nâng `Opt` đều chạy đúng cả hai engine (predicate thuần
/// `dyn_upcast_ok` chỉ nới lá dyn→dyn).
#[test]
fn dyn_upcast_container_238() {
    let d = tam("dynupcastcont");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Base:
    fn b(self) -> int
trait Sub: Base:
    fn s(self) -> int
type N:
    v: int
impl Base for N:
    fn b(self) -> int:
        self.v
impl Sub for N:
    fn s(self) -> int:
        self.v * 2
fn main():
    let n: dyn Sub = N(v: 5)
    let m: map[str, dyn Base] = {"a": n}
    print(m["a"].b())
    let xs: list[dyn Base] = [n]
    print(xs[0].b())
    let o: dyn Base? = n
    print(o)
"#,
    )
    .unwrap();
    for vm in [false, true] {
        let mut args: Vec<&str> = vec!["run", "main.vis"];
        if !vm {
            args.push("--interp");
        }
        let o = chay(&args, &d);
        assert!(o.status.success(), "vm={vm}: {}", stderr(&o));
        assert_eq!(stdout(&o), "5\n5\nSome(N(v: 5))\n", "vm={vm}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
