// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-711 (VD-762)** — `vis bundle`: đóng gói chương trình nhiều tệp thành **một** tệp.
//!
//! Phase 1 (`kind = 1`) là **archive nguồn**: giữ nguyên văn bản từng tệp đã nạp (kể cả tệp
//! `use pkg/...` + `vis.lock`) để `vis run app.visb` giải nén ra thư mục tạm rồi chạy lại chính
//! binary `vis` với **nguyên** cờ/argv — nhờ vậy caps/async/chẩn đoán/`.vish` giữ đúng 100% ngữ
//! nghĩa, không cần HIR lúc chạy. Phase 2 (`kind = 2`, bytecode) dùng chung khung này.
//!
//! # Khung `VISB` v1 (little-endian)
//!
//! ```text
//! magic "VISB" · version u16 · kind u8 · flags u8
//! main_rel: u32 len + UTF-8
//! n_files: u32
//!   mỗi tệp: u32 rel_len + rel · u64 text_len + text
//! sha256(32) trên toàn bộ phần trước  ← toàn vẹn, KHÔNG phải chữ ký
//! ```
//!
//! `rel` là đường dẫn **tương đối so với gốc khoá** (`goc_khoa`, nơi có `vis.lock`), dùng `/`
//! trên mọi nền tảng; tệp gói có dạng `.vis/pkg/<tên>/<phiên-bản>/…`. Giải mã kiểm nghiêm:
//! magic/version/kind, trailer sha256, UTF-8 hợp lệ, `rel` không tuyệt đối/không `..`/không ổ
//! đĩa, không trùng (không phân biệt hoa/thường), trần 8192 tệp / 32 MiB tệp / 128 MiB tổng.

use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

fn la_tep_cho_phep(rel: &str) -> bool {
    if matches!(rel, "vis.toml" | "vis.lock") {
        return true;
    }
    if rel.ends_with(".vis") || rel.ends_with(".vish") {
        return true;
    }
    if rel.starts_with("vendor/") {
        return rel.ends_with("/vis.toml") || rel.ends_with("/.vis-tree.sha256");
    }
    false
}

/// Magic container (`VISB`), độc lập magic bytecode `VBC1`.
pub(crate) const MAGIC: [u8; 4] = *b"VISB";
/// Phiên bản khung container.
pub(crate) const PHIEN_BAN: u16 = 1;
/// `kind = 1`: archive **nguồn** (phase 1). `kind = 2` dành cho bytecode (phase 2).
pub(crate) const KIND_NGUON: u8 = 1;
/// Trần số tệp trong một gói.
pub(crate) const MAX_TEP: usize = 8192;
/// Trần kích thước một tệp (byte).
pub(crate) const MAX_TEP_BYTES: usize = 32 * 1024 * 1024;
/// Trần tổng kích thước giải nén (byte).
pub(crate) const MAX_TONG_BYTES: usize = 128 * 1024 * 1024;
/// Trần độ dài `rel` (byte).
pub(crate) const MAX_REL_BYTES: usize = 1024;
/// **ST-1032** — trần đọc tệp gói `.visb` (tổng nội dung + header/khoảng dư an toàn).
const MAX_GOI_BYTES: u64 = MAX_TONG_BYTES as u64 + 16 * 1024 * 1024;

/// **ST-1032** — đọc container `.visb` có trần (metadata + `take`), tránh OOM trước
/// khi `GoiNguon::giai_ma` kịp kiểm trần nội dung.
fn doc_goi_bytes(path: &Path) -> Result<Vec<u8>, String> {
    use std::io::Read;
    // **ST-1081**: kiểm tệp thường + cỡ trước khi mở để `.visb` FIFO không treo; kiểm lại trên handle.
    let md0 = std::fs::metadata(path).map_err(|e| format!("không đọc metadata gói: {e}"))?;
    if !md0.is_file() {
        return Err("gói không phải tệp thường".to_string());
    }
    let f = std::fs::File::open(path).map_err(|e| format!("không mở được gói: {e}"))?;
    let md = f
        .metadata()
        .map_err(|e| format!("không đọc metadata gói: {e}"))?;
    if !md.is_file() {
        return Err("gói không phải tệp thường".to_string());
    }
    if md.len() > MAX_GOI_BYTES {
        return Err(format!("gói vượt trần {MAX_GOI_BYTES} byte ({})", md.len()));
    }
    let mut bytes = Vec::new();
    f.take(MAX_GOI_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("không đọc được gói: {e}"))?;
    if bytes.len() as u64 > MAX_GOI_BYTES {
        return Err(format!("gói vượt trần {MAX_GOI_BYTES} byte"));
    }
    Ok(bytes)
}

