// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1433 (0.15-3A/VD-1029)** — bộ định dạng SSE thuần byte cho `http.sse`.
//!
//! Tách khỏi `http_server.rs` để giữ R1; logic chạy qua `Host`/`NetHost`.

use std::time::{Duration, Instant};

use vis_core::value::Value;
use vis_syntax::Span;

use crate::builtin::Host;

/// Định dạng một sự kiện SSE (`data: …\n\n`, xuống dòng CRLF/CR chuẩn hoá về LF) thành một
/// HTTP chunk (`<hex>\r\n…\r\n`). Chuỗi rỗng ⇒ `data: \n\n`.
pub(super) fn khung_sse(s: &str, chunked: bool) -> Vec<u8> {
    let chuan = s.replace("\r\n", "\n").replace('\r', "\n");
    let mut payload = Vec::with_capacity(chuan.len() + 16);
    for dong in chuan.split('\n') {
        payload.extend_from_slice(b"data: ");
        payload.extend_from_slice(dong.as_bytes());
        payload.push(b'\n');
    }
    payload.push(b'\n');
    if !chunked {
        return payload;
    }
    let mut out = format!("{:x}\r\n", payload.len()).into_bytes();
    out.extend_from_slice(&payload);
    out.extend_from_slice(b"\r\n");
    out
}

/// Trạng thái một kết nối đáp SSE (giữ trong `TrangThai::GhiSse`).
pub(super) struct TienSse {
    stream: Value,
    pending: Vec<u8>,
    off: usize,
    han: Instant,
    done: bool,
    chunked: bool,
}

/// Kết quả một bước ghi SSE; `Tiep(st, tien_tri)` cho biết lượt này có ghi được byte nào không.
pub(super) enum Buoc {
    Tiep(TienSse, bool),
    Dong,
}

const HAN_GHI: Duration = Duration::from_secs(vis_core::limits::HTTP_WRITE_TIMEOUT_SECS);

/// Dựng trạng thái SSE từ stream sự kiện + phần đầu đáp đã dựng.
pub(super) fn moi(stream: Value, header: Vec<u8>, chunked: bool) -> TienSse {
    TienSse {
        stream,
        pending: header,
        off: 0,
        han: Instant::now() + HAN_GHI,
        done: false,
        chunked,
    }
}

/// Một bước ghi: nếu chưa có byte chờ thì kéo đúng một sự kiện kế tiếp; sau đó ghi một lát
/// (`thu_ghi` không chờ) để giữ công bằng giữa các kết nối. Hết stream ⇒ ghi chunk `0`
/// (HTTP/1.1) hoặc đóng (HTTP/1.0). Chỉ một sự kiện nằm trong bộ nhớ (backpressure).
pub(super) fn buoc(
    host: &mut dyn Host,
    tay: &str,
    mut st: TienSse,
    span: Span,
    now: Instant,
) -> Buoc {
    if st.pending.is_empty() && !st.done {
        let Value::Stream(rc) = &st.stream else {
            return Buoc::Dong;
        };
        match crate::builtin::stream_next_rc(host, rc, span) {
            Ok(Some(Value::Str(s))) => {
                st.pending = khung_sse(&s, st.chunked);
                st.off = 0;
                st.han = Instant::now() + HAN_GHI;
            }
            Ok(Some(other)) => {
                if let Some(io) = host.io() {
                    let _ = io.eprintln(&format!(
                        "[http.serve] SSE chỉ nhận `stream[str]`, gặp `{}` ⇒ đóng stream",
                        vis_core::value::Value::show(&other)
                    ));
                }
                st.done = true;
                if st.chunked {
                    st.pending = b"0\r\n\r\n".to_vec();
                    st.han = Instant::now() + HAN_GHI;
                }
                st.off = 0;
            }
            Ok(None) => {
                st.done = true;
                if st.chunked {
                    st.pending = b"0\r\n\r\n".to_vec();
                    st.han = Instant::now() + HAN_GHI;
                }
                st.off = 0;
            }
            Err(_) => {
                if let Some(io) = host.io() {
                    let _ = io.eprintln("[http.serve] SSE stream trap ⇒ đóng stream");
                }
                st.done = true;
                if st.chunked {
                    st.pending = b"0\r\n\r\n".to_vec();
                    st.han = Instant::now() + HAN_GHI;
                }
                st.off = 0;
            }
        }
    }
    if st.pending.is_empty() {
        return Buoc::Dong;
    }
    if now >= st.han {
        return Buoc::Dong;
    }
    match host.net() {
        Some(net) => match net.thu_ghi(tay, &st.pending[st.off..]) {
            Ok(0) => Buoc::Tiep(st, false),
            Ok(n) => {
                st.off += n;
                if st.off >= st.pending.len() {
                    st.pending.clear();
                    st.off = 0;
                    if st.done {
                        return Buoc::Dong;
                    }
                }
                Buoc::Tiep(st, true)
            }
            Err(_) => Buoc::Dong,
        },
        None => Buoc::Dong,
    }
}

#[cfg(test)]
mod tests {
    use super::khung_sse;

    #[test]
    fn khung_sse_don_dong_va_nhieu_dong() {
        assert_eq!(khung_sse("xin chao", false), b"data: xin chao\n\n");
        assert_eq!(khung_sse("xin chao", true), b"10\r\ndata: xin chao\n\n\r\n");
        // CRLF/CR chuẩn hoá và mỗi dòng vật lý có tiền tố `data: `.
        assert_eq!(
            khung_sse("a\r\nb\rc", true),
            b"19\r\ndata: a\ndata: b\ndata: c\n\n\r\n"
        );
        // Chuỗi rỗng vẫn là một sự kiện SSE hợp lệ.
        assert_eq!(khung_sse("", true), b"8\r\ndata: \n\n\r\n");
        // Ký tự UTF-8 nhiều byte tính theo độ dài byte của chunk.
        assert_eq!(khung_sse("ế", true), "b\r\ndata: ế\n\n\r\n".as_bytes());
    }
}
