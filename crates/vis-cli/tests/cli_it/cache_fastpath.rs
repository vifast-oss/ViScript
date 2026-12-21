// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-87b (VD-109)** — fast-path cache một tệp là **dead code** (đọc khoá v1, ghi khoá v2) ⇒ **bỏ**
//! fast-path; đường duy nhất `khoa_multi` (hit thật, bỏ codegen). Khoá: (rel, text, mode, deps).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

fn goc() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn thu_muc(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-fastpath-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn chay(cache: &Path, f: &Path, args: &[&str]) -> (i32, Vec<u8>, Vec<u8>, f64) {
    let t = Instant::now();
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(goc())
        .env("XDG_CACHE_HOME", cache)
        .arg("run")
        .arg("--no-strict-caps")
        .args(args)
        .arg(f)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        o.stdout,
        o.stderr,
        t.elapsed().as_secs_f64(),
    )
}

fn dem_vbc(dir: &Path) -> usize {
    tim_vbc(dir).len()
}

fn tim_vbc(dir: &Path) -> Vec<PathBuf> {
    let mut ds = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return ds;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            ds.extend(tim_vbc(&p));
        } else if p.extension().and_then(|x| x.to_str()) == Some("vbc") {
            ds.push(p);
        }
    }
    ds
}

/// Bản đồ `(đường .vbc, mtime)` — so sánh giữa hai lần chạy để chứng minh khoá **đọc** bằng
/// khoá **ghi**: cache hit thật thì lần 2 không ghi lại (và không thêm) tệp `.vbc`.
fn anh_xa_vbc(dir: &Path) -> std::collections::BTreeMap<PathBuf, std::time::SystemTime> {
    tim_vbc(dir)
        .into_iter()
        .map(|p| {
            let m = std::fs::metadata(&p)
                .expect("meta .vbc")
                .modified()
                .expect("mtime .vbc");
            (p, m)
        })
        .collect()
}

