// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1449 (0.16-2/VD-1043)** — `http.parse_multipart(content_type, body)`.
//!
//! Parser `multipart/form-data` thuần byte (không host, không mạng, không panic):
//! - `content_type` phải là `multipart/form-data` (không phân biệt hoa/thường) kèm tham số
//!   `boundary` không rỗng (1..=70 byte, bộ ký tự RFC 2046, không kết thúc bằng khoảng trắng).
//! - Trả `Ok(list[map[str, str]])`; mỗi phần có đủ 4 khoá `name`, `filename` (rỗng nếu không có),
//!   `content_type` (giá trị header `Content-Type` đã trim, rỗng nếu không có), `body` (UTF-8).
//! - Bỏ qua preamble trước boundary đầu và epilogue sau boundary đóng; `name`/`filename` hỗ trợ
//!   chuỗi trích dẫn có `\"`/`\\`; **ST-1461**: hỗ trợ `filename*` RFC 5987 (chỉ charset UTF-8,
//!   percent-decode, ưu tiên hơn `filename`) và gấp dòng header (obs-fold: CRLF + SP/HTAB thay bằng
//!   một khoảng trắng khi nối vào giá trị trước); **ST-1468**: header phần chứa ký tự điều khiển
//!   (C0 khác HTAB, DEL) bị từ chối, thân phần vẫn giữ UTF-8 tự do; phần nhị phân không phải
//!   UTF-8 vẫn trả `Err(Error)` dữ liệu (không trap).
//! - Trần: body ≤ `HTTP_MAX_BODY_BYTES`, tổng header mỗi phần ≤ `HTTP_MAX_HEADER_BYTES`, tối đa
//!   `HTTP_MAX_HEADERS` header/phần, tối đa `MAX_PARTS` phần; vi phạm ⇒ `Err`.

use super::*;

/// Trần số phần trong một thân multipart (chặn khuếch đại bộ nhớ từ đầu vào ác ý).
const MAX_PARTS: usize = 1024;
/// Trần số tham số trong một header `Content-Type`/`Content-Disposition` (chống header
/// nhiều tham số gây quét bậc hai; client hợp lệ hầu như dưới 10).
const MAX_PARAMS: usize = 64;

/// Một phần multipart đã parse (trường công khai cho test nội bộ + dispatch).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Phan {
    pub name: String,
    pub filename: String,
    pub content_type: String,
    pub body: String,
}

/// **ST-1707 (v0.91.0, VD-1208)** — phần multipart nhị phân: thân giữ nguyên byte (kể cả NUL/
/// `0x80..=0xFF`), metadata vẫn là chuỗi UTF-8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PhanBytes {
    pub name: String,
    pub filename: String,
    pub content_type: String,
    pub body: Vec<u8>,
}

/// Chuẩn hoá token header ASCII (RFC 9110 §5.6.2): `1*tchar`.
fn la_token(s: &str) -> bool {
    !s.is_empty()
        && s.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'!' | b'#'
                        | b'$'
                        | b'%'
                        | b'&'
                        | b'\''
                        | b'*'
                        | b'+'
                        | b'-'
                        | b'.'
                        | b'^'
                        | b'_'
                        | b'`'
                        | b'|'
                        | b'~'
                )
        })
}

fn bo_khoang(s: &str, i: &mut usize) {
    let b = s.as_bytes();
    while *i < b.len() && matches!(b[*i], b' ' | b'\t') {
        *i += 1;
    }
}

