// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-403c (ADR-011, VD-465)** — E2E `visup`.
//! Aggregator cấp 1 duy nhất để giữ R8 = 40/40.

use std::path::Path;
use std::process::Command;
use std::sync::RwLock;

/// **ST-406b**: khoá tránh race ETXTBSY trên Linux khi copy binary thực thi
/// và `fork()/exec()` đồng thời từ thread khác (fd ghi kế thừa tạm thời).
pub(crate) static EXEC_COPY_LOCK: RwLock<()> = RwLock::new(());

/// Copy tệp thực thi dưới write-lock để không có `spawn()` nào xen giữa lúc fd ghi còn mở.
pub(crate) fn copy_exec(src: &Path, dst: &Path) -> std::io::Result<u64> {
    let _g = EXEC_COPY_LOCK.write().unwrap_or_else(|e| e.into_inner());
    let n = std::fs::copy(src, dst)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dst, std::fs::Permissions::from_mode(0o755))?;
    }
    Ok(n)
}

/// Chạy lệnh: giữ read-lock chỉ quanh `spawn()`, thả trước `wait_with_output()`
/// để tiến trình con chạy song song. Retry tối đa 3 lần khi gặp ETXTBSY (errno 26).
pub(crate) fn run_cmd(cmd: &mut Command) -> std::io::Result<std::process::Output> {
    use std::process::Stdio;
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut last_err: Option<std::io::Error> = None;
    for _ in 0..4 {
        let child = {
            let _g = EXEC_COPY_LOCK.read().unwrap_or_else(|e| e.into_inner());
            cmd.spawn()
        };
        match child {
            Ok(c) => return c.wait_with_output(),
            Err(e) if e.raw_os_error() == Some(26) => {
                last_err = Some(e);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Err(e) => return Err(e),
        }
    }
    Err(last_err.unwrap_or_else(|| std::io::Error::other("ETXTBSY sau retry")))
}

#[path = "visup_it/store_cli.rs"]
mod store_cli;

#[path = "visup_it/proxy_resolve.rs"]
mod proxy_resolve;

#[path = "visup_it/net_update.rs"]
mod net_update;

#[path = "visup_it/net_tls.rs"]
mod net_tls;

#[path = "visup_it/st880c_visup_v2.rs"]
mod st880c_visup_v2;

#[path = "visup_it/st887_manifest.rs"]
mod st887_manifest;
