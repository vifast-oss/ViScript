// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-307/ST-310c (VD-285)** — chính sách quyền và sandbox preopen của plugin WASI.
//!
//! - [`ChinhSach`] tắt cứng plugin động khi `--strict-caps`/`--sandbox` — kiểm **trước** khi
//!   đọc bất kỳ tệp nào (`VS0604`).
//! - Cap `write = false` được preopen qua **bản sao tạm** hạ quyền (`r-x`/`r--`) vì WASI
//!   Preview 1 không có preopen chỉ đọc; cap `write = true` preopen thẳng thư mục gốc.
//! - Bản sao bỏ qua symlink, có trần tệp/byte/độ sâu; mọi lỗi là `Error` có mã, không panic.

use std::fs;
use std::path::{Path, PathBuf};

use vis_plugin_abi::{Cap, Error, Result};

/// Chính sách quyền của phiên chạy.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChinhSach {
    /// `--strict-caps`: plugin động **tắt cứng**.
    pub strict_caps: bool,
    /// `--sandbox`: plugin động **tắt cứng**.
    pub sandbox: bool,
}

impl ChinhSach {
    /// Chính sách mặc định (cho phép plugin động, vẫn chỉ trong `cap`).
    pub fn moi() -> Self {
        Self::default()
    }

    /// Dựng từ hai cờ CLI.
    pub fn tu_co(strict_caps: bool, sandbox: bool) -> Self {
        Self {
            strict_caps,
            sandbox,
        }
    }

    /// `true` nếu plugin động bị tắt.
    pub fn tat_plugin_dong(&self) -> bool {
        self.strict_caps || self.sandbox
    }

    /// Chặn sớm, **trước** mọi truy cập tệp.
    pub fn kiem_tra(&self) -> Result<()> {
        if self.strict_caps {
            return Err(Error::new(
                "VS0604",
                "plugin động bị tắt cứng khi bật `--strict-caps` (VD-278/VD-283)",
            ));
        }
        if self.sandbox {
            return Err(Error::new(
                "VS0604",
                "plugin động bị tắt cứng khi bật `--sandbox` (VD-278/VD-283)",
            ));
        }
        Ok(())
    }
}

/// Chuẩn hoá cap và dựng **bản sao chỉ-đọc** cho cap `write = false`.
pub(crate) fn chuan_hoa_caps(caps: Vec<Cap>) -> Result<(Vec<Cap>, Vec<PathBuf>, Vec<PathBuf>)> {
    let mut ra = Vec::with_capacity(caps.len());
    let mut preopens = Vec::with_capacity(caps.len());
    let mut tam = Vec::new();
    for c in caps.into_iter() {
        if c.kind != "Dir" {
            don_tam(&mut tam);
            return Err(Error::new(
                "VS0604",
                format!(
                    "plugin WASI chỉ nhận `cap[Dir]` ở bản này (nhận `cap[{}]`)",
                    c.kind
                ),
            ));
        }
        let root = match fs::canonicalize(&c.root) {
            Ok(r) => r,
            Err(e) => {
                don_tam(&mut tam);
                return Err(Error::io(format!(
                    "không canonicalize được cap `{}`: {e}",
                    c.root.display()
                )));
            }
        };
        if !root.is_dir() {
            don_tam(&mut tam);
            return Err(Error::new(
                "VS0604",
                format!("cap `{}` không phải thư mục", c.root.display()),
            ));
        }
        if c.write {
            preopens.push(root.clone());
            ra.push(Cap {
                kind: c.kind,
                root,
                write: true,
            });
            continue;
        }
        // **Sóng 183 (VD-580)**: đích sao chép tạo độc quyền, tên không đoán được —
        // không `remove_dir_all` trên đường dẫn đoán trước rồi tạo lại.
        let dich = match super::tao_thu_muc_tam_rieng("vis-plugin-ro") {
            Ok(d) => d,
            Err(e) => {
                don_tam(&mut tam);
                return Err(Error::io(format!("không tạo được bản sao chỉ đọc: {e}")));
            }
        };
        let mut dem = DemRo::default();
        if let Err(e) = sao_chep_ro(&root, &dich, &mut dem) {
            let _ = fs::remove_dir_all(&dich);
            don_tam(&mut tam);
            return Err(e);
        }
        if let Err(e) = ha_quyen_ro(&dich) {
            let _ = fs::remove_dir_all(&dich);
            don_tam(&mut tam);
            return Err(e);
        }
        preopens.push(dich.clone());
        tam.push(dich);
        ra.push(Cap {
            kind: c.kind,
            root,
            write: false,
        });
    }
    Ok((ra, preopens, tam))
}

