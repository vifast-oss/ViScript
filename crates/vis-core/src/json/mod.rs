// SPDX-License-Identifier: MIT OR Apache-2.0
//! **`json.decode`** (ST-33) — parse JSON thành [`Value`] của VS0, **không** panic.
//!
//! Ánh xạ (VD-64 (2)):
//! - object ⇒ `map[str, Any]` giữ **thứ tự xuất hiện**; trùng khoá ⇒ **giá trị cuối**, vị trí **đầu**
//! - array ⇒ `list[Any]`; number: **có** `.`/`e`/`E` ⇒ `float`, còn lại ⇒ `int` (tràn `i64` ⇒ lỗi)
//! - string (giải escape **đủ**: `\" \\ \/ \b \f \n \r \t \uXXXX`, **surrogate pair** ghép thành một
//!   scalar `\u{…}`; nửa cặp ⇒ lỗi); `true`/`false`; `null` ⇒ `None` (`Option` kiểu `{error}`)
//!
//! Lỗi ⇒ `Err("JSON không hợp lệ ở byte N: …")`, `N` là **byte** trong chuỗi gốc (không phải char).

use std::rc::Rc;

use crate::value::{EnumArgs, Name, Value, VisMap};

pub mod derive;
pub mod encode;
pub mod esc;
pub mod patch;
pub use esc::esc;

/// Độ sâu tối đa — chặn đệ quy phá ngăn xếp (`[[[[…`).
use crate::limits::JSON_MAX_DEPTH as MAX_DEPTH;

/// Parse `s` thành [`Value`]; lỗi cú pháp ⇒ `Err` **có byte offset** (không panic).
pub fn decode(s: &str) -> Result<Value, String> {
    let mut p = P::new(s);
    p.khoang_trang();
    let v = p.gia_tri(0)?;
    p.khoang_trang();
    if p.i != p.b.len() {
        return Err(p.loi("còn ký tự thừa sau giá trị"));
    }
    Ok(v)
}

/// Tên enum `Json`/biến thể dựng một lần cho cả cây khi parse strict trực tiếp.
#[derive(Clone)]
struct TenJson {
    json: Name,
    num: Name,
    bool_: Name,
    str_: Name,
    arr: Name,
    obj: Name,
    null: Name,
}

impl TenJson {
    fn new() -> Self {
        Self {
            json: Name::new("Json"),
            num: Name::new("Num"),
            bool_: Name::new("Bool"),
            str_: Name::new("Str"),
            arr: Name::new("Arr"),
            obj: Name::new("Obj"),
            null: Name::new("Null"),
        }
    }
}

thread_local! {
    /// **ST-1299**: nội bộ hoá 7 `Name` của cây `Json` một lần/thread; mỗi lượt decode chỉ
    /// clone `Rc` thay vì tra `NAME_CACHE`/`ENUM_NAMES` 7 lần.
    static TEN_JSON: TenJson = TenJson::new();
}

#[derive(Clone, Copy)]
enum NutJson {
    Num,
    Bool,
    Str,
    Arr,
    Obj,
    Null,
}

struct P<'a> {
    s: &'a str,
    b: &'a [u8],
    i: usize,
    ten: Option<TenJson>,
}

impl<'a> P<'a> {
    fn new(s: &'a str) -> Self {
        P {
            s,
            b: s.as_bytes(),
            i: 0,
            ten: None,
        }
    }

    fn new_boc(s: &'a str) -> Self {
        P {
            s,
            b: s.as_bytes(),
            i: 0,
            ten: Some(TEN_JSON.with(|t| t.clone())),
        }
    }

    fn dong(&self, nut: NutJson, args: EnumArgs) -> Value {
        let ten = self.ten.as_ref().expect("chỉ gọi ở chế độ strict-boc");
        let bien = match nut {
            NutJson::Num => &ten.num,
            NutJson::Bool => &ten.bool_,
            NutJson::Str => &ten.str_,
            NutJson::Arr => &ten.arr,
            NutJson::Obj => &ten.obj,
            NutJson::Null => &ten.null,
        };
        Value::enum_tu(ten.json.clone(), bien.clone(), args)
    }