/// Gói nguồn đã giải mã: `main_rel` + danh sách `(rel, text)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GoiNguon {
    pub main_rel: String,
    pub files: Vec<(String, String)>,
}

impl GoiNguon {
    /// Dựng gói từ danh sách `(rel, text)`. Sắp theo `rel` để **tất định byte** giữa hai lần đóng
    /// cùng đầu vào, rồi kiểm trùng (không phân biệt hoa/thường) + `main_rel` phải có mặt.
    pub fn moi(
        main_rel: impl Into<String>,
        mut files: Vec<(String, String)>,
    ) -> Result<Self, String> {
        let main_rel = main_rel.into();
        if files.is_empty() {
            return Err("gói không có tệp nào".to_string());
        }
        if files.len() > MAX_TEP {
            return Err(format!("gói có {} tệp, vượt trần {MAX_TEP}", files.len()));
        }
        files.sort_by(|a, b| a.0.cmp(&b.0));
        let mut thay = std::collections::HashSet::new();
        for (rel, text) in &files {
            kiem_rel(rel)?;
            // `kind = 1` chỉ chứa nguồn + `vis.toml`/`vis.lock` + `vendor/…` (ADR-026 §2.5).
            if !la_tep_cho_phep(rel) {
                return Err(format!(
                    "tệp `{rel}` không thuộc whitelist (nguồn `.vis`/`.vish`, `vis.toml`, `vis.lock`, `vendor/…`)"
                ));
            }
            if text.len() > MAX_TEP_BYTES {
                return Err(format!(
                    "tệp `{rel}` dài {} byte, vượt trần {MAX_TEP_BYTES}",
                    text.len()
                ));
            }
            if !thay.insert(rel.to_ascii_lowercase()) {
                return Err(format!("trùng đường dẫn trong gói: `{rel}`"));
            }
        }
        if !files.iter().any(|(r, _)| r == &main_rel) {
            return Err(format!(
                "tệp chính `{main_rel}` không có trong danh sách đóng gói"
            ));
        }
        Ok(GoiNguon { main_rel, files })
    }

    /// Mã hoá thành byte container (đã kèm trailer sha256).
    pub fn ma_hoa(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(
            16 + self.main_rel.len()
                + self
                    .files
                    .iter()
                    .map(|(r, t)| r.len() + t.len() + 16)
                    .sum::<usize>()
                + 32,
        );
        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&PHIEN_BAN.to_le_bytes());
        out.push(KIND_NGUON);
        out.push(0); // flags dự trữ
        ghi_chuoi(&mut out, &self.main_rel);
        out.extend_from_slice(&(self.files.len() as u32).to_le_bytes());
        for (rel, text) in &self.files {
            ghi_chuoi(&mut out, rel);
            out.extend_from_slice(&(text.len() as u64).to_le_bytes());
            out.extend_from_slice(text.as_bytes());
        }
        let bam = vis_bytecode::format::bytes_hash(&out);
        out.extend_from_slice(&bam);
        out
    }

    /// Giải mã + kiểm toàn vẹn. Mọi lỗi trả `Err` (CLI đổi thành exit 2), **không** panic.
    pub fn giai_ma(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 4 + 2 + 1 + 1 + 32 {
            return Err("tệp gói quá ngắn để là container VISB".to_string());
        }
        if bytes[..4] != MAGIC {
            return Err("không phải gói ViScript (thiếu magic `VISB`)".to_string());
        }
        let phien_ban = u16::from_le_bytes([bytes[4], bytes[5]]);
        if phien_ban != PHIEN_BAN {
            return Err(format!(
                "phiên bản container {phien_ban} không hỗ trợ (bản này đọc {PHIEN_BAN})"
            ));
        }
        let kind = bytes[6];
        if kind != KIND_NGUON {
            return Err(format!(
                "kind {kind} không hỗ trợ ở bản này (chỉ đọc kind {KIND_NGUON} = nguồn)"
            ));
        }
        // **ST-1129**: trường flags dự trữ phải bằng 0; byte lạ không được bỏ qua âm thầm.
        let flags = bytes[7];
        if flags != 0 {
            return Err(format!(
                "flags {flags} không hỗ trợ (bản này chỉ đọc flags 0)"
            ));
        }
        let (than, trailer) = bytes.split_at(bytes.len() - 32);
        if vis_bytecode::format::bytes_hash(than) != trailer {
            return Err("sha256 không khớp — gói hỏng hoặc bị sửa".to_string());
        }
        let mut r = Doc::moi(than, 8);
        let main_rel = r.chuoi(MAX_REL_BYTES)?;
        let n = r.u32()? as usize;
        if n == 0 || n > MAX_TEP {
            return Err(format!("số tệp {n} ngoài khoảng 1..={MAX_TEP}"));
        }
        let mut files = Vec::with_capacity(n);
        let mut tong = 0usize;
        for _ in 0..n {
            let rel = r.chuoi(MAX_REL_BYTES)?;
            let len = r.u64()?;
            if len > MAX_TEP_BYTES as u64 {
                return Err(format!(
                    "tệp `{rel}` dài {len} byte, vượt trần {MAX_TEP_BYTES}"
                ));
            }
            let text = r.chuoi_tho(len as usize)?;
            tong = tong.saturating_add(text.len());
            if tong > MAX_TONG_BYTES {
                return Err(format!(
                    "tổng dung lượng giải nén vượt trần {MAX_TONG_BYTES}"
                ));
            }
            files.push((rel, text));
        }
        if !r.het() {
            return Err("còn byte lạ sau danh sách tệp — gói không hợp lệ".to_string());
        }
        GoiNguon::moi(main_rel, files)
    }
}

