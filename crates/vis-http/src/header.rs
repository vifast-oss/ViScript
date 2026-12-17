// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-323b** — tách nguyên văn từ `lib.rs`: header/status/chunk parsing (R1 headroom).

use std::time::Instant;

use crate::{MAX_HEADER, MAX_HTTP};

/// Tìm `\r\n\r\n` trong `du` — vị trí **byte đầu** của dấu phân cách (helper chung
/// `vis_core::parse::http_header`).
#[doc(hidden)]
pub fn tim_header(du: &[u8]) -> Option<usize> {
    vis_core::parse::http_header::tim_ket_thuc_header(du)
}

/// **ST-265 (VD-250, #148)**: số ms **còn lại** tới deadline monotonic `han`; `None` khi đã hết
/// hạn. Mọi chờ chặn (connect, mỗi lần read) chỉ được dùng phần thời gian **còn lại** này — deadline
/// được tính **một lần** ở đầu `http_get`/`http_head` và **không** đặt lại cho mỗi hop redirect.
/// Luôn trả ≥ 1 khi còn hạn (tránh truyền 0 cho `set_read_timeout`/`connect_timeout`).
#[doc(hidden)]
pub fn con_lai_ms(han: Instant) -> Option<u64> {
    let con = han.saturating_duration_since(Instant::now());
    if con.is_zero() {
        None
    } else {
        Some(con.as_millis().clamp(1, u64::MAX as u128) as u64)
    }
}

/// **ST-953 (H4)** — trạng thái không được có thân theo khung hình HTTP: 1xx (kể cả 101 —
/// sau đó là giao thức khác), 204, 304.
pub fn khong_co_than(status: u16) -> bool {
    (100..=199).contains(&status) || status == 204 || status == 304
}

/// **ST-998** (RFC 9110 §15.2) — đáp tạm 1xx cần bỏ qua để đọc đáp cuối: 100–199
/// **trừ 101** (101 là đáp cuối: sau nó là giao thức khác, giữ hành vi cũ).
pub fn la_dap_tam_1xx(status: u16) -> bool {
    (100..=199).contains(&status) && status != 101
}

/// **ST-998** — trần số đáp tạm 1xx mỗi hop/kết nối (chống server chỉ gửi 1xx quét
/// vô hạn trong deadline chung `han`); vượt ⇒ Err.
pub(crate) const MAX_DAP_TAM_1XX: u8 = vis_core::limits::HTTP_MAX_1XX;

/// Thông tin header cần cho giao thức.
#[derive(Default)]
#[doc(hidden)]
pub struct DauHttp {
    pub status: u16,
    pub cl: Option<usize>,
    pub chunked: bool,
    pub location: Option<String>,
    /// **VS3-4b**: response cho phép giữ kết nối? (HTTP/1.1 mặc định có, `Connection: close` tắt;
    /// HTTP/1.0 chỉ khi `Connection: keep-alive`).
    pub giu_ket_noi: bool,
    /// Header đã hạ **chữ thường**, giữ thứ tự; dùng cho `http.head`.
    pub headers: Vec<(String, String)>,
    /// **ST-397a (ADR-004 #83)**: `Content-Encoding` đã chuẩn hoá (lowercase, trim).
    pub content_encoding: Option<String>,
}