    fn loi(&self, msg: &str) -> String {
        format!("JSON không hợp lệ ở byte {}: {msg}", self.i)
    }

    fn khoang_trang(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn gia_tri(&mut self, depth: usize) -> Result<Value, String> {
        if depth > MAX_DEPTH {
            return Err(self.loi("lồng quá sâu"));
        }
        let Some(&c) = self.b.get(self.i) else {
            return Err(self.loi("hết chuỗi khi đang chờ giá trị"));
        };
        match c {
            b'{' => self.doi_tuong(depth),
            b'[' => self.mang(depth),
            b'"' => {
                let s = self.chuoi()?;
                if self.ten.is_some() {
                    Ok(self.dong(NutJson::Str, EnumArgs::One(Value::Str(s))))
                } else {
                    Ok(Value::Str(s))
                }
            }
            b't' => {
                self.hang("true")?;
                if self.ten.is_some() {
                    Ok(self.dong(NutJson::Bool, EnumArgs::One(Value::Bool(true))))
                } else {
                    Ok(Value::Bool(true))
                }
            }
            b'f' => {
                self.hang("false")?;
                if self.ten.is_some() {
                    Ok(self.dong(NutJson::Bool, EnumArgs::One(Value::Bool(false))))
                } else {
                    Ok(Value::Bool(false))
                }
            }
            b'n' => {
                self.hang("null")?;
                if self.ten.is_some() {
                    Ok(self.dong(NutJson::Null, EnumArgs::Zero))
                } else {
                    Ok(Value::none())
                }
            }
            b'-' | b'0'..=b'9' => self.so(),
            _ => Err(self.loi("ký tự không mở đầu giá trị JSON hợp lệ")),
        }
    }

    fn hang(&mut self, tu: &str) -> Result<(), String> {
        if self.b[self.i..].starts_with(tu.as_bytes()) {
            self.i += tu.len();
            Ok(())
        } else {
            Err(self.loi("literal không hợp lệ (chờ `true`/`false`/`null`)"))
        }
    }

    fn doi_tuong(&mut self, depth: usize) -> Result<Value, String> {
        // **ST-315b review F4**: gộp **trực tiếp** vào `VisMap` khi gặp từng cặp — last-wins,
        // giữ vị trí chèn đầu — nên đỉnh bộ nhớ là O(số khoá unique), không O(số cặp) kể cả
        // object đối kháng lặp một khoá 100k lần.
        self.i += 1; // `{`
        let mut m = VisMap::new();
        self.khoang_trang();
        if self.b.get(self.i) == Some(&b'}') {
            self.i += 1;
            let v = Value::map(Vec::new());
            return Ok(if self.ten.is_some() {
                self.dong(NutJson::Obj, EnumArgs::One(v))
            } else {
                v
            });
        }
        loop {
            self.khoang_trang();
            if self.b.get(self.i) != Some(&b'"') {
                return Err(self.loi("khoá object phải là chuỗi"));
            }
            let k = self.chuoi()?;
            self.khoang_trang();
            if self.b.get(self.i) != Some(&b':') {
                return Err(self.loi("thiếu `:` sau khoá object"));
            }
            self.i += 1;
            self.khoang_trang();
            let v = self.gia_tri(depth + 1)?;
            m.insert_str(k, v);
            self.khoang_trang();
            match self.b.get(self.i) {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b'}') => {
                    self.i += 1;
                    let v = Value::map_tu(m);
                    return Ok(if self.ten.is_some() {
                        self.dong(NutJson::Obj, EnumArgs::One(v))
                    } else {
                        v
                    });
                }
                _ => return Err(self.loi("thiếu `,` hoặc `}` trong object")),
            }
        }
    }