/// Đọc một giá trị tham số header: chuỗi trích dẫn `"..."` (hỗ trợ `\x`) hoặc token tới `;`/OWS.
fn doc_gia_tri_tham_so(s: &str, i: &mut usize) -> Result<String, String> {
    let b = s.as_bytes();
    if b.get(*i) == Some(&b'"') {
        *i += 1;
        let mut out = String::new();
        while *i < b.len() {
            let c = b[*i];
            if c == b'"' {
                *i += 1;
                return Ok(out);
            }
            if c == b'\\' {
                *i += 1;
                if *i >= b.len() {
                    return Err("chuỗi trích dẫn kết thúc bằng `\\`".to_string());
                }
                let ch = s[*i..]
                    .chars()
                    .next()
                    .ok_or_else(|| "UTF-8 hỏng".to_string())?;
                out.push(ch);
                *i += ch.len_utf8();
                continue;
            }
            if c == b'\r' || c == b'\n' {
                return Err("chuỗi trích dẫn chứa CR/LF".to_string());
            }
            let ch = s[*i..]
                .chars()
                .next()
                .ok_or_else(|| "UTF-8 hỏng".to_string())?;
            out.push(ch);
            *i += ch.len_utf8();
        }
        return Err("thiếu dấu `\"` đóng tham số".to_string());
    }
    let bd = *i;
    while *i < b.len() && !matches!(b[*i], b';' | b' ' | b'\t') {
        *i += 1;
    }
    if *i == bd {
        return Err("giá trị tham số rỗng".to_string());
    }
    Ok(s[bd..*i].to_string())
}

/// Tách `gia_tri_chinh; k=v; k2="v2"` ⇒ `(gia_tri_chinh_thuong, [(k_thuong, v), ...])`.
/// Từ chối tham số trùng tên và ký tự lạ sau giá trị.
fn tach_tham_so(s: &str) -> Result<(String, Vec<(String, String)>), String> {
    let b = s.as_bytes();
    let mut i = 0usize;
    bo_khoang(s, &mut i);
    let bd = i;
    while i < b.len() && b[i] != b';' {
        i += 1;
    }
    let chinh = s[bd..i].trim().to_ascii_lowercase();
    if chinh.is_empty() {
        return Err("thiếu giá trị chính".to_string());
    }
    let mut params: Vec<(String, String)> = Vec::new();
    while i < b.len() {
        if b[i] != b';' {
            return Err("tham số phải bắt đầu bằng `;`".to_string());
        }
        i += 1;
        bo_khoang(s, &mut i);
        if i >= b.len() {
            break;
        }
        let kd = i;
        while i < b.len() && !matches!(b[i], b'=' | b';' | b' ' | b'\t') {
            i += 1;
        }
        if i == kd {
            return Err("tên tham số rỗng".to_string());
        }
        let key = s[kd..i].to_ascii_lowercase();
        if !la_token(&key) {
            return Err(format!("tên tham số không hợp lệ: `{key}`"));
        }
        if params.len() >= MAX_PARAMS {
            return Err(format!("header có quá {MAX_PARAMS} tham số"));
        }
        if params.iter().any(|(k, _)| k == &key) {
            return Err(format!("tham số trùng: `{key}`"));
        }
        bo_khoang(s, &mut i);
        let val = if i < b.len() && b[i] == b'=' {
            i += 1;
            bo_khoang(s, &mut i);
            if i >= b.len() {
                return Err(format!("tham số `{key}` thiếu giá trị"));
            }
            doc_gia_tri_tham_so(s, &mut i)?
        } else {
            String::new()
        };
        params.push((key, val));
        bo_khoang(s, &mut i);
        if i < b.len() && b[i] != b';' {
            return Err("ký tự lạ sau giá trị tham số".to_string());
        }
    }
    Ok((chinh, params))
}

fn tham_so<'a>(params: &'a [(String, String)], key: &str) -> Option<&'a str> {
    params
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

/// Kiểm `boundary` theo RFC 2046 §5.1.1: 1..=70 byte, `bchars`, không kết thúc bằng khoảng trắng.
fn kiem_boundary(bd: &str) -> Result<(), String> {
    if bd.is_empty() || bd.len() > 70 {
        return Err("boundary phải dài 1..=70 byte".to_string());
    }
    if bd.ends_with(' ') {
        return Err("boundary không được kết thúc bằng khoảng trắng".to_string());
    }
    if !bd.bytes().all(|b| {
        b.is_ascii_alphanumeric()
            || matches!(
                b,
                b'\''
                    | b'('
                    | b')'
                    | b'+'
                    | b'_'
                    | b','
                    | b'-'
                    | b'.'
                    | b'/'
                    | b':'
                    | b'='
                    | b'?'
                    | b' '
            )
    }) {
        return Err("boundary chứa ký tự ngoài bộ RFC 2046".to_string());
    }
    Ok(())
}