/// Giữ bản sao chỉ-đọc trong lúc `nap` chạy; lỗi giữa chừng vẫn dọn sạch.
pub(crate) struct GiuTam(pub(crate) Vec<PathBuf>);

impl Drop for GiuTam {
    fn drop(&mut self) {
        don_tam(&mut self.0);
    }
}

/// Dọn bản sao chỉ-đọc (mở quyền rồi xoá).
pub(crate) fn don_tam(ds: &mut Vec<PathBuf>) {
    for d in ds.drain(..) {
        let _ = khoi_phuc_quyen(&d);
        let _ = fs::remove_dir_all(&d);
    }
}

#[derive(Default)]
struct DemRo {
    files: usize,
    bytes: u64,
}

const MAX_RO_FILES: usize = 4096;
const MAX_RO_BYTES: u64 = 64 * 1024 * 1024;
const MAX_RO_SAU: usize = 32;

fn sao_chep_ro(goc: &Path, dich: &Path, dem: &mut DemRo) -> Result<()> {
    // `dich` đã được tạo độc quyền (0700) bởi caller — không tạo lại ở đây.
    sao_chep_vao(goc, dich, dem, 0)
}

fn sao_chep_vao(goc: &Path, dich: &Path, dem: &mut DemRo, sau: usize) -> Result<()> {
    if sau > MAX_RO_SAU {
        return Err(Error::new(
            "VS0604",
            format!("cap chỉ đọc `{}` quá sâu (> {MAX_RO_SAU})", goc.display()),
        ));
    }
    let ds = fs::read_dir(goc).map_err(|e| {
        Error::io(format!(
            "không đọc được cap chỉ đọc `{}`: {e}",
            goc.display()
        ))
    })?;
    for muc in ds {
        let muc = muc.map_err(|e| Error::io(format!("lỗi đọc cap chỉ đọc: {e}")))?;
        let loai = muc
            .file_type()
            .map_err(|e| Error::io(format!("lỗi kiểu tệp cap chỉ đọc: {e}")))?;
        if loai.is_symlink() {
            // Không đi theo symlink: bản sao không được phép trỏ ra ngoài root.
            continue;
        }
        let dich_con = dich.join(muc.file_name());
        if loai.is_dir() {
            // Thư mục đích nằm trong bản sao 0700 của ta: tạo trực tiếp (không `all`)
            // để mọi tên trùng đều là lỗi thay vì theo thư mục được trồng sẵn.
            fs::create_dir(&dich_con)
                .map_err(|e| Error::io(format!("không tạo được `{}`: {e}", dich_con.display())))?;
            sao_chep_vao(&muc.path(), &dich_con, dem, sau + 1)?;
        } else if loai.is_file() {
            let meta = muc
                .metadata()
                .map_err(|e| Error::io(format!("lỗi metadata cap chỉ đọc: {e}")))?;
            dem.files += 1;
            dem.bytes = dem.bytes.saturating_add(meta.len());
            if dem.files > MAX_RO_FILES || dem.bytes > MAX_RO_BYTES {
                return Err(Error::new(
                    "VS0604",
                    format!(
                        "cap chỉ đọc `{}` quá lớn để sao chép (>{MAX_RO_FILES} tệp hoặc >{MAX_RO_BYTES} byte)",
                        goc.display()
                    ),
                ));
            }
            fs::copy(muc.path(), &dich_con).map_err(|e| {
                Error::io(format!(
                    "không sao chép được `{}`: {e}",
                    muc.path().display()
                ))
            })?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn ha_quyen_ro(d: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    for muc in fs::read_dir(d).map_err(|e| Error::io(format!("lỗi đọc `{}`: {e}", d.display())))?
    {
        let muc = muc.map_err(|e| Error::io(format!("lỗi đọc `{}`: {e}", d.display())))?;
        let p = muc.path();
        let loai = muc
            .file_type()
            .map_err(|e| Error::io(format!("lỗi kiểu tệp `{}`: {e}", p.display())))?;
        if loai.is_dir() {
            ha_quyen_ro(&p)?;
            fs::set_permissions(&p, fs::Permissions::from_mode(0o700))
                .map_err(|e| Error::io(format!("không hạ quyền `{}`: {e}", p.display())))?;
        } else {
            fs::set_permissions(&p, fs::Permissions::from_mode(0o400))
                .map_err(|e| Error::io(format!("không hạ quyền `{}`: {e}", p.display())))?;
        }
    }
    // **ST-314a (W3 M3)**: thư mục 0700 + tệp 0400 (chỉ owner) — bản sao cap bí mật không còn
    // world-readable; 0700 vẫn cho owner dọn khi lỗi.
    fs::set_permissions(d, fs::Permissions::from_mode(0o700))
        .map_err(|e| Error::io(format!("không hạ quyền `{}`: {e}", d.display())))?;
    Ok(())
}

#[cfg(not(unix))]
fn ha_quyen_ro(d: &Path) -> Result<()> {
    for muc in fs::read_dir(d).map_err(|e| Error::io(format!("lỗi đọc `{}`: {e}", d.display())))?
    {
        let muc = muc.map_err(|e| Error::io(format!("lỗi đọc `{}`: {e}", d.display())))?;
        let p = muc.path();
        if muc.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            ha_quyen_ro(&p)?;
        }
        let mut q = fs::metadata(&p)
            .map_err(|e| Error::io(format!("lỗi metadata `{}`: {e}", p.display())))?
            .permissions();
        q.set_readonly(true);
        fs::set_permissions(&p, q)
            .map_err(|e| Error::io(format!("không hạ quyền `{}`: {e}", p.display())))?;
    }
    Ok(())
}

#[cfg(unix)]
fn khoi_phuc_quyen(d: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if !d.exists() {
        return Ok(());
    }
    fs::set_permissions(d, fs::Permissions::from_mode(0o755))
        .map_err(|e| Error::io(format!("không mở quyền `{}`: {e}", d.display())))?;
    for muc in fs::read_dir(d).map_err(|e| Error::io(format!("lỗi đọc `{}`: {e}", d.display())))?
    {
        let muc = muc.map_err(|e| Error::io(format!("lỗi đọc `{}`: {e}", d.display())))?;
        let p = muc.path();
        if muc.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            khoi_phuc_quyen(&p)?;
        } else {
            let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o644));
        }
    }
    Ok(())
}