    fn mang(&mut self, depth: usize) -> Result<Value, String> {
        self.i += 1; // `[`
        let mut xs: Vec<Value> = Vec::new();
        self.khoang_trang();
        if self.b.get(self.i) == Some(&b']') {
            self.i += 1;
            let v = Value::list(xs);
            return Ok(if self.ten.is_some() {
                self.dong(NutJson::Arr, EnumArgs::One(v))
            } else {
                v
            });
        }
        loop {
            self.khoang_trang();
            xs.push(self.gia_tri(depth + 1)?);
            self.khoang_trang();
            match self.b.get(self.i) {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b']') => {
                    self.i += 1;
                    let v = Value::list(xs);
                    return Ok(if self.ten.is_some() {
                        self.dong(NutJson::Arr, EnumArgs::One(v))
                    } else {
                        v
                    });
                }
                _ => return Err(self.loi("thiếu `,` hoặc `]` trong array")),
            }
        }
    }

    fn chuoi(&mut self) -> Result<String, String> {
        self.i += 1; // `"`
                     // **ST-420a (VD-503)**: quét byte tới `"`/`\`/ký tự điều khiển rồi chép **một lát**
                     // (UTF-8 hợp lệ theo vùng) — bỏ vòng `chars().next()` + `push` từng scalar.
        let bd = self.i;
        loop {
            let Some(&c) = self.b.get(self.i) else {
                return Err(self.loi("hết chuỗi khi đang đọc string"));
            };
            match c {
                b'"' => {
                    let s = self.s[bd..self.i].to_string();
                    self.i += 1;
                    return Ok(s);
                }
                b'\\' => {
                    // Có escape: chép lát sạch trước rồi xử lý phần còn lại từng bước.
                    let mut out = String::with_capacity((self.i - bd) + 8);
                    out.push_str(&self.s[bd..self.i]);
                    self.escape(&mut out)?;
                    return self.chuoi_tiep(out);
                }
                0x00..=0x1f => return Err(self.loi("ký tự điều khiển thô trong string")),
                _ => self.i += 1,
            }
        }
    }

    /// Phần đuôi của [`Self::chuoi`] sau khi đã gặp ít nhất một escape: tiếp tục quét byte và
    /// chép lát sạch giữa các escape.
    fn chuoi_tiep(&mut self, mut out: String) -> Result<String, String> {
        let mut bd = self.i;
        loop {
            let Some(&c) = self.b.get(self.i) else {
                return Err(self.loi("hết chuỗi khi đang đọc string"));
            };
            match c {
                b'"' => {
                    out.push_str(&self.s[bd..self.i]);
                    self.i += 1;
                    return Ok(out);
                }
                b'\\' => {
                    out.push_str(&self.s[bd..self.i]);
                    self.escape(&mut out)?;
                    bd = self.i;
                }
                0x00..=0x1f => return Err(self.loi("ký tự điều khiển thô trong string")),
                _ => self.i += 1,
            }
        }
    }

    fn escape(&mut self, out: &mut String) -> Result<(), String> {
        self.i += 1; // `\`
        let Some(&c) = self.b.get(self.i) else {
            return Err(self.loi("hết chuỗi sau `\\`"));
        };
        self.i += 1;
        match c {
            b'"' => out.push('"'),
            b'\\' => out.push('\\'),
            b'/' => out.push('/'),
            b'b' => out.push('\u{8}'),
            b'f' => out.push('\u{c}'),
            b'n' => out.push('\n'),
            b'r' => out.push('\r'),
            b't' => out.push('\t'),
            b'u' => {
                let h = self.hex4()?;
                let cp = if (0xD800..=0xDBFF).contains(&h) {
                    // Nửa CAO của surrogate pair ⇒ **bắt buộc** `\uDC00..\uDFFF` theo sau.
                    if self.b.get(self.i) == Some(&b'\\') && self.b.get(self.i + 1) == Some(&b'u') {
                        self.i += 2;
                        let lo = self.hex4()?;
                        if !(0xDC00..=0xDFFF).contains(&lo) {
                            return Err(self.loi("surrogate thấp không hợp lệ"));
                        }
                        0x1_0000 + ((h - 0xD800) as u32) * 0x400 + (lo - 0xDC00) as u32
                    } else {
                        return Err(self.loi("surrogate cao đơn (thiếu nửa thấp)"));
                    }
                } else if (0xDC00..=0xDFFF).contains(&h) {
                    return Err(self.loi("surrogate thấp đơn (thiếu nửa cao)"));
                } else {
                    h as u32
                };
                let ch = char::from_u32(cp).ok_or_else(|| self.loi("mã Unicode không hợp lệ"))?;
                out.push(ch);
            }
            _ => return Err(self.loi("escape không hợp lệ")),
        }
        Ok(())
    }

    fn hex4(&mut self) -> Result<u16, String> {
        if self.i + 4 > self.b.len() {
            return Err(self.loi("`\\u` thiếu 4 chữ số hex"));
        }
        let mut v: u16 = 0;
        for k in 0..4 {
            let d = self.b[self.i + k];
            let n = match d {
                b'0'..=b'9' => d - b'0',
                b'a'..=b'f' => d - b'a' + 10,
                b'A'..=b'F' => d - b'A' + 10,
                _ => return Err(self.loi("`\\u` có ký tự không phải hex")),
            };
            v = v * 16 + n as u16;
        }
        self.i += 4;
        Ok(v)
    }

    fn so(&mut self) -> Result<Value, String> {
        let dau = self.i;
        if self.b.get(self.i) == Some(&b'-') {
            self.i += 1;
        }
        let bd = self.i;
        while matches!(self.b.get(self.i), Some(b'0'..=b'9')) {
            self.i += 1;
        }
        if self.i == bd {
            return Err(self.loi("số thiếu chữ số"));
        }
        let mut la_float = false;
        if self.b.get(self.i) == Some(&b'.') {
            la_float = true;
            self.i += 1;
            let fd = self.i;
            while matches!(self.b.get(self.i), Some(b'0'..=b'9')) {
                self.i += 1;
            }
            if self.i == fd {
                return Err(self.loi("phần thập phân thiếu chữ số"));
            }
        }
        if matches!(self.b.get(self.i), Some(b'e') | Some(b'E')) {
            la_float = true;
            self.i += 1;
            if matches!(self.b.get(self.i), Some(b'+') | Some(b'-')) {
                self.i += 1;
            }
            let ed = self.i;
            while matches!(self.b.get(self.i), Some(b'0'..=b'9')) {
                self.i += 1;
            }
            if self.i == ed {
                return Err(self.loi("phần mũ thiếu chữ số"));
            }
        }
        let tok = &self.s[dau..self.i];
        // Lỗi số ⇒ báo ở **byte bắt đầu token** (không phải cuối token).
        let bat_dau = dau;
        if la_float {
            let f: f64 = tok
                .parse()
                .map_err(|_| format!("JSON không hợp lệ ở byte {bat_dau}: số thực không hợp lệ"))?;
            if !f.is_finite() {
                return Err(format!(
                    "JSON không hợp lệ ở byte {bat_dau}: số thực tràn (không hữu hạn)"
                ));
            }
            let v = Value::Float(f);
            Ok(if self.ten.is_some() {
                self.dong(NutJson::Num, EnumArgs::One(v))
            } else {
                v
            })
        } else {
            // **ST-884**: cộng chữ số thủ công (bỏ `str::parse::<i64>()`), giữ nguyên biên
            // `i64::MIN` và thông điệp tràn i64.
            let bytes = tok.as_bytes();
            let (am, digits) = match bytes.first() {
                Some(b'-') => (true, &bytes[1..]),
                _ => (false, bytes),
            };
            let mut acc: u64 = 0;
            for &d in digits {
                acc = acc
                    .checked_mul(10)
                    .and_then(|v| v.checked_add((d - b'0') as u64))
                    .ok_or_else(|| {
                        format!("JSON không hợp lệ ở byte {bat_dau}: số nguyên tràn i64")
                    })?;
            }
            let gioi_han: u64 = if am {
                9_223_372_036_854_775_808
            } else {
                9_223_372_036_854_775_807
            };
            if acc > gioi_han {
                return Err(format!(
                    "JSON không hợp lệ ở byte {bat_dau}: số nguyên tràn i64"
                ));
            }
            let n = if am {
                if acc == gioi_han {
                    i64::MIN
                } else {
                    -(acc as i64)
                }
            } else {
                acc as i64
            };
            let v = Value::Int(n);
            Ok(if self.ten.is_some() {
                self.dong(NutJson::Num, EnumArgs::One(v))
            } else {
                v
            })
        }
    }
}