fn boundary_tu_content_type(ct: &str) -> Result<Vec<u8>, String> {
    let (main, params) = tach_tham_so(ct)?;
    if main != "multipart/form-data" {
        return Err(format!(
            "Content-Type phải là `multipart/form-data`, được `{main}`"
        ));
    }
    let bd =
        tham_so(&params, "boundary").ok_or_else(|| "Content-Type thiếu `boundary`".to_string())?;
    kiem_boundary(bd)?;
    Ok(format!("--{bd}").into_bytes())
}

/// Tìm boundary kế tiếp từ `tu`: mốc phải ở đầu thân (`i == 0`, chỉ lần đầu) hoặc sau `\r\n`.
/// Trả `(vị_trí_mốc, là_boundary_đóng, vị_trí_sau_dòng_boundary)`.
fn tim_boundary(
    b: &[u8],
    moc: &[u8],
    tu: usize,
    dau_tien: bool,
) -> Result<Option<(usize, bool, usize)>, String> {
    let mut i = tu;
    while i + moc.len() <= b.len() {
        if &b[i..i + moc.len()] == moc
            && ((i == 0 && dau_tien) || (i >= 2 && &b[i - 2..i] == b"\r\n"))
        {
            let mut j = i + moc.len();
            let dong = b.get(j..j + 2) == Some(b"--");
            if dong {
                j += 2;
            }
            while j < b.len() && matches!(b[j], b' ' | b'\t') {
                j += 1;
            }
            if j == b.len() {
                if dong {
                    return Ok(Some((i, true, j)));
                }
                return Err("boundary thiếu `--` đóng hoặc CRLF".to_string());
            }
            if b.get(j..j + 2) == Some(b"\r\n") {
                return Ok(Some((i, dong, j + 2)));
            }
            // Mốc trùng nội dung không phải dòng boundary hợp lệ ⇒ bỏ qua, tìm tiếp.
        }
        i += 1;
    }
    Ok(None)
}

fn tach_header(block: &str) -> Result<Vec<(String, String)>, String> {
    if block.len() > vis_core::limits::HTTP_MAX_HEADER_BYTES {
        return Err("header phần multipart vượt 64 KiB".to_string());
    }
    let mut out: Vec<(String, String)> = Vec::new();
    for line in block.split("\r\n") {
        if line.is_empty() {
            continue;
        }
        // **ST-1468**: cấm ký tự điều khiển trong header (trừ HTAB): NUL, CR/LF trần, DEL và
        // CTL C0 khác; thân phần vẫn là UTF-8 tự do (có thể chứa NUL) — chỉ header bị siết.
        if line.bytes().any(|b| (b < 0x20 && b != b'\t') || b == 0x7f) {
            return Err("header phần multipart chứa ký tự điều khiển".to_string());
        }
        // **ST-1461**: obs-fold — dòng bắt đầu bằng SP/HTAB nối vào giá trị header trước,
        // thay CRLF bằng đúng một khoảng trắng (RFC 9110 §5.5); không có header trước ⇒ Err.
        if line.starts_with(' ') || line.starts_with('\t') {
            let Some((_, prev)) = out.last_mut() else {
                return Err("header phần multipart gấp dòng khi chưa có header".to_string());
            };
            let tiep = line.trim_matches(|c| c == ' ' || c == '\t');
            if !tiep.is_empty() {
                if !prev.is_empty() {
                    prev.push(' ');
                }
                prev.push_str(tiep);
            }
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            return Err("header phần multipart thiếu `:`".to_string());
        };
        let k = k.trim();
        if !la_token(k) {
            return Err(format!("tên header phần multipart không hợp lệ: `{k}`"));
        }
        if out.len() >= vis_core::limits::HTTP_MAX_HEADERS {
            return Err("phần multipart có quá 100 header".to_string());
        }
        let kl = k.to_ascii_lowercase();
        if out.iter().any(|(kk, _)| kk == &kl) {
            return Err(format!("header phần multipart trùng: `{kl}`"));
        }
        let v = v.trim_matches(|c| c == ' ' || c == '\t');
        out.push((kl, v.to_string()));
    }
    Ok(out)
}