/// Kiểm một `rel` an toàn để ghi vào thư mục tạm: tương đối, chỉ thành phần `Normal`, không ổ đĩa.
pub(crate) fn kiem_rel(rel: &str) -> Result<(), String> {
    if rel.is_empty() {
        return Err("đường dẫn tệp trong gói rỗng".to_string());
    }
    if rel.len() > MAX_REL_BYTES {
        return Err(format!("đường dẫn `{rel}` dài quá {MAX_REL_BYTES} byte"));
    }
    if rel.contains('\\') || rel.contains('\0') || rel.contains(':') {
        return Err(format!(
            "đường dẫn `{rel}` chứa `\\`, NUL hoặc `:` — không hợp lệ trong gói"
        ));
    }
    let p = Path::new(rel);
    if p.is_absolute() {
        return Err(format!("đường dẫn `{rel}` tuyệt đối — không được phép"));
    }
    for c in p.components() {
        match c {
            Component::Normal(s) if !s.is_empty() => {
                let ten = s.to_string_lossy();
                if ten.ends_with('.') || ten.ends_with(' ') {
                    return Err(format!("tên tệp `{rel}` kết thúc bằng `.`/dấu cách"));
                }
                let goc = ten.split('.').next().unwrap_or("").to_ascii_uppercase();
                let cam = matches!(goc.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                    || (goc.len() == 4
                        && (goc.starts_with("COM") || goc.starts_with("LPT"))
                        && goc[3..]
                            .parse::<u8>()
                            .map(|n| (1..=9).contains(&n))
                            .unwrap_or(false));
                if cam {
                    return Err(format!("tên `{rel}` trùng thiết bị dành riêng của Windows"));
                }
            }
            _ => {
                return Err(format!(
                    "đường dẫn `{rel}` chứa thành phần không an toàn (`..`/`.`/gốc)"
                ))
            }
        }
    }
    Ok(())
}

fn ghi_chuoi(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

/// Con trỏ đọc có biên — mọi lần đọc đều kiểm độ dài trước, không index tràn.
struct Doc<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Doc<'a> {
    fn moi(b: &'a [u8], i: usize) -> Self {
        Doc { b, i }
    }

    fn u32(&mut self) -> Result<u32, String> {
        let s = self.lay(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    fn u64(&mut self) -> Result<u64, String> {
        let s = self.lay(8)?;
        let mut a = [0u8; 8];
        a.copy_from_slice(s);
        Ok(u64::from_le_bytes(a))
    }

    fn lay(&mut self, n: usize) -> Result<&'a [u8], String> {
        let het = self
            .i
            .checked_add(n)
            .ok_or_else(|| "độ dài trường tràn".to_string())?;
        if het > self.b.len() {
            return Err("gói cụt giữa trường".to_string());
        }
        let s = &self.b[self.i..het];
        self.i = het;
        Ok(s)
    }

    fn chuoi(&mut self, toi_da: usize) -> Result<String, String> {
        let n = self.u32()? as usize;
        if n > toi_da {
            return Err(format!("trường dài {n} byte, vượt trần {toi_da}"));
        }
        self.chuoi_tho(n)
    }

    /// Đọc `n` byte **thô** (không tiền tố độ dài) và kiểm UTF-8.
    fn chuoi_tho(&mut self, n: usize) -> Result<String, String> {
        let s = self.lay(n)?;
        String::from_utf8(s.to_vec()).map_err(|_| "trường không phải UTF-8 hợp lệ".to_string())
    }

    fn het(&self) -> bool {
        self.i == self.b.len()
    }
}

/// Dựng gói từ một lần nạp **thành công** (bản v2 — `vis.toml` + `vis.lock` + `vendor/`).
pub(crate) fn tu_loaded(loaded: &crate::modules::Loaded) -> Result<GoiNguon, String> {
    super::bundle_goi::tu_loaded_v2(loaded)
}

/// Giải nén gói rồi chạy lại **chính binary `vis`** với nguyên `rest` (chỉ thay token tệp gói
/// bằng tệp chính đã giải nén) — giữ cwd, stdio, mọi cờ và argv sau `--`.
pub(crate) fn chay_goi(tep: &str, rest: &[String], tep_i: usize) -> ExitCode {
    let bytes = match doc_goi_bytes(Path::new(tep)) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("vis run: không đọc được gói `{tep}`: {e}");
            return ExitCode::from(2);
        }
    };
    let goi = match GoiNguon::giai_ma(&bytes) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("vis run: gói `{tep}` không hợp lệ: {e}");
            return ExitCode::from(2);
        }
    };
    let root = match tao_thu_muc_tam() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("vis run: không tạo được thư mục tạm: {e}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = giai_nen(&goi, &root) {
        let _ = std::fs::remove_dir_all(&root);
        eprintln!("vis run: giải nén gói `{tep}` lỗi: {e}");
        return ExitCode::from(2);
    }
    let main = root.join(&goi.main_rel);
    let mut child: Vec<std::ffi::OsString> = Vec::with_capacity(rest.len());
    for (i, a) in rest.iter().enumerate() {
        if i == tep_i {
            child.push(main.clone().into_os_string());
        } else {
            child.push(a.into());
        }
    }
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("vis"));
    let kq = std::process::Command::new(exe)
        .arg("run")
        .args(&child)
        // Chẩn đoán trong con hiển thị `<gói>!<rel>` thay vì đường tạm (xem [`ten_hien`]).
        .env("VIS_BUNDLE_GOC", tep)
        .env("VIS_BUNDLE_ROOT", &root)
        .status();
    let _ = std::fs::remove_dir_all(&root);
    match kq {
        Ok(st) => ExitCode::from(ma_thoat(st)),
        Err(e) => {
            eprintln!("vis run: không chạy lại được binary `vis`: {e}");
            ExitCode::from(2)
        }
    }
}