/// **VD-222 (điểm 4)** — bọc kết quả parse JSON vào cây enum `Json` thật
/// (`Null`/`Bool`/`Num`/`Str`/`Arr`/`Obj`). Đầu vào là giá trị **cây cũ** (`Value::Int`,
/// `Value::Map`, `Value::List`, `Value::none()`…) như `decode` sinh ra.
pub fn boc(v: Value) -> Value {
    // **ST-858**: dựng 5 `Name` một lần cho cả cây — trước đây `Name::new("Json")` +
    // `Name::new(variant)` chạy 2 lần/node (TLS + RefCell + so nội dung), ~32k/lượt decode.
    struct TenBoc {
        json: Name,
        num: Name,
        bool_: Name,
        str_: Name,
        arr: Name,
        obj: Name,
        null: Name,
    }
    let ten = TenBoc {
        json: Name::new("Json"),
        num: Name::new("Num"),
        bool_: Name::new("Bool"),
        str_: Name::new("Str"),
        arr: Name::new("Arr"),
        obj: Name::new("Obj"),
        null: Name::new("Null"),
    };
    fn node(ten: &TenBoc, variant: &Name, args: EnumArgs) -> Value {
        Value::enum_tu(ten.json.clone(), variant.clone(), args)
    }
    fn boc_vao(v: Value, ten: &TenBoc) -> Value {
        match v {
            Value::Int(n) => node(ten, &ten.num, EnumArgs::One(Value::Int(n))),
            Value::Float(f) => node(ten, &ten.num, EnumArgs::One(Value::Float(f))),
            Value::Bool(b) => node(ten, &ten.bool_, EnumArgs::One(Value::Bool(b))),
            Value::Str(s) => node(ten, &ten.str_, EnumArgs::One(Value::Str(s))),
            Value::List(mut xs) => {
                // **Sóng 115**: `Rc::make_mut` giữ nguyên `Rc` khi unique, chỉ clone khi chia sẻ.
                for x in Rc::make_mut(&mut xs).iter_mut() {
                    let old = std::mem::replace(x, Value::Unit);
                    *x = boc_vao(old, ten);
                }
                node(ten, &ten.arr, EnumArgs::One(Value::List(xs)))
            }
            Value::Set(xs) => {
                let items = Rc::try_unwrap(xs)
                    .map(crate::value::VisSet::into_items)
                    .unwrap_or_else(|r| r.as_slice().to_vec());
                node(
                    ten,
                    &ten.arr,
                    EnumArgs::One(Value::list(
                        items.into_iter().map(|x| boc_vao(x, ten)).collect(),
                    )),
                )
            }
            Value::Map(mut kv) => {
                // **Sóng 115**: giữ nguyên `Rc`/chỉ mục khi unique; CoW chỉ khi chia sẻ.
                Rc::make_mut(&mut kv).map_values_mut(|x| boc_vao(x, ten));
                node(ten, &ten.obj, EnumArgs::One(Value::Map(kv)))
            }
            // `null` (cây cũ dùng `Option.None`) ⇒ biến thể `Null`.
            Value::Enum(e) if e.enum_name == "Option" && e.variant == "None" => {
                node(ten, &ten.null, EnumArgs::Zero)
            }
            other => other,
        }
    }
    boc_vao(v, &ten)
}

