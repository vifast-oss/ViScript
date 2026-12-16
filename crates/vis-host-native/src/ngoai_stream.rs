// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-877 (VD-901)** — phần streaming của `Runner`: `proc.spawn` (chuẩn bị lệnh dùng chung
//! với `run`, spawn stdout/dòng, `ProcLines` reap/kill con). Tách khỏi `ngoai.rs` giữ R1 ≤ 1.000.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use vis_core::Abort;
use vis_diag::{COMMAND_CODES, RUNTIME_CODES};
use vis_syntax::Span;

use super::ngoai::{doc_dong_tran, loi, Runner, MAX_DONG, MAX_STDIN};

/// **ST-950**: trần đầu ra mỗi chiều stdout/stderr của một stage ngoài (8 MiB).
pub(crate) use vis_core::limits::PROC_OUT_MAX_BYTES as MAX_OUT;

/// **ST-1042** — trần đọc tệp qua `fs.read`/`read_bytes`/`read_lines`/`read_raw` (16 MiB).
pub(crate) use vis_core::limits::FS_READ_MAX_BYTES as MAX_DOC_FS;

/// **ST-1042** — mở tệp thường an toàn (Unix dùng `O_NONBLOCK` để FIFO không treo trước
/// khi `fstat` kịp từ chối; từ chối mọi loại không phải tệp thường).
#[cfg(unix)]
pub(crate) fn mo_tep_thuong(p: &str) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let fl = rustix::fs::OFlags::NONBLOCK.bits() as i32;
    let f = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(fl)
        .open(p)?;
    if !f.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    Ok(f)
}

#[cfg(not(unix))]
pub(crate) fn mo_tep_thuong(p: &str) -> std::io::Result<std::fs::File> {
    let f = std::fs::File::open(p)?;
    if !f.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    Ok(f)
}

/// **ST-1089** — mở tệp để ghi/append an toàn: Unix dùng `O_NONBLOCK` để FIFO/thư mục
/// không treo trước khi kiểm, rồi từ chối mọi loại không phải tệp thường trên handle.
#[cfg(unix)]
pub(crate) fn mo_tep_ghi_thuong(p: &str, append: bool) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let fl = rustix::fs::OFlags::NONBLOCK.bits() as i32;
    let mut o = std::fs::OpenOptions::new();
    if append {
        o.append(true).create(true);
    } else {
        o.write(true).create(true).truncate(true);
    }
    let f = o.custom_flags(fl).open(p)?;
    if !f.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    Ok(f)
}

#[cfg(not(unix))]
pub(crate) fn mo_tep_ghi_thuong(p: &str, append: bool) -> std::io::Result<std::fs::File> {
    let mut o = std::fs::OpenOptions::new();
    if append {
        o.append(true).create(true);
    } else {
        o.write(true).create(true).truncate(true);
    }
    let f = o.open(p)?;
    if !f.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    Ok(f)
}

/// **ST-1042** — đọc từ handle đã mở có trần (`take(max+1)`) và kiểm tệp thường.
pub(crate) fn doc_tep_tu_file(f: &mut std::fs::File, max: usize) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let md = f.metadata()?;
    if !md.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    if md.len() > max as u64 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("vượt trần {max} byte"),
        ));
    }
    let mut b = Vec::new();
    f.take((max as u64) + 1).read_to_end(&mut b)?;
    if b.len() > max {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("vượt trần {max} byte"),
        ));
    }
    Ok(b)
}

/// **ST-1042** — đọc byte một đường dẫn có trần.
pub(crate) fn doc_duong_dan(p: &str, max: usize) -> std::io::Result<Vec<u8>> {
    let mut f = mo_tep_thuong(p)?;
    doc_tep_tu_file(&mut f, max)
}

/// **ST-1042** — đọc chuỗi UTF-8 một đường dẫn có trần.
pub(crate) fn doc_chuoi_duong_dan(p: &str, max: usize) -> std::io::Result<String> {
    let b = doc_duong_dan(p, max)?;
    String::from_utf8(b).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        )
    })
}

