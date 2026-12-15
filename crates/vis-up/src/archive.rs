// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-404b (ADR-011 Pha 2)** — giải nén an toàn `.tar.gz` / `.zip`.
//!
//! Chặn symlink/hardlink/device, path traversal (`..`, `/`, `\`, `:`),
//! giới hạn 64 MiB tổng và 256 tệp.

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

pub(crate) const GIOI_HAN_TONG: u64 = 64 * 1024 * 1024;
pub(crate) const GIOI_HAN_TEP: usize = 256;

/// Giới hạn kích thước PAX header (S5).
const GIOI_HAN_PAX: u64 = 1024 * 1024;

/// **ST-1124** — mở chỉ-đọc O_NONBLOCK trên Unix (dùng chung vis-up) để khe metadata→open
/// không treo FIFO; nền khác giữ `File::open`.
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
pub(crate) fn mo_tep_thuong(p: &Path) -> io::Result<fs::File> {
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
    fs::OpenOptions::new()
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
pub(crate) fn mo_tep_thuong(p: &Path) -> io::Result<fs::File> {
    fs::File::open(p)
}

/// **ST-1053** — đọc trọn tệp có trần `max` byte: chỉ tệp thường (kiểm trước khi mở để
/// FIFO không treo, kiểm lại trên handle chống đua), đọc `take(max+1)`.
pub(crate) fn doc_tong_co_tran(p: &Path, max: u64) -> Result<Vec<u8>, String> {
    let md = fs::metadata(p).map_err(|e| format!("không đọc metadata `{}`: {e}", p.display()))?;
    if !md.is_file() {
        return Err(format!("`{}` không phải tệp thường", p.display()));
    }
    let f = mo_tep_thuong(p).map_err(|e| format!("không đọc `{}`: {e}", p.display()))?;
    if !f.metadata().map(|m| m.is_file()).unwrap_or(false) {
        return Err(format!("`{}` không phải tệp thường", p.display()));
    }
    let mut b = Vec::new();
    f.take(max.saturating_add(1))
        .read_to_end(&mut b)
        .map_err(|e| format!("không đọc `{}`: {e}", p.display()))?;
    if b.len() as u64 > max {
        return Err(format!("`{}` vượt quá giới hạn {max} byte", p.display()));
    }
    Ok(b)
}

/// **ST-1054** — đọc chuỗi UTF-8 có trần qua [`doc_tong_co_tran`].
pub(crate) fn doc_chuoi_co_tran(p: &Path, max: u64) -> Result<String, String> {
    let b = doc_tong_co_tran(p, max)?;
    String::from_utf8(b).map_err(|_| format!("`{}` không phải UTF-8", p.display()))
}

/// Giải nén archive (`.tar.gz` hoặc `.zip`) vào `dst_dir`.
pub fn giai_nen(archive: &Path, dst_dir: &Path) -> Result<(), String> {
    let name = archive
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        giai_nen_tar_gz(archive, dst_dir)
    } else if name.ends_with(".zip") {
        giai_nen_zip(archive, dst_dir)
    } else {
        Err(format!(
            "visup: định dạng archive không hỗ trợ `{}` (chỉ .tar.gz/.zip)",
            archive.display()
        ))
    }
}

/// **ST-883** — segment nguy hiểm trên Windows (đuôi space/chấm hoặc tên thiết bị).
fn seg_windows_nguy_hiem(seg: &str) -> bool {
    if seg.ends_with(' ') || seg.ends_with('.') {
        return true;
    }
    let stem = seg.split('.').next().unwrap_or("").trim_end();
    let upper = stem.to_ascii_uppercase();
    if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
        return true;
    }
    let b = upper.as_bytes();
    b.len() == 4 && (upper.starts_with("COM") || upper.starts_with("LPT")) && b[3].is_ascii_digit()
}

fn kiem_ten_an_toan(name: &str) -> Result<PathBuf, String> {
    if name.is_empty() {
        return Err("visup: archive chứa tên tệp rỗng".to_string());
    }
    if name.contains('\\') || name.contains(':') || name.starts_with('/') {
        return Err(format!(
            "visup: archive chứa đường dẫn không an toàn `{name}`"
        ));
    }
    let mut rel = PathBuf::new();
    for seg in name.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return Err(format!("visup: archive chứa path traversal `{name}`"));
        }
        if seg_windows_nguy_hiem(seg) {
            return Err(format!(
                "visup: archive chứa tên không an toàn trên Windows `{name}`"
            ));
        }
        rel.push(seg);
    }
    if rel.as_os_str().is_empty() {
        return Err(format!("visup: archive chứa đường dẫn rỗng `{name}`"));
    }
    Ok(rel)
}

