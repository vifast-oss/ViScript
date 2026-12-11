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
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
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
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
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
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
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
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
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
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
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
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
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

/// Giới hạn hiện tại (khóa đặc tả): phương thức mặc định của trait chưa được
/// miễn khỏi kiểm completeness của `impl`, nên gọi qua `dyn` bị chối VS0403.
/// Khi lát riêng hỗ trợ thân mặc định xong thì test này phải đổi thành kỳ vọng chạy.
#[test]
fn dyn_trait_default_method_chua_ho_tro() {
    let d = tam("defaultmethod");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Hien:
    fn hien(self) -> str
    fn loi_chao(self) -> str:
        "chào"
type HocSinh:
    ten: str
    diem: int
impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten} được {self.diem} điểm"
fn nhan(x: dyn Hien) -> str:
    x.loi_chao()
fn main():
    let hs: HocSinh = {ten: "An", diem: 9}
    print(nhan(hs))
"#,
    )
    .unwrap();
    let o = chay(&["check", "main.vis"], &d);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(!o.status.success(), "hiện tại phải bị chối tĩnh: {s}");
    assert!(s.contains("VS0403"), "cần VS0403, got: {s}");
    assert!(s.contains("loi_chao"), "cần nêu tên phương thức, got: {s}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Literal đưa thẳng vào đích `dyn` bị VS0412 kèm gợi ý dùng constructor hoặc
/// biến có annot; constructor không cài trait và biến ẩn danh không được gợi ý sai.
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
    let o = chay(&["check", "main.vis"], &truc_tiep);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(
        !o.status.success(),
        "literal thẳng vào dyn phải bị chối: {s}"
    );
    assert!(s.contains("VS0412"), "cần VS0412, got: {s}");
    assert!(s.contains("gợi ý:"), "cần gợi ý, got: {s}");
    assert!(
        s.contains("HocSinh(ten: ..."),
        "gợi ý phải nêu constructor HocSinh, got: {s}"
    );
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

/// Số nguyên literal vào trường `float` qua record literal bị chối tĩnh VS0412
/// (khác constructor vốn nới int→float cho literal): giữ hành vi hiện tại, không
/// nới ở tầng hạ. Ép dyn cũng không tới được runtime.
#[test]
fn dyn_int_literal_vao_float_bi_choi() {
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
    let o = chay(&["check", "main.vis"], &d);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(
        !o.status.success(),
        "int literal vào float phải bị chối: {s}"
    );
    assert!(s.contains("VS0412"), "cần VS0412, got: {s}");
    let _ = std::fs::remove_dir_all(&d);
}