/// Đọc status + `Content-Length` + `Transfer-Encoding` + `Location` + `Connection` từ khối header
/// (không gồm `\r\n\r\n`).
#[doc(hidden)]
pub fn doc_header_day_du(dau: &[u8]) -> Result<DauHttp, String> {
    let text = String::from_utf8_lossy(dau);
    let mut lines = text.split("\r\n");
    let status_line = lines.next().unwrap_or("");
    // **ST-1024** (RFC 9112 §2.2): bare CR/LF trong status line/header là framing sai.
    if status_line.bytes().any(|b| b == b'\r' || b == b'\n') {
        return Err(format!("status line chứa CR/LF trần: `{status_line}`"));
    }
    let mut phan = status_line.split_whitespace();
    let phien_ban = phan.next().unwrap_or("");
    // **ST-1022** (RFC 9112 §4): status-code đúng 3 DIGIT (không nhận `99`, `0200`, `+200`).
    let tok = phan.next().unwrap_or("");
    // **ST-1235**: chữ số thuần + đúng 3 ký tự qua `vis_core::parse::so`.
    let status: u16 = if tok.len() == 3 {
        vis_core::parse::so::parse_u16(tok)
    } else {
        None
    }
    .ok_or_else(|| format!("status line HTTP không hợp lệ: `{status_line}`"))?;
    let mut out = DauHttp {
        status,
        ..Default::default()
    };
    let mut ket_noi = String::new();
    // **ST-1006**: có mặt TE (bất kỳ coding nào) để xét tổ hợp TE+CL ở cuối hàm.
    let mut co_te = false;
    // **ST-1022**: đếm `chunked` để chặn lặp (RFC 9112 §6.1) và tham số trái phép (§7.1).
    let mut so_chunked = 0usize;
    for l in lines {
        // **ST-1009**: dòng rỗng cuối khối (split thừa sau CRLF) bỏ qua; dòng không-`:`
        // khác ⇒ Err thay vì nuốt im lặng.
        if l.is_empty() {
            continue;
        }
        if l.bytes().any(|b| b == b'\r' || b == b'\n') {
            return Err("dòng header chứa CR/LF trần".to_string());
        }
        // **ST-1004** (RFC 9112 §5.2, đối xứng ST-996 phía server): dòng bắt đầu bằng
        // SP/HTAB là obs-fold — từ chối thay vì trim-đọc-thành-header-mới ở dưới
        // (đặc biệt nguy khi dòng gấp chứa `Content-Length:`/`Transfer-Encoding:`).
        if l.starts_with(' ') || l.starts_with('\t') {
            return Err(
                "obs-fold không được hỗ trợ: dòng header bắt đầu bằng khoảng trắng".to_string(),
            );
        }
        let Some((k, v)) = l.split_once(':') else {
            return Err(format!("dòng header thiếu dấu `:`: `{l}`"));
        };
        // **ST-1004** (RFC 9112 §5): không khoảng trắng (BWS) giữa tên header và `:`.
        if k.ends_with(' ') || k.ends_with('\t') {
            return Err(format!("khoảng trắng giữa tên header và dấu `:`: `{k}`"));
        }
        // **ST-1272**: không trim tên header (NBSP/Unicode space không được nuốt); OWS chỉ SP/HTAB.
        // **ST-1009** (RFC 9112 §5): tên header phải là token (khuôn `la_token_header`
        // dùng chung với builder request; server đã kiểm tương đương từ ST-996).
        if !crate::request::la_token_header(k) {
            return Err(format!("tên header không hợp lệ: `{k}`"));
        }
        // **ST-1164**: kiểm CTL trên giá trị thô trước trim (VT/FF không bị trim nuốt).
        if crate::request::co_ctl_header(v) {
            return Err(format!("header `{k}` chứa ký tự điều khiển"));
        }
        let v = v.trim_matches([' ', '\t']);
        if k.eq_ignore_ascii_case("content-length") {
            // **ST-1022/ST-1235**: CL chỉ gồm DIGIT (không nhận `+5`) qua `vis_core::parse::so`.
            if !vis_core::parse::so::chi_chu_so(v) {
                return Err(format!("Content-Length không hợp lệ: `{v}`"));
            }
            let n = vis_core::parse::so::parse_usize(v)
                .ok_or_else(|| format!("Content-Length không hợp lệ: `{v}`"))?;
            if let Some(cu) = out.cl {
                if cu != n {
                    return Err("Content-Length lặp khác giá trị".to_string());
                }
            }
            out.cl = Some(n);
        } else if k.eq_ignore_ascii_case("transfer-encoding") {
            co_te = true;
            // **ST-999** (RFC 9110 §5.3 + RFC 9112 §6.1): nhiều dòng TE tương
            // đương một danh sách gộp bằng dấu phẩy — `chunked` ở **bất kỳ**
            // dòng nào cũng là khung thân, dòng sau không được đè mất nó.
            // **ST-1022** (RFC 9112 §6.1/§7.1): chunked lặp hoặc có tham số ⇒ Err;
            // tên coding phải là token hợp lệ.
            for x in v.split(',') {
                let x = x.trim_matches([' ', '\t']);
                if x.is_empty() {
                    continue;
                }
                let (ten_c, co_ts) = match x.split_once(';') {
                    Some((n, _)) => (n.trim_matches([' ', '\t']), true),
                    None => (x, false),
                };
                if !crate::request::la_token_header(ten_c) {
                    return Err(format!("Transfer-Encoding không hợp lệ: `{v}`"));
                }
                if ten_c.eq_ignore_ascii_case("chunked") {
                    if co_ts {
                        return Err("Transfer-Encoding: chunked không được có tham số".to_string());
                    }
                    so_chunked += 1;
                    if so_chunked > 1 {
                        return Err(
                            "Transfer-Encoding: chunked lặp (áp dụng hơn một lần)".to_string()
                        );
                    }
                    out.chunked = true;
                }
            }
        } else if k.eq_ignore_ascii_case("location") {
            // **ST-1021** (RFC 9110 §10.2.2): Location là một URI-reference đơn;
            // lặp khác giá trị ⇒ từ chối (lặp cùng giá trị giữ như CL/CE).
            if let Some(cu) = &out.location {
                if *cu != v {
                    return Err("Location lặp khác giá trị".to_string());
                }
            }
            out.location = Some(v.to_string());
        } else if k.eq_ignore_ascii_case("connection") {
            // **ST-999** (RFC 9110 §5.3, §7.6.1): nối các dòng bằng dấu phẩy rồi
            // xét danh sách gộp ở dưới như một dòng duy nhất.
            if !ket_noi.is_empty() {
                ket_noi.push(',');
            }
            ket_noi.push_str(&v.to_ascii_lowercase());
        } else if k.eq_ignore_ascii_case("content-encoding") {
            // **ST-1006**: CE lặp khác giá trị ⇒ Err (khuôn CL lặp khác ở trên);
            // trước đây dòng sau đè dòng trước — `gzip` rồi `identity` làm thân
            // gzip được trả nguyên trạng như đã giải nén.
            let m = v.trim().to_ascii_lowercase();
            if let Some(cu) = &out.content_encoding {
                if *cu != m {
                    return Err("Content-Encoding lặp khác giá trị".to_string());
                }
            }
            out.content_encoding = Some(m);
        }
        out.headers.push((k.to_ascii_lowercase(), v.to_string()));
    }
    // **ST-1006** (RFC 9112 §6.1/§6.2/§6.3 quy tắc 3): cấm CL trong message có TE
    // ở mọi dạng — trước đây chỉ chặn khi TE chứa `chunked`, còn `gzip`/`identity`
    // + CL bị đọc theo CL và bỏ qua TE. TE rỗng + CL cũng reject (fail-closed).
    if co_te && out.cl.is_some() {
        return Err("Content-Length và Transfer-Encoding không được cùng có".to_string());
    }
    let dong = ket_noi.split(',').any(|x| x.trim() == "close");
    let giu = ket_noi.split(',').any(|x| x.trim() == "keep-alive");
    // **ST-1006** (RFC 9112 §9.3): `close` xét trước cả version — thắng tuyệt đối;
    // HTTP/1.1 mặc định persist; HTTP/1.0 cần `keep-alive`; version lạ ⇒ đóng.
    out.giu_ket_noi = !dong
        && (phien_ban.eq_ignore_ascii_case("HTTP/1.1")
            || (phien_ban.eq_ignore_ascii_case("HTTP/1.0") && giu));
    // **ST-1006** (RFC 9112 §6.1): HTTP/1.0 chứa Transfer-Encoding ⇒ khung lỗi,
    // xử lý xong đóng kết nối (không tái dùng) dù có `keep-alive`.
    if co_te && phien_ban.eq_ignore_ascii_case("HTTP/1.0") {
        out.giu_ket_noi = false;
    }
    // 101 Switching Protocols không phải HTTP/1.1 thường ⇒ không tái dùng.
    if out.status == 101 {
        out.giu_ket_noi = false;
    }
    Ok(out)
}