/// **ST-1461** — giải mã `filename*` RFC 5987 (`charset'lang'percent-encoded`), chỉ nhận UTF-8,
/// percent-decode theo byte rồi kiểm UTF-8; từ chối percent hỏng, ký tự ngoài attr-char, charset
/// khác `UTF-8` và NUL/CR/LF sau giải mã.
fn giai_filename_sao(s: &str) -> Result<String, String> {
    let mut phan = s.splitn(3, '\'');
    let charset = phan
        .next()
        .ok_or_else(|| "filename* thiếu charset".to_string())?;
    let _lang = phan
        .next()
        .ok_or_else(|| "filename* thiếu dấu `'`".to_string())?;
    let encoded = phan
        .next()
        .ok_or_else(|| "filename* phải có dạng charset'lang'value".to_string())?;
    if !charset.eq_ignore_ascii_case("UTF-8") {
        return Err(format!(
            "filename* chỉ hỗ trợ charset UTF-8, được `{charset}`"
        ));
    }
    let hex = |b: u8| -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    };
    let mut out: Vec<u8> = Vec::with_capacity(encoded.len());
    let b = encoded.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        if c == b'%' {
            if i + 2 >= b.len() {
                return Err("filename* có percent-encoding cụt".to_string());
            }
            let hi = hex(b[i + 1]).ok_or_else(|| "filename* percent-encoding sai".to_string())?;
            let lo = hex(b[i + 2]).ok_or_else(|| "filename* percent-encoding sai".to_string())?;
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        // attr-char RFC 5987 §3.2.1 (không gồm `'`, `%`, `*`).
        if c.is_ascii_alphanumeric()
            || matches!(
                c,
                b'!' | b'#' | b'$' | b'&' | b'+' | b'-' | b'.' | b'^' | b'_' | b'`' | b'|' | b'~'
            )
        {
            out.push(c);
            i += 1;
        } else {
            return Err("filename* chứa ký tự ngoài attr-char RFC 5987".to_string());
        }
    }
    let ten = String::from_utf8(out).map_err(|_| "filename* UTF-8 không hợp lệ".to_string())?;
    if ten.contains(['\0', '\r', '\n']) {
        return Err("filename* chứa ký tự điều khiển NUL/CR/LF".to_string());
    }
    Ok(ten)
}

fn parse_phan(raw: &[u8]) -> Result<PhanBytes, String> {
    let vi_tri = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "phần multipart thiếu dòng trống sau header".to_string())?;
    let header_bytes = &raw[..vi_tri];
    let body_bytes = &raw[vi_tri + 4..];
    let header_str = std::str::from_utf8(header_bytes)
        .map_err(|_| "header phần multipart không phải UTF-8".to_string())?;
    let headers = tach_header(header_str)?;
    let cd = headers
        .iter()
        .find(|(k, _)| k == "content-disposition")
        .map(|(_, v)| v.as_str())
        .ok_or_else(|| "phần multipart thiếu `Content-Disposition`".to_string())?;
    let (main, params) = tach_tham_so(cd)?;
    if main != "form-data" {
        return Err(format!(
            "Content-Disposition phải là `form-data`, được `{main}`"
        ));
    }
    let name = tham_so(&params, "name")
        .ok_or_else(|| "phần multipart thiếu tham số `name`".to_string())?
        .to_string();
    // **ST-1461**: `filename*` RFC 5987 (nếu có) thắng `filename` theo RFC 6266 §4.3.
    let filename = match tham_so(&params, "filename*") {
        Some(sao) => giai_filename_sao(sao)?,
        None => tham_so(&params, "filename").unwrap_or("").to_string(),
    };
    let content_type = headers
        .iter()
        .find(|(k, _)| k == "content-type")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    Ok(PhanBytes {
        name,
        filename,
        content_type,
        body: body_bytes.to_vec(),
    })
}