/// **ST-1027** — không cho ghi/đi xuyên qua bất kỳ thành phần symlink có sẵn trong đích.
fn kiem_khong_symlink(dst_dir: &Path, rel: &Path) -> Result<(), String> {
    let mut cur = dst_dir.to_path_buf();
    for comp in rel.components() {
        cur.push(comp.as_os_str());
        match fs::symlink_metadata(&cur) {
            Ok(md) => {
                if md.file_type().is_symlink() {
                    return Err(format!(
                        "visup: đích giải nén chứa symlink `{}`",
                        cur.display()
                    ));
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => break,
            Err(e) => return Err(format!("visup: không đọc được `{}`: {e}", cur.display())),
        }
    }
    Ok(())
}

fn dam_bao_cha(dst_dir: &Path, rel: &Path) -> Result<PathBuf, String> {
    kiem_khong_symlink(dst_dir, rel)?;
    let full = dst_dir.join(rel);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("visup: không tạo thư mục `{}`: {e}", parent.display()))?;
    }
    Ok(full)
}

struct GioiHanR<'a, R: Read> {
    inner: &'a mut R,
    con_lai: u64,
}

impl<'a, R: Read> Read for GioiHanR<'a, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.con_lai == 0 {
            return Ok(0);
        }
        let muon = buf.len().min(self.con_lai as usize);
        let n = self.inner.read(&mut buf[..muon])?;
        self.con_lai = self.con_lai.saturating_sub(n as u64);
        Ok(n)
    }
}

