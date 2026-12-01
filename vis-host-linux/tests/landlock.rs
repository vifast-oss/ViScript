// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-132 (VD-120)** — ca kiểm **chứng minh kernel chặn thật** (không phải `FsGuard`).
//!
//! Mỗi ca chạy trong một luồng riêng của harness (Landlock áp cho **luồng gọi** và mọi tiến trình
//! con kế tiếp), nên các ca không ảnh hưởng nhau.
//!
//! Ca **quan trọng nhất** là ca tiến trình con: nó `exec` `/bin/cat` — **không** đi qua `FsGuard`
//! của runtime — nên nếu bị `EACCES` thì bằng chứng là **kernel** chặn, đúng yêu cầu VD-120.

#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use vis_host_linux::sandbox::{ap_dung, ap_dung_voi_execute, ChoPhep, KetQua, LoiSandbox, Muc};

/// Thư mục tạm riêng cho từng ca (dưới `/tmp`, tồn tại trước khi áp sandbox).
fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-ll-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

/// Áp sandbox và đòi kernel cưỡng chế **đầy đủ** — ca nào không đạt thì đỏ, không được bỏ qua.
fn ap(cho: &[ChoPhep]) -> KetQua {
    let kq = ap_dung(cho).expect("áp sandbox phải thành công trên runner Linux");
    assert_eq!(kq.muc, Muc::Day, "kernel phải cưỡng chế ĐẦY ĐỦ: {kq:?}");
    assert!(kq.no_new_privs, "PR_SET_NO_NEW_PRIVS phải bật");
    kq
}

/// **ST-295** — như [`ap`] nhưng ruleset **xử lý `Execute`** (đường CLI khi có `cap[Proc]` +
/// `--grant`).
fn ap_exec(cho: &[ChoPhep]) -> KetQua {
    let kq = ap_dung_voi_execute(cho, true).expect("áp sandbox (Execute) phải thành công");
    assert_eq!(kq.muc, Muc::Day, "kernel phải cưỡng chế ĐẦY ĐỦ: {kq:?}");
    kq
}

fn doc(p: &Path) -> std::io::Result<String> {
    fs::read_to_string(p)
}

#[test]
fn doc_trong_thu_muc_duoc_phep() {
    let d = tam("ro-trong");
    let f = d.join("a.txt");
    fs::write(&f, "xin chao\n").expect("ghi tệp mẫu");
    let kq = ap(&[ChoPhep {
        duong: d.clone(),
        ghi: false,
        la_tep: false,
    }]);
    assert!((3..=5).contains(&kq.abi), "abi thực: {}", kq.dong());
    assert_eq!(kq.so_luat, 1);
    assert_eq!(doc(&f).expect("đọc trong phạm vi phải được"), "xin chao\n");
    assert!(
        kq.dong().starts_with("sandbox: landlock ABI=") && kq.dong().contains("mức=đầy đủ"),
        "{}",
        kq.dong()
    );
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn doc_ngoai_bi_kernel_chan() {
    let trong = tam("ro-trong2");
    let ngoai = tam("ro-ngoai2");
    let f = ngoai.join("bi-mat.txt");
    fs::write(&f, "khong duoc doc\n").expect("ghi tệp ngoài");
    ap(&[ChoPhep {
        duong: trong.clone(),
        ghi: false,
        la_tep: false,
    }]);
    let e = doc(&f).expect_err("đọc tệp ngoài phạm vi PHẢI bị chặn");
    assert_eq!(
        e.kind(),
        std::io::ErrorKind::PermissionDenied,
        "phải là PermissionDenied, thật {e:?}"
    );
    let _ = fs::remove_dir_all(&trong);
    let _ = fs::remove_dir_all(&ngoai);
}

#[test]
fn ghi_trong_thu_muc_duoc_phep() {
    let d = tam("rw-trong");
    let kq = ap(&[ChoPhep {
        duong: d.clone(),
        ghi: true,
        la_tep: false,
    }]);
    assert_eq!(kq.muc, Muc::Day);
    fs::write(d.join("moi.txt"), "ok\n").expect("ghi trong phạm vi phải được");
    assert_eq!(doc(&d.join("moi.txt")).expect("đọc lại"), "ok\n");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn ghi_ngoai_bi_chan() {
    let trong = tam("rw-trong2");
    let ngoai = tam("rw-ngoai2");
    ap(&[ChoPhep {
        duong: trong.clone(),
        ghi: true,
        la_tep: false,
    }]);
    let e = fs::write(ngoai.join("x.txt"), "khong\n").expect_err("ghi ngoài phải bị chặn");
    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "thật {e:?}");
    let _ = fs::remove_dir_all(&trong);
    let _ = fs::remove_dir_all(&ngoai);
}

#[test]
fn ghi_trong_thu_muc_chi_doc_bi_chan() {
    let d = tam("ro-ghi");
    fs::write(d.join("co.txt"), "x\n").expect("tệp mẫu");
    ap(&[ChoPhep {
        duong: d.clone(),
        ghi: false,
        la_tep: false,
    }]);
    let e = fs::write(d.join("moi.txt"), "y\n").expect_err("ghi vào thư mục chỉ đọc phải bị chặn");
    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "thật {e:?}");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn tep_don_ghi_truncate_duoc_con_chi_doc_thi_khong() {
    // **ST-315c (#197)** — ABI::V3 xử lý `Truncate`: tệp đơn `(write)` phải ghi + truncate được;
    // tệp đơn chỉ-đọc phải bị kernel từ chối `O_TRUNC`. Trước vá, `fs::write` ở (1) trả EACCES.
    let d = tam("tep-don-truncate");
    let f_ghi = d.join("ghi.txt");
    let f_ro = d.join("ro.txt");
    fs::write(&f_ghi, "noi dung cu\n").expect("tệp ghi mẫu");
    fs::write(&f_ro, "khong duoc sua\n").expect("tệp ro mẫu");
    let kq = ap(&[
        ChoPhep {
            duong: f_ghi.clone(),
            ghi: true,
            la_tep: true,
        },
        ChoPhep {
            duong: f_ro.clone(),
            ghi: false,
            la_tep: true,
        },
    ]);
    assert!((3..=5).contains(&kq.abi));
    assert_eq!(kq.so_luat, 2);
    // (1) `fs::write` dùng `O_TRUNC` ⇒ cần cả `WriteFile` + `Truncate`.
    fs::write(&f_ghi, "moi\n").expect("tệp đơn (write) phải ghi + truncate được");
    assert_eq!(fs::read_to_string(&f_ghi).unwrap(), "moi\n");
    // (2) `truncate(2)` qua `set_len` cũng phải được.
    let fh = fs::OpenOptions::new()
        .write(true)
        .open(&f_ghi)
        .expect("mở tệp ghi");
    fh.set_len(0)
        .expect("truncate(2) trên tệp đơn (write) phải được");
    drop(fh);
    assert_eq!(fs::metadata(&f_ghi).unwrap().len(), 0);
    // (3) Tệp chỉ-đọc: mở với `O_TRUNC` bị `EACCES`, nội dung giữ nguyên.
    let e = fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(&f_ro)
        .expect_err("tệp đơn chỉ-đọc KHÔNG được truncate");
    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "thật {e:?}");
    assert_eq!(fs::read_to_string(&f_ro).unwrap(), "khong duoc sua\n");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn truncate_tep_co_san_trong_thu_muc_chi_doc_bi_chan() {
    // **ST-316d (ST-315c F5)** — tệp **có sẵn** trong `cap[Dir]` chỉ-đọc: `O_TRUNC` (qua
    // `OpenOptions::truncate`) và `fs::write` (cũng `O_TRUNC`) đều phải bị kernel chặn, nội dung
    // giữ nguyên. Ca #19 chỉ phủ luật **tệp đơn**; ca này phủ luật **thư mục**.
    let d = tam("ro-tran");
    let f = d.join("co.txt");
    fs::write(&f, "giu nguyen\n").expect("tệp mẫu");
    ap(&[ChoPhep {
        duong: d.clone(),
        ghi: false,
        la_tep: false,
    }]);
    let e = fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(&f)
        .expect_err("O_TRUNC tệp trong thư mục chỉ-đọc phải bị chặn");
    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "thật {e:?}");
    let e2 = fs::write(&f, "de\n").expect_err("ghi đè tệp trong thư mục chỉ-đọc phải bị chặn");
    assert_eq!(
        e2.kind(),
        std::io::ErrorKind::PermissionDenied,
        "thật {e2:?}"
    );
    assert_eq!(
        fs::read_to_string(&f).unwrap(),
        "giu nguyen\n",
        "nội dung tệp phải nguyên vẹn sau khi bị chặn"
    );
    let _ = fs::remove_dir_all(&d);
}

