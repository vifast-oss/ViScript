// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1449 (0.16-2/VD-1043)** — `http.parse_multipart(content_type, body)`.
//!
//! Parser `multipart/form-data` thuần byte (không host, không mạng, không panic):
//! - `content_type` phải là `multipart/form-data` (không phân biệt hoa/thường) kèm tham số
//!   `boundary` không rỗng (1..=70 byte, bộ ký tự RFC 2046, không kết thúc bằng khoảng trắng).
//! - Trả `Ok(list[map[str, str]])`; mỗi phần có đủ 4 khoá `name`, `filename` (rỗng nếu không có),
//!   `content_type` (giá trị header `Content-Type` đã trim, rỗng nếu không có), `body` (UTF-8).
//! - Bỏ qua preamble trước boundary đầu và epilogue sau boundary đóng; `name`/`filename` hỗ trợ
//!   chuỗi trích dẫn có `\"`/`\\`; không hỗ trợ `filename*`, gấp dòng header (obs-fold), phần nhị
//!   phân không phải UTF-8 — các ca đó trả `Err(Error)` dữ liệu (không trap).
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
        if line.starts_with(' ') || line.starts_with('\t') {
            return Err("header phần multipart gấp dòng chưa hỗ trợ".to_string());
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

fn parse_phan(raw: &[u8]) -> Result<Phan, String> {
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
    let filename = tham_so(&params, "filename").unwrap_or("").to_string();
    let content_type = headers
        .iter()
        .find(|(k, _)| k == "content-type")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    let body = String::from_utf8(body_bytes.to_vec())
        .map_err(|_| "nội dung phần multipart không phải UTF-8".to_string())?;
    Ok(Phan {
        name,
        filename,
        content_type,
        body,
    })
}

/// Parse `content_type` + `body` thành danh sách phần (không host, tất định).
pub(crate) fn parse(content_type: &str, body: &str) -> Result<Vec<Phan>, String> {
    if body.len() > vis_core::limits::HTTP_MAX_BODY_BYTES {
        return Err("thân multipart vượt 8 MiB".to_string());
    }
    let moc = boundary_tu_content_type(content_type)?;
    let b = body.as_bytes();
    let Some((_, dong_dau, sau_dau)) = tim_boundary(b, &moc, 0, true)? else {
        return Err("thân multipart không chứa boundary".to_string());
    };
    if dong_dau {
        return Ok(Vec::new());
    }
    let mut parts: Vec<Phan> = Vec::new();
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

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let _ = host;
    let name = id.as_str();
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
