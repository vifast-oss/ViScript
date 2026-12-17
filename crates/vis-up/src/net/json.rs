// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — parser JSON tối giản của visup tách cơ cấu từ `net.rs`.
// ---- minimal JSON parser ----
#[derive(Debug, Clone, PartialEq)]
pub enum JVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JVal>),
    Obj(std::collections::BTreeMap<String, JVal>),
}
impl JVal {
    pub fn as_str(&self) -> Option<&str> {
        if let JVal::Str(s) = self {
            Some(s)
        } else {
            None
        }
    }
    pub fn as_obj(&self) -> Option<&std::collections::BTreeMap<String, JVal>> {
        if let JVal::Obj(m) = self {
            Some(m)
        } else {
            None
        }
    }
    pub fn as_u64(&self) -> Option<u64> {
        if let JVal::Num(n) = self {
            if *n >= 0.0 {
                Some(*n as u64)
            } else {
                None
            }
        } else {
            None
        }
    }
}

const JSON_MAX_DEPTH: usize = 64;

struct Jp<'a> {
    b: &'a [u8],
    i: usize,
    depth: usize,
}
impl<'a> Jp<'a> {
    fn skip_ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.b.get(self.i).copied()
    }
    fn parse_val(&mut self) -> Result<JVal, String> {
        self.skip_ws();
        match self.peek().ok_or_else(|| "visup: JSON rỗng".to_string())? {
            b'"' => Ok(JVal::Str(self.parse_str()?)),
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b't' => {
                self.expect(b"true")?;
                Ok(JVal::Bool(true))
            }
            b'f' => {
                self.expect(b"false")?;
                Ok(JVal::Bool(false))
            }
            b'n' => {
                self.expect(b"null")?;
                Ok(JVal::Null)
            }
            b'-' | b'0'..=b'9' => self.parse_num(),
            c => Err(format!("visup: JSON ký tự không hợp lệ `{}`", c as char)),
        }
    }
    fn expect(&mut self, s: &[u8]) -> Result<(), String> {
        self.skip_ws();
        if self.b.get(self.i..self.i + s.len()) == Some(s) {
            self.i += s.len();
            Ok(())
        } else {
            Err("visup: JSON token không hợp lệ".to_string())
        }
    }
    fn parse_str(&mut self) -> Result<String, String> {
        self.expect(b"\"")?;
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self
                        .b
                        .get(self.i)
                        .ok_or_else(|| "visup: JSON string bị cắt".to_string())?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            if self.i + 4 > self.b.len() {
                                return Err("visup: JSON \\u không hợp lệ".to_string());
                            }
                            let hex =
                                std::str::from_utf8(&self.b[self.i..self.i + 4]).unwrap_or("");
                            let cp = vis_core::parse::so::parse_hex_u16(hex)
                                .ok_or_else(|| "visup: JSON \\u không hợp lệ".to_string())?;
                            self.i += 4;
                            if (0xD800..=0xDBFF).contains(&cp) {
                                // ST-890: bắt buộc cặp surrogate thấp hợp lệ, không panic/trừ tràn.
                                if self.b.get(self.i..self.i + 2) != Some(b"\\u") {
                                    return Err("visup: JSON surrogate không có cặp".to_string());
                                }
                                self.i += 2;
                                if self.i + 4 > self.b.len() {
                                    return Err("visup: JSON surrogate không hợp lệ".to_string());
                                }
                                let hex2 =
                                    std::str::from_utf8(&self.b[self.i..self.i + 4]).unwrap_or("");
                                let lo = vis_core::parse::so::parse_hex_u16(hex2)
                                    .ok_or_else(|| "visup: JSON surrogate".to_string())?;
                                if !(0xDC00..=0xDFFF).contains(&lo) {
                                    return Err("visup: JSON surrogate không hợp lệ".to_string());
                                }
                                self.i += 4;
                                let cp =
                                    0x10000 + (((cp as u32 - 0xD800) << 10) | (lo as u32 - 0xDC00));
                                out.push(
                                    char::from_u32(cp)
                                        .ok_or_else(|| "visup: JSON surrogate".to_string())?,
                                );
                            } else if (0xDC00..=0xDFFF).contains(&cp) {
                                return Err("visup: JSON surrogate lẻ".to_string());
                            } else if let Some(ch) = char::from_u32(cp as u32) {
                                out.push(ch);
                            } else {
                                return Err("visup: JSON \\u ngoài miền".to_string());
                            }
                        }
                        _ => return Err("visup: JSON escape không hợp lệ".to_string()),
                    }
                }
                _ => {
                    // utf-8 byte
                    if c < 0x80 {
                        if c < 0x20 {
                            return Err("visup: JSON string chứa ký tự điều khiển".to_string());
                        }
                        out.push(c as char);
                    } else {
                        // decode utf8 sequence
                        let w = if c & 0xE0 == 0xC0 {
                            2
                        } else if c & 0xF0 == 0xE0 {
                            3
                        } else if c & 0xF8 == 0xF0 {
                            4
                        } else {
                            1
                        };
                        let end = (self.i - 1 + w).min(self.b.len());
                        let s = std::str::from_utf8(&self.b[self.i - 1..end])
                            .map_err(|_| "visup: JSON UTF-8 lỗi".to_string())?;
                        for ch in s.chars() {
                            out.push(ch);
                        }
                        self.i = end;
                    }
                }
            }
        }
        Err("visup: JSON string chưa đóng".to_string())
    }
    fn vao_sau(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > JSON_MAX_DEPTH {
            return Err(format!(
                "visup: JSON lồng quá sâu (tối đa {JSON_MAX_DEPTH})"
            ));
        }
        Ok(())
    }
    fn ra_ngoai(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }
    fn parse_obj(&mut self) -> Result<JVal, String> {
        self.vao_sau()?;
        self.expect(b"{")?;
        let mut m = std::collections::BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            self.ra_ngoai();
            return Ok(JVal::Obj(m));
        }
        loop {
            let k = self.parse_str()?;
            self.skip_ws();
            self.expect(b":")?;
            let v = self.parse_val()?;
            if m.contains_key(&k) {
                self.ra_ngoai();
                return Err(format!("visup: JSON object trùng khoá `{k}`"));
            }
            m.insert(k, v);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b'}') => {
                    self.i += 1;
                    break;
                }
                _ => {
                    self.ra_ngoai();
                    return Err("visup: JSON object lỗi cú pháp".to_string());
                }
            }
        }
        self.ra_ngoai();
        Ok(JVal::Obj(m))
    }
    fn parse_arr(&mut self) -> Result<JVal, String> {
        self.vao_sau()?;
        self.expect(b"[")?;
        let mut a = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            self.ra_ngoai();
            return Ok(JVal::Arr(a));
        }
        loop {
            a.push(self.parse_val()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b']') => {
                    self.i += 1;
                    break;
                }
                _ => {
                    self.ra_ngoai();
                    return Err("visup: JSON array lỗi cú pháp".to_string());
                }
            }
        }
        self.ra_ngoai();
        Ok(JVal::Arr(a))
    }
    fn parse_num(&mut self) -> Result<JVal, String> {
        self.skip_ws();
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        // **ST-1104** (RFC 8259): phần nguyên `0 | [1-9][0-9]*`, không leading zero.
        if self.i >= self.b.len() || !self.b[self.i].is_ascii_digit() {
            return Err("visup: JSON number lỗi".to_string());
        }
        if self.b[self.i] == b'0' {
            self.i += 1;
            if self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                return Err("visup: JSON number lỗi".to_string());
            }
        } else {
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                self.i += 1;
            }
        }
        if self.i < self.b.len() && self.b[self.i] == b'.' {
            self.i += 1;
            let dau = self.i;
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                self.i += 1;
            }
            if self.i == dau {
                return Err("visup: JSON number lỗi".to_string());
            }
        }
        if self.i < self.b.len() && (self.b[self.i] == b'e' || self.b[self.i] == b'E') {
            self.i += 1;
            if self.i < self.b.len() && (self.b[self.i] == b'+' || self.b[self.i] == b'-') {
                self.i += 1;
            }
            let dau = self.i;
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                self.i += 1;
            }
            if self.i == dau {
                return Err("visup: JSON number lỗi".to_string());
            }
        }
        let s = std::str::from_utf8(&self.b[start..self.i])
            .map_err(|_| "visup: JSON number lỗi".to_string())?;
        let n: f64 = s
            .parse()
            .map_err(|_| "visup: JSON number lỗi".to_string())?;
        if !n.is_finite() {
            return Err("visup: JSON number vượt miền".to_string());
        }
        Ok(JVal::Num(n))
    }
}

pub fn parse_json(s: &str) -> Result<JVal, String> {
    let mut p = Jp {
        b: s.as_bytes(),
        i: 0,
        depth: 0,
    };
    let v = p.parse_val()?;
    p.skip_ws();
    if p.i != p.b.len() {
        return Err("visup: JSON thừa dữ liệu sau giá trị".to_string());
    }
    Ok(v)
}