/// Giữ API cũ cho unit test: `(status, Content-Length)`.
#[cfg(test)]
pub(crate) fn doc_header(dau: &[u8]) -> Result<(u16, Option<usize>), String> {
    let d = doc_header_day_du(dau)?;
    Ok((d.status, d.cl))
}

/// Ghép thân **chunked** (RFC 7230 §4.1). `None` = còn thiếu byte; `Err` = cú pháp/chunk quá cap.
/// Hỗ trợ **chunk mở rộng** `<hex>;ext=1\r\n` (bỏ phần sau `;`); chunk `0` kết thúc, **bỏ trailer**
/// nhưng đọc hết trailer để kết nối có thể tái dùng. Trả `(body, số byte đã dùng)`.
///
/// **ST-1002**: dòng size/trailer bị chặn độ dài và kiểm CR/LF trần như `DocChunked` phía
/// server — (1) cửa sổ tìm CRLF bị chặn theo trần, dòng đã vượt trần mà chưa CRLF ⇒ `Err`
/// ngay thay vì `Ok(None)`; (2) trần trailer tính trước khi tiêu thụ dòng và trước khi
/// nhận dòng trống kết thúc; (3) còn `\r`/`\n` nào trong dòng ngoài CRLF kết thúc ⇒ Err
/// (trước đây `trim_ascii()` nuốt `\r` trần ở cuối dòng size, vd `3\r\r\n` từng được nhận).
#[doc(hidden)]
pub fn ghep_chunked(du: &[u8]) -> Result<Option<(Vec<u8>, usize)>, String> {
    let mut i = 0usize;
    let mut out = Vec::new();
    loop {
        let con_lai = &du[i..];
        let tim = &con_lai[..con_lai.len().min(MAX_DONG_SIZE + 2)];
        let Some(pos) = tim.windows(2).position(|w| w == b"\r\n") else {
            // Chưa thấy CRLF trong cửa sổ: vượt trần ⇒ Err ngay. Ân huệ đúng 1 byte `\r`
            // treo ở cuối buffer (dòng bị cắt giữa CR|LF giữa hai lần đọc): khi đó độ dài
            // hiệu dụng vẫn ≤ trần và phải chờ tiếp, không được Err oan.
            let hieu_dung = con_lai.len() - usize::from(con_lai.last() == Some(&b'\r'));
            if hieu_dung > MAX_DONG_SIZE {
                return Err(format!("chunk size line quá dài (> {MAX_DONG_SIZE} byte)"));
            }
            return Ok(None);
        };
        if pos > MAX_DONG_SIZE {
            return Err(format!("chunk size line quá dài (> {MAX_DONG_SIZE} byte)"));
        }
        let line = &con_lai[..pos];
        if line.iter().any(|b| *b == b'\r' || *b == b'\n') {
            return Err("chunk size chứa CR/LF trần".to_string());
        }
        let size_txt = line
            .split(|b| *b == b';')
            .next()
            .unwrap_or(line)
            .trim_ascii();
        // **ST-1029/ST-1235**: chunk-size chỉ gồm hex digit (không nhận `+3`) qua `vis_core::parse::so`.
        let size_s = std::str::from_utf8(size_txt).unwrap_or("");
        if !vis_core::parse::so::chi_hex(size_s) {
            return Err(format!(
                "chunk size không hợp lệ: `{}`",
                String::from_utf8_lossy(size_txt)
            ));
        }
        let n = vis_core::parse::so::parse_hex_usize(size_s).ok_or_else(|| {
            format!(
                "chunk size không hợp lệ: `{}`",
                String::from_utf8_lossy(size_txt)
            )
        })?;
        i += pos + 2;
        if n == 0 {
            // Trailer: 0+ dòng header rồi dòng trống; bỏ nội dung, nhưng phải đọc hết.
            let bat_dau = i;
            let mut loi_trailer: Option<String> = None;
            loop {
                let con_lai = &du[i..];
                let da_dung = i - bat_dau;
                // Phần trần còn lại trong lần gọi này (đếm cả CRLF của từng dòng,
                // khớp DocChunked đếm từng byte). Cửa sổ tìm CRLF bị chặn theo đó.
                let han_con = MAX_HEADER - da_dung;
                let tim = &con_lai[..con_lai.len().min(han_con + 2)];
                let Some(pos) = tim.windows(2).position(|w| w == b"\r\n") else {
                    if con_lai.len() > han_con {
                        return Err(format!("chunk trailer quá lớn (> {MAX_HEADER} byte)"));
                    }
                    return Ok(None);
                };
                // Kiểm trần TRƯỚC khi tiêu thụ dòng và trước khi nhận dòng trống:
                // tổng chạm/vượt trần ở đúng dòng trống vẫn phải Err.
                if da_dung + pos + 2 > MAX_HEADER {
                    return Err(format!("chunk trailer quá lớn (> {MAX_HEADER} byte)"));
                }
                let dong = &du[i..i + pos];
                if dong.iter().any(|b| *b == b'\r' || *b == b'\n') {
                    return Err("chunk trailer chứa CR/LF trần".to_string());
                }
                i += pos + 2;
                if dong.is_empty() {
                    if let Some(e) = loi_trailer {
                        return Err(e);
                    }
                    return Ok(Some((out, i)));
                }
                if loi_trailer.is_none() {
                    if let Err(e) = kiem_dong_trailer(dong) {
                        loi_trailer = Some(e);
                    }
                }
            }
        }
        if out.len().saturating_add(n) > MAX_HTTP {
            return Err(format!("phản hồi vượt giới hạn {MAX_HTTP} byte (8 MiB)"));
        }
        if du.len() < i + n + 2 {
            return Ok(None);
        }
        out.extend_from_slice(&du[i..i + n]);
        i += n;
        if &du[i..i + 2] != b"\r\n" {
            return Err("chunk thiếu `\\r\\n` sau dữ liệu".to_string());
        }
        i += 2;
    }
}