// **ĐO ĐƯỢC (ST-132), ghi lại thay vì giấu**: trên kernel `7.0.0-43-generic` (Landlock ABI 8),
// mọi `execve` **bên trong** một domain Landlock đều trả `EACCES` — đo 4 biến thể: (a) không xử lý
// `Execute`; (b) xử lý `Execute` + cấp trên thư mục chứa; (c) cấp `Execute` trên `/`; (d) chạy tệp
// sao chép trong thư mục được cấp. Cả 4 đều `EACCES`, kể cả khi `READ|EXEC` đã được cấp.
// Hệ quả: **không dựng được** ca "tiến trình con bỏ qua FsGuard" bằng `exec` trong môi trường này,
// nên ca đó **không** nằm ở đây. Bằng chứng kernel tương đương đã có ở các ca dưới: chúng gọi
// thẳng syscall (`fs::read_to_string`/`fs::write`) — **không** đi qua `FsGuard`, nên bị chặn nghĩa
// là **kernel** chặn. Chi tiết + biến thể: `viscript/agent/archive/journal-pre-v040/st132-landlock.md` §4.

/// **Bằng chứng kernel ở TIẾN TRÌNH CON** (VD-120): dựng một helper **tĩnh** (`crt-static`) để nó
/// không cần `ld.so` (execve một binary động cần quyền `EXECUTE` trên cả interpreter), rồi cho
/// tiến trình con đọc/ghi/liệt kê **ngoài** ruleset — nó không đi qua `FsGuard` nào.
///
/// **ST-132b**: thêm chế độ `ls <thư mục>` (`fs::read_dir`) để ca âm thứ ba chứng minh kernel chặn
/// **mở thư mục** ngoài phạm vi (`EACCES` ở `openat(O_DIRECTORY)`), không chỉ chặn đọc tệp.
///
/// **ST-166 (nợ #132)** — sửa **chỉ phần dựng helper**, kỳ vọng của mọi ca **không đổi**:
/// - **Đường dựng không còn phụ thuộc PATH của runner**: `rustc` dò theo thứ tự `RUSTC` (cargo/rustup
///   đặt) → `$CARGO_HOME/bin` → `$HOME/.cargo/bin` → PATH; PATH của **tiến trình rustc** được bổ sung
///   thư mục toolchain + `/usr/bin:/bin` (nơi có trình liên kết `cc`). Trước đây gọi trần `"rustc"`
///   ⇒ runner chạy qua `ssh`/CI có PATH rút gọn (sự cố R28 §5 #6, xem `viscript/bin/vis-remote`) làm
///   **6 ca dùng helper** đỏ vì **môi trường** (3 ca âm + 3 ca đối chứng), không phải vì sản phẩm.
/// - **Cờ tĩnh chỉ đặt trên Linux**: Landlock/`execve` của helper cần binary **tĩnh** (không `ld.so`
///   phải mở thêm đường ngoài ruleset), nhưng `crt-static` không cần và không phải target nào cũng hỗ
///   trợ (macOS: `cargo test` của crate này không chạy được vì `landlock` chỉ có trên Linux —
///   `JOURNAL/st132b-read-dir.md` §6). Vì vậy cờ được chọn theo `cfg(target_os)`, phần còn lại giữ
///   nguyên: vẫn `-O`, vẫn helper **tĩnh** trên Linux, không `#[ignore]`, không bỏ ca, không nới ngưỡng.
fn dung_helper(d: &Path) -> PathBuf {
    let src = d.join("h.rs");
    let out = d.join("helper");
    fs::write(
        &src,
        r#"fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 { eprintln!("dung: doc|ghi|ls <tep|thu-muc> [noi-dung]"); std::process::exit(2); }
    let kq: std::io::Result<Vec<String>> = match a[1].as_str() {
        "doc" => std::fs::read_to_string(&a[2]).map(|_| Vec::new()),
        "ghi" => std::fs::write(&a[2], a.get(3).cloned().unwrap_or_default()).map(|_| Vec::new()),
        "ls" => std::fs::read_dir(&a[2]).and_then(|it| {
            let mut ten = Vec::new();
            for e in it { ten.push(e?.file_name().to_string_lossy().into_owned()); }
            ten.sort();
            Ok(ten)
        }),
        _ => { eprintln!("che do la: {}", a[1]); std::process::exit(2); }
    };
    match kq {
        Ok(ten) => { for t in ten { println!("{t}"); } std::process::exit(0); }
        Err(e) => { eprintln!("loi: {e}"); std::process::exit(7); }
    }
}
"#,
    )
    .expect("ghi nguồn helper");
    let rustc = duong_rustc();
    let path = path_dung_helper();
    let mut lenh = Command::new(&rustc);
    lenh.env("PATH", &path).arg("-O");
    if cfg!(target_os = "linux") {
        lenh.args(["-C", "target-feature=+crt-static"]);
    }
    let kq = lenh
        .arg("-o")
        .arg(&out)
        .arg(&src)
        .stdin(Stdio::inherit())
        .output()
        .unwrap_or_else(|e| panic!("chạy `{}` để dựng helper: {e}", rustc.display()));
    assert!(
        kq.status.success(),
        "rustc phải dựng được helper tĩnh (rustc={}, PATH={}): {}",
        rustc.display(),
        path.display(),
        String::from_utf8_lossy(&kq.stderr)
    );
    out
}