/// Parse `content_type` + `body` byte thô thành danh sách phần nhị phân (không host, tất định).
pub(crate) fn parse_raw(content_type: &str, body: &[u8]) -> Result<Vec<PhanBytes>, String> {
    if body.len() > vis_core::limits::HTTP_MAX_BODY_BYTES {
        return Err("thân multipart vượt 8 MiB".to_string());
    }
    let moc = boundary_tu_content_type(content_type)?;
    let b = body;
    let Some((_, dong_dau, sau_dau)) = tim_boundary(b, &moc, 0, true)? else {
        return Err("thân multipart không chứa boundary".to_string());
    };
    if dong_dau {
        return Ok(Vec::new());
    }
    let mut parts: Vec<PhanBytes> = Vec::new();
    let mut bat_dau = sau_dau;
    loop {
        let Some((moc_pos, dong, sau_dong)) = tim_boundary(b, &moc, bat_dau, false)? else {
            return Err("thiếu boundary đóng (`--boundary--`)".to_string());
        };
        if moc_pos < 2 {
            return Err("boundary thiếu CRLF trước".to_string());
        }
        let ket_thuc = moc_pos - 2;
        if ket_thuc < bat_dau {
            return Err("phần multipart rỗng hoặc boundary sai thứ tự".to_string());
        }
        parts.push(parse_phan(&b[bat_dau..ket_thuc])?);
        if parts.len() > MAX_PARTS {
            return Err("multipart vượt 1024 phần".to_string());
        }
        if dong {
            return Ok(parts);
        }
        bat_dau = sau_dong;
    }
}

/// Parse `content_type` + `body` UTF-8 thành danh sách phần văn bản (giữ API cũ).
pub(crate) fn parse(content_type: &str, body: &str) -> Result<Vec<Phan>, String> {
    let raw = parse_raw(content_type, body.as_bytes())?;
    raw.into_iter()
        .map(|p| {
            let body = String::from_utf8(p.body)
                .map_err(|_| "nội dung phần multipart không phải UTF-8".to_string())?;
            Ok(Phan {
                name: p.name,
                filename: p.filename,
                content_type: p.content_type,
                body,
            })
        })
        .collect()
}

fn multipart_part_record(p: PhanBytes) -> Value {
    Value::record(
        "MultipartPart",
        vec![
            ("name".into(), Value::Str(p.name)),
            ("filename".into(), Value::Str(p.filename)),
            ("content_type".into(), Value::Str(p.content_type)),
            ("body".into(), Value::Bytes(p.body)),
        ],
    )
}

fn doc_part(v: &Value, name: &str, i: usize) -> Result<PhanBytes, String> {
    let Some(rec) = v.as_record() else {
        return Err(format!("`{name}`: phần tử {i} không phải `MultipartPart`"));
    };
    if rec.name != "MultipartPart" {
        return Err(format!(
            "`{name}`: phần tử {i} cần `MultipartPart`, được `{}`",
            rec.name
        ));
    }
    let mut ten = None;
    let mut tep = None;
    let mut loai = None;
    let mut than = None;
    for (k, v) in &rec.fields {
        match k.as_str() {
            "name" => {
                if let Value::Str(s) = v {
                    ten = Some(s.clone());
                }
            }
            "filename" => {
                if let Value::Str(s) = v {
                    tep = Some(s.clone());
                }
            }
            "content_type" => {
                if let Value::Str(s) = v {
                    loai = Some(s.clone());
                }
            }
            "body" => {
                if let Value::Bytes(b) = v {
                    than = Some(b.clone());
                }
            }
            _ => {}
        }
    }
    let ten = ten.ok_or_else(|| format!("`{name}`: phần tử {i} thiếu `name: str`"))?;
    let tep = tep.ok_or_else(|| format!("`{name}`: phần tử {i} thiếu `filename: str`"))?;
    let loai = loai.ok_or_else(|| format!("`{name}`: phần tử {i} thiếu `content_type: str`"))?;
    let than = than.ok_or_else(|| format!("`{name}`: phần tử {i} thiếu `body: bytes`"))?;
    for (nhan, s) in [("name", &ten), ("filename", &tep), ("content_type", &loai)] {
        if s.contains(['\0', '\r', '\n']) {
            return Err(format!("`{name}`: phần tử {i} có `{nhan}` chứa NUL/CR/LF"));
        }
    }
    Ok(PhanBytes {
        name: ten,
        filename: tep,
        content_type: loai,
        body: than,
    })
}