/// Tên hiển thị cho chẩn đoán khi đang chạy trong gói: `<gói>!<rel>` thay vì đường dẫn tạm.
/// Ngoài gói (không có env) trả nguyên `tep` — mọi đường chạy thường không đổi byte.
pub(crate) fn ten_hien(tep: &str) -> String {
    let (Ok(goc), Ok(root)) = (
        std::env::var("VIS_BUNDLE_GOC"),
        std::env::var("VIS_BUNDLE_ROOT"),
    ) else {
        return tep.to_string();
    };
    let Ok(r) = Path::new(tep).strip_prefix(&root) else {
        return tep.to_string();
    };
    let r = r.to_string_lossy().replace('\\', "/");
    if r.is_empty() {
        goc
    } else {
        format!("{goc}!{r}")
    }
}

/// Mã thoát của tiến trình con; chết vì tín hiệu ⇒ `128 + signal` (như shell), nền khác ⇒ 101.
fn ma_thoat(st: std::process::ExitStatus) -> u8 {
    match st.code() {
        Some(c) => c.clamp(0, 255) as u8,
        None => {
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                128u8.saturating_add(st.signal().unwrap_or(0) as u8)
            }
            #[cfg(not(unix))]
            {
                101
            }
        }
    }
}

/// Thư mục tạm **độc quyền** cho một lần chạy gói: tên khó đoán, `0700` trên Unix, `create`
/// (không phải `create_dir_all`) để không tái dùng thư mục có sẵn.
fn tao_thu_muc_tam() -> Result<PathBuf, String> {
    let base = std::env::temp_dir();
    let pid = std::process::id();
    let goc = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for n in 0..16u128 {
        let t = base.join(format!("visb-{pid}-{}", goc + n));
        #[cfg(unix)]
        let r = {
            use std::os::unix::fs::DirBuilderExt;
            std::fs::DirBuilder::new().mode(0o700).create(&t)
        };
        #[cfg(not(unix))]
        let r = std::fs::create_dir(&t);
        match r {
            Ok(()) => return Ok(t),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("`{}`: {e}", t.display())),
        }
    }
    Err("thử 16 tên thư mục tạm đều trùng".to_string())
}