/// **ST-166 (nợ #132)** — thư mục toolchain của rustup (`CARGO_HOME/bin`, `$HOME/.cargo/bin`): nơi
/// `cargo`/`rustc` thật nằm khi runner **không** đặt nó trong PATH (phiên `ssh`/CI rút gọn).
fn thu_muc_toolchain() -> Vec<PathBuf> {
    let mut ds = Vec::new();
    if let Some(g) = std::env::var_os("CARGO_HOME") {
        ds.push(PathBuf::from(g).join("bin"));
    }
    if let Some(h) = std::env::var_os("HOME") {
        ds.push(PathBuf::from(h).join(".cargo").join("bin"));
    }
    ds
}

/// **ST-166 (nợ #132)** — đường tới `rustc` dựng helper, **không** phụ thuộc PATH của runner:
/// `RUSTC` → `$CARGO_HOME/bin/rustc` → `$HOME/.cargo/bin/rustc` → `rustc` (như cũ, để không đổi hành
/// vi trên runner chuẩn).
fn duong_rustc() -> PathBuf {
    if let Some(r) = std::env::var_os("RUSTC") {
        let p = PathBuf::from(r);
        if p.is_file() {
            return p;
        }
    }
    for d in thu_muc_toolchain() {
        let p = d.join("rustc");
        if p.is_file() {
            return p;
        }
    }
    PathBuf::from("rustc")
}

/// **ST-166 (nợ #132)** — PATH cho **lần dựng helper**: giữ PATH hiện tại rồi **bổ sung** thư mục
/// toolchain + thư mục hệ thống chuẩn (nơi có `cc`), bỏ trùng. Nhờ vậy helper vẫn dựng được khi PATH
/// của runner bị rút gọn — đỏ-trước `JOURNAL/st166-do-truoc-ps.log` (mục B).
fn path_dung_helper() -> std::ffi::OsString {
    let mut muc: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    for d in thu_muc_toolchain() {
        muc.push(d);
    }
    for d in ["/usr/bin", "/bin", "/usr/sbin", "/sbin"] {
        muc.push(PathBuf::from(d));
    }
    let mut ra: Vec<PathBuf> = Vec::new();
    for m in muc {
        if !ra.contains(&m) {
            ra.push(m);
        }
    }
    std::env::join_paths(ra).expect("ghép PATH cho lần dựng helper")
}