/// **ST-1002** — trần dòng kích thước chunk (kể cả phần mở rộng sau `;`, không kể CRLF).
const MAX_DONG_SIZE: usize = vis_core::limits::HTTP_MAX_CHUNK_LINE_BYTES;

/// **ST-397a (ADR-004 #83)** — giải nén thân HTTP theo `Content-Encoding` (chỉ gzip supported).
/// Trần chống zip-bomb: thân sau giải nén không vượt `MAX_HTTP`.
#[doc(hidden)]
pub fn giai_nen_than(raw: &[u8], content_encoding: Option<&str>) -> Result<Vec<u8>, String> {
    let ce = content_encoding.unwrap_or("").trim().to_ascii_lowercase();
    if ce.is_empty() || ce == "identity" {
        return Ok(raw.to_vec());
    }
    // **ST-1021** (RFC 9110 §8.4): CE là danh sách coding theo thứ tự áp dụng;
    // giải nén theo thứ tự ngược. Gồm `identity` và gzip nhiều lớp. Token lạ ⇒
    // giữ nguyên như chính sách cũ (không giải được thì trả đúng byte nhận).
    let toks: Vec<&str> = ce
        .split(',')
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .collect();
    if toks
        .iter()
        .any(|t| !matches!(*t, "gzip" | "x-gzip" | "identity"))
    {
        return Ok(raw.to_vec());
    }
    use flate2::read::MultiGzDecoder;
    use std::io::Read;
    let mut cur = raw.to_vec();
    for t in toks.iter().rev() {
        if *t == "identity" {
            continue;
        }
        let dec = MultiGzDecoder::new(&cur[..]);
        let mut out = Vec::new();
        match dec.take((MAX_HTTP as u64) + 1).read_to_end(&mut out) {
            Ok(_) => {}
            Err(e) => return Err(format!("lỗi giải nén gzip HTTP: {e}")),
        }
        if out.len() > MAX_HTTP {
            return Err(format!(
                "phản hồi gzip sau giải nén vượt giới hạn {MAX_HTTP} byte (8 MiB)"
            ));
        }
        cur = out;
    }
    Ok(cur)
}