fn quote_tham_so(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

fn encode_parts(parts: &[PhanBytes], boundary: &str) -> Result<Vec<u8>, String> {
    kiem_boundary(boundary)?;
    if parts.len() > MAX_PARTS {
        return Err("multipart vượt 1024 phần".to_string());
    }
    let mut out: Vec<u8> = Vec::new();
    let moc = format!("--{boundary}");
    for p in parts {
        out.extend_from_slice(moc.as_bytes());
        out.extend_from_slice(b"\r\n");
        out.extend_from_slice(b"Content-Disposition: form-data; name=");
        out.extend_from_slice(quote_tham_so(&p.name).as_bytes());
        if !p.filename.is_empty() {
            out.extend_from_slice(b"; filename=");
            out.extend_from_slice(quote_tham_so(&p.filename).as_bytes());
        }
        out.extend_from_slice(b"\r\n");
        if !p.content_type.is_empty() {
            out.extend_from_slice(b"Content-Type: ");
            out.extend_from_slice(p.content_type.as_bytes());
            out.extend_from_slice(b"\r\n");
        }
        out.extend_from_slice(b"\r\n");
        out.extend_from_slice(&p.body);
        out.extend_from_slice(b"\r\n");
        if out.len() > vis_core::limits::HTTP_MAX_BODY_BYTES {
            return Err("thân multipart vượt 8 MiB".to_string());
        }
    }
    out.extend_from_slice(moc.as_bytes());
    out.extend_from_slice(b"--\r\n");
    if out.len() > vis_core::limits::HTTP_MAX_BODY_BYTES {
        return Err("thân multipart vượt 8 MiB".to_string());
    }
    Ok(out)
}

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let _ = host;
    let name = id.as_str();
    if id == StdId::HttpParseMultipartBytes {
        let ct = chuoi(name, &args[0], 0, span)?;
        let Value::Bytes(body) = &args[1] else {
            return Ok(err_std(
                name,
                format!("`{name}`: đối số 2 cần `bytes`, được `{}`", args[1].show()),
            ));
        };
        return match parse_raw(ct, body) {
            Ok(parts) => Ok(Value::ok(Value::list(
                parts.into_iter().map(multipart_part_record).collect(),
            ))),
            Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
        };
    }
    if id == StdId::HttpMultipartEncode {
        let Value::List(parts_v) = &args[0] else {
            return Ok(err_std(
                name,
                format!("`{name}`: đối số 1 cần `list[MultipartPart]`"),
            ));
        };
        let boundary = chuoi(name, &args[1], 1, span)?;
        let mut parts = Vec::with_capacity(parts_v.len());
        for (i, v) in parts_v.iter().enumerate() {
            match doc_part(v, name, i) {
                Ok(p) => parts.push(p),
                Err(e) => return Ok(err_std(name, e)),
            }
        }
        return match encode_parts(&parts, boundary) {
            Ok(bytes) => Ok(Value::ok(Value::Bytes(bytes))),
            Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
        };
    }
    if id != StdId::HttpParseMultipart {
        return Err(loi(format!("`std/{name}` không phải hàm multipart"), span));
    }
    let ct = chuoi(name, &args[0], 0, span)?;
    let body = chuoi(name, &args[1], 1, span)?;
    match parse(ct, body) {
        Ok(parts) => {
            let xs = parts
                .into_iter()
                .map(|p| {
                    Value::map(vec![
                        (Value::Str("name".to_string()), Value::Str(p.name)),
                        (Value::Str("filename".to_string()), Value::Str(p.filename)),
                        (
                            Value::Str("content_type".to_string()),
                            Value::Str(p.content_type),
                        ),
                        (Value::Str("body".to_string()), Value::Str(p.body)),
                    ])
                })
                .collect();
            Ok(Value::ok(Value::list(xs)))
        }
        Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bd(s: &str) -> String {
        s.trim_start_matches('\n').replace('\n', "\r\n")
    }

    #[test]
    fn parse_hai_phan_va_escape_ten() {
        let body = bd("
--X
Content-Disposition: form-data; name=\"ten\"

ViScript
--X
Content-Disposition: form-data; name=\"tep\"; filename=\"a \\\"b\\\".txt\"
Content-Type: text/plain; charset=utf-8

xin chao
--X--
");
        let parts = parse(
            "multipart/form-data; boundary=\"X\"",
            body.trim_start_matches("\r\n"),
        )
        .unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].name, "ten");
        assert_eq!(parts[0].filename, "");
        assert_eq!(parts[0].content_type, "");
        assert_eq!(parts[0].body, "ViScript");
        assert_eq!(parts[1].name, "tep");
        assert_eq!(parts[1].filename, "a \"b\".txt");
        assert_eq!(parts[1].content_type, "text/plain; charset=utf-8");
        assert_eq!(parts[1].body, "xin chao");
    }

    #[test]
    fn preamble_epilogue_va_boundary_khong_dong() {
        let body = "preamble\r\n--b\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n--b--\r\nepilogue";
        let parts = parse("multipart/form-data; boundary=b", body).unwrap();
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].body, "1");
        // `--bX` trong nội dung không phải boundary.
        let body2 = "--b\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n--bX\r\n--b--";
        let parts2 = parse("multipart/form-data; boundary=b", body2).unwrap();
        assert_eq!(parts2[0].body, "--bX");
    }

    #[test]
    fn gioi_han_tham_so_header_va_khong_panic_voi_rac() {
        let nhieu = format!(
            "multipart/form-data; boundary=b{}",
            (0..200).map(|i| format!("; p{i}=x")).collect::<String>()
        );
        let e = parse(&nhieu, "--b--").expect_err("quá 64 tham số");
        assert!(e.contains("quá 64 tham số"), "{e}");
        // PRNG tất định: 400 thân rác ASCII (gồm CR/LF, dấu `--`, dấu `:`/`;`/`"`/`\\`) không panic.
        let mut seed: u64 = 0x9e3779b97f4a7c15;
        let mut next = || {
            seed ^= seed << 7;
            seed ^= seed >> 9;
            seed ^= seed << 8;
            seed
        };
        let alphabet: &[u8] = b"abcXYZ-_:;\"\\ \r\n09";
        for _ in 0..400 {
            let n = (next() % 160) as usize;
            let mut bytes = Vec::with_capacity(n);
            for _ in 0..n {
                bytes.push(alphabet[(next() as usize) % alphabet.len()]);
            }
            let body = String::from_utf8_lossy(&bytes).into_owned();
            let ct = if next() & 1 == 0 {
                "multipart/form-data; boundary=a"
            } else {
                "multipart/form-data; boundary=\"a b\""
            };
            let _ = parse(ct, &body);
            let _ = parse(&format!("multipart/form-data; boundary={body}"), &body);
        }
    }

    #[test]
    fn st1461_filename_sao_va_obs_fold() {
        let body = "--x\r\nContent-Disposition: form-data; name=\"a\";\r\n filename*=UTF-8''%E2%9C%93%20caf%C3%A9.txt\r\n\r\nnoi dung\r\n--x--";
        let parts = parse("multipart/form-data; boundary=x", body).unwrap();
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].filename, "✓ café.txt");
        assert_eq!(parts[0].body, "noi dung");

        // filename* thắng filename khi có cả hai; charset không phân biệt hoa thường, lang bỏ qua.
        let body2 = "--x\r\nContent-Disposition: form-data; name=\"a\"; filename=\"cu.txt\"; filename*=utf-8'vi'ten%20m%E1%BB%9Bi.txt\r\n\r\n1\r\n--x--";
        let p2 = parse("multipart/form-data; boundary=x", body2).unwrap();
        assert_eq!(p2[0].filename, "ten mới.txt");

        // obs-fold: nối dòng SP/HTAB bằng một khoảng trắng; gấp giữa header vẫn parse được.
        let body3 = "--x\r\nContent-Disposition: form-data;\r\n\tname=\"a\";\r\n filename=\"b.txt\"\r\nX-A: 1\r\n 2\r\n\r\n2\r\n--x--";
        let p3 = parse("multipart/form-data; boundary=x", body3).unwrap();
        assert_eq!(p3[0].name, "a");
        assert_eq!(p3[0].filename, "b.txt");

        // Lỗi filename*: charset lạ, percent cụt/sai, ký tự ngoài attr-char, UTF-8 hỏng, CRLF mã hoá.
        for sao in [
            "ISO-8859-1''caf%E9.txt",
            "UTF-8''abc%",
            "UTF-8''abc%2G",
            "UTF-8''a*b",
            "UTF-8''%FF",
            "UTF-8''a%0Ab",
        ] {
            let b = format!(
                "--x\r\nContent-Disposition: form-data; name=\"a\"; filename*={sao}\r\n\r\n1\r\n--x--"
            );
            let e = parse("multipart/form-data; boundary=x", &b).expect_err(sao);
            assert!(e.contains("filename*"), "{sao}: {e}");
        }
        // obs-fold khi chưa có header nào ⇒ Err.
        let b4 =
            "--x\r\n continuation\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n--x--";
        let e4 = parse("multipart/form-data; boundary=x", b4).expect_err("fold đầu");
        assert!(e4.contains("gấp dòng"), "{e4}");
    }

    #[test]
    fn st1468_tu_choi_ky_tu_dieu_khien_trong_header_nhung_than_duoc_phep() {
        for hdr in [
            "X-A: a\0b",
            "X-A: a\rb",
            "X-A: a\nb",
            "X-A: a\u{7f}b",
            "X-A: a\u{1}b",
        ] {
            let body = format!(
                "--x\r\nContent-Disposition: form-data; name=\"a\"\r\n{hdr}\r\n\r\n1\r\n--x--"
            );
            let e = parse("multipart/form-data; boundary=x", &body).expect_err(hdr);
            assert!(e.contains("ký tự điều khiển"), "{hdr:?}: {e}");
        }
        // NUL/DEL/CTL trong giá trị header không kèm CR/LF ⇒ đúng lỗi điều khiển.
        for c in ["\0", "\u{7f}", "\u{1}"] {
            let body = format!(
                "--x\r\nContent-Disposition: form-data; name=\"a\"\r\nX-A: a{c}b\r\n\r\n1\r\n--x--"
            );
            let e = parse("multipart/form-data; boundary=x", &body).expect_err(c);
            assert!(e.contains("ký tự điều khiển"), "{c:?}: {e}");
        }
        // Thân phần UTF-8 vẫn giữ nguyên NUL/CTL (không bị siết oan).
        let body =
            "--x\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\na\0b\u{7f}\u{1}c\r\n--x--";
        let parts = parse("multipart/form-data; boundary=x", body).unwrap();
        assert_eq!(parts[0].body, "a\0b\u{7f}\u{1}c");
    }

    #[test]
    fn loi_content_type_va_khung() {
        for (ct, body, want) in [
            ("text/plain", "", "multipart/form-data"),
            ("multipart/form-data", "--x--", "boundary"),
            ("multipart/form-data; boundary=", "--x--", "giá trị"),
            ("multipart/form-data; boundary=\"a \"", "--a --", "kết thúc"),
            (
                "multipart/form-data; boundary=x; boundary=y",
                "--x--",
                "trùng",
            ),
            (
                "multipart/form-data; boundary=x",
                "--x\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1",
                "boundary",
            ),
            (
                "multipart/form-data; boundary=x",
                "--x\r\nContent-Disposition: form-data\r\n\r\n1\r\n--x--",
                "name",
            ),
            (
                "multipart/form-data; boundary=x",
                "--x\r\nContent-Disposition: inline; name=\"a\"\r\n\r\n1\r\n--x--",
                "form-data",
            ),
            (
                "multipart/form-data; boundary=x",
                "--x\r\nX: y\r\n\r\n1\r\n--x--",
                "Content-Disposition",
            ),
            (
                "multipart/form-data; boundary=x",
                "--x\r\n: y\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n--x--",
                "không hợp lệ",
            ),
            (
                "multipart/form-data; boundary=x",
                "--x\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n",
                "boundary",
            ),
        ] {
            let e = parse(ct, body).expect_err(ct);
            assert!(
                e.contains(want),
                "ct={ct} body={body:?}: `{e}` không chứa `{want}`"
            );
        }
    }
}