fn chay_con(helper: &Path, args: &[&str]) -> std::process::Output {
    let mut c = Command::new(helper);
    for a in args {
        c.arg(a);
    }
    c.stdin(Stdio::inherit()).output().expect("chạy helper")
}

#[test]
fn con_doc_ngoai_pham_vi_bi_kernel_chan() {
    let trong = tam("con2-trong");
    let ngoai = tam("con2-ngoai");
    let helper = dung_helper(&trong);
    let f = ngoai.join("bi-mat.txt");
    fs::write(&f, "bi mat\n").expect("tệp ngoài");
    ap(&[ChoPhep {
        duong: trong.clone(),
        ghi: false,
        la_tep: false,
    }]);
    let out = chay_con(&helper, &["doc", f.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(7), "con phải bị từ chối: {out:?}");
    let loi = String::from_utf8_lossy(&out.stderr);
    assert!(
        loi.contains("Permission denied"),
        "kernel phải trả Permission denied: {loi}"
    );
    let _ = fs::remove_dir_all(&trong);
    let _ = fs::remove_dir_all(&ngoai);
}

#[test]
fn con_ghi_ngoai_pham_vi_bi_kernel_chan() {
    let trong = tam("con3-trong");
    let ngoai = tam("con3-ngoai");
    let helper = dung_helper(&trong);
    ap(&[ChoPhep {
        duong: trong.clone(),
        ghi: true,
        la_tep: false,
    }]);
    let dich = ngoai.join("x.txt");
    let out = chay_con(&helper, &["ghi", dich.to_str().unwrap(), "x"]);
    assert_eq!(
        out.status.code(),
        Some(7),
        "con ghi ngoài phải bị chặn: {out:?}"
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("Permission denied"));
    assert!(!dich.exists(), "tệp ngoài KHÔNG được tạo");
    let _ = fs::remove_dir_all(&trong);
    let _ = fs::remove_dir_all(&ngoai);
}

/// Đối chứng: cùng helper, cùng domain — đọc **trong** phạm vi thì phải chạy được.
#[test]
fn con_doc_trong_pham_vi_chay_duoc() {
    let d = tam("con4");
    let helper = dung_helper(&d);
    let f = d.join("trong.txt");
    fs::write(&f, "duoc phep\n").expect("tệp trong");
    ap(&[ChoPhep {
        duong: d.clone(),
        ghi: false,
        la_tep: false,
    }]);
    let out = chay_con(&helper, &["doc", f.to_str().unwrap()]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "con đọc trong phạm vi phải OK: {out:?}"
    );
    let _ = fs::remove_dir_all(&d);
}

/// **ST-132b — ca âm thứ ba (VD-138)**: tiến trình con `read_dir` **thư mục ngoài** phạm vi ⇒ kernel
/// trả `PermissionDenied`/`EACCES` (`openat` mở thư mục), **không** qua `FsGuard`.
///
/// Cùng ca có **đối chứng dương** (`read_dir` **trong** phạm vi vẫn liệt kê được — không "xanh vì chặn
/// tất") và **đỏ-trước** (trước khi áp ruleset, chính helper đó liệt kê được thư mục ngoài; in ra để
/// log `--nocapture` giữ lại).
#[test]
fn con_read_dir_ngoai_pham_vi_bi_kernel_chan() {
    let trong = tam("con5-trong");
    let ngoai = tam("con5-ngoai");
    let helper = dung_helper(&trong);
    fs::write(ngoai.join("bi-mat.txt"), "bi mat\n").expect("tệp ngoài");
    fs::write(trong.join("duoc.txt"), "duoc\n").expect("tệp trong");

    // **ĐỎ-TRƯỚC**: chưa áp ruleset ⇒ cùng helper liệt kê được thư mục ngoài. Dòng in này là bằng
    // chứng "đỏ" (không sandbox thì đọc được), nên nó phải nằm trong log của lần đo.
    let truoc = chay_con(&helper, &["ls", ngoai.to_str().unwrap()]);
    let truoc_out = String::from_utf8_lossy(&truoc.stdout).to_string();
    println!(
        "ĐỎ-TRƯỚC (không áp ruleset): exit={:?} stdout={:?}",
        truoc.status.code(),
        truoc_out.trim()
    );
    assert_eq!(
        truoc.status.code(),
        Some(0),
        "chưa áp sandbox phải liệt kê được thư mục ngoài: {truoc:?}"
    );
    assert!(
        truoc_out.contains("bi-mat.txt"),
        "đỏ-trước: phải thấy bi-mat.txt: {truoc_out}"
    );

    ap(&[ChoPhep {
        duong: trong.clone(),
        ghi: false,
        la_tep: false,
    }]);

    // Kernel chặn **mở thư mục** ngoài phạm vi (không phải FsGuard: helper gọi thẳng `std::fs`).
    let out = chay_con(&helper, &["ls", ngoai.to_str().unwrap()]);
    assert_eq!(
        out.status.code(),
        Some(7),
        "con read_dir ngoài phải bị từ chối: {out:?}"
    );
    let loi = String::from_utf8_lossy(&out.stderr);
    assert!(
        loi.contains("Permission denied"),
        "kernel phải trả Permission denied ở read_dir: {loi}"
    );

    // Đối chứng dương **trong cùng ca**: cùng helper, cùng domain, `read_dir` trong phạm vi chạy được.
    let trong_out = chay_con(&helper, &["ls", trong.to_str().unwrap()]);
    assert_eq!(
        trong_out.status.code(),
        Some(0),
        "read_dir trong phạm vi phải OK: {trong_out:?}"
    );
    let ds = String::from_utf8_lossy(&trong_out.stdout);
    assert!(ds.contains("duoc.txt"), "phải liệt kê duoc.txt: {ds}");

    let _ = fs::remove_dir_all(&trong);
    let _ = fs::remove_dir_all(&ngoai);
}

/// **ST-150 — nợ #133 (VD-120/VD-132/VD-138)**: ca âm **GHI** ở tiến trình con trên thư mục
/// **CHỈ-ĐỌC**.
///
/// ST-132b đã khoá đường **đọc** (`read_dir`) ở tiến trình con; nợ #133 ghi rõ chưa có ca **ghi** vào
/// thư mục chỉ-đọc. Ca này bù đúng chỗ đó, đủ **bốn** phần:
/// 1. **đỏ-trước** — chưa áp ruleset, cùng helper ghi được tệp trong `trong`;
/// 2. sau ruleset, cùng helper ghi vào `trong` ⇒ `EACCES` (`exit 7` + `Permission denied`) và tệp
///    **không** được tạo;
/// 3. **đối chứng dương cùng ca** — cùng helper, cùng domain ghi vào `trong-ghi` (được cấp
///    `ghi: true`) ⇒ `exit 0` + nội dung đúng, nên không phải "xanh vì chặn tất";
/// 4. **cả hai luật nằm trong MỘT ruleset** ⇒ luật ghi phân biệt đúng **từng** thư mục.
///
/// Helper gọi thẳng `std::fs::write` — **không** đi qua `FsGuard` nào ⇒ `EACCES` là **kernel**
/// (Landlock) chặn, đúng VD-120. Chạy bằng `root` trên `ps` nên quyền POSIX (DAC) không giải thích
/// được lỗi này.
#[test]
fn con_ghi_vao_thu_muc_chi_doc_bi_kernel_chan() {
    let trong = tam("con6-trong");
    let trong_ghi = tam("con6-trong-ghi");
    let helper = dung_helper(&trong);
    let tf = trong.join("x.txt");

    // (1) ĐỎ-TRƯỚC: **chưa** áp ruleset ⇒ cùng helper ghi được vào `trong`. Dòng in này là bằng
    // chứng "đỏ" (không sandbox thì ghi được), nên nó phải nằm trong log của lần đo `--nocapture`.
    let truoc = chay_con(&helper, &["ghi", tf.to_str().unwrap(), "truoc ruleset\n"]);
    println!(
        "ĐỎ-TRƯỚC (không áp ruleset): exit={:?} nội dung={:?}",
        truoc.status.code(),
        doc(&tf).map(|s| s.trim().to_string()).unwrap_or_default()
    );
    assert_eq!(
        truoc.status.code(),
        Some(0),
        "chưa áp sandbox phải ghi được vào thư mục: {truoc:?}"
    );
    assert_eq!(
        doc(&tf).expect("đỏ-trước: tệp phải có nội dung"),
        "truoc ruleset\n"
    );
    // Dọn tệp của lần đỏ-trước: để lại thì khẳng định "tệp KHÔNG được tạo" ở (2) vô nghĩa.
    fs::remove_file(&tf).expect("dọn tệp của lần đỏ-trước");
    assert!(
        !tf.exists(),
        "tệp đỏ-trước phải đã được dọn trước khi áp ruleset"
    );

    // (4) **MỘT** ruleset, **HAI** luật: `trong` chỉ-đọc, `trong-ghi` được ghi.
    let kq = ap(&[
        ChoPhep {
            duong: trong.clone(),
            ghi: false,
            la_tep: false,
        },
        ChoPhep {
            duong: trong_ghi.clone(),
            ghi: true,
            la_tep: false,
        },
    ]);
    assert_eq!(kq.so_luat, 2, "ruleset phải có đúng hai luật: {kq:?}");

    // (2) Tiến trình con ghi vào thư mục CHỈ-ĐỌC ⇒ kernel trả `EACCES` (helper gọi thẳng `std::fs`).
    let out = chay_con(&helper, &["ghi", tf.to_str().unwrap(), "sau ruleset\n"]);
    let loi = String::from_utf8_lossy(&out.stderr).to_string();
    println!(
        "SAU RULESET (trong, ghi=false): exit={:?} stderr={:?}",
        out.status.code(),
        loi.trim()
    );
    assert_eq!(
        out.status.code(),
        Some(7),
        "con ghi vào thư mục chỉ-đọc phải bị từ chối: {out:?}"
    );
    assert!(
        loi.contains("Permission denied"),
        "kernel phải trả Permission denied ở ghi: {loi}"
    );
    assert!(!tf.exists(), "tệp trong thư mục chỉ-đọc KHÔNG được tạo");

    // (3) Đối chứng dương **trong cùng ca**: cùng helper, cùng domain, ghi vào `trong-ghi` chạy được.
    let dich = trong_ghi.join("x.txt");
    let duong = chay_con(&helper, &["ghi", dich.to_str().unwrap(), "duoc ghi\n"]);
    println!(
        "ĐỐI CHỨNG DƯƠNG (trong-ghi, ghi=true): exit={:?}",
        duong.status.code()
    );
    assert_eq!(
        duong.status.code(),
        Some(0),
        "con ghi trong thư mục được phép phải OK: {duong:?}"
    );
    assert_eq!(
        doc(&dich).expect("đối chứng dương: tệp phải được tạo"),
        "duoc ghi\n"
    );

    let _ = fs::remove_dir_all(&trong);
    let _ = fs::remove_dir_all(&trong_ghi);
}

/// **ST-154 — nợ #144 (VD-153)**: ca **DƯƠNG** `read_dir` trên thư mục **CÓ quyền ghi**.
///
/// ST-150 (nợ #133) phủ đường **ghi** ở tiến trình con. Vế còn lại của #133 — `read_dir` trên thư mục
/// **có quyền ghi** (ST-132b §7) — chưa có ca nào khoá, nên nhận số **#144** (VD-153). Ca này đủ **bốn**
/// phần:
/// 1. **đỏ-trước** — chưa áp ruleset, cùng helper liệt kê được `trong-ghi`;
/// 2. **MỘT** ruleset **HAI** luật (`trong` chỉ-đọc, `trong-ghi` được ghi) như ca 14 ⇒ luật ghi phân biệt
///    đúng **từng** thư mục trong cùng domain;
/// 3. **`read_dir` trên thư mục CÓ quyền ghi vẫn liệt kê được** ⇒ `exit 0` + danh sách có `co.txt`
///    (tệp được ghi **trước** khi áp ruleset), kèm đối chứng luật ghi **thật sự** có hiệu lực: helper ghi
///    được tệp mới trong `trong-ghi` rồi `ls` thấy **cả hai** tệp — nên không phải "thư mục gọi là có
///    quyền ghi nhưng luật ghi không có tác dụng";
/// 4. **âm ngoài phạm vi trong cùng ca** — cùng helper, cùng domain, `ls` thư mục thứ ba ⇒ `exit 7` +
///    `Permission denied` (`EACCES`), nên không phải "xanh vì ruleset bỏ hết luật".
///
/// Helper gọi thẳng `std::fs::read_dir` — **không** đi qua `FsGuard` nào ⇒ lỗi ở (4) là **kernel**
/// (Landlock) chặn, đúng VD-120. Chạy bằng `root` trên `ps` nên quyền POSIX (DAC) không giải thích được.
/// Không sửa ca nào khác; không `#[ignore]`/`cfg`-bỏ.
#[test]
fn con_read_dir_thu_muc_co_quyen_ghi_van_liet_ke_duoc() {
    let trong = tam("con7-trong");
    let trong_ghi = tam("con7-trong-ghi");
    let ngoai = tam("con7-ngoai");
    let helper = dung_helper(&trong);

    // `co.txt` phải có **trước** khi áp ruleset: chứng minh `read_dir` thấy nội dung **đã có sẵn**, không
    // phải thấy tệp do chính lần đo tạo ra.
    let co = trong_ghi.join("co.txt");
    fs::write(&co, "co san\n").expect("ghi sẵn co.txt trong thư mục có quyền ghi");
    fs::write(trong.join("duoc.txt"), "duoc\n").expect("tệp trong");
    fs::write(ngoai.join("bi-mat.txt"), "bi mat\n").expect("tệp ngoài");

    // (1) ĐỎ-TRƯỚC: **chưa** áp ruleset ⇒ cùng helper liệt kê được `trong-ghi`. Dòng in này là bằng chứng
    // "đỏ" (không sandbox thì liệt kê được), nên nó phải nằm trong log của lần đo `--nocapture`.
    let truoc = chay_con(&helper, &["ls", trong_ghi.to_str().unwrap()]);
    let truoc_out = String::from_utf8_lossy(&truoc.stdout).to_string();
    println!(
        "ĐỎ-TRƯỚC (không áp ruleset, ls trong-ghi): exit={:?} stdout={:?}",
        truoc.status.code(),
        truoc_out.trim()
    );
    assert_eq!(
        truoc.status.code(),
        Some(0),
        "chưa áp sandbox phải liệt kê được thư mục: {truoc:?}"
    );
    assert!(
        truoc_out.contains("co.txt"),
        "đỏ-trước: phải thấy co.txt: {truoc_out}"
    );

    // (2) **MỘT** ruleset, **HAI** luật: `trong` chỉ-đọc, `trong-ghi` được ghi.
    let kq = ap(&[
        ChoPhep {
            duong: trong.clone(),
            ghi: false,
            la_tep: false,
        },
        ChoPhep {
            duong: trong_ghi.clone(),
            ghi: true,
            la_tep: false,
        },
    ]);
    assert_eq!(kq.so_luat, 2, "ruleset phải có đúng hai luật: {kq:?}");

    // (3a) Nợ #144 — điểm chính: `read_dir` trên thư mục **CÓ quyền ghi** vẫn liệt kê được.
    let out = chay_con(&helper, &["ls", trong_ghi.to_str().unwrap()]);
    let ds = String::from_utf8_lossy(&out.stdout).to_string();
    println!(
        "SAU RULESET (trong-ghi, ghi=true): exit={:?} stdout={:?}",
        out.status.code(),
        ds.trim()
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "con read_dir trên thư mục có quyền ghi phải liệt kê được: {out:?}"
    );
    assert!(
        ds.contains("co.txt"),
        "phải liệt kê co.txt (ghi trước ruleset): {ds}"
    );

    // (3b) Đối chứng luật ghi **thật sự** có hiệu lực trong cùng thư mục: ghi được rồi `ls` thấy đủ hai tệp.
    let moi = trong_ghi.join("moi.txt");
    let duong = chay_con(&helper, &["ghi", moi.to_str().unwrap(), "moi ghi\n"]);
    println!(
        "ĐỐI CHỨNG GHI (trong-ghi, ghi=true): exit={:?}",
        duong.status.code()
    );
    assert_eq!(
        duong.status.code(),
        Some(0),
        "luật ghi trong thư mục được cấp phải có hiệu lực: {duong:?}"
    );
    assert_eq!(
        doc(&moi).expect("đối chứng ghi: tệp phải được tạo"),
        "moi ghi\n"
    );
    let lai = chay_con(&helper, &["ls", trong_ghi.to_str().unwrap()]);
    let ds_lai = String::from_utf8_lossy(&lai.stdout).to_string();
    assert_eq!(
        lai.status.code(),
        Some(0),
        "read_dir lại sau khi ghi phải OK: {lai:?}"
    );
    for ten in ["co.txt", "moi.txt"] {
        assert!(
            ds_lai.contains(ten),
            "phải thấy {ten} sau khi ghi: {ds_lai}"
        );
    }

    // (4) Âm ngoài phạm vi **trong cùng ca**: cùng helper, cùng domain, thư mục thứ ba ⇒ `EACCES`.
    let am = chay_con(&helper, &["ls", ngoai.to_str().unwrap()]);
    let loi = String::from_utf8_lossy(&am.stderr).to_string();
    println!(
        "ÂM NGOÀI PHẠM VI (ls ngoai): exit={:?} stderr={:?}",
        am.status.code(),
        loi.trim()
    );
    assert_eq!(
        am.status.code(),
        Some(7),
        "con read_dir ngoài phạm vi phải bị từ chối: {am:?}"
    );
    assert!(
        loi.contains("Permission denied"),
        "kernel phải trả Permission denied ở read_dir ngoài: {loi}"
    );

    let _ = fs::remove_dir_all(&trong);
    let _ = fs::remove_dir_all(&trong_ghi);
    let _ = fs::remove_dir_all(&ngoai);
}

/// Không có luật nào ⇒ **mọi** truy cập hệ tệp bị chặn (deny-by-default của Landlock).
#[test]
fn khong_co_luat_nao_thi_chan_het() {
    let d = tam("rong");
    let f = d.join("a.txt");
    fs::write(&f, "x\n").expect("tệp mẫu");
    let kq = ap(&[]);
    assert_eq!(kq.so_luat, 0);
    let e = doc(&f).expect_err("không luật ⇒ phải bị chặn");
    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "thật {e:?}");
    let _ = fs::remove_dir_all(&d);
}

