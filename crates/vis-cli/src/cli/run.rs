// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-116b**: helper `vis run` (thoát/quyền/run-dry) — tách khỏi `main.rs`; `run_run` ở lại main
//! để giữ nguyên `cache::khoa_multi` (ca `cache_fastpath` kiểm `main.rs`).

use crate::*;
use std::process::ExitCode;

/// **VD-270**: cách dùng `vis run` — stderr + exit **2**.
///
/// Đường tệp giữ **nguyên văn**; dòng `--stdin` nêu nguồn ảo `-`, việc **không** đọc/ghi cache,
/// luật thoát như đường tệp và ba cờ **cần đường dẫn tệp** bị từ chối (`--dump-bytecode`,
/// `--dump-deps`, `--dry`).
pub(crate) fn usage_run_text() -> String {
    let mut s = String::new();
    s.push_str("dùng: vis run [--tap] [--interp] [--workers <N>] [--stdin] [--time] [--max-budget <N>|--unlimited-budget] [--dump-bytecode] [--dump-deps] [--dry] [--sandbox] [--sandbox-check] [--strict-caps] [--no-strict-caps] [--audit-caps] [--grant tên=path] [--no-cache] [--sqlite-debug] [--lang vi|en|ja|zh|ko] [-e <mã>|--stdin] [--no-extern] [<tệp.vis>] [-- args…]\n  --lang vi|en|ja|zh|ko: ngôn ngữ câu chẩn đoán (CLI > VIS_LANG > vi; mặc định vi byte-identical)
  --stdin: đọc UTF-8 từ stdin, chạy như một tệp script ảo tên `-`; không nhận tệp, không đọc/ghi cache; thoát như đường tệp (0 sạch / 1 `Result::Err` / 2 lỗi dùng–kiểu / 101 trap); `--tap` báo `ok|not ok 1 - -`; `--dump-bytecode`/`--dump-deps`/`--dry` không đi với `--stdin`\n  --workers <N>: số worker evaluator cho tác vụ CPU (mặc định 1 = đường cũ; N >= 1; N>1 dùng WorkerPool, ngân sách phiên dùng chung). Biến môi trường VIS_WORKERS=1|<N>|auto (ưu tiên --workers)\n  --max-budget <N>: ngân sách thực thi ngữ nghĩa cho lần chạy (mặc định 40000000 đơn vị; vượt ⇒ `VS0510`, exit 101); `N` là số nguyên dương\n  --unlimited-budget: tắt giới hạn ngân sách ngữ nghĩa cho workload hợp lệ dài hơn (hàng rào fuel của VM vẫn giữ)\n  --time: in **một** dòng `# time: <ms> ms` (hoặc `# time: <us> us` khi < 1 ms) ra stderr; đo **đồng hồ tường** quanh **đúng lời gọi runtime** (không tính nạp/parse/tyck/codegen/cache/sandbox, không tính lúc in kết quả); chỉ in khi runtime **đã chạy** (lỗi trước khi chạy ⇒ không có dòng); với `--tap`, dòng này là chú thích TAP, in **sau** dòng `ok|not ok`\n  --strict-caps: mọi truy cập `std/fs`/`std/net` và tiến trình ngoài (`cap[Proc]`) phải nằm trong `cap` đã khai (**mặc định: bật siết** — VD-124/ST-409e)\n  --no-strict-caps: tắt siết tường minh; chương trình dùng gói `use pkg/...` sẽ in **một** dòng cảnh báo ra stderr\n  --audit-caps: ghi nhận ra stderr các truy cập thiếu cap[Dir]/cap[Net]/cap[Proc] mà không chặn thực thi (mâu thuẫn --strict-caps)\n  -e <mã>: chạy mã nguồn trực tiếp (khẳng định không kèm tệp; tắt cache như --stdin)
  --no-extern: tắt các mô-đun ngoài (std.*/pkg) — chỉ lõi ngôn ngữ
  --explain-perms: in nhật ký quyền (cấp/bị chặn), cảnh báo connection DB rò khi kết thúc phiên; **không** in banner SQLite (dùng --sqlite-debug)
  --sqlite-debug: in banner phiên bản SQLite + thông điệp thô từ SQLite (có thể chứa SQL fragment/bound values; mặc định: chỉ mã lỗi)");
    s.push('\n');
    s
}

pub(crate) fn usage_run() -> ExitCode {
    eprint!("{}", usage_run_text());
    ExitCode::from(2)
}

pub(crate) fn usage_run_ok() -> ExitCode {
    print!("{}", usage_run_text());
    ExitCode::SUCCESS
}

/// **ST-290 (VD-273)** — lựa chọn ngân sách của `vis run`. `MacDinh` giữ `BUDGET_DEFAULT` (40M).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NganSach {
    MacDinh,
    GioiHan(u64),
    KhongGioiHan,
}