fn giai_nen(goi: &GoiNguon, root: &Path) -> Result<(), String> {
    // **Sentinel `.git`** (0 byte): `tim_goc_khoa` dừng leo cha tại gốc thư mục tạm, nên không
    // bao giờ nạp nhầm `vis.lock`/`.vis/pkg` do kẻ khác đặt ở `/tmp`. Ghi **trước** mọi tệp.
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join(".git"))
        .map_err(|e| format!("không tạo được sentinel `.git`: {e}"))?;
    for (rel, text) in &goi.files {
        kiem_rel(rel)?;
        let full = root.join(rel);
        if let Some(p) = full.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("`{}`: {e}", p.display()))?;
        }
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&full)
            .map_err(|e| format!("`{}`: {e}", full.display()))?;
        f.write_all(text.as_bytes())
            .map_err(|e| format!("`{}`: {e}", full.display()))?;
    }
    Ok(())
}

fn usage_text() -> &'static str {
    "dùng: vis bundle <tệp.vis|tệp.vish> [-o <ra.visb>] [--force]\n  \
     vi   vis bundle --verify <gói.visb>   kiểm toàn vẹn (sha256/định dạng), không chạy\n  \
     vi   vis bundle --list <gói.visb>     liệt kê `<rel>\\t<số byte>` từng tệp\n  \
     đóng gói cả đồ thị module (kể cả `use pkg/...` + vis.lock) thành một tệp `.visb`\n  \
     chạy lại: vis run <ra.visb> [-- <đối số>]\n"
}

/// `vis bundle --help` — trợ giúp ra **stdout**, exit 0 (cùng hợp đồng với `vis run --help`).
pub(crate) fn usage_bundle_ok() -> ExitCode {
    print!("{}", usage_text());
    ExitCode::SUCCESS
}

fn usage_bundle() -> ExitCode {
    eprint!("{}", usage_text());
    ExitCode::from(2)
}