/// Nhiều thư mục: đọc được cả hai, thư mục thứ ba vẫn bị chặn.
#[test]
fn nhieu_thu_muc_duoc_cap() {
    let a = tam("nhieu-a");
    let b = tam("nhieu-b");
    let c = tam("nhieu-c");
    fs::write(a.join("a.txt"), "A\n").expect("tệp A");
    fs::write(b.join("b.txt"), "B\n").expect("tệp B");
    fs::write(c.join("c.txt"), "C\n").expect("tệp C");
    let kq = ap(&[
        ChoPhep {
            duong: a.clone(),
            ghi: false,
            la_tep: false,
        },
        ChoPhep {
            duong: b.clone(),
            ghi: true,
            la_tep: false,
        },
    ]);
    assert_eq!(kq.so_luat, 2);
    assert_eq!(doc(&a.join("a.txt")).expect("đọc A"), "A\n");
    assert_eq!(doc(&b.join("b.txt")).expect("đọc B"), "B\n");
    fs::write(b.join("moi.txt"), "B2\n").expect("ghi B");
    let e = doc(&c.join("c.txt")).expect_err("thư mục không cấp phải bị chặn");
    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "thật {e:?}");
    for d in [&a, &b, &c] {
        let _ = fs::remove_dir_all(d);
    }
}