#[cfg(not(unix))]
fn khoi_phuc_quyen(d: &Path) -> Result<()> {
    if !d.exists() {
        return Ok(());
    }
    for muc in fs::read_dir(d).map_err(|e| Error::io(format!("lỗi đọc `{}`: {e}", d.display())))?
    {
        let muc = muc.map_err(|e| Error::io(format!("lỗi đọc `{}`: {e}", d.display())))?;
        let p = muc.path();
        if muc.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            khoi_phuc_quyen(&p)?;
        } else if let Ok(meta) = fs::metadata(&p) {
            let mut q = meta.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            q.set_readonly(false);
            let _ = fs::set_permissions(&p, q);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Sóng 183 (VD-580)** — bản sao chỉ-đọc không đi qua tên cũ bị trồng sẵn.
    #[test]
    fn ban_sao_ro_khong_dung_ten_cu_da_trom() {
        let src = crate::wasi::tao_thu_muc_tam_rieng("vis-plugin-ro-src").expect("src");
        std::fs::write(src.join("a.txt"), "goc").expect("ghi gốc");
        let pid = std::process::id();
        let mut planted = Vec::new();
        for n in 0..32u64 {
            let d = std::env::temp_dir().join(format!("vis-plugin-ro-{pid}-0-{n}.d"));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).expect("trồng thư mục cũ");
            planted.push(d);
        }
        let (_ra, preopens, mut tam) =
            super::chuan_hoa_caps(vec![Cap::dir(src.clone(), false)]).expect("chuẩn hoá cap");
        assert_eq!(preopens.len(), 1);
        assert!(
            !planted.contains(&preopens[0]),
            "bản sao không được dùng tên cũ: {}",
            preopens[0].display()
        );
        assert!(!std::fs::symlink_metadata(&preopens[0])
            .expect("metadata")
            .file_type()
            .is_symlink());
        assert_eq!(
            std::fs::read_to_string(preopens[0].join("a.txt")).expect("đọc bản sao"),
            "goc"
        );
        super::don_tam(&mut tam);
        for d in &planted {
            let _ = std::fs::remove_dir_all(d);
        }
        let _ = std::fs::remove_dir_all(&src);
    }
}