/// **ST-1024** (RFC 9112 §6.5) — trailer là field-line hợp lệ: không obs-fold/BWS,
/// phải có `:` và tên token; nội dung trailer vẫn bị bỏ (không chuyển tiếp).
fn kiem_dong_trailer(dong: &[u8]) -> Result<(), String> {
    if dong.starts_with(b" ") || dong.starts_with(b"\t") {
        return Err("chunk trailer bắt đầu bằng khoảng trắng (obs-fold)".to_string());
    }
    let Some(pos) = dong.iter().position(|b| *b == b':') else {
        return Err("chunk trailer thiếu dấu `:`".to_string());
    };
    let ten = &dong[..pos];
    if ten.ends_with(b" ") || ten.ends_with(b"\t") {
        return Err("chunk trailer có khoảng trắng trước `:`".to_string());
    }
    let ten = std::str::from_utf8(ten).map_err(|_| "chunk trailer tên không ASCII".to_string())?;
    if !crate::request::la_token_header(ten) {
        return Err(format!("chunk trailer tên header không hợp lệ: `{ten}`"));
    }
    // **ST-1272**: kiểm CTL trên phần giá trị trailer (trừ HTAB), đồng bộ server.
    if dong[pos + 1..]
        .iter()
        .any(|b| (*b < 0x20 && *b != b'\t') || *b == 0x7f)
    {
        return Err("chunk trailer chứa ký tự điều khiển".to_string());
    }
    Ok(())
}

/// **ST-397d** — nén gzip thuần Rust (dùng cho test tích hợp không phụ thuộc `python3`).
#[doc(hidden)]
pub fn nen_gzip(raw: &[u8]) -> Vec<u8> {
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;
    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    let _ = enc.write_all(raw);
    enc.finish().unwrap_or_default()
}