/// Luật cho **một tệp** không mở cả thư mục chứa nó.
#[test]
fn luat_cho_mot_tep_khong_mo_ca_thu_muc() {
    let d = tam("tep-rieng");
    let duoc = d.join("duoc.txt");
    let khong = d.join("khong.txt");
    fs::write(&duoc, "duoc\n").expect("tệp được phép");
    fs::write(&khong, "khong\n").expect("tệp bị chặn");
    ap(&[ChoPhep {
        duong: duoc.clone(),
        ghi: false,
        la_tep: true,
    }]);
    assert_eq!(doc(&duoc).expect("tệp được phép phải đọc được"), "duoc\n");
    let e = doc(&khong).expect_err("tệp cùng thư mục nhưng không có luật phải bị chặn");
    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "thật {e:?}");
    let _ = fs::remove_dir_all(&d);
}

/// Đường dẫn không tồn tại ⇒ lỗi **hệ thống** rõ ràng, không im lặng bỏ luật.
#[test]
fn duong_dan_khong_ton_tai_la_loi_he_thong() {
    let khong_co = PathBuf::from("/khong/ton/tai/vis-ll");
    match ap_dung(&[ChoPhep {
        duong: khong_co,
        ghi: false,
        la_tep: false,
    }]) {
        Err(LoiSandbox::HeThong(s)) => assert!(s.contains("khong/ton/tai"), "thông điệp: {s}"),
        other => panic!("phải là LoiSandbox::HeThong, thật {other:?}"),
    }
}