/// **ST-238 / VD-242 (nợ #169)**: `true` nếu cây giá trị chứa số `Float`/`Percent` không hữu hạn.
/// Đi cấu trúc `Value` thuần, không gọi mã người dùng.
pub fn co_so_phi_huu_han(v: &Value) -> bool {
    match v {
        Value::Float(f) | Value::Percent(f) => !f.is_finite(),
        Value::List(xs) => xs.iter().any(co_so_phi_huu_han),
        Value::Set(xs) => xs.iter().any(co_so_phi_huu_han),
        Value::Map(kv) => kv
            .iter()
            .any(|(k, val)| co_so_phi_huu_han(k) || co_so_phi_huu_han(val)),
        Value::Record(r) => r.fields.iter().any(|(_, x)| co_so_phi_huu_han(x)),
        Value::Enum(e) => e.args.iter().any(co_so_phi_huu_han),
        _ => false,
    }
}

/// **ST-240 / VD-242 §3.5 (nợ #175)**: JSON cấm số có số `0` đầu (`01`, `-01`, `00`). Tầng
/// `crate::json::decode` dùng `str::parse::<i64>()` nên vẫn nhận các token đó; chặn ở **cửa
/// `std.json.decode`** (không đụng tầng parse dùng chung với LSP/CLI). Quét theo token số, bỏ qua
/// nội dung chuỗi (kể cả escape) để không đụng `"01"` hợp lệ. Trả byte offset của token sai.
pub fn zero_dau(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        match b[i] {
            b'"' => {
                // **ST-1299**: bỏ cờ trạng thái chuỗi/escape khỏi mọi byte ngoài chuỗi — quét
                // trọn chuỗi trong vòng lặp riêng, nhảy 2 byte qua `\x` để giữ nguyên luật.
                i += 1;
                while i < b.len() {
                    match b[i] {
                        b'\\' => i += 2,
                        b'"' => {
                            i += 1;
                            break;
                        }
                        _ => i += 1,
                    }
                }
            }
            b'-' | b'0'..=b'9' => {
                let bat_dau = i;
                if b[i] == b'-' {
                    i += 1;
                }
                // `0` theo sau bởi chữ số ⇒ phần nguyên có số 0 đầu (JSON không hợp lệ).
                if b.get(i) == Some(&b'0') && i + 1 < b.len() && b[i + 1].is_ascii_digit() {
                    return Some(bat_dau);
                }
                // Tiêu thụ **toàn bộ** token số — `100` (hai số 0 cuối) phải hợp lệ.
                while i < b.len() && matches!(b[i], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
                {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    None
}

/// **ST-240 / VD-242 §3.5 (nợ #173)**: giữ dấu float trong JSON. `format!("{}", 1.0_f64)` cho
/// `"1"`, decoder sẽ đọc thành `Int`; thêm `.0` khi chuỗi in ra không có dấu thập phân/mũ.
///
/// **VD-258**: `Display` của Rust in số rất nhỏ/lớn thành hàng trăm chữ số (ví dụ `5e-324` →
/// 326 chữ số thập phân); `str::parse::<f64>` (decoder JSON) từ chối một số dạng đó, nên encode
/// xong decode lại **hỏng**. Khi chuỗi quá dài, dùng dạng khoa học `{:e}` (luôn có `e` ⇒ vẫn giữ
/// dấu float và round-trip qua decoder).
pub fn float_json(f: f64) -> String {
    let mut out = String::with_capacity(24);
    float_json_into(f, &mut out);
    out
}

/// **ST-1571 (v0.46.0)** — ghi trực tiếp số thực dạng JSON vào buffer đích, tránh `String` tạm
/// (`format!` cũ). Byte-identical với `float_json`: hữu hạn dùng `Display`, chuỗi > 96 B dùng
/// dạng khoa học `{:e}`, thêm `.0` khi thiếu dấu thập phân/mũ; không hữu hạn ⇒ `null`.
pub fn float_json_into(f: f64, out: &mut String) {
    if !f.is_finite() {
        out.push_str("null");
        return;
    }
    use std::fmt::Write as _;
    let start = out.len();
    let _ = write!(out, "{f}");
    if out.len() - start > 96 {
        out.truncate(start);
        let _ = write!(out, "{f:e}");
        return;
    }
    let can_them = {
        let s = &out[start..];
        !s.contains('.') && !s.contains('e') && !s.contains('E')
    };
    if can_them {
        out.push_str(".0");
    }
}

/// Mã hoá JSON **compact** (hoặc pretty 2 dấu cách) cho giá trị VS0.
///
/// Quy ước: `map` theo **thứ tự chèn**; bản ghi theo thứ tự trường; `None` ⇒ `null`; `Result` ⇒
/// `{"ok":…}`/`{"err":…}`; enum ⇒ `{"variant":…, "value":…}`. Khoá chuỗi được escape.
///
/// **Lưu ý**: `Float` không hữu hạn vẫn in `null` ở hàm thấp-level này (dùng cho LSP/CLI); cửa
/// `std.json.encode` chặn riêng ở trên theo VD-242 Q4b.
pub fn json(v: &Value, pretty: bool, out: &mut String) {
    // **ST-420a (VD-503)**: một bộ mã hoá duy nhất (`encode::json_impl`) cho cả hai cửa;
    // `strict = false` không bao giờ trả lỗi.
    let _ = encode::json_impl(v, pretty, out, false);
}

/// **ST-420a (VD-503)** — mã hoá **nghiêm** một lượt cho `std.json.encode`: NaN/Inf bị phát hiện
/// **ngay khi ghi** (không quét đệ quy trước rồi quét lại lần hai), cấp phát `String` một lần với
/// ước lượng kích thước. Trả lỗi nguyên văn của cửa `std.json.encode` khi gặp số không hữu hạn.
pub fn json_strict(v: &Value, pretty: bool) -> Result<String, &'static str> {
    // **Sóng 115**: 1024 B đủ cho payload 20×3 trường (~560 B) và phần lớn object nhỏ,
    // tránh realloc/copy; vẫn chỉ cấp phát một lần.
    let mut s = String::with_capacity(1024);
    encode::json_impl(v, pretty, &mut s, true)?;
    Ok(s)
}

/// **ST-420a (VD-503)** — `json.decode` một lượt: kiểm số `0` đầu (nợ #175) **trong cùng** bước
/// quét thay vì quét chuỗi hai lần, rồi bọc cây kết quả vào enum `Json`.
pub fn decode_strict_boc(s: &str) -> Result<Value, String> {
    if let Some(off) = zero_dau(s) {
        return Err(format!("JSON không hợp lệ ở byte {off}: số có số 0 đầu"));
    }
    // **ST-884**: parse thẳng ra cây enum `Json` (bỏ lượt `boc` thứ hai trên toàn cây).
    let mut p = P::new_boc(s);
    p.khoang_trang();
    let v = p.gia_tri(0)?;
    p.khoang_trang();
    if p.i != p.b.len() {
        return Err(p.loi("còn ký tự thừa sau giá trị"));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_parse_thang_khop_boc_decode_va_loi_giu_nguyen() {
        for src in [
            r#"{"b":2,"a":[1,true,null]}"#,
            r#"{"n":-9223372036854775808,"m":9223372036854775807,"s":"ế ă","a":[],"o":{},"x":null}"#,
            r#"[1.0,2e3,-0,false,true,null,"a\"b\u00e9"]"#,
        ] {
            let thang = decode_strict_boc(src).unwrap();
            let cu = boc(decode(src).unwrap());
            assert_eq!(
                json_strict(&thang, false).unwrap(),
                json_strict(&cu, false).unwrap(),
                "lệch {src}"
            );
        }
        for (src, msg) in [
            ("01", "số có số 0 đầu"),
            ("-01", "số có số 0 đầu"),
            ("9223372036854775808", "số nguyên tràn i64"),
            ("-9223372036854775809", "số nguyên tràn i64"),
        ] {
            let e = decode_strict_boc(src).unwrap_err();
            assert!(e.contains(msg), "{src}: {e}");
        }
    }

    /// **ST-1299**: `zero_dau` bỏ qua chuỗi (kể cả `\"`/`\\` escape) và báo đúng byte đầu
    /// token số có `0` đầu; ca hợp lệ `"01"`/`100`/`0.5` không báo.
    #[test]
    fn zero_dau_bo_qua_escape_va_giu_offset() {
        assert_eq!(zero_dau(r#""01""#), None);
        assert_eq!(zero_dau(r#""a\"01\"""#), None);
        assert_eq!(zero_dau(r#""a\\""#), None);
        assert_eq!(zero_dau("100"), None);
        assert_eq!(zero_dau("[0,0.5,-0]"), None);
        assert_eq!(zero_dau(r#"{"a":"x\"01","b":01}"#), Some(17));
        assert_eq!(zero_dau(r#"["\"",-01]"#), Some(6));
        assert_eq!(
            decode_strict_boc(r#"{"a":"x\"01","b":01}"#).unwrap_err(),
            "JSON không hợp lệ ở byte 17: số có số 0 đầu"
        );
    }

    /// **ST-1571**: `float_json_into` ghi nối đúng sau tiền tố có sẵn, cắt đúng đoạn dài > 96 B
    /// (dạng khoa học) và byte-identical `float_json` cho các biên.
    #[test]
    fn float_json_into_ghi_noi_va_cat_dung_tien_to() {
        assert_eq!(float_json(1.0), "1.0");
        assert_eq!(float_json(-0.0), "-0.0");
        assert_eq!(float_json(f64::NAN), "null");
        assert_eq!(float_json(f64::from_bits(1)), "5e-324");
        let mut out = String::from("pre:");
        float_json_into(f64::from_bits(1), &mut out);
        assert_eq!(out, "pre:5e-324");
        float_json_into(1.5, &mut out);
        assert_eq!(out, "pre:5e-3241.5");
    }

    #[test]
    fn boc_giu_thu_tu_va_roundtrip() {
        let src = r#"{"b":2,"a":[1,true,null]}"#;
        let b = boc(decode(src).unwrap());
        let mut out = String::new();
        json(&b, false, &mut out);
        assert_eq!(out, src);
    }

    /// **ST-858**: `boc` dựng `Name` một lần nhưng cây `Json` vẫn mang đúng tên/giá trị;
    /// encode cây `Json` giữ số nguyên biên và Unicode.
    #[test]
    fn boc_ten_dung_lai_giu_nguyen_json() {
        let src = r#"{"n":-9223372036854775808,"m":9223372036854775807,"s":"ế ă","a":[],"o":{},"x":null}"#;
        let b = boc(decode(src).unwrap());
        assert_eq!(json_strict(&b, false).unwrap(), src);
        if let Value::Enum(e) = &b {
            assert_eq!(e.enum_name.as_str(), "Json");
            assert_eq!(e.variant.as_str(), "Obj");
        } else {
            panic!("boc phải trả Value::Enum Json");
        }
    }

    #[test]
    fn boc_khi_rc_chia_se_van_dung() {
        let v = decode(r#"{"a":[1,2]}"#).unwrap();
        let shared = v.clone();
        let b = boc(v);
        let mut out = String::new();
        json(&b, false, &mut out);
        assert_eq!(out, r#"{"a":[1,2]}"#);
        assert_eq!(
            json_strict(&shared, false).unwrap(),
            r#"{"a":[1,2]}"#,
            "bản gốc chia sẻ Rc không bị đột biến"
        );
    }
}