/// Kết quả một luồng đọc ống ngoài: `(byte đã đọc tối đa trần, có vượt trần không)`.
type KetDoc = std::io::Result<(Vec<u8>, bool)>;
/// Handle luồng đọc ống ngoài (đặt alias tránh `clippy::type_complexity`).
type TayDoc = std::thread::JoinHandle<KetDoc>;

/// Đọc một ống tới EOF ở thread riêng; tích luỹ tối đa `tran` byte đầu, vượt thì
/// tiếp tục rút ống bỏ dữ liệu (không deadlock) và báo cờ `qua`.
pub(crate) fn doc_ong_co_tran<R: std::io::Read + Send + 'static>(mut r: R, tran: usize) -> TayDoc {
    std::thread::spawn(move || {
        let mut out: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        let mut qua = false;
        loop {
            match r.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    let room = tran.saturating_sub(out.len());
                    out.extend_from_slice(&buf[..n.min(room)]);
                    if n > room {
                        qua = true;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok((out, qua))
    })
}

/// Gom kết quả reader thread; thread panic/đọc lỗi đều thành trap có tên chiều.
pub(crate) fn gop_doc(
    ten: &str,
    chieu: &str,
    span: Span,
    h: Option<TayDoc>,
) -> Result<(Vec<u8>, bool), Abort> {
    match h {
        None => Ok((Vec::new(), false)),
        Some(h) => match h.join() {
            Ok(Ok(v)) => Ok(v),
            Ok(Err(e)) => Err(loi(
                &RUNTIME_CODES[0],
                format!("không đọc được {chieu} `{ten}`: {e}"),
                span,
            )),
            Err(_) => Err(loi(
                &RUNTIME_CODES[0],
                format!("lỗi luồng đọc {chieu} `{ten}`"),
                span,
            )),
        },
    }
}

impl Runner {
    /// **ST-877 (VD-901)** — dùng chung kiểm cap/allowlist/canonicalize/trần stdin/log cho
    /// `run`, `run_out`, `run_with` và `spawn` (một nguồn, không lệch luật quyền).
    pub(crate) fn chuan_bi_chay(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Result<Option<PathBuf>, Abort> {
        if !self.cho_phep_proc {
            return Err(loi(
                &COMMAND_CODES[3],
                format!("[quyền] cần khai `cap[Proc]` cho `{ten}`"),
                span,
            ));
        }
        if self.audit_proc {
            eprintln!("[audit-caps] thiếu cap[Proc] cho `{ten}`");
        }
        let mut duong_chay: Option<PathBuf> = None;
        if let Some(ds) = &self.allow_proc {
            let Some(d) = crate::quyen::chuan_lenh(ten) else {
                return Err(loi(
                    &COMMAND_CODES[3],
                    format!("[quyền] không phân giải được lệnh `{ten}` để kiểm allowlist"),
                    span,
                ));
            };
            if !ds.iter().any(|g| d.as_path() == std::path::Path::new(g)) {
                return Err(loi(
                    &COMMAND_CODES[3],
                    format!(
                        "[quyền] lệnh `{ten}` không nằm trong allowlist của `cap[Proc]` (đã cấp: {})",
                        ds.join(", ")
                    ),
                    span,
                ));
            }
            duong_chay = Some(d);
        }
        if stdin.len() > MAX_STDIN {
            return Err(loi(
                &RUNTIME_CODES[0],
                format!(
                    "stdin của stage `{ten}` quá lớn: {} byte (giới hạn {MAX_STDIN} byte = 8 MiB)",
                    stdin.len()
                ),
                span,
            ));
        }
        if self.giai_thich {
            eprintln!("EXEC {ten} {args:?}");
            if !stdin.is_empty() {
                eprintln!("PIPE stdin {ten} ({} byte)", stdin.len());
            }
        }
        Ok(duong_chay)
    }

    pub(crate) fn mo_proc_dong(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Result<Box<dyn vis_core::host::LineReader>, Abort> {
        let opts = vis_core::host::SpawnOpts {
            timeout_ms: 0,
            idle_timeout_ms: self.timeout_ms,
            stderr: vis_core::host::StderrMode::Inherit,
        };
        self.mo_proc_dong_voi(ten, args, stdin, &opts, span)
    }

    pub(crate) fn mo_proc_dong_voi(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        opts: &vis_core::host::SpawnOpts,
        span: Span,
    ) -> Result<Box<dyn vis_core::host::LineReader>, Abort> {
        let duong_chay = self.chuan_bi_chay(ten, args, stdin, span)?;
        let mut cmd = match &duong_chay {
            Some(p) => Command::new(p),
            None => Command::new(ten),
        };
        cmd.args(args).stdin(Stdio::piped()).stdout(Stdio::piped());
        match opts.stderr {
            vis_core::host::StderrMode::Inherit => {
                cmd.stderr(Stdio::inherit());
            }
            vis_core::host::StderrMode::Discard => {
                cmd.stderr(Stdio::null());
            }
            vis_core::host::StderrMode::Pipe => {
                cmd.stderr(Stdio::piped());
            }
        }
        dat_nhom_rieng(&mut cmd);
        let mut con = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                return Err(loi(
                    &RUNTIME_CODES[0],
                    format!("không chạy được chương trình ngoài `{ten}`: {e}"),
                    span,
                ));
            }
        };
        if let Some(mut si) = con.stdin.take() {
            let du_lieu = stdin.as_bytes().to_vec();
            std::thread::spawn(move || {
                use std::io::Write;
                let _ = si.write_all(&du_lieu);
                let _ = si.flush();
            });
        }
        let Some(out) = con.stdout.take() else {
            // Vá rò tiến trình: lấy stdout lỗi ⇒ kill+reap con vừa spawn rồi báo lỗi.
            let _ = con.kill();
            let _ = con.wait();
            return Err(loi(
                &RUNTIME_CODES[0],
                format!("không lấy được stdout của `{ten}`"),
                span,
            ));
        };
        let err_rx = if opts.stderr == vis_core::host::StderrMode::Pipe {
            let er = con.stderr.take();
            let (tx, rx) = std::sync::mpsc::channel();
            if let Some(mut er) = er {
                std::thread::spawn(move || {
                    let mut buf = [0u8; 8192];
                    let mut out: Vec<u8> = Vec::new();
                    let mut qua = false;
                    loop {
                        match std::io::Read::read(&mut er, &mut buf) {
                            Ok(0) => break,
                            Ok(n) => {
                                let room = MAX_OUT.saturating_sub(out.len());
                                out.extend_from_slice(&buf[..n.min(room)]);
                                if n > room {
                                    qua = true;
                                }
                            }
                            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                            Err(_) => break,
                        }
                    }
                    let _ = tx.send((out, qua));
                });
            }
            Some(rx)
        } else {
            None
        };
        let (tx, rx) = std::sync::mpsc::sync_channel::<Result<Option<String>, String>>(16);
        let ten_doc = ten.to_string();
        std::thread::spawn(move || {
            let mut br = std::io::BufReader::new(out);
            loop {
                match doc_dong_tran(&mut br, MAX_DONG) {
                    Ok(None) => {
                        let _ = tx.send(Ok(None));
                        break;
                    }
                    Ok(Some(s)) => {
                        if tx.send(Ok(Some(s))).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ =
                            tx.send(Err(format!("không đọc được dòng stdout `{ten_doc}`: {e}")));
                        break;
                    }
                }
            }
        });
        let han_tong = if opts.timeout_ms == 0 {
            None
        } else {
            Some(super::ngoai::han_chet(opts.timeout_ms))
        };
        Ok(Box::new(ProcLines {
            child: con,
            rx,
            err_rx,
            ten: ten.to_string(),
            han_tong,
            idle_ms: opts.idle_timeout_ms,
            xong: false,
        }))
    }
}

/// **ST-950b** — đặt process group riêng trên Unix để kill cả cây con (`process_group(0)`,
/// không unsafe; khuôn ST-324a `vistest/tien_trinh.rs`).
#[cfg(unix)]
fn dat_nhom_rieng(c: &mut Command) {
    use std::os::unix::process::CommandExt;
    c.process_group(0);
}

#[cfg(not(unix))]
fn dat_nhom_rieng(_c: &mut Command) {}

/// **ST-1206 (VD-927)** — nhóm tiến trình còn sống không? (`kill -0 -pid` qua `/bin/sh` như
/// TERM/KILL; không spawn được/không rõ ⇒ coi như còn sống để giữ đường leo thang cũ).
#[cfg(unix)]
fn nhom_con_song(pid: u32) -> bool {
    Command::new("/bin/sh")
        .args(["-c", &format!("kill -0 -{pid} 2>/dev/null")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(true)
}

/// **ST-950b** — giết cả nhóm tiến trình của `pid` (Unix `kill -SIG -pgid`, Windows `taskkill /T`).
pub(crate) fn giet_ca_nhom(pid: u32) {
    #[cfg(unix)]
    {
        if pid == 0 {
            return; // chặn bắn vào nhóm của chính tiến trình hiện tại (pid 0 không từ Child::id)
        }
        let _ = Command::new("/bin/sh")
            .args(["-c", &format!("kill -TERM -{pid}")])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        // Fast-path: nhóm đã chết (hoặc chưa từng có) ⇒ không chờ 50ms, không bắn KILL thừa.
        let han = Instant::now() + Duration::from_millis(50);
        loop {
            if !nhom_con_song(pid) {
                return;
            }
            let con = han.saturating_duration_since(Instant::now());
            if con.is_zero() {
                break;
            }
            std::thread::sleep(con.min(Duration::from_millis(5)));
        }
        let _ = Command::new("/bin/sh")
            .args(["-c", &format!("kill -KILL -{pid}")])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = pid;
    }
}

/// **ST-950b** (VD-927) — reader dòng cho `proc.spawn`/`proc.spawn_with`: reader thread +
/// hàng đợi có trần, hạn tổng/idle, kill cả nhóm rồi reap khi Drop/lỗi.
struct ProcLines {
    child: std::process::Child,
    rx: std::sync::mpsc::Receiver<Result<Option<String>, String>>,
    err_rx: Option<std::sync::mpsc::Receiver<(Vec<u8>, bool)>>,
    ten: String,
    han_tong: Option<std::time::Instant>,
    idle_ms: u64,
    xong: bool,
}

/// **ST-950b** — hạn từ mili-giây an toàn tràn (khớp `han_chet` nhưng dùng cho idle mọi nền).
fn han_tu_ms(ms: u64) -> Instant {
    let moc = Instant::now();
    moc.checked_add(Duration::from_millis(ms))
        .unwrap_or_else(|| moc + Duration::from_secs(31_536_000))
}

impl ProcLines {
    fn giet(&mut self) {
        if self.xong {
            return;
        }
        let pid = self.child.id();
        giet_ca_nhom(pid);
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.xong = true;
    }

    fn hau_to_stderr(&mut self) -> String {
        let rx = self.err_rx.take();
        let Some(rx) = rx else {
            return String::new();
        };
        match rx.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok((b, qua)) => {
                let s = String::from_utf8_lossy(&b);
                let mut t: String = s.trim().chars().take(512).collect();
                if qua {
                    t.push('…');
                }
                if t.is_empty() {
                    String::new()
                } else {
                    format!("; stderr: {t}")
                }
            }
            Err(_) => String::new(),
        }
    }

    /// Chờ con thoát sau khi stdout đã EOF. Phân biệt hạn tổng/idle **trước** khi giết; khi
    /// con đã thoát thì vẫn dọn process group để cháu không rò.
    fn cho_chet(&mut self) -> Result<(), String> {
        if self.xong {
            return Ok(());
        }
        let idle_han = if self.idle_ms > 0 {
            Some(han_tu_ms(self.idle_ms))
        } else {
            None
        };
        let han = match (self.han_tong, idle_han) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) => {
                    // Leader đã thoát: cháu có thể còn giữ FD/tiến trình ⇒ dọn nhóm còn sót.
                    giet_ca_nhom(self.child.id());
                    self.xong = true;
                    return Ok(());
                }
                Ok(None) => {}
                Err(_) => break,
            }
            if let Some(h) = han {
                if Instant::now() >= h {
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        if self.xong {
            return Ok(());
        }
        let now = Instant::now();
        let qua_tong = self.han_tong.map(|h| now >= h).unwrap_or(false);
        self.giet();
        let err = self.hau_to_stderr();
        if qua_tong {
            Err(format!("quá thời gian tổng `{}`{}", self.ten, err))
        } else {
            Err(format!(
                "quá thời gian chờ dòng stdout `{}` ({} ms không có dòng mới){}",
                self.ten, self.idle_ms, err
            ))
        }
    }
}

impl vis_core::host::LineReader for ProcLines {
    fn next_line(&mut self) -> Result<Option<String>, String> {
        if self.xong {
            return Ok(None);
        }
        let now = Instant::now();
        if let Some(h) = self.han_tong {
            if now >= h {
                self.giet();
                let err = self.hau_to_stderr();
                return Err(format!("quá thời gian tổng `{}`{}", self.ten, err));
            }
        }
        let idle_han = if self.idle_ms > 0 {
            Some(han_tu_ms(self.idle_ms))
        } else {
            None
        };
        let cho = match (self.han_tong, idle_han) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let kq = match cho {
            Some(h) => {
                let dur = h.saturating_duration_since(Instant::now());
                self.rx.recv_timeout(dur)
            }
            None => self
                .rx
                .recv()
                .map_err(|_| std::sync::mpsc::RecvTimeoutError::Disconnected),
        };
        match kq {
            Ok(Ok(None)) => self.cho_chet().map(|_| None),
            Ok(Ok(Some(line))) => Ok(Some(line)),
            Ok(Err(e)) => {
                self.giet();
                Err(e)
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                // Quyết định nhãn TRƯỚC khi `giet()` (giet có sleep 50ms làm lệch mốc).
                let now = Instant::now();
                let qua_tong = self.han_tong.map(|h| now >= h).unwrap_or(false);
                self.giet();
                let err = self.hau_to_stderr();
                if qua_tong {
                    return Err(format!("quá thời gian tổng `{}`{}", self.ten, err));
                }
                Err(format!(
                    "quá thời gian chờ dòng stdout `{}` ({} ms không có dòng mới){}",
                    self.ten, self.idle_ms, err
                ))
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                self.giet();
                Err(format!(
                    "không đọc được dòng stdout `{}`: luồng đọc đã dừng",
                    self.ten
                ))
            }
        }
    }
}

impl Drop for ProcLines {
    fn drop(&mut self) {
        self.giet();
    }
}

#[cfg(test)]
mod tests {
    use super::super::ngoai::{doc_dong_tran, MAX_DONG};
    use super::doc_ong_co_tran;
    use std::io::Cursor;

    #[test]
    fn st950_doc_ong_co_tran_chia_tran_va_drain() {
        let (out, qua) = doc_ong_co_tran(std::io::Cursor::new(vec![b'a'; 100]), 10)
            .join()
            .unwrap()
            .unwrap();
        assert_eq!(out.len(), 10);
        assert!(qua);
        let (out, qua) = doc_ong_co_tran(std::io::Cursor::new(vec![b'b'; 10]), 10)
            .join()
            .unwrap()
            .unwrap();
        assert_eq!(out, vec![b'b'; 10]);
        assert!(!qua, "đúng trần không được coi là vượt");
        let (out, qua) = doc_ong_co_tran(std::io::Cursor::new(Vec::<u8>::new()), 10)
            .join()
            .unwrap()
            .unwrap();
        assert!(out.is_empty() && !qua);
        assert!(super::super::ngoai::han_chet(u64::MAX) > std::time::Instant::now());
    }

    #[test]
    fn doc_dong_tran_bien_va_crlf() {
        assert_eq!(
            doc_dong_tran(&mut Cursor::new(b"abc\n".to_vec()), 4).unwrap(),
            Some("abc".into())
        );
        // Đúng trần, không newline ở EOF vẫn hợp lệ.
        assert_eq!(
            doc_dong_tran(&mut Cursor::new(b"abcd".to_vec()), 4).unwrap(),
            Some("abcd".into())
        );
        // Vượt trần 1 byte (tính cả `\n`) ⇒ lỗi.
        let e = doc_dong_tran(&mut Cursor::new(b"abcd\n".to_vec()), 4).unwrap_err();
        assert!(e.contains("vượt trần"), "{e}");
        assert_eq!(
            doc_dong_tran(&mut Cursor::new(b"ab\r\n".to_vec()), 4).unwrap(),
            Some("ab".into())
        );
        let mut c = Cursor::new(b"x\ny\n".to_vec());
        assert_eq!(doc_dong_tran(&mut c, 16).unwrap(), Some("x".into()));
        assert_eq!(doc_dong_tran(&mut c, 16).unwrap(), Some("y".into()));
        assert_eq!(doc_dong_tran(&mut c, 16).unwrap(), None);
    }

    #[test]
    fn doc_dong_tran_utf8_va_tran_that() {
        let e = doc_dong_tran(&mut Cursor::new(vec![0xff, b'\n']), MAX_DONG).unwrap_err();
        assert!(e.contains("UTF-8"), "{e}");
        let mut big = Cursor::new(vec![b'a'; MAX_DONG + 1]);
        let e = doc_dong_tran(&mut big, MAX_DONG).unwrap_err();
        assert!(e.contains("vượt trần") && e.contains("8 MiB"), "{e}");
    }
    #[test]
    fn st1042_doc_tep_tu_file_chan_qua_tran() {
        let d = std::env::temp_dir().join(format!("vis-host-1042-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let nho = d.join("nho");
        std::fs::write(&nho, b"abc").unwrap();
        let lon = d.join("lon");
        let f = std::fs::File::create(&lon).unwrap();
        f.set_len(super::MAX_DOC_FS as u64 + 1).unwrap();
        drop(f);
        let mut f = std::fs::File::open(&lon).unwrap();
        let e = super::doc_tep_tu_file(&mut f, super::MAX_DOC_FS).unwrap_err();
        assert!(e.to_string().contains("vượt trần"), "{e}");
        let mut f = std::fs::File::open(&nho).unwrap();
        assert_eq!(
            super::doc_tep_tu_file(&mut f, super::MAX_DOC_FS).unwrap(),
            b"abc"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
    #[cfg(unix)]
    #[test]
    fn st1206_giet_ca_nhom_fast_path_da_chet_va_leo_thang_kill() {
        use std::process::{Command, Stdio};
        use std::time::{Duration, Instant};
        // C1: nhóm đã chết thì probe trả false, không ngủ đủ 50ms.
        let mut c = Command::new("/bin/sh")
            .args(["-c", "exit 0"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let pid = c.id();
        let _ = c.wait();
        assert!(!super::nhom_con_song(pid), "nhóm đã chết phải probe false");
        let t = Instant::now();
        super::giet_ca_nhom(pid);
        assert!(
            t.elapsed() < Duration::from_millis(40),
            "fast-path phải dưới 40ms, thực tế {:?}",
            t.elapsed()
        );

        // C2: bỏ qua TERM vẫn bị KILL sau grace, và tiến trình không rò.
        use std::os::unix::process::CommandExt;
        let mut c = Command::new("/bin/sh")
            .args(["-c", "trap '' TERM; sleep 30"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .unwrap();
        let pid = c.id();
        std::thread::sleep(Duration::from_millis(100));
        assert!(
            super::nhom_con_song(pid),
            "nhóm trap TERM phải còn sống trước khi giết"
        );
        let t = Instant::now();
        super::giet_ca_nhom(pid);
        let mut da_chet = false;
        while t.elapsed() < Duration::from_secs(5) {
            if let Ok(Some(_)) = c.try_wait() {
                da_chet = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        if da_chet {
            let _ = c.wait();
        } else {
            let _ = c.kill();
            let _ = c.wait();
            panic!("nhóm bỏ qua TERM phải bị KILL trong 5s");
        }
        assert!(t.elapsed() < Duration::from_secs(5));
    }
}
