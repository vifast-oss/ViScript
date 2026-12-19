// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-318e (VD-297)** — kiểu kết quả và bộ chạy ca của `vis test`: `test fn`/fixture, tuần tự
//! và song song. Tách nguyên văn khỏi `vistest.rs` (0 đổi hành vi/TAP/JSON).

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use super::*;

/// Kết quả **một lần chạy** một ca — tương ứng một dòng TAP và một phần tử `cases` JSON.
pub(super) struct Kq {
    pub(super) ok: bool,
    /// Dòng chi tiết ngay sau `not ok` (không có `# `, không có newline); rỗng khi `ok`.
    pub(super) chi_tiet: String,
    /// `message` cho `--json` (đã làm một dòng + cắt ≤200 ký tự).
    pub(super) msg: String,
    /// **ST-1383 (0.13-6d)**: lần chạy này đã ghi (tạo/đè) tệp `.snap` hay chưa.
    pub(super) snap_ghi: bool,
}

impl Kq {
    fn ok() -> Self {
        Kq {
            ok: true,
            chi_tiet: String::new(),
            msg: String::new(),
            snap_ghi: false,
        }
    }

    /// **ST-1383**: `ok` kèm đánh dấu đã ghi `.snap` (`--update-snapshots`).
    fn ok_snap() -> Self {
        Kq {
            snap_ghi: true,
            ..Kq::ok()
        }
    }

    fn hong(chi_tiet: String, msg: impl Into<String>) -> Self {
        Kq {
            ok: false,
            chi_tiet,
            msg: mot_dong(&msg.into()),
            snap_ghi: false,
        }
    }
}

/// **ST-1383 (0.13-6d, ADR-040)** — ghi snapshot nguyên tử, chỉ trong gốc test, từ chối đích
/// symlink/không phải tệp thường và fixture symlink. `goc` là gốc người dùng truyền (thư mục
/// hoặc chính tệp fixture); `snap` phải nằm trong thư mục đó.
pub(super) fn ghi_snap_an_toan(
    goc: &Path,
    fixture: &Path,
    snap: &Path,
    data: &[u8],
) -> Result<(), String> {
    let fm = std::fs::symlink_metadata(fixture)
        .map_err(|e| format!("không đọc được metadata `{}`: {e}", fixture.display()))?;
    if fm.file_type().is_symlink() || !fm.file_type().is_file() {
        return Err(format!("`{}` không phải tệp thường", fixture.display()));
    }
    match std::fs::symlink_metadata(snap) {
        Ok(m) if m.file_type().is_symlink() || !m.file_type().is_file() => {
            return Err(format!("đích `{}` không phải tệp thường", snap.display()));
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("không kiểm được `{}`: {e}", snap.display())),
    }
    let goc_dir = if goc.is_dir() {
        goc
    } else {
        match goc.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        }
    };
    let goc_canon = std::fs::canonicalize(goc_dir)
        .map_err(|e| format!("không phân giải được gốc `{}`: {e}", goc_dir.display()))?;
    let snap_parent = snap
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent_canon = std::fs::canonicalize(snap_parent).map_err(|e| {
        format!(
            "không phân giải được thư mục `{}`: {e}",
            snap_parent.display()
        )
    })?;
    if !parent_canon.starts_with(&goc_canon) {
        return Err(format!(
            "`{}` nằm ngoài gốc test `{}`",
            snap.display(),
            goc.display()
        ));
    }
    // Ghi nguyên tử; `tu_choi_dich_symlink = true` kiểm lại đích sát lúc rename.
    vis_core::host::fsio::ghi_tep_atomic_voi_quyen(snap, data, None, true, true)
        .map_err(|e| format!("ghi `{}`: {e}", snap.display()))
}

