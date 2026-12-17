// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — helper tách cơ cấu khỏi tệp cha.
use super::*;

/// **ST-300m1** — `io::Error` từ errno **theo nền** (không hardcode số của Linux).
pub(super) fn loi_os(e: rustix::io::Errno) -> io::Error {
    io::Error::from_raw_os_error(e.raw_os_error())
}

/// Thành phần `Normal` của `rel`; từ chối rỗng/`..`/tuyệt đối (phòng thủ sau `strip_prefix`).
pub(super) fn thanh(rel: &Path) -> io::Result<Vec<&OsStr>> {
    let mut v = Vec::new();
    for c in rel.components() {
        match c {
            Component::Normal(x) => v.push(x),
            Component::CurDir => {}
            Component::RootDir | Component::ParentDir | Component::Prefix(_) => {
                return Err(loi_os(rustix::io::Errno::INVAL));
            }
        }
    }
    if v.is_empty() {
        return Err(loi_os(rustix::io::Errno::ISDIR)); // EISDIR
    }
    Ok(v)
}

/// Lỗi **dữ liệu** (không phải vi phạm quyền) cho metadata — `FsGuard` ghép tiền tố host cũ.
pub(super) fn loi_data(msg: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

pub(super) fn kiem_tep_thuong(fd: &OwnedFd) -> io::Result<()> {
    let st = fs::fstat(fd).map_err(io::Error::from)?;
    if fs::FileType::from_raw_mode(st.st_mode).is_file() {
        Ok(())
    } else {
        Err(loi_data("không phải tệp thường"))
    }
}