fn giai_nen_tar_gz(archive: &Path, dst_dir: &Path) -> Result<(), String> {
    // **ST-1163**: chỉ tệp thường + mở O_NONBLOCK (chống treo FIFO kể cả khe metadata→open).
    let md = fs::metadata(archive)
        .map_err(|e| format!("visup: không mở archive `{}`: {e}", archive.display()))?;
    if !md.is_file() {
        return Err(format!(
            "visup: không mở archive `{}`: không phải tệp thường",
            archive.display()
        ));
    }
    let f = mo_tep_thuong(archive)
        .map_err(|e| format!("visup: không mở archive `{}`: {e}", archive.display()))?;
    if !f.metadata().map(|m| m.is_file()).unwrap_or(false) {
        return Err(format!(
            "visup: không mở archive `{}`: không phải tệp thường",
            archive.display()
        ));
    }
    let gz = flate2::read::MultiGzDecoder::new(f);
    let mut tar = TarReader {
        r: gz,
        ten_cho: None,
    };
    let mut tong: u64 = 0;
    let mut dem: usize = 0;
    let mut da_co: std::collections::BTreeSet<PathBuf> = std::collections::BTreeSet::new();
    while let Some(ent) = tar.next_entry()? {
        dem += 1;
        if dem > GIOI_HAN_TEP {
            return Err(format!("visup: archive vượt quá {GIOI_HAN_TEP} tệp"));
        }
        let rel = kiem_ten_an_toan(&ent.name)?;
        match ent.kind {
            TarKind::Directory => {
                kiem_khong_symlink(dst_dir, &rel)?;
                fs::create_dir_all(dst_dir.join(&rel))
                    .map_err(|e| format!("visup: không tạo thư mục `{}`: {e}", rel.display()))?;
            }
            TarKind::Regular => {
                if !da_co.insert(rel.clone()) {
                    return Err(format!(
                        "visup: archive chứa mục trùng lặp `{}`",
                        rel.display()
                    ));
                }
                if tong.saturating_add(ent.size) > GIOI_HAN_TONG {
                    return Err("visup: archive vượt quá giới hạn 64 MiB".to_string());
                }
                let full = dam_bao_cha(dst_dir, &rel)?;
                let mut out = fs::File::create(&full)
                    .map_err(|e| format!("visup: không ghi `{}`: {e}", full.display()))?;
                let mut limited = GioiHanR {
                    inner: &mut tar.r,
                    con_lai: ent.size,
                };
                let n = io::copy(&mut limited, &mut out)
                    .map_err(|e| format!("visup: lỗi giải nén `{}`: {e}", ent.name))?;
                if n != ent.size {
                    return Err(format!("visup: kích thước tệp `{}` không khớp", ent.name));
                }
                tar.skip_pad(ent.size)?;
                tong += ent.size;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mode = if ent.mode & 0o111 != 0 { 0o755 } else { 0o644 };
                    let _ = fs::set_permissions(&full, fs::Permissions::from_mode(mode));
                }
            }
            TarKind::Pax | TarKind::LongName => {
                // S5: đã đọc/skip data trong next(); chỉ đếm vào GIOI_HAN_TEP.
            }
            TarKind::Unsupported => {
                return Err(format!(
                    "visup: archive chứa mục không hỗ trợ (symlink/hardlink/device): `{}`",
                    ent.name
                ));
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TarKind {
    Regular,
    Directory,
    Pax,
    LongName,
    Unsupported,
}

/// Đọc tên `path` từ PAX header `x` (cùng luật độ dài record của `vis-pkg::archive`).
fn doc_pax_path(data: &[u8]) -> Result<Option<String>, String> {
    let s = std::str::from_utf8(data)
        .map_err(|e| format!("visup: PAX header không phải UTF-8: {e}"))?;
    let s = s.strip_suffix('\n').unwrap_or(s);
    let mut path = None;
    for line in s.split('\n') {
        let Some((len_s, rest)) = line.split_once(' ') else {
            return Err("visup: PAX header hỏng (thiếu độ dài)".to_string());
        };
        // **ST-1163**: độ dài PAX chỉ chữ số thập phân (chặn `+11`, parse nhận `+`).
        if len_s.is_empty() || !len_s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("visup: PAX header độ dài hỏng: `{len_s}`"));
        }
        let len: usize = len_s
            .parse()
            .map_err(|_| format!("visup: PAX header độ dài hỏng: `{len_s}`"))?;
        if len != line.len() + 1 || len < 4 {
            return Err("visup: PAX header độ dài không khớp".to_string());
        }
        if let Some((k, v)) = rest.split_once('=') {
            if k == "path" {
                path = Some(v.to_string());
            }
        }
    }
    Ok(path)
}
struct TarEntry {
    name: String,
    size: u64,
    #[cfg_attr(not(unix), allow(dead_code))]
    mode: u32,
    kind: TarKind,
}
struct TarReader<R: Read> {
    r: R,
    /// Tên dài từ PAX `x`/GNU longname `L` chờ áp cho mục kế tiếp.
    ten_cho: Option<String>,
}

impl<R: Read> TarReader<R> {
    fn read_exact_or_eof(&mut self, buf: &mut [u8]) -> Result<bool, String> {
        let mut off = 0;
        while off < buf.len() {
            let n = self
                .r
                .read(&mut buf[off..])
                .map_err(|e| format!("visup: lỗi đọc tar: {e}"))?;
            if n == 0 {
                if off == 0 {
                    return Ok(false);
                }
                return Err("visup: tar header bị cắt ngắn".to_string());
            }
            off += n;
        }
        Ok(true)
    }

    fn skip_pad(&mut self, size: u64) -> Result<(), String> {
        let pad = (512 - (size % 512)) % 512;
        if pad == 0 {
            return Ok(());
        }
        let mut buf = [0u8; 512];
        self.r
            .read_exact(&mut buf[..pad as usize])
            .map_err(|e| format!("visup: lỗi đọc tar pad: {e}"))
    }

    fn next_entry(&mut self) -> Result<Option<TarEntry>, String> {
        let mut header = [0u8; 512];
        if !self.read_exact_or_eof(&mut header)? {
            return Ok(None);
        }
        if header.iter().all(|&b| b == 0) {
            return Ok(None);
        }
        // checksum
        let mut sum: u32 = 0;
        for (i, &b) in header.iter().enumerate() {
            if (148..156).contains(&i) {
                sum += b' ' as u32;
            } else {
                sum += b as u32;
            }
        }
        let chks = parse_octal(&header[148..156]);
        if chks != sum as u64 {
            return Err("visup: tar checksum không hợp lệ".to_string());
        }
        let name = parse_name(&header);
        let mode = parse_octal(&header[100..108]) as u32;
        let size = parse_octal(&header[124..136]);
        let typeflag = header[156];
        let kind = match typeflag {
            b'0' | 0 => TarKind::Regular,
            b'5' => TarKind::Directory,
            b'x' | b'g' | b'X' | b'G' => TarKind::Pax,
            b'L' => TarKind::LongName,
            b'1' | b'2' | b'3' | b'4' | b'6' => TarKind::Unsupported,
            _ => TarKind::Unsupported,
        };
        // S5: chặn PAX/longname quá lớn để tránh DoS.
        if matches!(kind, TarKind::Pax | TarKind::LongName) {
            if size > GIOI_HAN_PAX {
                return Err(format!(
                    "visup: PAX header `{name}` vượt quá giới hạn {} byte",
                    GIOI_HAN_PAX
                ));
            }
            let data = self.read_data(size)?;
            if kind == TarKind::Pax {
                if typeflag == b'x' {
                    if let Some(p) = doc_pax_path(&data)? {
                        self.ten_cho = Some(p);
                    }
                }
            } else {
                let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
                let ten = std::str::from_utf8(&data[..end])
                    .map_err(|e| format!("visup: GNU longname không phải UTF-8: {e}"))?;
                self.ten_cho = Some(ten.to_string());
            }
            return Ok(Some(TarEntry {
                name,
                size: 0,
                mode,
                kind,
            }));
        }
        let name = self.ten_cho.take().unwrap_or(name);
        if matches!(kind, TarKind::Directory) {
            if size > 0 {
                return Err(format!("visup: thư mục tar `{name}` có dữ liệu"));
            }
            return Ok(Some(TarEntry {
                name,
                size: 0,
                mode,
                kind,
            }));
        }
        if matches!(kind, TarKind::Unsupported) {
            return Err(format!(
                "visup: archive chứa mục không hỗ trợ (symlink/hardlink/device): `{name}`"
            ));
        }
        Ok(Some(TarEntry {
            name,
            size,
            mode,
            kind,
        }))
    }

    fn read_data(&mut self, size: u64) -> Result<Vec<u8>, String> {
        let mut data = vec![0u8; size as usize];
        self.r
            .read_exact(&mut data)
            .map_err(|e| format!("visup: lỗi đọc tar: {e}"))?;
        self.skip_pad(size)?;
        Ok(data)
    }
}

fn parse_octal(field: &[u8]) -> u64 {
    let mut v: u64 = 0;
    for &b in field {
        if b == 0 || b == b' ' {
            if v == 0 {
                continue;
            } else {
                break;
            }
        }
        if !(b'0'..=b'7').contains(&b) {
            break;
        }
        v = v.saturating_mul(8).saturating_add((b - b'0') as u64);
    }
    // some tar uses base-256 for large values; rare, treat as 0-safe fallback
    v
}

fn parse_name(header: &[u8; 512]) -> String {
    let name = parse_cstr(&header[0..100]);
    let magic = &header[257..263];
    let prefix = parse_cstr(&header[345..500]);
    if (magic.starts_with(b"ustar")) && !prefix.is_empty() {
        format!("{prefix}/{name}")
    } else {
        name
    }
}

fn parse_cstr(buf: &[u8]) -> String {
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..len]).trim().to_string()
}