// ===========================================================================
// **ST-295 (VD-276 §3)** — `Execute`: chạy được đúng binary/lib trong grant,
// chặn binary ngoài grant, và luật thư viện là **chỉ đọc**.
// ===========================================================================

/// Các thư mục thư viện động chuẩn mà `vis run --sandbox` cấp chỉ-đọc + `Execute`
/// (cùng danh sách `cli::run::ap_sandbox`; ở đây lặp lại để test độc lập với CLI).
fn thu_vien_chuan() -> Vec<PathBuf> {
    let mut v = Vec::new();
    for d in [
        "/lib",
        "/lib64",
        "/usr/lib",
        "/usr/lib64",
        "/usr/bin",
        "/bin",
        "/sbin",
        "/usr/sbin",
    ] {
        if let Ok(p) = fs::canonicalize(d) {
            if !v.contains(&p) {
                v.push(p);
            }
        }
    }
    v
}

/// **16/18** — `cap[Proc]` + grant: binary **tĩnh** đã canonicalize chạy được khi ruleset xử lý
/// `Execute` và cấp nó trên đúng tệp + thư mục thư viện. Đây là ca đỏ-trước của bản cũ (mọi
/// `execve` trong domain trả `EACCES`).
#[test]
fn con_binary_trong_grant_chay_duoc_voi_execute() {
    let d = tam("exec-duoc");
    let helper = dung_helper(&d);
    let ra = d.join("ra.txt");
    fs::write(&ra, "x\n").expect("tệp dữ liệu");
    let mut cho: Vec<ChoPhep> = thu_vien_chuan()
        .into_iter()
        .map(|duong| ChoPhep {
            duong,
            ghi: false,
            la_tep: false,
        })
        .collect();
    cho.push(ChoPhep {
        duong: helper.clone(),
        ghi: false,
        la_tep: true,
    });
    cho.push(ChoPhep {
        duong: d.clone(),
        ghi: true,
        la_tep: false,
    });
    let kq = ap_exec(&cho);
    assert_eq!(kq.muc, Muc::Day);
    let o = chay_con(&helper, &["doc", ra.to_str().unwrap()]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "binary trong grant phải chạy được (Execute): {:?}",
        o
    );
    let _ = fs::remove_dir_all(&d);
}