/// **ST-87b / ST-326d (nợ #58)** — không còn fast-path chết. Thay vì đọc source rồi grep tên hàm
/// (brittle: đổi tên hàm là đỏ dù hành vi không đổi), ca đo **hành vi quan sát được** đã có ở
/// `mot_module_lan_hai_byte_y_het_va_nhanh` + khoá cache observable: hai lần chạy phải byte y hệt,
/// không marker `(cache)` của nhánh cũ, lần 2 nhanh (hit thật, bỏ codegen) và **không ghi lại**
/// `.vbc` (khoá đọc = khoá ghi). Nếu còn đường đọc khoá v1 / ghi khoá v2 thì lần 2 trượt khoá ⇒
/// codegen lại + ghi lại `.vbc` ⇒ ca đỏ. Bảo chứng "không còn fast-path chết" được giữ nguyên.
#[test]
fn khong_con_fast_path_khoa_v1() {
    let d = thu_muc("kv1");
    let cache = d.join("cache");
    std::fs::create_dir_all(&cache).expect("cache");
    let f = d.join("a.vis");
    std::fs::write(&f, "print(1 + 2)\n").expect("ghi");

    let (c1, o1, e1, t1) = chay(&cache, &f, &["--tap"]);
    assert_eq!(c1, 0, "lần 1 phải chạy ok: {e1:?}");
    assert_eq!(o1, b"3\n");
    let ban1 = anh_xa_vbc(&cache);
    assert!(!ban1.is_empty(), "phải có .vbc sau lần 1");

    let (c2, o2, e2, t2) = chay(&cache, &f, &["--tap"]);
    // Cùng một đường chạy: không rẽ nhánh khác giữa hai lần.
    assert_eq!((c1, &o1, &e1), (c2, &o2, &e2), "hai lần phải byte y hệt");
    // Không còn marker in bởi fast-path chết.
    assert!(
        !e1.windows(7).any(|w| w == b"(cache)"),
        "đã bỏ fast-path: {e1:?}"
    );
    // Cache hit thật ⇒ lần 2 nhanh, không codegen lại.
    // ST-413a/VD-486: nới biên trên Windows (CreateProcess+Defender) để tránh flake CI; Linux/macOS giữ 0.10s.
    const NGUONG_LAN2: f64 = if cfg!(windows) { 1.5 } else { 0.10 };
    // **ST-1457**: dưới tải song song, một lượt cache hit có thể bị CPU/IO tranh chấp quá
    // ngưỡng; thử lại tối đa 3 lượt và lấy lượt nhanh nhất (vẫn giữ ý nghĩa: cache hit thật
    // phải nhanh, hồi quy thật thì cả 3 lượt đều chậm) — output/mtime vẫn kiểm mọi lượt.
    let mut t2 = t2;
    let mut luot = 1;
    while t2 >= NGUONG_LAN2 && luot < 3 {
        let (c3, o3, e3, t3) = chay(&cache, &f, &["--tap"]);
        assert_eq!(
            (c1, &o1, &e1),
            (c3, &o3, &e3),
            "lượt thử lại {luot} phải byte y hệt"
        );
        t2 = t2.min(t3);
        luot += 1;
    }
    assert!(
        t2 < NGUONG_LAN2,
        "lần 2 (tốt nhất/{luot} lượt) phải ~12–20 ms (ngưỡng {:.2}s), thật {:.1} ms (lần 1 {:.1} ms)",
        NGUONG_LAN2,
        t2 * 1000.0,
        t1 * 1000.0
    );
    // Khoá observable: đúng khoá ghi ⇒ lần 2 đọc trúng, không thêm và không ghi lại `.vbc`.
    let ban2 = anh_xa_vbc(&cache);
    assert_eq!(
        ban1, ban2,
        "cache hit phải giữ nguyên tập .vbc + mtime (khoá đọc phải bằng khoá ghi)"
    );

    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-87b ca (a)** — một tệp **một module**: hai lần `--vm --tap` **byte y hệt**, lần 2 **~12–20 ms**
/// (không còn marker `(cache)` vì đường duy nhất là `khoa_multi`; cache hit bỏ codegen).
#[test]
fn mot_module_lan_hai_byte_y_het_va_nhanh() {
    let d = thu_muc("a");
    let cache = d.join("cache");
    std::fs::create_dir_all(&cache).expect("cache");
    let f = d.join("a.vis");
    std::fs::write(&f, "print(1 + 2)\n").expect("ghi");
    let (c1, o1, e1, t1) = chay(&cache, &f, &["--tap"]);
    let (c2, o2, e2, t2) = chay(&cache, &f, &["--tap"]);
    assert_eq!((c1, &o1, &e1), (c2, &o2, &e2), "hai lần phải byte y hệt");
    assert_eq!(o1, b"3\n");
    assert!(
        !e1.windows(7).any(|w| w == b"(cache)"),
        "đã bỏ fast-path: {e1:?}"
    );
    // ST-413a/VD-486: nới biên trên Windows (CreateProcess+Defender) để tránh flake CI; Linux/macOS giữ 0.10s.
    const NGUONG_LAN2: f64 = if cfg!(windows) { 1.5 } else { 0.10 };
    // **ST-1457**: thử lại tối đa 3 lượt khi dưới tải (lấy min), vẫn kiểm byte y hệt mọi lượt.
    let mut t2 = t2;
    let mut luot = 1;
    while t2 >= NGUONG_LAN2 && luot < 3 {
        let (c3, o3, e3, t3) = chay(&cache, &f, &["--tap"]);
        assert_eq!(
            (c1, &o1, &e1),
            (c3, &o3, &e3),
            "lượt thử lại {luot} phải byte y hệt"
        );
        t2 = t2.min(t3);
        luot += 1;
    }
    assert!(
        t2 < NGUONG_LAN2,
        "lần 2 (tốt nhất/{luot} lượt) phải ~12–20 ms (ngưỡng {:.2}s), thật {:.1} ms (lần 1 {:.1} ms)",
        NGUONG_LAN2,
        t2 * 1000.0,
        t1 * 1000.0
    );
    assert!(dem_vbc(&cache) >= 1, "phải có .vbc");
    println!(
        "FASTPATH_MOT_MODULE lan1={:.1}ms lan2={:.1}ms",
        t1 * 1000.0,
        t2 * 1000.0
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-87b ca (b)** — `use ./x`: cache hit đúng như cũ (không hồi quy); chạy lần 2 **không ghi lại**
/// `.vbc` (mtime không đổi) và byte y hệt.
#[test]
fn module_cache_hit_khong_hoi_quy() {
    let d = thu_muc("b");
    let cache = d.join("cache");
    std::fs::create_dir_all(&cache).expect("cache");
    let x = d.join("x.vis");
    let main = d.join("main.vis");
    std::fs::write(&x, "pub fn gia_tri() -> int:\n    1\n").expect("ghi x");
    std::fs::write(&main, "from ./x use gia_tri\nprint(gia_tri())\n").expect("ghi main");
    let (_, o1, e1, t1) = chay(&cache, &main, &[]);
    assert_eq!(o1, b"1\n", "{e1:?}");
    assert_eq!(dem_vbc(&cache), 1, "một khoá multi");
    let vbc1 = tim_vbc(&cache);
    assert_eq!(vbc1.len(), 1);
    let mtime1 = std::fs::metadata(&vbc1[0]).unwrap().modified().unwrap();
    let (_, o2, e2, t2) = chay(&cache, &main, &[]);
    assert_eq!(o1, o2, "{e2:?}");
    assert_eq!(dem_vbc(&cache), 1);
    let vbc2 = tim_vbc(&cache);
    assert_eq!(vbc2.len(), 1);
    let mtime2 = std::fs::metadata(&vbc2[0]).unwrap().modified().unwrap();
    assert_eq!(mtime1, mtime2, "cache hit không được ghi lại .vbc");
    assert!(
        t2 <= t1 + 0.20,
        "lần 2 không chậm hơn: {:.1} vs {:.1} ms",
        t2 * 1000.0,
        t1 * 1000.0
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-87b ca (c)** — sửa **tệp chính** ⇒ khoá đổi ⇒ cache miss (kết quả mới).
#[test]
fn sua_tep_chinh_cache_miss() {
    let d = thu_muc("c");
    let cache = d.join("cache");
    std::fs::create_dir_all(&cache).expect("cache");
    let f = d.join("a.vis");
    std::fs::write(&f, "print(1)\n").expect("ghi");
    assert_eq!(chay(&cache, &f, &[]).1, b"1\n");
    std::fs::write(&f, "print(2)\n").expect("sửa");
    assert_eq!(chay(&cache, &f, &[]).1, b"2\n");
    assert_eq!(dem_vbc(&cache), 2, "khoá chính đổi ⇒ thêm .vbc");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-87b ca (d)** — sửa **tệp phụ** (`./x`) ⇒ khoá multi đổi ⇒ cache miss.
#[test]
fn sua_tep_phu_cache_miss() {
    let d = thu_muc("d");
    let cache = d.join("cache");
    std::fs::create_dir_all(&cache).expect("cache");
    let x = d.join("x.vis");
    let main = d.join("main.vis");
    std::fs::write(&x, "pub fn gia_tri() -> int:\n    1\n").expect("ghi x");
    std::fs::write(&main, "from ./x use gia_tri\nprint(gia_tri())\n").expect("ghi main");
    assert_eq!(chay(&cache, &main, &[]).1, b"1\n");
    std::fs::write(&x, "pub fn gia_tri() -> int:\n    3\n").expect("sửa x");
    assert_eq!(chay(&cache, &main, &[]).1, b"3\n");
    assert_eq!(dem_vbc(&cache), 2, "khoá phụ đổi ⇒ thêm .vbc");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-425 (VD-507)** — mặc định `vis run` chạy **VM** (ghi cache `.vbc`); `--interp` chạy engine
/// thông dịch và **không** ghi cache. Lần chạy thứ hai mặc định phải là cache hit (không thêm tệp).
#[test]
fn mac_dinh_vm_tao_cache_va_interp_khong() {
    let d = thu_muc("vm-default");
    let f = d.join("a.vis");
    std::fs::write(&f, "fn main():\n    print(1)\n").expect("ghi");
    let c_vm = d.join("cache-vm");
    std::fs::create_dir_all(&c_vm).expect("cache");
    let (ma, out, err, _) = chay(&c_vm, &f, &[]);
    assert_eq!(ma, 0, "stderr: {}", String::from_utf8_lossy(&err));
    assert_eq!(out, b"1\n");
    assert!(
        dem_vbc(&c_vm) > 0,
        "mặc định phải chạy VM và ghi cache .vbc"
    );

    let c_interp = d.join("cache-interp");
    std::fs::create_dir_all(&c_interp).expect("cache");
    let (ma2, out2, err2, _) = chay(&c_interp, &f, &["--interp"]);
    assert_eq!(ma2, 0, "stderr: {}", String::from_utf8_lossy(&err2));
    assert_eq!(out2, b"1\n", "parity stdout giữa VM và interp");
    assert_eq!(dem_vbc(&c_interp), 0, "--interp không được ghi cache .vbc");

    let n1 = dem_vbc(&c_vm);
    assert_eq!(chay(&c_vm, &f, &[]).1, b"1\n");
    assert_eq!(dem_vbc(&c_vm), n1, "cache hit không thêm .vbc");
    let _ = std::fs::remove_dir_all(&d);
}