/// **VD-270**: chạy **một lần** ca `p` — `test fn` (bản sao `thanh_main`) hoặc fixture `.out/.err`.
///
/// **ST-1383 (0.13-6d, ADR-040)** — snapshot `.snap` cho fixture:
/// - Khi fixture **không** có `.trap`/`.out_prefix`/`.err`, `<tên>.snap` cùng thư mục là kỳ vọng
///   **stdout thô byte-khớp tuyệt đối** (không bỏ dòng SPDX, kể cả newline cuối) và **ưu tiên
///   hơn** `<tên>.out` nếu cả hai tồn tại; `.exit` vẫn áp như cũ (mặc định 0).
/// - `.trap`/`.out_prefix`/`.err` giữ nguyên hành vi cũ và **không dùng** `.snap`.
/// - `--update-snapshots`: chỉ ghi khi exit khớp kỳ vọng; ghi đè `.snap` đã có, hoặc **tạo mới**
///   `.snap` khi fixture không có `.out/.snap/.err/.trap/.out_prefix`. Fixture chỉ có `.out`
///   giữ nguyên `.out` (không tự chuyển sang `.snap`). Không cờ + không `.snap` ⇒ hành vi cũ.
///
/// Tách khỏi vòng chọn ca để `--repeat` gọi lại nguyên xi từng lần; `--timeout` áp **mỗi lần**
/// chạy của **cả hai** nhánh — `test fn` **và** fixture `.out/.err` (VD-270 mở rộng ST-105).
///
/// Thư mục tạm theo ca tạo **độc quyền** bằng helper chung của plugin-host (VD-580) —
/// tên cũ `vis-test-{pid}-{don_vi}` đoán được khiến symlink trồng sẵn tráo được tệp sắp chạy.
fn chay_mot_lan(
    don_vi: usize,
    p: &Path,
    bai_test: Option<&str>,
    ten: &str,
    cfg: &CauHinhChay<'_>,
) -> Kq {
    if let Some(ten_test) = bai_test {
        // **ST-869 (VD-894)**: chạy `vis run` trên **chính đường dẫn tệp gốc**, chọn `test fn`
        // bằng cờ nội bộ `--test-entry` (giữ ngữ cảnh `use ./`, `use ../`, `vis.lock`).
        let _ = don_vi; // chỉ số đơn vị không còn dùng đặt tên
        let mut c = Command::new(std::env::current_exe().unwrap_or_else(|_| PathBuf::from("vis")));
        dat_path_tro_giup(&mut c);
        c.arg("run");
        if cfg.strict {
            c.arg("--strict-caps");
        } else {
            c.arg("--no-strict-caps");
        }
        for spec in cfg.caps {
            c.arg("--cap").arg(spec);
        }
        c.arg("--no-cache");
        if !cfg.vm {
            c.arg("--interp");
        }
        if let Some(l) = cfg.lang {
            c.arg("--lang").arg(l.as_str());
        }
        c.arg("--test-entry").arg(ten_test);
        c.arg(p);
        let (code, _out, stderr, qua_han) = chay_theo_han(&mut c, cfg.timeout_han);
        if qua_han {
            let ms = cfg.timeout_han.unwrap_or(0);
            let m = format!("quá hạn {ms} ms");
            return Kq::hong(format!("{ten}: {m}"), m);
        }
        if code == 0 {
            return Kq::ok();
        }
        let (ma, dong, cot, msg) =
            chan_doan(&stderr).unwrap_or(("VS?".into(), 1, 1, String::new()));
        return Kq::hong(
            format!("{ten}:{dong}:{cot}: {ma} {msg}"),
            format!("{ma} {msg}"),
        );
    }
    let err = p.with_extension("err");
    let trap = p.with_extension("trap");
    let prefix = p.with_extension("out_prefix");
    let (code, out, stderr, qua_han) =
        chay(p, cfg.vm, cfg.strict, cfg.caps, cfg.timeout_han, cfg.lang);
    // **VD-270**: hạn thắng mọi kỳ vọng `.err`/`.out`; cùng câu với nhánh `test fn`.
    if qua_han {
        let ms = cfg.timeout_han.unwrap_or(0);
        let m = format!("quá hạn {ms} ms");
        return Kq::hong(format!("{ten}: {m}"), m);
    }

    // Bổ sung: helper đọc fixture `.exit` / dòng kỳ vọng đầu (SPDX-safe). Nested fn — không đụng module khác.
    fn doc_exit(p: &Path) -> Option<i32> {
        let s = doc_tep_test(&p.with_extension("exit")).ok()?;
        s.lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with('#'))?
            .parse::<i32>()
            .ok()
    }
    fn dong_dau(p: &Path, ext: &str) -> String {
        let s = doc_tep_test(&p.with_extension(ext)).unwrap_or_default();
        s.lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with('#'))
            .unwrap_or("")
            .to_string()
    }

    // `.trap` (28 ca): kỳ vọng **đúng mã** VSxxxx trong stderr và exit ≠ 0 (`.exit` override khi có).
    if trap.exists() {
        let mong = dong_dau(p, "trap");
        let ma_thuc = chan_doan(&stderr).map(|(m, _, _, _)| m).unwrap_or_default();
        let exit_ok = doc_exit(p).map_or(code != 0, |e| code == e);
        if exit_ok && !mong.is_empty() && ma_thuc == mong {
            return Kq::ok();
        }
        let (ma, dong, cot, msg) = chan_doan(&stderr).unwrap_or((
            if mong.is_empty() { "VS?".into() } else { mong },
            1,
            1,
            String::new(),
        ));
        return Kq::hong(
            format!("{ten}:{dong}:{cot}: {ma} {msg}"),
            format!("{ma} {msg}"),
        );
    }

    // `.out_prefix` (2 ca): stdout **bắt đầu bằng** prefix, sau `bo_spdx`; exit mặc định 0.
    if prefix.exists() {
        let prefix_str = doc_tep_test(&prefix).unwrap_or_default();
        let mong = bo_spdx(&prefix_str);
        let muon = doc_exit(p).unwrap_or(0);
        if code == muon && bo_spdx(&out).starts_with(mong) {
            return Kq::ok();
        }
        return Kq::hong(
            format!("{ten}:1:1: VS0000 stdout khác kỳ vọng"),
            "VS0000 stdout khác kỳ vọng",
        );
    }

    if err.exists() {
        let mong = dong_dau(p, "err");
        let muon = doc_exit(p).unwrap_or_else(|| if mong.starts_with("VS05") { 101 } else { 2 });
        // ST-30b: hai đường **đã đồng bộ** chẩn đoán ⇒ `--vm` khoá **đúng mã** như interp.
        if code == muon && stderr.contains(&mong) {
            return Kq::ok();
        }
        let (ma, dong, cot, msg) =
            chan_doan(&stderr).unwrap_or((mong.clone(), 1, 1, String::new()));
        return Kq::hong(
            format!("{ten}:{dong}:{cot}: {ma} {msg}"),
            format!("{ma} {msg}"),
        );
    }
    // **ST-1383 (0.13-6d, ADR-040)**: `.snap` (stdout byte-exact) ưu tiên hơn `.out`.
    let snap_path = p.with_extension("snap");
    let out_path = p.with_extension("out");
    let muon_exit = doc_exit(p).unwrap_or(0);
    fn loi_thoat(ten: &str, code: i32, stderr: &str) -> Kq {
        if code != 0 {
            let (ma, dong, cot, msg) =
                chan_doan(stderr).unwrap_or(("VS?".into(), 1, 1, String::new()));
            return Kq::hong(
                format!("{ten}:{dong}:{cot}: {ma} {msg}"),
                format!("{ma} {msg}"),
            );
        }
        Kq::hong(
            format!("{ten}:1:1: VS0000 stdout khác kỳ vọng"),
            "VS0000 stdout khác kỳ vọng",
        )
    }
    if snap_path.exists() {
        if cfg.update_snap {
            if code != muon_exit {
                return loi_thoat(ten, code, &stderr);
            }
            return match ghi_snap_an_toan(cfg.goc, p, &snap_path, out.as_bytes()) {
                Ok(()) => Kq::ok_snap(),
                Err(e) => Kq::hong(
                    format!("{ten}:1:1: VS0000 không ghi được snapshot: {e}"),
                    "VS0000 không ghi được snapshot",
                ),
            };
        }
        let mong = doc_tep_byte_test(&snap_path).unwrap_or_default();
        if code == muon_exit && out.as_bytes() == mong.as_slice() {
            return Kq::ok();
        }
        if code != 0 {
            return loi_thoat(ten, code, &stderr);
        }
        return Kq::hong(
            format!("{ten}:1:1: VS0000 stdout khác snapshot (dùng --update-snapshots để cập nhật)"),
            "VS0000 stdout khác snapshot (dùng --update-snapshots để cập nhật)",
        );
    }
    // `--update-snapshots`: fixture chưa có kỳ vọng nào (`err`/`trap`/`out_prefix` đã xử lý ở
    // trên, không có `.out`/`.snap`) ⇒ tạo mới `.snap` với stdout thô.
    if cfg.update_snap && !out_path.exists() {
        if code != muon_exit {
            return loi_thoat(ten, code, &stderr);
        }
        return match ghi_snap_an_toan(cfg.goc, p, &snap_path, out.as_bytes()) {
            Ok(()) => Kq::ok_snap(),
            Err(e) => Kq::hong(
                format!("{ten}:1:1: VS0000 không ghi được snapshot: {e}"),
                "VS0000 không ghi được snapshot",
            ),
        };
    }
    let want_path = p.with_extension("out");
    let want = doc_tep_test(&want_path).unwrap_or_default();
    let want = bo_spdx(&want);
    if code == doc_exit(p).unwrap_or(0) && out == want {
        return Kq::ok();
    }
    if code != 0 {
        let (ma, dong, cot, msg) =
            chan_doan(&stderr).unwrap_or(("VS?".into(), 1, 1, String::new()));
        return Kq::hong(
            format!("{ten}:{dong}:{cot}: {ma} {msg}"),
            format!("{ma} {msg}"),
        );
    }
    Kq::hong(
        format!("{ten}:1:1: VS0000 stdout khác kỳ vọng"),
        "VS0000 stdout khác kỳ vọng",
    )
}

