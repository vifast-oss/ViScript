// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Host chương trình ngoài** (ST-27) — chỉ ở `vis-cli`; `vis-interp` chỉ thấy `trait Ngoai`.
//!
//! Chạy bằng [`std::process::Command`] (mảng đối số, **không** `sh -c`), env kế thừa, timeout (mặc
//! định 10 s), cap đồng thời = 1 (VS0/VS1 chưa có job). `exit != 0` ⇒ `VS0501` kèm **stderr** của
//! tiến trình (không trộn stdout). Mỗi lần chạy in một dòng `EXEC …` khi `--explain-perms`.
mod than;
use than::*;
pub(crate) use than::{doc_theo_handle, FileLines};

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use vis_core::host::{DocQuaHandle, DuongDanHandle};
use vis_core::{Abort, Trap, Value};
use vis_diag::RUNTIME_CODES;
use vis_syntax::Span;

use crate::ngoai_stream::{
    doc_chuoi_duong_dan, doc_duong_dan, doc_ong_co_tran, doc_tep_tu_file, gop_doc,
    mo_tep_ghi_thuong, mo_tep_thuong, MAX_DOC_FS, MAX_OUT,
};

/// Runner cho chương trình ngoài.
pub struct Runner {
    /// In `EXEC …` ra stderr trước mỗi lần chạy (nhật ký quyền).
    pub giai_thich: bool,
    /// Bao nhiêu mili-giây thì bỏ cuộc (mặc định 10 000).
    pub timeout_ms: u64,
    /// **ST-93 (VD-111)**: `--strict-caps` ⇒ chỉ chạy khi `main` khai `cap[Proc]`; `true` ngoài strict.
    pub cho_phep_proc: bool,
    /// **ST-395d (VD-458)**: ghi nhận thiếu `cap[Proc]` tại thời điểm thực sự gọi lệnh ngoài.
    pub audit_proc: bool,
    /// **ST-97 (VD-112)**: `Some(ds)` ⇒ chỉ chạy lệnh khớp allowlist `--grant` của `cap[Proc]`.
    pub allow_proc: Option<Vec<String>>,
}

impl Default for Runner {
    fn default() -> Self {
        Self {
            giai_thich: false,
            timeout_ms: std::env::var("VIS_CMD_TIMEOUT_MS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(10_000),
            cho_phep_proc: true,
            audit_proc: false,
            allow_proc: None,
        }
    }
}

pub(crate) fn loi(ma: &'static vis_diag::Code, msg: impl Into<String>, span: Span) -> Abort {
    Abort::Trap(Trap::new(ma, msg, span))
}

/// Cap **stdin** mỗi stage ngoài (ST-34): 8 MiB. Vượt ⇒ `VS0501` **trước khi spawn**.
pub(crate) use vis_core::limits::PROC_STDIN_MAX_BYTES as MAX_STDIN;

/// **ST-888**: trần một dòng cho streaming (`fs.read_lines_stream`, `proc.spawn`) — 8 MiB,
/// cùng mức `MAX_STDIN` và `IoHostNative::read_line`; vượt ⇒ `Err` ⇒ trap `VS0501` tại điểm kéo.
pub(crate) use vis_core::limits::IO_LINE_MAX_BYTES as MAX_DONG;

/// **ST-950**: hạn chót từ `timeout_ms` không panic khi env cực lớn; tràn ⇒ 1 năm.
pub(crate) fn han_chet(timeout_ms: u64) -> Instant {
    let moc = Instant::now();
    moc.checked_add(Duration::from_millis(timeout_ms))
        .unwrap_or_else(|| moc + Duration::from_secs(31_536_000))
}

/// Đọc một dòng vật lý **có trần** (`max` byte, tính cả `\n`), dừng ngay khi vượt trần mà không
/// đọc tiếp phần còn lại của dòng. `Ok(None)` = EOF; bỏ `\n` rồi `\r` cuối dòng như `read_line`.
pub(crate) fn doc_dong_tran<R: std::io::BufRead>(
    r: &mut R,
    max: usize,
) -> Result<Option<String>, String> {
    let mut out: Vec<u8> = Vec::new();
    'doc: loop {
        let (n, co_xuong_dong) = {
            let buf = r
                .fill_buf()
                .map_err(|e| format!("không đọc được dòng: {e}"))?;
            if buf.is_empty() {
                break 'doc;
            }
            let (n, co) = match buf.iter().position(|&b| b == b'\n') {
                Some(i) => (i + 1, true),
                None => (buf.len(), false),
            };
            if out.len().saturating_add(n) > max {
                let muc = if max == MAX_DONG { " (8 MiB)" } else { "" };
                return Err(format!("dòng vượt trần {max} byte{muc}"));
            }
            out.extend_from_slice(&buf[..n]);
            (n, co)
        };
        r.consume(n);
        if co_xuong_dong {
            break;
        }
    }
    if out.is_empty() {
        return Ok(None);
    }
    if out.last() == Some(&b'\n') {
        out.pop();
        if out.last() == Some(&b'\r') {
            out.pop();
        }
    }
    String::from_utf8(out)
        .map(Some)
        .map_err(|e| format!("dòng không phải UTF-8: {e}"))
}