/// `vis bundle <entry> [-o ra.visb] [--force]` — nạp đầy đủ, từ chối khi còn lỗi, rồi ghi
/// container bằng tệp tạm + `rename` (không bao giờ để lại gói cụt).
pub(crate) fn run_bundle(rest: &[String]) -> ExitCode {
    let dt = match crate::cli::du_an::tach_tuy_chon(rest) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("vis bundle: {e}");
            return ExitCode::from(2);
        }
    };
    let rest = &dt.rest[..];
    let mut out: Option<String> = None;
    let mut force = false;
    let mut kiem = false;
    let mut liet_ke = false;
    let mut tep: Option<String> = None;
    let mut default_out: Option<PathBuf> = None;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "-o" | "--out" => {
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("vis bundle: `-o` cần đường dẫn tệp ra");
                    return ExitCode::from(2);
                };
                out = Some(v.clone());
            }
            "--force" => force = true,
            // **ST-712 (VD-763)**: kiểm/liệt kê gói — cửa CI, không nạp nguồn.
            "--verify" => kiem = true,
            "--list" => liet_ke = true,
            a if a.starts_with('-') => {
                eprintln!("vis bundle: không hỗ trợ cờ `{a}`");
                return usage_bundle();
            }
            a => {
                if tep.is_some() {
                    eprintln!("vis bundle: chỉ nhận một tệp đầu vào");
                    return usage_bundle();
                }
                tep = Some(a.to_string());
            }
        }
        i += 1;
    }
    if tep.is_none() {
        let cwd = match std::env::current_dir() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("vis bundle: không lấy được thư mục hiện tại: {e}");
                return ExitCode::from(2);
            }
        };
        match crate::cli::du_an::boi_canh(&cwd, dt.member.as_deref()) {
            Ok(Some(bc)) => {
                let name = if bc.tom.name.is_empty() {
                    cwd.file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "app".to_string())
                } else {
                    bc.tom.name.clone()
                };
                let dout = cwd.join(format!("{name}.visb"));
                if kiem || liet_ke {
                    tep = Some(dout.to_string_lossy().to_string());
                } else {
                    match bc.entry() {
                        Ok(e) => {
                            default_out = Some(dout);
                            tep = Some(e.to_string_lossy().to_string());
                        }
                        Err(e) => {
                            eprintln!("vis bundle: {e}");
                            return ExitCode::from(2);
                        }
                    }
                }
            }
            Ok(None) => return usage_bundle(),
            Err(e) => {
                eprintln!("vis bundle: {e}");
                return ExitCode::from(2);
            }
        }
    }
    let Some(tep) = tep else {
        return usage_bundle();
    };
    if (kiem || liet_ke) && (out.is_some() || force) {
        eprintln!("vis bundle: `--verify`/`--list` không đi với `-o`/`--force`");
        return ExitCode::from(2);
    }
    if kiem || liet_ke {
        let bytes = match doc_goi_bytes(Path::new(&tep)) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("vis bundle: không đọc được gói `{tep}`: {e}");
                return ExitCode::from(2);
            }
        };
        let goi = match GoiNguon::giai_ma(&bytes) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("vis bundle: gói `{tep}` không hợp lệ: {e}");
                return ExitCode::from(2);
            }
        };
        if liet_ke {
            for (rel, text) in &goi.files {
                println!("{rel}\t{}", text.len());
            }
            eprintln!(
                "# main={} · {} tệp · {} byte",
                goi.main_rel,
                goi.files.len(),
                bytes.len()
            );
        } else {
            println!(
                "vis bundle: OK — {} tệp, {} byte, main={}",
                goi.files.len(),
                bytes.len(),
                goi.main_rel
            );
        }
        return ExitCode::SUCCESS;
    }
    if tep.ends_with(".visb") {
        eprintln!("vis bundle: đầu vào phải là nguồn `.vis`/`.vish`, không phải gói");
        return ExitCode::from(2);
    }
    let out = out.unwrap_or_else(|| {
        if let Some(d) = default_out {
            return d.to_string_lossy().into_owned();
        }
        Path::new(&tep)
            .with_extension("visb")
            .to_string_lossy()
            .into_owned()
    });
    // **ST-712d (VD-763)** — không cho `-o` trỏ lại chính tệp đầu vào: `--force` sẽ ghi đè nguồn
    // bằng gói và người dùng mất mã. So **canonical** (đầu ra chưa tồn tại ⇒ bỏ qua).
    if let (Ok(a), Ok(b)) = (std::fs::canonicalize(&tep), std::fs::canonicalize(&out)) {
        if a == b {
            eprintln!("vis bundle: đầu ra trùng tệp đầu vào `{tep}` — chọn tên khác");
            return ExitCode::from(2);
        }
    }
    let loaded = match crate::modules::load_with(&tep, true) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("vis bundle: {e}");
            return ExitCode::from(2);
        }
    };
    let loi = loaded
        .diags
        .iter()
        .filter(|(_, d)| d.code.severity != vis_diag::Severity::Warning || d.code.short == "VS0107")
        .count();
    if !loaded.diags.is_empty() {
        for (rel, d) in &loaded.diags {
            let nhan = if d.code.severity == vis_diag::Severity::Warning && d.code.short != "VS0107"
            {
                "warning"
            } else {
                "error"
            };
            eprintln!(
                "{rel}:{}:{}: {nhan} {}: {}",
                d.line, d.col, d.code.short, d.message
            );
        }
        if loi > 0 {
            eprintln!("vis bundle: không đóng gói khi còn lỗi");
            return ExitCode::from(2);
        }
    }
    let goi = match tu_loaded(&loaded) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("vis bundle: {e}");
            return ExitCode::from(2);
        }
    };
    let bytes = goi.ma_hoa();
    let p = Path::new(&out);
    if p.exists() && !force {
        eprintln!("vis bundle: `{out}` đã tồn tại (dùng `--force` để ghi đè)");
        return ExitCode::from(2);
    }
    let dir = p
        .parent()
        .filter(|s| !s.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let ten = p
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("bundle.visb");
    let tam = match ghi_tmp_bundle(dir, ten, &bytes) {
        Ok(p2) => p2,
        Err(e) => {
            eprintln!("vis bundle: {e}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = std::fs::rename(&tam, p) {
        let _ = std::fs::remove_file(&tam);
        eprintln!(
            "vis bundle: không đổi tên `{}` → `{out}`: {e}",
            tam.display()
        );
        return ExitCode::from(2);
    }
    eprintln!(
        "vis bundle: {} tệp, {} byte → {out}",
        goi.files.len(),
        bytes.len()
    );
    ExitCode::SUCCESS
}

/// **ST-939** — tạo tệp tmp mới bằng `create_new` + sync, tên khó đoán trước; không ghi
/// theo symlink trồng sẵn.
fn ghi_tmp_bundle(dir: &Path, ten: &str, data: &[u8]) -> Result<PathBuf, String> {
    use std::io::Write;
    let nano = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for thu in 0..8u32 {
        let cand = dir.join(format!(".{ten}.tmp-{}-{nano}-{thu}", std::process::id()));
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o666);
        }
        match opts.open(&cand) {
            Ok(mut f) => {
                let kq = f.write_all(data).and_then(|_| f.sync_all());
                drop(f);
                return match kq {
                    Ok(()) => Ok(cand),
                    Err(e) => {
                        let _ = std::fs::remove_file(&cand);
                        Err(format!("không ghi được `{}`: {e}", cand.display()))
                    }
                };
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("không tạo được `{}`: {e}", cand.display())),
        }
    }
    Err(format!("không tạo được tệp tạm cho `{ten}` sau 8 lần"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goi_mau() -> GoiNguon {
        GoiNguon::moi(
            "app.vis",
            vec![
                (
                    "app.vis".to_string(),
                    "use ./m\nfn main():\n    print(m.x)\n".to_string(),
                ),
                ("m.vis".to_string(), "pub let x = 1\n".to_string()),
            ],
        )
        .unwrap()
    }

    #[test]
    fn ghi_tmp_bundle_create_new_khong_theo_symlink_cu() {
        let d = std::env::temp_dir().join(format!("vis-bundle-tmp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let ten = "app.visb";
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let victim = d.join("victim.txt");
            std::fs::write(&victim, b"VICTIM").unwrap();
            let old = d.join(format!("{ten}.tmp{}", std::process::id()));
            let _ = std::fs::remove_file(&old);
            symlink(&victim, &old).unwrap();
            let p = ghi_tmp_bundle(&d, ten, b"PAYLOAD").unwrap();
            assert_ne!(p, old);
            assert_eq!(std::fs::read(&p).unwrap(), b"PAYLOAD");
            assert_eq!(std::fs::read(&victim).unwrap(), b"VICTIM");
            assert!(std::fs::symlink_metadata(&old)
                .unwrap()
                .file_type()
                .is_symlink());
            let _ = std::fs::remove_file(&p);
        }
        let p = ghi_tmp_bundle(&d, ten, b"DATA").unwrap();
        let m = std::fs::symlink_metadata(&p).unwrap();
        assert!(m.file_type().is_file() && !m.file_type().is_symlink());
        assert_eq!(std::fs::read(&p).unwrap(), b"DATA");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn dong_roi_mo_lai_nguyen_ven_va_tat_dinh() {
        let g = goi_mau();
        let a = g.ma_hoa();
        let b = g.ma_hoa();
        assert_eq!(a, b, "đóng hai lần phải ra cùng byte");
        let m = GoiNguon::giai_ma(&a).unwrap();
        assert_eq!(m, g);
        assert_eq!(m.main_rel, "app.vis");
        assert_eq!(m.files.len(), 2);
    }

    #[test]
    fn thu_tu_tep_khong_anh_huong_byte() {
        let a = GoiNguon::moi(
            "a.vis",
            vec![
                ("a.vis".to_string(), "fn main():\n    ()\n".to_string()),
                ("z.vis".to_string(), "pub let z = 2\n".to_string()),
            ],
        )
        .unwrap();
        let b = GoiNguon::moi(
            "a.vis",
            vec![
                ("z.vis".to_string(), "pub let z = 2\n".to_string()),
                ("a.vis".to_string(), "fn main():\n    ()\n".to_string()),
            ],
        )
        .unwrap();
        assert_eq!(a.ma_hoa(), b.ma_hoa());
    }

    #[test]
    fn sai_magic_phien_ban_kind_va_sha() {
        let g = goi_mau();
        let good = g.ma_hoa();

        let mut x = good.clone();
        x[0] = b'X';
        assert!(GoiNguon::giai_ma(&x).unwrap_err().contains("magic"));

        let mut x = good.clone();
        x[4] = 9;
        assert!(GoiNguon::giai_ma(&x).unwrap_err().contains("phiên bản"));

        let mut x = good.clone();
        x[6] = 2;
        assert!(GoiNguon::giai_ma(&x).unwrap_err().contains("kind"));

        let mut x = good.clone();
        let n = x.len();
        x[n - 1] ^= 0xFF;
        assert!(GoiNguon::giai_ma(&x).unwrap_err().contains("sha256"));

        assert!(GoiNguon::giai_ma(&[0u8; 10])
            .unwrap_err()
            .contains("quá ngắn"));
    }

    #[test]
    fn tu_choi_dan_dan_nguy_hiem() {
        for rel in [
            "/etc/passwd",
            "../x.vis",
            "a/../../b.vis",
            "./a.vis",
            "C:/x.vis",
            "a\\b.vis",
        ] {
            assert!(
                GoiNguon::moi(rel, vec![(rel.to_string(), String::new())]).is_err(),
                "phải từ chối `{rel}`"
            );
        }
        // Trùng không phân biệt hoa/thường (Windows).
        let e = GoiNguon::moi(
            "A.vis",
            vec![
                ("A.vis".to_string(), String::new()),
                ("a.vis".to_string(), String::new()),
            ],
        )
        .unwrap_err();
        assert!(e.contains("trùng"), "{e}");
        // main_rel vắng mặt.
        assert!(GoiNguon::moi("khong-co.vis", vec![("a.vis".into(), String::new())]).is_err());
    }

    /// **ST-713 (VD-764)** — đột biến ngẫu nhiên trên gói hợp lệ: mọi ca chỉ `Err`/`Ok`, **không
    /// panic**, kể cả khi trailer được tính lại để đi sâu vào nhánh giải mã trường.
    #[test]
    fn dot_bien_ngau_nhien_khong_panic() {
        let goc = goi_mau().ma_hoa();
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        for _ in 0..2000 {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let mut b = goc.clone();
            let n = (x as usize % 3) + 1;
            for k in 0..n {
                let i = ((x >> (k * 8)) as usize) % b.len();
                b[i] ^= 0xA5;
            }
            let cut = (x as usize) % (b.len() + 1);
            b.truncate(cut);
            let _ = GoiNguon::giai_ma(&b);
        }
        // Đột biến **phần thân** rồi tính lại sha: ép decoder đi vào các nhánh độ dài.
        for _ in 0..2000 {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let mut b = goc.clone();
            let n = b.len();
            let i = (x as usize) % (n - 32);
            b[i] ^= 0x5A;
            let (than, _) = b.split_at(n - 32);
            let h = vis_bytecode::format::bytes_hash(than);
            b[n - 32..].copy_from_slice(&h);
            let _ = GoiNguon::giai_ma(&b);
        }
    }

    /// Header khai số tệp/độ dài khổng lồ nhưng sha hợp lệ: phải bị chặn bởi trần **trước** khi
    /// cấp phát (không treo/OOM).
    #[test]
    fn header_bom_bi_chan_truoc_cap_phat() {
        let mut than = Vec::new();
        than.extend_from_slice(&MAGIC);
        than.extend_from_slice(&PHIEN_BAN.to_le_bytes());
        than.push(KIND_NGUON);
        than.push(0);
        than.extend_from_slice(&1u32.to_le_bytes());
        than.push(b'a');
        than.extend_from_slice(&u32::MAX.to_le_bytes()); // n_files
        let mut b = than.clone();
        b.extend_from_slice(&vis_bytecode::format::bytes_hash(&than));
        let e = GoiNguon::giai_ma(&b).unwrap_err();
        assert!(e.contains("số tệp"), "{e}");

        // n = 1 nhưng độ dài tệp = u64::MAX (vượt trần trước khi đọc byte).
        let mut than = Vec::new();
        than.extend_from_slice(&MAGIC);
        than.extend_from_slice(&PHIEN_BAN.to_le_bytes());
        than.push(KIND_NGUON);
        than.push(0);
        than.extend_from_slice(&1u32.to_le_bytes());
        than.push(b'a');
        than.extend_from_slice(&1u32.to_le_bytes());
        than.extend_from_slice(&1u32.to_le_bytes());
        than.push(b'a');
        than.extend_from_slice(&u64::MAX.to_le_bytes());
        let mut b = than.clone();
        b.extend_from_slice(&vis_bytecode::format::bytes_hash(&than));
        let e = GoiNguon::giai_ma(&b).unwrap_err();
        assert!(e.contains("vượt trần"), "{e}");
    }

    #[test]
    fn goi_cut_giua_truong_khong_panic() {
        let good = goi_mau().ma_hoa();
        for cut in (0..good.len() - 33).step_by(7) {
            let _ = GoiNguon::giai_ma(&good[..cut]);
        }
        // Cắt đúng sau magic+header nhưng còn trailer sai kích thước.
        assert!(GoiNguon::giai_ma(&good[..20]).is_err());
    }
    #[test]
    fn st1032_doc_goi_bytes_chan_qua_tran() {
        let d = std::env::temp_dir().join(format!("vis-bundle-1032-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let lon = d.join("lon.visb");
        let f = std::fs::File::create(&lon).unwrap();
        f.set_len(MAX_GOI_BYTES + 1).unwrap();
        drop(f);
        let e = doc_goi_bytes(&lon).unwrap_err();
        assert!(e.contains("vượt trần"), "{e}");
        let nho = d.join("nho.visb");
        std::fs::write(&nho, b"abc").unwrap();
        assert_eq!(doc_goi_bytes(&nho).unwrap(), b"abc");
        let _ = std::fs::remove_dir_all(&d);
    }
}