/// **VD-270**: cấu hình chạy chung cho đường tuần tự và song song (gom tham số, tránh lặp).
#[derive(Clone, Copy)]
pub(super) struct CauHinhChay<'a> {
    pub(super) goc: &'a Path,
    pub(super) vm: bool,
    pub(super) strict: bool,
    /// **ST-409e (`ADR-014` #33)**: `--cap <spec>` cộng dồn chuyển tiếp xuống `vis run` con.
    pub(super) caps: &'a [String],
    pub(super) timeout_han: Option<u64>,
    pub(super) repeat: usize,
    pub(super) jobs: usize,
    pub(super) fail_fast: bool,
    pub(super) lang: Option<vis_diag::Lang>,
    /// **ST-1383 (0.13-6d)**: `--update-snapshots` — ghi đè/tạo mới tệp `.snap`.
    pub(super) update_snap: bool,
}

/// **VD-270**: chạy **tuần tự** mọi đơn vị (hành vi cũ, `--jobs 1`) — `--fail-fast` dừng **trước**
/// đơn vị kế tiếp ngay sau lần đỏ đầu; đuôi chưa chạy để `None`.
pub(super) fn chay_tuan_tu(ca: &[(PathBuf, Option<String>)], cfg: &CauHinhChay<'_>) -> KetQuaDonVi {
    let so_don_vi = ca.len().saturating_mul(cfg.repeat);
    let mut ra: KetQuaDonVi = (0..so_don_vi).map(|_| None).collect();
    let mut hong = 0usize;
    let mut don_vi = 0usize;
    'ca: for (p, bai_test) in ca {
        let ten_goc = ten_goc_cua(cfg.goc, p, bai_test.as_deref());
        for k in 1..=cfg.repeat {
            // **VD-267/VD-270**: `--fail-fast` dừng **trước** lần lặp kế tiếp ngay sau lần đỏ đầu.
            if cfg.fail_fast && hong > 0 {
                break 'ca;
            }
            let ten = ten_don_vi(&ten_goc, k, cfg.repeat);
            // **VD-270** (`--slowest`): chỉ đo **lần chạy** của đơn vị, không tính lúc in.
            let bat = std::time::Instant::now();
            let kq = chay_mot_lan(don_vi, p, bai_test.as_deref(), &ten_goc, cfg);
            let thoi_gian = bat.elapsed();
            if !kq.ok {
                hong += 1;
            }
            ra[don_vi] = Some((ten, kq, thoi_gian));
            don_vi += 1;
        }
    }
    ra
}