impl Runner {
    /// Chạy một chương trình ngoài, ghi `stdin` (thread riêng, đóng khi xong), có timeout.
    ///
    /// **Không** deadlock: writer stdin + reader stdout/stderr chạy song song (ST-950),
    /// mỗi chiều có trần 8 MiB và rút tiếp tới EOF khi vượt trần.
    /// Timeout **10 s/stage** (VD-60); thông điệp nêu **stage nào** (ST-34).
    fn chay_raw(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Result<vis_core::host::KetQua, Abort> {
        self.chay_raw_full(ten, args, stdin, None, &[], span)
    }

    /// **Sóng 143 (VD-541)** — như [`Runner::chay_raw`] nhưng đặt `cwd`/`env` cho tiến trình con.
    fn chay_raw_full(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        cwd: Option<&str>,
        env: &[(String, String)],
        span: Span,
    ) -> Result<vis_core::host::KetQua, Abort> {
        let duong_chay = self.chuan_bi_chay(ten, args, stdin, span)?;
        let mut cmd = match &duong_chay {
            Some(p) => Command::new(p),
            None => Command::new(ten),
        };
        cmd.args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(d) = cwd {
            cmd.current_dir(d);
        }
        for (k, v) in env {
            cmd.env(k, v);
        }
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
        // **ST-950**: đọc stdout/stderr song song ở thread riêng để tránh deadlock khi
        // đầu ra vượt dung lượng ống; trần mỗi chiều 8 MiB, vượt thì rút tiếp tới EOF rồi báo.
        let doc_out = con.stdout.take().map(|o| doc_ong_co_tran(o, MAX_OUT));
        let doc_err = con.stderr.take().map(|e| doc_ong_co_tran(e, MAX_OUT));
        if let Some(mut si) = con.stdin.take() {
            let du_lieu = stdin.as_bytes().to_vec();
            std::thread::spawn(move || {
                use std::io::Write;
                // Lỗi `EPIPE` sau khi tiến trình bị giết (timeout) — **bỏ qua**.
                let _ = si.write_all(&du_lieu);
                let _ = si.flush();
            });
        }
        let han = han_chet(self.timeout_ms);
        let status = loop {
            match con.try_wait() {
                Ok(Some(s)) => break s,
                Ok(None) => {
                    if Instant::now() >= han {
                        let _ = con.kill();
                        let _ = con.wait();
                        return Err(loi(
                            &RUNTIME_CODES[0],
                            format!("stage `{ten}` quá thời gian ({} ms)", self.timeout_ms),
                            span,
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(e) => {
                    let _ = con.kill();
                    let _ = con.wait();
                    return Err(loi(
                        &RUNTIME_CODES[0],
                        format!("lỗi chờ `{ten}`: {e}"),
                        span,
                    ));
                }
            }
        };
        let (out, qua_out) = gop_doc(ten, "stdout", span, doc_out)?;
        let (err, qua_err) = gop_doc(ten, "stderr", span, doc_err)?;
        if qua_out {
            return Err(loi(
                &RUNTIME_CODES[0],
                format!("đầu ra stdout của stage `{ten}` vượt quá trần {MAX_OUT} byte (8 MiB)"),
                span,
            ));
        }
        if qua_err {
            return Err(loi(
                &RUNTIME_CODES[0],
                format!("đầu ra stderr của stage `{ten}` vượt quá trần {MAX_OUT} byte (8 MiB)"),
                span,
            ));
        }
        Ok(vis_core::host::KetQua {
            stdout: String::from_utf8_lossy(&out).to_string(),
            stderr: String::from_utf8_lossy(&err).to_string(),
            code: status.code().unwrap_or(-1),
        })
    }
}

impl vis_core::host::Ngoai for Runner {
    fn chay(
        &mut self,
        ten: &str,
        args: &[String],
        raw: bool,
        stdin: &str,
        span: Span,
    ) -> vis_core::R<Value> {
        let kq = self.chay_raw(ten, args, stdin, span)?;
        if kq.code != 0 {
            let gon = kq.stderr.trim();
            return Err(loi(
                &RUNTIME_CODES[0],
                if gon.is_empty() {
                    format!("chương trình ngoài `{ten}` thoát mã {}", kq.code)
                } else {
                    format!("chương trình ngoài `{ten}` thoát mã {}: {gon}", kq.code)
                },
                span,
            ));
        }
        if raw {
            return Ok(Value::Str(kq.stdout));
        }
        Ok(tach_dong(&kq.stdout))
    }

    fn chay_day_du(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Result<vis_core::host::KetQua, Abort> {
        self.chay_raw(ten, args, stdin, span)
    }

    fn chay_day_du_with(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        cwd: Option<&str>,
        env: &[(String, String)],
        span: Span,
    ) -> Result<vis_core::host::KetQua, Abort> {
        self.chay_raw_full(ten, args, stdin, cwd, env, span)
    }

    fn chay_dong(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Result<Box<dyn vis_core::host::LineReader>, Abort> {
        self.mo_proc_dong(ten, args, stdin, span)
    }

    fn chay_dong_voi(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        opts: &vis_core::host::SpawnOpts,
        span: Span,
    ) -> Result<Box<dyn vis_core::host::LineReader>, Abort> {
        self.mo_proc_dong_voi(ten, args, stdin, opts, span)
    }
}

/// Tách `stdout` thành `list[str]` — **bỏ** newline cuối, không sinh dòng rỗng thừa.
fn tach_dong(s: &str) -> Value {
    let mut t = s;
    if let Some(x) = t.strip_suffix('\n') {
        t = x;
    }
    let mut dong: Vec<Value> = Vec::new();
    if !t.is_empty() {
        for d in t.split('\n') {
            dong.push(Value::Str(d.to_string()));
        }
    }
    Value::list(dong)
}

impl FileLines {
    pub(crate) fn mo(f: std::fs::File) -> Self {
        Self {
            reader: std::io::BufReader::new(f),
        }
    }
}

impl vis_core::host::LineReader for FileLines {
    fn next_line(&mut self) -> Result<Option<String>, String> {
        doc_dong_tran(&mut self.reader, MAX_DONG)
    }
}

/// **Host hệ thống tệp** (ST-33) — `std::fs` **chỉ** ở đây; `vis-interp`/`vis-vm` chỉ thấy trait.
///
/// Chốt an toàn (Agent 0 duyệt): **cho phép** đường dẫn tuyệt đối và `..` (không sandbox — consent
/// thật/`cap[Dir]` là **VS2**); mỗi lần truy cập in `FS …` ra stderr khi `--explain-perms`.
impl vis_core::host::FsHost for Runner {
    fn read(&mut self, p: &str) -> Result<String, String> {
        self.nhat_ky("read", p);
        doc_chuoi_duong_dan(p, MAX_DOC_FS).map_err(|e| format!("không đọc được `{p}`: {e}"))
    }

    /// **ST-124 (VD-130b)**: mở **một lần** rồi trả `(nội dung, dev, ino)` của **chính handle** đó —
    /// tầng quyền dùng `(dev, ino)` để xác nhận "tệp đã mở" đúng là tệp mà đường dẫn canonicalize
    /// trỏ tới (chống TOCTOU kiểm-rồi-mở) mà **không** cần `unsafe`.
    #[cfg(unix)]
    fn read_danh_tinh(&mut self, p: &str) -> Result<(String, u64, u64), String> {
        use std::os::unix::fs::MetadataExt;
        self.nhat_ky("read", p);
        let loi = |e: std::io::Error| format!("không đọc được `{p}`: {e}");
        let mut f = mo_tep_thuong(p).map_err(loi)?;
        let md = f.metadata().map_err(loi)?;
        let bytes = doc_tep_tu_file(&mut f, MAX_DOC_FS).map_err(loi)?;
        let s = String::from_utf8(bytes)
            .map_err(|_| format!("không đọc được `{p}`: stream did not contain valid UTF-8"))?;
        Ok((s, md.dev(), md.ino()))
    }

    /// **ST-137 (VD-141)**: đọc **từ handle** + báo **đường dẫn thật của handle** để tầng quyền
    /// quyết định trên vật đã mở (Linux: `/proc/self/fd`).
    fn read_theo_handle(&mut self, p: &str) -> Result<DocQuaHandle, String> {
        self.nhat_ky("read", p);
        doc_theo_handle(p, Path::new("/proc/self/fd"))
    }

    fn write(&mut self, p: &str, s: &str) -> Result<(), String> {
        use std::io::Write as _;
        self.nhat_ky("write", p);
        let loi = |e: std::io::Error| format!("không ghi được `{p}`: {e}");
        let mut f = mo_tep_ghi_thuong(p, false).map_err(loi)?;
        f.write_all(s.as_bytes()).map_err(loi)
    }

    /// **VD-266**: thêm **cuối** tệp (tạo nếu thiếu), **không** cắt — `append(true)` + `create(true)`.
    fn append(&mut self, p: &str, s: &str) -> Result<(), String> {
        use std::io::Write as _;
        self.nhat_ky("append", p);
        let loi = |e: std::io::Error| format!("không ghi được `{p}`: {e}");
        let mut f = mo_tep_ghi_thuong(p, true).map_err(loi)?;
        f.write_all(s.as_bytes()).map_err(loi)
    }

    /// **VD-266**: đọc tệp rồi tách dòng bằng [`chia_dong`](vis_core::host::chia_dong) —
    /// **cùng** ngữ nghĩa với mock.
    fn read_lines(&mut self, p: &str) -> Result<Vec<String>, String> {
        self.nhat_ky("read_lines", p);
        doc_chuoi_duong_dan(p, MAX_DOC_FS)
            .map(|s| vis_core::host::chia_dong(&s))
            .map_err(|e| format!("không đọc được `{p}`: {e}"))
    }

    /// **ST-874 (VD-898)**: mở `BufReader<File>` một lần — O(1) RAM, không nạp toàn tệp;
    /// **ST-888**: mỗi dòng có trần `MAX_DONG` (8 MiB), vượt ⇒ trap tại điểm kéo.
    fn open_lines(&mut self, p: &str) -> Result<Box<dyn vis_core::host::LineReader>, String> {
        self.nhat_ky("open_lines", p);
        let f = mo_tep_thuong(p).map_err(|e| format!("không đọc được `{p}`: {e}"))?;
        Ok(Box::new(FileLines::mo(f)))
    }

    /// **ST-877 (VD-901)**: thư mục tạm độc quyền 0700 (entropy OS), không qua cap vì không có
    /// đường dẫn người dùng; thao tác sau trên đường dẫn trả về vẫn qua cap như mọi đường dẫn.
    fn temp_dir(&mut self, prefix: &str) -> Result<String, String> {
        self.nhat_ky("temp_dir", prefix);
        let p = vis_core::host::temp::tao_thu_muc_tam_rieng(prefix)
            .map_err(|e| format!("không tạo được thư mục tạm: {e}"))?;
        p.into_os_string()
            .into_string()
            .map_err(|_| "đường dẫn thư mục tạm không phải UTF-8".to_string())
    }

    /// **ST-877 (VD-901)**: tệp tạm rỗng độc quyền 0600 (entropy OS).
    fn temp_file(&mut self, prefix: &str) -> Result<String, String> {
        self.nhat_ky("temp_file", prefix);
        let p = vis_core::host::temp::tao_tep_tam_rieng(prefix)
            .map_err(|e| format!("không tạo được tệp tạm: {e}"))?;
        p.into_os_string()
            .into_string()
            .map_err(|_| "đường dẫn tệp tạm không phải UTF-8".to_string())
    }

    /// **VD-266**: tạo **một** thư mục (`create_dir`, không phải `mkdir -p`).
    fn mkdir(&mut self, p: &str) -> Result<(), String> {
        self.nhat_ky("mkdir", p);
        std::fs::create_dir(p).map_err(|e| format!("không tạo được thư mục `{p}`: {e}"))
    }

    /// **VD-270 (mkdir-all)**: tạo **đệ quy** mọi thư mục thiếu — xem `tao_thu_muc_de_quy`
    /// (không đi theo symlink; đích đã là thư mục ⇒ `Ok`; tệp/symlink ⇒ `Err` dữ liệu).
    fn mkdir_all(&mut self, p: &str) -> Result<(), String> {
        self.nhat_ky("mkdir_all", p);
        tao_thu_muc_de_quy(p).map_err(|e| format!("không tạo được thư mục `{p}`: {e}"))
    }

    /// **VD-266**: xoá **một tệp**, **từ chối** thư mục (không đệ quy). `symlink_metadata` để không
    /// đi theo symlink cuối: symlink trỏ tới thư mục vẫn bị xoá **chính link**, không đụng đích.
    fn remove(&mut self, p: &str) -> Result<(), String> {
        self.nhat_ky("remove", p);
        match std::fs::symlink_metadata(p) {
            Ok(md) if md.is_dir() => Err(format!("không xoá được `{p}`: là thư mục (chỉ xoá tệp)")),
            _ => std::fs::remove_file(p).map_err(|e| format!("không xoá được `{p}`: {e}")),
        }
    }

    /// **ST-557 (VD-637)**: xoá thư mục **rỗng**; tệp/symlink ⇒ `Err` (không đi theo link).
    fn remove_dir(&mut self, p: &str) -> Result<(), String> {
        self.nhat_ky("remove_dir", p);
        match std::fs::symlink_metadata(p) {
            Ok(md) if md.file_type().is_dir() => {
                std::fs::remove_dir(p).map_err(|e| format!("không xoá được thư mục `{p}`: {e}"))
            }
            Ok(_) => Err(format!("không xoá được `{p}`: không phải thư mục thật")),
            Err(e) => Err(format!("không xoá được `{p}`: {e}")),
        }
    }

    /// **ST-557 (VD-637)**: xoá **đệ quy** thư mục; gốc phải là thư mục thật. Dùng
    /// `std::fs::remove_dir_all` (không đi theo symlink trong cây; symlink bị xoá chính nó).
    fn remove_all(&mut self, p: &str) -> Result<(), String> {
        self.nhat_ky("remove_all", p);
        match std::fs::symlink_metadata(p) {
            Ok(md) if md.file_type().is_dir() => std::fs::remove_dir_all(p)
                .map_err(|e| format!("không xoá được cây thư mục `{p}`: {e}")),
            Ok(_) => Err(format!(
                "không xoá được `{p}`: không phải thư mục thật (tệp/symlink)"
            )),
            Err(e) => Err(format!("không xoá được `{p}`: {e}")),
        }
    }

    /// **VD-270 (fs-current-dir)**: `std::env::current_dir` trả đường dẫn **tuyệt đối**;
    /// `OsString::into_string` **từ chối** UTF-8 không hợp lệ (không cắt cụt bằng lossy). Không
    /// có đường dẫn người dùng nên **không** kiểm `cap` — tầng quyền không tham gia.
    fn current_dir(&mut self) -> Result<String, String> {
        self.nhat_ky("current_dir", ".");
        std::env::current_dir()
            .map_err(|e| format!("không lấy được thư mục làm việc hiện tại: {e}"))?
            .into_os_string()
            .into_string()
            .map_err(|_| "thư mục làm việc hiện tại không phải UTF-8".to_string())
    }

    /// **VD-269**: chép tệp — xem `chep_tep` (chỉ tệp thường, không symlink, không ghi đè đích).
    fn copy(&mut self, from: &str, to: &str) -> Result<(), String> {
        self.nhat_ky("copy", from);
        self.nhat_ky("copy →", to);
        chep_tep(from, to)
    }

    /// **VD-269**: đổi tên tệp cùng hệ tệp — xem `doi_ten_tep` (từ chối đích đã tồn tại).
    fn rename(&mut self, from: &str, to: &str) -> Result<(), String> {
        self.nhat_ky("rename", from);
        self.nhat_ky("rename →", to);
        doi_ten_tep(from, to)
    }

    /// **ST-762a (VD-796)**: thay thế tệp đích — xem `thay_the_tep` (ghi đè có kiểm loại).
    fn replace(&mut self, from: &str, to: &str) -> Result<(), String> {
        self.nhat_ky("replace", from);
        self.nhat_ky("replace →", to);
        thay_the_tep(from, to)
    }

    /// **VD-270**: số **byte** của **tệp thường**. `symlink_metadata` ⇒ **không** đi theo symlink
    /// (symlink ⇒ `Err`); thư mục/thiếu/loại khác ⇒ `Err` dữ liệu. `int` là 64-bit; tệp lớn hơn
    /// `i64::MAX` bị từ chối thay vì tràn.
    fn size(&mut self, p: &str) -> Result<i64, String> {
        self.nhat_ky("size", p);
        let loi = |e: std::io::Error| format!("không lấy được kích thước `{p}`: {e}");
        let md = std::fs::symlink_metadata(p).map_err(loi)?;
        if md.file_type().is_symlink() {
            return Err(format!(
                "không lấy được kích thước `{p}`: là symlink (không đi theo)"
            ));
        }
        if !md.is_file() {
            return Err(format!(
                "không lấy được kích thước `{p}`: không phải tệp thường"
            ));
        }
        i64::try_from(md.len()).map_err(|_| format!("không lấy được kích thước `{p}`: quá lớn"))
    }

    /// **ST-566 (VD-644)**: mốc sửa cuối (epoch mili-giây) theo `symlink_metadata`; symlink ⇒
    /// `Err` (không đi theo); chấp nhận tệp **và** thư mục thường.
    fn modified(&mut self, p: &str) -> Result<i64, String> {
        self.nhat_ky("modified", p);
        let loi = |e: std::io::Error| format!("không lấy được mốc sửa `{p}`: {e}");
        let md = std::fs::symlink_metadata(p).map_err(loi)?;
        if md.file_type().is_symlink() {
            return Err(format!(
                "không lấy được mốc sửa `{p}`: là symlink (không đi theo)"
            ));
        }
        if !(md.is_file() || md.is_dir()) {
            return Err(format!(
                "không lấy được mốc sửa `{p}`: không phải tệp/thư mục thường"
            ));
        }
        let t = md.modified().map_err(loi)?;
        let ms = match t.duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => d.as_millis() as i64,
            // Trước epoch: làm tròn **xuống** (cùng `div_euclid` của đường cap), không cắt 0.
            Err(e) => -(e.duration().as_nanos().div_ceil(1_000_000) as i64),
        };
        Ok(ms)
    }

    /// **VD-270**: `true` ⇔ **tệp thường**, theo `symlink_metadata` (**không** đi theo symlink nên
    /// symlink ⇒ `false`). Thiếu `p` ⇒ `Ok(false)`; lỗi khác (vd không đủ quyền OS) ⇒ `Err`.
    fn is_file(&mut self, p: &str) -> Result<bool, String> {
        self.nhat_ky("is_file", p);
        match std::fs::symlink_metadata(p) {
            Ok(md) => Ok(md.is_file()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(format!("không xem được loại `{p}`: {e}")),
        }
    }

    /// **VD-270**: `true` ⇔ **thư mục**, theo `symlink_metadata` (symlink ⇒ `false`). Thiếu `p` ⇒
    /// `Ok(false)`; lỗi khác (vd không đủ quyền OS) ⇒ `Err`.
    fn is_dir(&mut self, p: &str) -> Result<bool, String> {
        self.nhat_ky("is_dir", p);
        match std::fs::symlink_metadata(p) {
            Ok(md) => Ok(md.is_dir()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(format!("không xem được loại `{p}`: {e}")),
        }
    }

    /// **VD-270 (fs-is-symlink)**: `true` ⇔ **chính** `p` là symlink, theo `symlink_metadata`
    /// (**không** đi theo link) — nên **dangling symlink** vẫn `true` (khác `exists`). Tệp/thư mục
    /// thường và `p` thiếu ⇒ `Ok(false)`; lỗi khác (vd `ENOTDIR`, không đủ quyền OS) ⇒ `Err`.
    fn is_symlink(&mut self, p: &str) -> Result<bool, String> {
        self.nhat_ky("is_symlink", p);
        match std::fs::symlink_metadata(p) {
            Ok(md) => Ok(md.file_type().is_symlink()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(format!("không xem được loại `{p}`: {e}")),
        }
    }

    /// **VD-270 (fs-read-link)**: đọc **đích** của symlink tại `p` bằng `std::fs::read_link` —
    /// **không** đi theo link, nên **dangling** vẫn trả đích. Đích trả **nguyên văn** (tương đối
    /// hay tuyệt đối đúng như lúc tạo). Tệp/thư mục thường, `p` thiếu, `ENOTDIR`, không đủ quyền
    /// OS ⇒ `Err` dữ liệu; đích không phải UTF-8 cũng ⇒ `Err` (không cắt cụt thay bằng lossy).
    fn read_link(&mut self, p: &str) -> Result<String, String> {
        self.nhat_ky("read_link", p);
        let dich =
            std::fs::read_link(p).map_err(|e| format!("không đọc được liên kết `{p}`: {e}"))?;
        dich.into_os_string()
            .into_string()
            .map_err(|_| format!("không đọc được liên kết `{p}`: đích không phải UTF-8 hợp lệ"))
    }

    /// **VD-270 (fs-canonicalize)**: đường dẫn **tuyệt đối đã phân giải** của `p` bằng
    /// `std::fs::canonicalize` — **chạm đĩa** và đọc `cwd` cho đường dẫn tương đối; symlink và
    /// `..` được phân giải theo trạng thái **hiện tại** của hệ tệp (khác `path.normalize` thuần
    /// từ vựng). `p` phải **tồn tại**: rỗng/thiếu/`ENOENT` (gồm cả **dangling**), lỗi quyền OS,
    /// hoặc kết quả không phải UTF-8 ⇒ `Err` dữ liệu (không cắt cụt thay bằng lossy).
    fn canonicalize(&mut self, p: &str) -> Result<String, String> {
        self.nhat_ky("canonicalize", p);
        let c = std::fs::canonicalize(p)
            .map_err(|e| format!("không phân giải được đường dẫn `{p}`: {e}"))?;
        c.into_os_string().into_string().map_err(|_| {
            format!("không phân giải được đường dẫn `{p}`: kết quả không phải UTF-8 hợp lệ")
        })
    }

    /// **VD-270 (fsbytes)**: đọc **toàn bộ** tệp thành byte thô (`std::fs::read`); thiếu
    /// tệp/thư mục/lỗi đọc ⇒ `Err` **dữ liệu**.
    fn read_bytes(&mut self, p: &str) -> Result<Vec<u8>, String> {
        self.nhat_ky("read_bytes", p);
        doc_duong_dan(p, MAX_DOC_FS).map_err(|e| format!("không đọc được `{p}`: {e}"))
    }

    /// **VD-270 (fsbytes)**: ghi **toàn bộ** `data` (`std::fs::write`: tạo mới hoặc cắt rồi ghi);
    /// lỗi OS ⇒ `Err` **dữ liệu**.
    fn write_bytes(&mut self, p: &str, data: &[u8]) -> Result<(), String> {
        self.nhat_ky("write_bytes", p);
        std::fs::write(p, data).map_err(|e| format!("không ghi được `{p}`: {e}"))
    }

    /// **VD-268**: duyệt **đệ quy** dưới `p` bằng `read_dir` + `DirEntry::file_type()` (không đi
    /// theo symlink). Trả đường dẫn **tương đối** so với `p`, phân cách `/`; thư mục kèm `/`; DFS,
    /// mỗi cấp sắp theo byte của tên; mục ẩn vẫn gồm. Symlink bị **bỏ hoàn toàn** ⇒ không có vòng.
    ///
    /// `p` được theo nếu chính nó là symlink (quyền đã kiểm trên đích canonicalize); chỉ các mục
    /// **bên trong** mới bị bỏ. Lỗi đọc bất kỳ (thiếu/không phải thư mục/không đọc được thư mục
    /// con) ⇒ `Err` dữ liệu.
    fn walk(&mut self, p: &str) -> Result<Vec<String>, String> {
        self.nhat_ky("walk", p);
        let md =
            std::fs::metadata(p).map_err(|e| format!("không duyệt được thư mục `{p}`: {e}"))?;
        if !md.is_dir() {
            return Err(format!("không duyệt được `{p}`: không phải thư mục"));
        }
        let mut ra = Vec::new();
        duyet_de_quy(Path::new(p), "", &mut ra)?;
        Ok(ra)
    }

    fn exists(&mut self, p: &str) -> bool {
        self.nhat_ky("exists", p);
        std::path::Path::new(p).exists()
    }

    fn list_entries(&mut self, p: &str) -> Result<Vec<vis_core::host::MucFs>, String> {
        self.nhat_ky("list_entries", p);
        let rd = std::fs::read_dir(p).map_err(|e| format!("không đọc được thư mục `{p}`: {e}"))?;
        let mut muc: Vec<vis_core::host::MucFs> = Vec::new();
        for e in rd {
            let e = e.map_err(|x| format!("lỗi đọc mục trong `{p}`: {x}"))?;
            let md = e
                .metadata()
                .map_err(|x| format!("lỗi đọc metadata của mục trong `{p}`: {x}"))?;
            let modified_ns = md
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_nanos() as i64)
                .unwrap_or(0);
            let mode = {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    md.permissions().mode()
                }
                #[cfg(not(unix))]
                {
                    0
                }
            };
            muc.push(vis_core::host::MucFs {
                name: e.file_name().to_string_lossy().to_string(),
                size: md.len(),
                modified_ns,
                is_file: md.is_file(),
                mode,
            });
        }
        muc.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));
        Ok(muc)
    }

    fn list(&mut self, p: &str) -> Result<Vec<String>, String> {
        self.nhat_ky("list", p);
        let rd = std::fs::read_dir(p).map_err(|e| format!("không đọc được thư mục `{p}`: {e}"))?;
        let mut ten: Vec<String> = Vec::new();
        for e in rd {
            let e = e.map_err(|x| format!("lỗi đọc mục trong `{p}`: {x}"))?;
            ten.push(e.file_name().to_string_lossy().to_string());
        }
        // **Sắp xếp** theo byte — ổn định giữa các hệ tệp; **không** đệ quy.
        ten.sort();
        Ok(ten)
    }
}

impl Runner {
    fn nhat_ky(&self, thao_tac: &str, p: &str) {
        if self.giai_thich {
            eprintln!("FS {thao_tac} {p}");
        }
    }
}