fn giai_nen_zip(archive: &Path, dst_dir: &Path) -> Result<(), String> {
    // S1 + **ST-1053**: đọc archive có trần qua `take(max+1)` từ handle đã kiểm tệp thường
    // (đóng khe metadata→fs::read và chặn FIFO).
    let data = doc_tong_co_tran(archive, GIOI_HAN_TONG)
        .map_err(|e| format!("visup: archive `{}`: {e}", archive.display()))?;
    let eocd = tim_eocd(&data)?;
    let mut off = eocd.cd_off as usize;
    let cd_end = off.saturating_add(eocd.cd_size as usize);
    if cd_end > data.len() {
        return Err("visup: zip central directory vượt quá tệp".to_string());
    }
    let mut tong: u64 = 0;
    let mut dem: usize = 0usize;
    let mut da_co: std::collections::BTreeSet<PathBuf> = std::collections::BTreeSet::new();
    for _ in 0..eocd.cd_count {
        if off + 46 > cd_end {
            return Err("visup: zip CD bị cắt ngắn".to_string());
        }
        let sig = u32_le(&data[off..off + 4]);
        if sig != 0x02014b50 {
            return Err("visup: zip CD signature không hợp lệ".to_string());
        }
        let flags = u16_le(&data[off + 8..off + 10]);
        let method = u16_le(&data[off + 10..off + 12]);
        let comp_size = u32_le(&data[off + 20..off + 24]) as u64;
        let uncomp_size = u32_le(&data[off + 24..off + 28]) as u64;
        let name_len = u16_le(&data[off + 28..off + 30]) as usize;
        let extra_len = u16_le(&data[off + 30..off + 32]) as usize;
        let comment_len = u16_le(&data[off + 32..off + 34]) as usize;
        let ext_attr = u32_le(&data[off + 38..off + 42]);
        let lh_off = u32_le(&data[off + 42..off + 46]) as usize;
        let name_start = off + 46;
        let name_end = name_start + name_len;
        if name_end > data.len() {
            return Err("visup: zip name vượt biên".to_string());
        }
        let name = String::from_utf8_lossy(&data[name_start..name_end]).to_string();
        let next = name_end + extra_len + comment_len;
        off = next;

        if flags & 0x1 != 0 {
            return Err(format!("visup: zip mục mã hoá không được hỗ trợ: `{name}`"));
        }
        // symlink detection via Unix mode in upper 16 bits
        let unix_mode = ext_attr >> 16;
        let file_type = unix_mode & 0o170000;
        if file_type == 0o120000 {
            return Err(format!(
                "visup: zip chứa symlink không được hỗ trợ: `{name}`"
            ));
        }

        let is_dir = name.ends_with('/');
        let rel_name = name.trim_end_matches('/').to_string();
        if rel_name.is_empty() {
            continue;
        }
        let rel = kiem_ten_an_toan(&rel_name)?;
        dem += 1;
        if dem > GIOI_HAN_TEP {
            return Err(format!("visup: archive vượt quá {GIOI_HAN_TEP} tệp"));
        }

        if is_dir || file_type == 0o040000 {
            kiem_khong_symlink(dst_dir, &rel)?;
            fs::create_dir_all(dst_dir.join(&rel))
                .map_err(|e| format!("visup: không tạo thư mục `{}`: {e}", rel.display()))?;
            continue;
        }
        if !da_co.insert(rel.clone()) {
            return Err(format!("visup: zip chứa mục trùng lặp `{}`", rel.display()));
        }
        // regular file (or unknown mode - treat as regular)
        if file_type != 0 && file_type != 0o100000 {
            return Err(format!("visup: zip chứa loại tệp không hỗ trợ: `{name}`"));
        }
        if tong.saturating_add(uncomp_size) > GIOI_HAN_TONG {
            return Err("visup: archive vượt quá giới hạn 64 MiB".to_string());
        }

        // read local file header
        if lh_off + 30 > data.len() {
            return Err("visup: zip LFH vượt biên".to_string());
        }
        if u32_le(&data[lh_off..lh_off + 4]) != 0x04034b50 {
            return Err("visup: zip LFH signature không hợp lệ".to_string());
        }
        let lh_name_len = u16_le(&data[lh_off + 26..lh_off + 28]) as usize;
        let lh_extra_len = u16_le(&data[lh_off + 28..lh_off + 30]) as usize;
        let data_start = lh_off + 30 + lh_name_len + lh_extra_len;
        let data_end = data_start.saturating_add(comp_size as usize);
        if data_end > data.len() {
            return Err("visup: zip data vượt biên".to_string());
        }
        let comp_data = &data[data_start..data_end];

        let out_bytes = match method {
            0 => {
                if comp_size != uncomp_size {
                    return Err(format!("visup: zip stored size không khớp: `{name}`"));
                }
                comp_data.to_vec()
            }
            8 => {
                // S1: giới hạn đọc chống zip-bomb - dừng ngay khi vượt uncomp_size hoặc ngân sách.
                let gioi_han = uncomp_size
                    .saturating_add(1)
                    .min(GIOI_HAN_TONG.saturating_sub(tong).saturating_add(1));
                let mut dec = flate2::read::DeflateDecoder::new(comp_data);
                let mut limited = (&mut dec).take(gioi_han);
                let mut out = Vec::with_capacity(uncomp_size.min(GIOI_HAN_TONG) as usize);
                limited
                    .read_to_end(&mut out)
                    .map_err(|e| format!("visup: lỗi giải nén zip `{name}`: {e}"))?;
                out
            }
            _ => {
                return Err(format!(
                    "visup: zip compression method {method} không hỗ trợ: `{name}`"
                ))
            }
        };
        if out_bytes.len() as u64 != uncomp_size {
            return Err(format!(
                "visup: zip kích thước giải nén không khớp: `{name}`"
            ));
        }

        let full = dam_bao_cha(dst_dir, &rel)?;
        fs::write(&full, &out_bytes)
            .map_err(|e| format!("visup: không ghi `{}`: {e}", full.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if unix_mode & 0o111 != 0 { 0o755 } else { 0o644 };
            let _ = fs::set_permissions(&full, fs::Permissions::from_mode(mode));
        }
        tong += uncomp_size;
    }
    Ok(())
}

struct Eocd {
    cd_off: u32,
    cd_size: u32,
    cd_count: u32,
}

fn tim_eocd(data: &[u8]) -> Result<Eocd, String> {
    if data.len() < 22 {
        return Err("visup: zip quá nhỏ".to_string());
    }
    let max_back = data.len().min(22 + 65535);
    for i in (data.len() - max_back..=data.len() - 22).rev() {
        if u32_le(&data[i..i + 4]) == 0x06054b50 {
            let comment_len = u16_le(&data[i + 20..i + 22]) as usize;
            if i + 22 + comment_len != data.len() {
                continue;
            }
            let cd_count = u16_le(&data[i + 10..i + 12]) as u32;
            let cd_size = u32_le(&data[i + 12..i + 16]);
            let cd_off = u32_le(&data[i + 16..i + 20]);
            return Ok(Eocd {
                cd_off,
                cd_size,
                cd_count,
            });
        }
    }
    Err("visup: không tìm thấy EOCD trong zip".to_string())
}

fn u16_le(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}
fn u32_le(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t_entry(typeflag: u8, name: &str, size: u64, data: &[u8]) -> Vec<u8> {
        let mut h = [0u8; 512];
        let nb = name.as_bytes();
        h[..nb.len()].copy_from_slice(nb);
        h[100..108].copy_from_slice(b"0000644\0");
        let sz = format!("{size:011o}\0");
        h[124..136].copy_from_slice(sz.as_bytes());
        h[156] = typeflag;
        for x in &mut h[148..156] {
            *x = b' ';
        }
        let sum: u32 = h.iter().map(|&x| x as u32).sum();
        h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
        let mut out = h.to_vec();
        out.extend_from_slice(data);
        let pad = (512 - (data.len() % 512)) % 512;
        out.extend(std::iter::repeat_n(0u8, pad));
        out
    }

    #[test]
    fn st890_tar_thu_muc_co_du_lieu_va_unsupported_tu_choi() {
        // Directory size=0 hợp lệ
        let d = t_entry(b'5', "dir", 0, b"");
        let mut r = TarReader {
            r: &d[..],
            ten_cho: None,
        };
        assert!(r.next_entry().unwrap().is_some());
        let d0 = t_entry(b'5', "dir", 3, b"abc");
        let mut r = TarReader {
            r: &d0[..],
            ten_cho: None,
        };
        let e = r.next_entry().err().unwrap();
        assert!(e.contains("có dữ liệu"), "{e}");
        let un = t_entry(b'1', "link", 0, b"");
        let mut r = TarReader {
            r: &un[..],
            ten_cho: None,
        };
        let e = r.next_entry().err().unwrap();
        assert!(e.contains("không hỗ trợ"), "{e}");
    }

    #[test]
    fn st890_next_entry_fuzz_khong_panic() {
        let mut s: u64 = 0xA5A5_1234_DEAD_BEEF;
        for ca in 0..800u32 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let len = (s as usize) % 1600;
            let mut v = vec![0u8; len];
            for b in &mut v {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                *b = (s >> 32) as u8;
            }
            let r = std::panic::catch_unwind(|| {
                let mut tr = TarReader {
                    r: &v[..],
                    ten_cho: None,
                };
                let _ = tr.next_entry();
            });
            assert!(r.is_ok(), "panic ca={ca}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn st1027_tar_khong_ghi_xuyen_symlink_trong_dich() {
        use std::io::Write;
        let d = std::env::temp_dir().join(format!("visup-st1027-arch-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let dst = d.join("dst");
        let victim = d.join("victim");
        fs::create_dir_all(&dst).unwrap();
        fs::create_dir_all(&victim).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&victim, dst.join("link")).unwrap();
        let mut tar = Vec::new();
        tar.extend(t_entry(b'0', "link/evil.txt", 4, b"evil"));
        tar.extend(vec![0u8; 1024]);
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(&tar).unwrap();
        let gz = enc.finish().unwrap();
        let arc = d.join("a.tar.gz");
        fs::write(&arc, &gz).unwrap();
        let e = giai_nen_tar_gz(&arc, &dst).unwrap_err();
        assert!(e.contains("symlink"), "{e}");
        assert!(!victim.join("evil.txt").exists());
        // Mục Directory dưới symlink cũng bị chặn.
        let mut tar = Vec::new();
        tar.extend(t_entry(b'5', "link/sub", 0, b""));
        tar.extend(vec![0u8; 1024]);
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(&tar).unwrap();
        let gz = enc.finish().unwrap();
        fs::write(&arc, &gz).unwrap();
        let e = giai_nen_tar_gz(&arc, &dst).unwrap_err();
        assert!(e.contains("symlink"), "{e}");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn st890_eocd_eocd_gia_trong_comment_bi_bo_qua() {
        let mut real = vec![0u8; 22];
        real[0..4].copy_from_slice(&0x06054b50u32.to_le_bytes());
        real[10..12].copy_from_slice(&1u16.to_le_bytes());
        real[12..16].copy_from_slice(&10u32.to_le_bytes());
        real[16..20].copy_from_slice(&7u32.to_le_bytes());
        let mut comment = b"note".to_vec();
        comment.extend_from_slice(&0x06054b50u32.to_le_bytes());
        comment.extend_from_slice(&[1, 2, 3, 4]);
        real[20..22].copy_from_slice(&(comment.len() as u16).to_le_bytes());
        real.extend_from_slice(&comment);
        let e = tim_eocd(&real).unwrap();
        assert_eq!(e.cd_off, 7);
        assert_eq!(e.cd_count, 1);
    }
    #[test]
    fn st1053_doc_tong_co_tran_chan_qua_tran_va_khong_thuong() {
        let d = std::env::temp_dir().join(format!("visup-st1053-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let p = d.join("nho");
        fs::write(&p, b"abc").unwrap();
        assert_eq!(doc_tong_co_tran(&p, 3).unwrap(), b"abc");
        assert!(doc_tong_co_tran(&p, 2).unwrap_err().contains("vượt quá"));
        let lon = d.join("lon");
        let f = fs::File::create(&lon).unwrap();
        f.set_len(GIOI_HAN_TONG + 1).unwrap();
        drop(f);
        let e = doc_tong_co_tran(&lon, GIOI_HAN_TONG).unwrap_err();
        assert!(e.contains("vượt quá"), "{e}");
        #[cfg(unix)]
        {
            let fifo = d.join("fifo");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            let e = doc_tong_co_tran(&fifo, GIOI_HAN_TONG).unwrap_err();
            assert!(e.contains("tệp thường"), "{e}");
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn st1163_tar_gz_tu_choi_fifo_va_pax_do_dai_chi_so() {
        assert!(doc_pax_path(b"+11 path=x\n")
            .unwrap_err()
            .contains("độ dài hỏng"));
        assert_eq!(doc_pax_path(b"10 path=x\n").unwrap().as_deref(), Some("x"));
        assert!(doc_pax_path(b" path=x\n").is_err());
        #[cfg(unix)]
        {
            let d = std::env::temp_dir().join(format!("visup-st1163-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(&d).unwrap();
            let fifo = d.join("hang.tar.gz");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            let dst = d.join("dst");
            let e = giai_nen_tar_gz(&fifo, &dst).unwrap_err();
            assert!(e.contains("tệp thường"), "{e}");
            let _ = fs::remove_dir_all(&d);
        }
    }
}