/// **VD-270**: chạy **song song** `jobs` đơn vị bằng `std::thread::scope` + atomic + kênh; kết quả
/// ghi vào **đúng ô** của nó nên in ra vẫn theo thứ tự gốc.
///
/// `--fail-fast`: worker kiểm cờ `dung` **trước khi nhận** đơn vị mới; đơn vị đã nhận vẫn hoàn tất
/// rồi mới gửi kết quả. Vì chỉ số phát bằng `fetch_add` nên tập đã nhận luôn là **tiền tố** của
/// thứ tự gốc; đơn vị sau ca đỏ có thể đã kịp chạy (khác bản tuần tự), plan đếm đúng số đã chạy.
pub(super) fn chay_song_song(
    ca: &[(PathBuf, Option<String>)],
    cfg: &CauHinhChay<'_>,
) -> KetQuaDonVi {
    let so_don_vi = ca.len().saturating_mul(cfg.repeat);
    let mut ra: KetQuaDonVi = (0..so_don_vi).map(|_| None).collect();
    if so_don_vi == 0 {
        return ra;
    }
    let tiep = AtomicUsize::new(0);
    let dung = AtomicBool::new(false);
    let (tx, rx) = std::sync::mpsc::channel::<(usize, String, Kq, std::time::Duration)>();
    // **ST-1050**: trần cứng số luồng worker (kể cả khi `--jobs` khổng lồ).
    const JOBS_TOI_DA: usize = 256;
    std::thread::scope(|s| {
        for _ in 0..cfg.jobs.min(so_don_vi).min(JOBS_TOI_DA) {
            let tx = tx.clone();
            let tiep = &tiep;
            let dung = &dung;
            let cfg = *cfg;
            s.spawn(move || loop {
                if cfg.fail_fast && dung.load(Ordering::Acquire) {
                    break;
                }
                let don_vi = tiep.fetch_add(1, Ordering::AcqRel);
                if don_vi >= so_don_vi {
                    break;
                }
                let i_ca = don_vi / cfg.repeat;
                let k = don_vi % cfg.repeat + 1;
                let (p, bai_test) = &ca[i_ca];
                let ten_goc = ten_goc_cua(cfg.goc, p, bai_test.as_deref());
                let ten = ten_don_vi(&ten_goc, k, cfg.repeat);
                // **VD-270** (`--slowest`): thời gian tường của **đơn vị** (chỉ lúc chạy).
                let bat = std::time::Instant::now();
                let kq = chay_mot_lan(don_vi, p, bai_test.as_deref(), &ten_goc, &cfg);
                let thoi_gian = bat.elapsed();
                if cfg.fail_fast && !kq.ok {
                    dung.store(true, Ordering::Release);
                }
                if tx.send((don_vi, ten, kq, thoi_gian)).is_err() {
                    break;
                }
            });
        }
        // Đóng đầu gửi gốc: vòng nhận dưới đây kết thúc khi **mọi** worker xong.
        drop(tx);
        for (don_vi, ten, kq, thoi_gian) in rx {
            ra[don_vi] = Some((ten, kq, thoi_gian));
        }
    });
    ra
}