/// Đọc giá trị `--max-budget <N>`: số nguyên dương thập phân; `0`, rỗng hoặc tràn `u64` ⇒ lỗi dùng.
pub(crate) fn doc_gioi_han(s: &str) -> Result<u64, String> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("`--max-budget {s}` phải là số nguyên dương"));
    }
    let n: u64 = s
        .parse()
        .map_err(|_| format!("`--max-budget {s}` vượt miền u64"))?;
    if n == 0 {
        return Err(
            "`--max-budget` phải > 0 (dùng `--unlimited-budget` để bỏ giới hạn)".to_string(),
        );
    }
    Ok(n)
}

/// **ST-290 (VD-273)** — áp lựa chọn ngân sách vào chính sách phiên (**một nguồn** cho interp
/// và VM). Gọi **trước** khi chạy; mặc định không đụng gì (giữ `BUDGET_DEFAULT`).
pub(crate) fn ap_ngan_sach(chon: NganSach) {
    match chon {
        NganSach::MacDinh => {}
        NganSach::GioiHan(n) => vis_runtime::rt::fee::dat_gioi_han(n),
        NganSach::KhongGioiHan => vis_runtime::rt::fee::bo_gioi_han(),
    }
}

/// **VD-270**: định dạng **một** dòng `vis run --time`.
///
/// `us` là số **micro-giây** đồng hồ tường đã đo. `>= 1000` ⇒ in mili-giây (**chia nguyên**,
/// làm tròn xuống); ngược lại in micro-giây. Đơn vị ASCII `ms`/`us` để máy đọc; luôn đúng một
/// dòng, không phụ thuộc ngôn ngữ/`--tap`.
pub(crate) fn dong_thoi_gian(us: u128) -> String {
    if us >= 1000 {
        format!("# time: {} ms", us / 1000)
    } else {
        format!("# time: {us} us")
    }
}

/// **ST-418c (VD-499)**: chọn định dạng thời gian (`VIS_TIME_US=1` => µs).
pub(crate) fn dinh_dang_thoi_gian(us: u128) -> String {
    if std::env::var("VIS_TIME_US").as_deref() == Ok("1") {
        format!("# time: {us} us")
    } else {
        dong_thoi_gian(us)
    }
}

/// **VD-270**: in dòng thời gian ra **stderr** khi `--time` **và** runtime đã thực sự chạy
/// (`us = Some`). Lỗi trước khi chạy (đọc/parse/tyck/codegen) ⇒ `None` ⇒ **không** in, để dòng
/// này không bị hiểu nhầm là thời gian của một chương trình chưa chạy.
pub(crate) fn in_thoi_gian(bat: bool, us: Option<u128>) {
    if bat {
        if let Some(us) = us {
            eprintln!("{}", dinh_dang_thoi_gian(us));
        }
    }
}

/// **VD-270**: `vis run --stdin` — đọc **toàn bộ** stdin theo UTF-8. Lỗi đọc hoặc byte không hợp
/// UTF-8 là lỗi **đầu vào/dùng** ⇒ stderr + exit **2** (không in TAP), như `vis check --stdin`.
pub(crate) fn doc_stdin() -> Result<String, ExitCode> {
    let raw = match crate::cli::fmt::doc_stdin_bytes(crate::cli::fmt::TRAN_STDIN_BYTES) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("vis run: không đọc được stdin: {e}");
            return Err(ExitCode::from(2));
        }
    };
    String::from_utf8(raw).map_err(|_| {
        eprintln!("vis run: stdin không phải UTF-8 hợp lệ");
        ExitCode::from(2)
    })
}