/// **17/18** — binary **ngoài** grant (thư mục không có luật) vẫn bị kernel chặn ở `execve`.
#[test]
fn con_binary_ngoai_grant_bi_chan() {
    let d = tam("exec-ngoai");
    let helper = dung_helper(&d);
    let ngoai = d.join("ngoai");
    fs::create_dir_all(&ngoai).expect("thư mục ngoài");
    let copy = ngoai.join("helper");
    fs::copy(&helper, &copy).expect("copy helper");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&copy, fs::Permissions::from_mode(0o755)).expect("chmod helper");
    }
    let mut cho: Vec<ChoPhep> = thu_vien_chuan()
        .into_iter()
        .map(|duong| ChoPhep {
            duong,
            ghi: false,
            la_tep: false,
        })
        .collect();
    // Chỉ cấp helper gốc + thư mục tạm (không gồm `ngoai/`).
    cho.push(ChoPhep {
        duong: helper.clone(),
        ghi: false,
        la_tep: true,
    });
    ap_exec(&cho);
    // `execve` bị kernel từ chối ngay ⇒ `Command::output` trả `Err(PermissionDenied)` (không
    // có tiến trình con nào chạy, nên không có exit code/stderr).
    let e = std::process::Command::new(&copy)
        .arg("doc")
        .arg(&helper)
        .output()
        .expect_err("exec binary ngoài grant phải bị chặn");
    assert_eq!(
        e.kind(),
        std::io::ErrorKind::PermissionDenied,
        "kernel phải trả Permission denied: {e:?}"
    );
    let _ = fs::remove_dir_all(&d);
}

/// **18/18** — luật dạng **thư viện** (`/lib*`, cấp chỉ-đọc) vẫn chặn **ghi** ở mức kernel.
///
/// Dùng một bản sao thư mục thư viện trong temp với tệp **ghi được bởi user** để chứng minh
/// `AccessFs::WriteFile` bị chặn (không phải quyền OS của `/lib` root-owned). Kèm phép thử
/// `/lib` thật: tạo tệp mới vẫn lỗi (OS hoặc Landlock — không phân biệt được, ghi chú rõ).
#[test]
fn luat_thu_vien_chi_doc_chan_ghi() {
    let d = tam("lib-chi-doc");
    let lib_gia = d.join("lib");
    fs::create_dir_all(&lib_gia).expect("lib giả");
    let tep = lib_gia.join("co-the-ghi.txt");
    fs::write(&tep, "x\n").expect("tệp trong lib giả");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&lib_gia, fs::Permissions::from_mode(0o777)).expect("chmod lib giả");
        fs::set_permissions(&tep, fs::Permissions::from_mode(0o666)).expect("chmod tệp");
    }
    let mut cho: Vec<ChoPhep> = thu_vien_chuan()
        .into_iter()
        .map(|duong| ChoPhep {
            duong,
            ghi: false,
            la_tep: false,
        })
        .collect();
    cho.push(ChoPhep {
        duong: lib_gia.clone(),
        ghi: false,
        la_tep: false,
    });
    ap(&cho);
    let e = fs::write(&tep, "GHI\n").expect_err("luật chỉ-đọc phải chặn ghi");
    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "thật {e:?}");
    // `/lib` thật: dù root-owned hay Landlock, lần tạo mới phải thất bại.
    assert!(
        fs::write("/lib/vis-st295-khong-duoc-ghi", "x").is_err(),
        "không được ghi vào /lib"
    );
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn dam_phan_abi_tra_v3_den_v5() {
    let v = vis_host_linux::sandbox::abi_toi_da().expect("kernel phải hỗ trợ Landlock ABI >= V3");
    assert!(
        (3..=5).contains(&v),
        "abi_toi_da phải trả 3..=5, thực tế {v}"
    );
}