/// **ST-72b**: lỗi **vượt quyền** (`VS0604`, message đánh dấu `[quyền]`) là lỗi **môi trường/dùng**
/// ⇒ exit **2** (yêu cầu ST-72b).
///
/// **R9 (VD-178, C1)**: lỗi **lúc chạy** có mã (`VS05xx`) ⇒ exit **101** (panic), không phải 1.
/// `VS0604` **không do quyền** (thiếu host) vẫn exit **1** như trước.
pub(crate) fn ma_thoat_khi_loi(diags: &[(String, u32, u32, String)]) -> u8 {
    if diags.iter().any(|d| d.3.starts_with("[quyền]")) {
        2
    } else if diags.iter().any(|d| d.0.starts_with("VS05")) {
        101
    } else {
        1
    }
}

/// **ST-1121** — mở chỉ-đọc O_NONBLOCK trên Unix để khe metadata→open không treo FIFO.
#[cfg(all(
    unix,
    any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
))]
fn mo_tran_ngan(p: &std::path::Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    #[cfg(any(target_os = "linux", target_os = "android"))]
    const O_NONBLOCK: i32 = 0o4000;
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    const O_NONBLOCK: i32 = 0x0004;
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(p)
}

#[cfg(not(all(
    unix,
    any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
)))]
fn mo_tran_ngan(p: &std::path::Path) -> std::io::Result<std::fs::File> {
    std::fs::File::open(p)
}

/// **ST-1099** — đọc tệp nhỏ có trần `max` byte (FIFO/thiết bị không treo, quá trần lỗi).
/// **ST-1121**: kiểm lại loại/cỡ trên handle sau khi mở (O_NONBLOCK trên Unix).
fn doc_tran_ngan(p: &std::path::Path, max: usize) -> std::io::Result<String> {
    use std::io::Read;
    let md = std::fs::metadata(p)?;
    if !md.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    let f = mo_tran_ngan(p)?;
    let md2 = f.metadata()?;
    if !md2.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    if md2.len() > max as u64 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("vượt trần {max} byte"),
        ));
    }
    let mut b = Vec::new();
    f.take(max as u64 + 1).read_to_end(&mut b)?;
    if b.len() > max {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("vượt trần {max} byte"),
        ));
    }
    String::from_utf8(b).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        )
    })
}

/// **ST-73 (VD-107)**: probe Landlock **chỉ đọc tệp** (không syscall, không `unsafe`).
/// Trả `(dòng in, mã thoát)`: Linux có ⇒ 0, không ⇒ 3, không đọc được ⇒ 4; nền khác ⇒ 3.
pub(crate) fn probe_landlock() -> (String, u8) {
    let os = std::env::consts::OS;
    if os != "linux" {
        return (format!("landlock: không hỗ trợ trên {os}"), 3);
    }
    match doc_tran_ngan(std::path::Path::new("/sys/kernel/security/lsm"), 8192) {
        Ok(raw) => {
            let lsm: Vec<String> = raw
                .trim()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let co = lsm.iter().any(|x| x == "landlock");
            #[cfg(target_os = "linux")]
            let abi_str = if co {
                vis_host_linux::sandbox::abi_toi_da()
                    .map(|v| format!(", ABI=V{v}"))
                    .unwrap_or_default()
            } else {
                String::new()
            };
            #[cfg(not(target_os = "linux"))]
            let abi_str = String::new();
            (
                format!(
                    "landlock: {} (LSM: {}{})",
                    if co { "có" } else { "không" },
                    lsm.join(","),
                    abi_str
                ),
                if co { 0 } else { 3 },
            )
        }
        Err(e) => (format!("landlock: không rõ ({e})"), 4),
    }
}

/// `vis run --sandbox-check`: in **stdout** 3 dòng chẩn đoán, exit theo probe, **không** chạy.
pub(crate) fn in_sandbox_check(
    caps: &[quyen::CapKhai],
    strict_caps: bool,
    no_strict_caps: bool,
) -> ExitCode {
    let (dong_landlock, ma) = probe_landlock();
    println!("{dong_landlock}");
    // ST-409b (VD-475, ADR-014 #33): strict-caps mặc định toàn cục trên v2.0.
    println!(
        "cưỡng chế runtime: {}",
        if no_strict_caps && !strict_caps {
            "tắt"
        } else {
            "bật"
        }
    );
    let mut dk: Vec<&str> = Vec::new();
    if caps.iter().any(|c| c.kind == "Dir" || c.kind == "File") {
        dk.push("fs");
    }
    if caps.iter().any(|c| c.kind == "Net") {
        dk.push("net");
    }
    println!(
        "cap điều kiện: {}",
        if dk.is_empty() {
            "không".to_string()
        } else {
            dk.join(",")
        }
    );
    if strict_caps || no_strict_caps {
        println!("strict-caps: {}", if strict_caps { "bật" } else { "tắt" });
    }
    ExitCode::from(ma)
}

/// **ST-72 (VD-106 (2))**: in danh sách quyền khai báo của `main` (từ **CST**), exit 0, không chạy.
///
/// Định dạng cố định (stdout **rỗng**; danh sách ra **stderr** như `--dump-deps`):
/// `tên: cap[Loại] đường-dẫn (write)`. Không có quyền ⇒ `(không khai báo quyền)`.
pub(crate) fn run_dry(
    tep: &str,
    text: &str,
    mode: Mode,
    // **ST-409e**: giữ tham số để API không đổi (`--strict-caps` = mặc định của `v2.0`, không còn
    // tác dụng riêng); trạng thái in ra lấy từ `no_strict_caps`.
    _strict_caps: bool,
    no_strict_caps: bool,
) -> ExitCode {
    let caps = quyen::ds_cap(text, mode);
    let _ = tep;
    // **ST-409e (`ADR-014` #33)**: trên `track/v2.0` mặc định **đã siết** ⇒ `--dry` luôn in trạng
    // thái cưỡng chế (nguồn sự thật là `no_strict_caps`), không phụ thuộc người dùng có truyền cờ
    // `--strict-caps` hay không.
    if caps.is_empty() {
        eprintln!("(không khai báo quyền)");
        eprintln!(
            "strict-caps: {}",
            if no_strict_caps { "tắt" } else { "bật" }
        );
        return ExitCode::SUCCESS;
    }
    for c in &caps {
        let quyen = if c.write { " (write)" } else { "" };
        if c.path.is_empty() {
            eprintln!("{}: cap[{}]{quyen}", c.name, c.kind);
        } else {
            eprintln!("{}: cap[{}] {}{quyen}", c.name, c.kind, c.path);
        }
    }
    eprintln!(
        "strict-caps: {}",
        if no_strict_caps { "tắt" } else { "bật" }
    );
    ExitCode::SUCCESS
}

/// **ST-132 (VD-120)**: `vis run --sandbox` — cưỡng chế quyền bằng **kernel** (Landlock) trên Linux.
///
/// Áp **sau** khi đã nạp xong chương trình/module và **trước** khi chạy: Landlock chỉ chặn được
/// truy cập phát sinh **sau** lời gọi. Chỉ **hệ tệp** (`cap[Dir]`/`cap[File]`); `cap[Net]` và
/// `cap[Proc]` vẫn cưỡng chế ở runtime như cũ.
///
/// Trả `Err(exit)` khi phải dừng: **3** = nền không hỗ trợ (giống `--sandbox-check`), **2** = lỗi
/// dựng luật (đường dẫn không tồn tại, kernel từ chối).
#[cfg(target_os = "linux")]
pub(crate) fn ap_sandbox(q: &quyen::Quyen) -> Result<(), ExitCode> {
    use vis_host_linux::sandbox::{ap_dung_voi_execute, ChoPhep, LoiSandbox, Muc};
    let mut cho: Vec<ChoPhep> = q
        .moc
        .iter()
        .filter(|c| (c.kind == "Dir" || c.kind == "File") && !c.root.is_empty())
        .map(|c| ChoPhep {
            duong: std::path::PathBuf::from(&c.root),
            ghi: c.write,
            la_tep: c.kind == "File",
        })
        .collect();
    // **ST-295 (VD-276 §3)** — `cap[Proc]` + `--grant`: mở **chỉ đọc + Execute** cho thư viện động
    // chuẩn và **đúng binary đã canonicalize**. Nhờ đó `--sandbox` không còn chặn oan mọi
    // `execve`; quyền chạy **lệnh nào** vẫn do allowlist runtime quyết định.
    if let Some(ds) = &q.allow_proc {
        let them = |ds: &mut Vec<ChoPhep>, duong: std::path::PathBuf, la_tep: bool| {
            let Ok(duong) = std::fs::canonicalize(duong) else {
                return;
            };
            let c = ChoPhep {
                duong,
                ghi: false,
                la_tep,
            };
            if !ds.contains(&c) {
                ds.push(c);
            }
        };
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
            them(&mut cho, std::path::PathBuf::from(d), false);
        }
        for b in ds {
            them(&mut cho, std::path::PathBuf::from(b), true);
        }
    }
    // Chỉ xử lý `Execute` khi có `cap[Proc]` + `--grant` (VD-276 §3); không grant ⇒ giữ tập quyền cũ.
    match ap_dung_voi_execute(&cho, q.allow_proc.is_some()) {
        Ok(kq) => {
            eprintln!("{}", kq.dong());
            if matches!(kq.muc, Muc::Khong) {
                eprintln!("sandbox: kernel KHÔNG cưỡng chế được (exit 3)");
                return Err(ExitCode::from(3));
            }
            Ok(())
        }
        Err(LoiSandbox::KhongHoTro(s)) => {
            eprintln!("sandbox: {s} (exit 3)");
            Err(ExitCode::from(3))
        }
        Err(e) => {
            eprintln!("sandbox: {e}");
            Err(ExitCode::from(2))
        }
    }
}

/// Nền không phải Linux: `--sandbox` **không** cưỡng chế được ⇒ exit **3** như `--sandbox-check`.
#[cfg(not(target_os = "linux"))]
pub(crate) fn ap_sandbox(_q: &quyen::Quyen) -> Result<(), ExitCode> {
    eprintln!(
        "sandbox: chỉ hỗ trợ trên Linux (nền này: {}) (exit 3)",
        std::env::consts::OS
    );
    Err(ExitCode::from(3))
}

#[cfg(test)]
mod vd270_tests {
    use super::{doc_tran_ngan, dong_thoi_gian};

    /// **VD-270**: biên đơn vị — dưới 1 ms là `us` (chia nguyên), từ 1 ms là `ms` (làm tròn xuống).
    #[test]
    fn dinh_dang_thoi_gian_theo_don_vi() {
        assert_eq!(dong_thoi_gian(0), "# time: 0 us");
        assert_eq!(dong_thoi_gian(1), "# time: 1 us");
        assert_eq!(dong_thoi_gian(999), "# time: 999 us");
        assert_eq!(dong_thoi_gian(1_000), "# time: 1 ms");
        assert_eq!(dong_thoi_gian(1_999), "# time: 1 ms");
        assert_eq!(dong_thoi_gian(1_234_567), "# time: 1234 ms");
    }

    #[cfg(all(
        unix,
        any(
            target_os = "linux",
            target_os = "android",
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "dragonfly"
        )
    ))]
    #[test]
    fn st1121_mo_tran_ngan_khong_treo_fifo() {
        let d = std::env::temp_dir().join(format!("vis-run-1121-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let fifo = d.join("f");
        assert!(std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success());
        let f = super::mo_tran_ngan(&fifo).expect("O_NONBLOCK phải trả ngay");
        assert!(!f.metadata().unwrap().is_file());
        assert!(super::doc_tran_ngan(&fifo, 8192).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn st1099_doc_tran_ngan_chan_qua_tran() {
        let d = std::env::temp_dir().join(format!("vis-run-1099-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("lsm");
        std::fs::write(&p, "capability,landlock\n").unwrap();
        assert_eq!(
            doc_tran_ngan(&p, 8192).unwrap().trim(),
            "capability,landlock"
        );
        let f = std::fs::OpenOptions::new().write(true).open(&p).unwrap();
        f.set_len(8193).unwrap();
        drop(f);
        assert!(doc_tran_ngan(&p, 8192).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **ST-418c (VD-499)**: `VIS_TIME_US=1` ép in µs; mặc định giữ nguyên ms.
    #[test]
    fn vis_time_us_opt_in() {
        std::env::remove_var("VIS_TIME_US");
        assert_eq!(super::dinh_dang_thoi_gian(1_234_567), "# time: 1234 ms");
        std::env::set_var("VIS_TIME_US", "1");
        assert_eq!(super::dinh_dang_thoi_gian(1_234_567), "# time: 1234567 us");
        std::env::remove_var("VIS_TIME_US");
    }
}
