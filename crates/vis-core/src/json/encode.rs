// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-420a (VD-503)** — mã hoá JSON **một lượt** dùng chung cho `json` (không nghiêm) và
//! `json.encode` (nghiêm, kiểm NaN/Inf **ngay khi ghi**). Tách khỏi `mod.rs` để giữ R1.
//!
//! Hợp đồng đầu ra **không đổi** so với `json_tai` cũ ở chế độ không nghiêm: map theo thứ tự
//! chèn, bản ghi theo thứ tự trường, `None` ⇒ `null`, `Result` ⇒ `{"ok":…}`/`{"err":…}`, enum ⇒
//! `{"variant":…, "value":…}`; float không hữu hạn ⇒ `null` (LSP/CLI không trap).

use crate::value::Value;

/// Thông điệp lỗi **nguyên văn** của `std.json.encode` khi gặp NaN/Inf (giữ byte-exact).
pub(super) const MSG_NAN: &str =
    "json.encode: giá trị số không hữu hạn (NaN/inf) không được mã hoá";

/// **ST-789** — `json.encode` nghiêm từ chối **handle** `chan`/`stream`/`task` thay vì lặng lẽ
/// ghi `null` (`json` không nghiêm cho LSP/CLI vẫn best-effort `null`; `cap` giữ `null` có chủ
/// đích để không lộ kind/root — xem `security_it::cap_khong_lo`).
pub(super) const MSG_HANDLE: &str =
    "json.encode: không mã hoá được giá trị handle (chan/stream/task)";

/// **ST-935 (F7)** — trần độ sâu đệ quy của bộ mã hoá: giá trị tự dựng bằng chương
/// trình có thể sâu hơn mọi trần của parser (decode 128). 512 nới hơn decode để
/// dữ liệu hợp lệ từ JSON không bao giờ chạm trần, vẫn chặn abort do đệ quy.
pub(super) use crate::limits::JSON_MAX_ENCODE_DEPTH as MAX_ENCODE_DEPTH;

/// **ST-935** — thông điệp nguyên văn khi vượt trần độ sâu ở cửa nghiêm.
pub(super) const MSG_SAU: &str = "json.encode: cấu trúc lồng quá sâu (vượt trần 512 mức)";

/// Mã hoá `v` vào `out`. `strict` bật kiểm NaN/Inf trong **cùng lượt ghi** (trả `Err(MSG_NAN)`).
pub(super) fn json_impl(
    v: &Value,
    pretty: bool,
    out: &mut String,
    strict: bool,
) -> Result<(), &'static str> {
    out.reserve(64);
    let mut e = Enc {
        out,
        pretty,
        strict,
        sau: 0,
    };
    e.tai(v, 0)
}

struct Enc<'a> {
    out: &'a mut String,
    pretty: bool,
    strict: bool,
    /// **ST-935**: đếm độ sâu thật (kể cả `Some` trong suốt với `depth` pretty).
    sau: usize,
}

impl Enc<'_> {
    fn thut(&mut self, depth: usize) {
        for _ in 0..depth {
            self.out.push_str("  ");
        }
    }

    fn mo(&mut self, depth: usize) {
        if self.pretty {
            self.out.push('\n');
            self.thut(depth + 1);
        }
    }

    fn dong(&mut self, depth: usize) {
        if self.pretty {
            self.out.push('\n');
            self.thut(depth);
        }
    }

    /// Ghi chuỗi JSON có dấu bao; **zero-escape fast-path** (`push_str` một lần) khi không có
    /// `"`/`\`/ký tự điều khiển.
    fn chuoi(&mut self, s: &str) {
        self.out.reserve(s.len() + 2);
        self.out.push('"');
        if s.bytes().any(|b| b < 0x20 || b == b'"' || b == b'\\') {
            crate::json::esc::esc_into(s, self.out);
        } else {
            self.out.push_str(s);
        }
        self.out.push('"');
    }

    fn so_float(&mut self, f: f64) -> Result<(), &'static str> {
        if f.is_finite() {
            self.out.push_str(&crate::json::float_json(f));
            return Ok(());
        }
        if self.strict {
            return Err(MSG_NAN);
        }
        self.out.push_str("null");
        Ok(())
    }

    /// **ST-858**: ghi số nguyên thập phân vào buffer stack — tránh máy `core::fmt`/`pad_integral`
    /// (điểm nóng ~8% của `json_roundtrip`); `i64::MIN` dùng `unsigned_abs`, 0 unsafe.
    fn so_nguyen(&mut self, n: i64) {
        let mut buf = [0u8; 21];
        let mut i = buf.len();
        let am = n < 0;
        let mut x = n.unsigned_abs();
        loop {
            i -= 1;
            buf[i] = b'0' + (x % 10) as u8;
            x /= 10;
            if x == 0 {
                break;
            }
        }
        if am {
            i -= 1;
            buf[i] = b'-';
        }
        if let Ok(s) = std::str::from_utf8(&buf[i..]) {
            self.out.push_str(s);
        }
    }

    /// **ST-935** — guard độ sâu: mọi đường đệ quy đều qua đây (kể cả `Some` truyền
    /// nguyên `depth` pretty). Strict ⇒ `Err(MSG_SAU)`; không nghiêm ⇒ thay cây con
    /// bằng `null` (giữ JSON hợp lệ, giữ bất biến cửa `json()` ở `json/mod.rs`).
    fn tai(&mut self, v: &Value, depth: usize) -> Result<(), &'static str> {
        if self.sau >= MAX_ENCODE_DEPTH {
            if self.strict {
                return Err(MSG_SAU);
            }
            self.out.push_str("null");
            return Ok(());
        }
        self.sau += 1;
        let kq = self.tai_than(v, depth);
        self.sau -= 1;
        kq
    }

    fn tai_than(&mut self, v: &Value, depth: usize) -> Result<(), &'static str> {
        match v {
            Value::Unit => self.out.push_str("null"),
            Value::Bool(b) => self.out.push_str(if *b { "true" } else { "false" }),
            Value::Int(n) => self.so_nguyen(*n),
            Value::Float(f) => self.so_float(*f)?,
            Value::Size(n) | Value::Duration(n) => self.so_nguyen(*n),
            // `percent` lưu dưới dạng `f64` ⇒ cùng quy ước giữ dấu float (#173).
            Value::Percent(p) => self.so_float(*p)?,
            Value::Str(s) | Value::Path(s) => self.chuoi(s),
            Value::Char(c) => {
                let mut buf = [0u8; 4];
                self.chuoi(c.encode_utf8(&mut buf));
            }
            Value::Bytes(b) => self.chuoi(&String::from_utf8_lossy(b)),
            Value::List(xs) => {
                self.out.reserve(xs.len() * 2 + 2);
                self.out.push('[');
                for (i, x) in xs.iter().enumerate() {
                    if i > 0 {
                        self.out.push(',');
                    }
                    self.mo(depth);
                    self.tai(x, depth + 1)?;
                }
                if !xs.is_empty() {
                    self.dong(depth);
                }
                self.out.push(']');
            }
            Value::Set(xs) => {
                self.out.reserve(xs.len() * 2 + 2);
                self.out.push('[');
                for (i, x) in xs.iter().enumerate() {
                    if i > 0 {
                        self.out.push(',');
                    }
                    self.mo(depth);
                    self.tai(x, depth + 1)?;
                }
                if !xs.is_empty() {
                    self.dong(depth);
                }
                self.out.push(']');
            }
            Value::Map(kv) => {
                self.out.reserve(kv.len() * 4 + 2);
                self.out.push('{');
                for (i, (k, val)) in kv.iter().enumerate() {
                    if i > 0 {
                        self.out.push(',');
                    }
                    self.mo(depth);
                    match k {
                        Value::Str(s) | Value::Path(s) => self.chuoi(s),
                        other => self.chuoi(&other.show()),
                    }
                    self.out.push_str(if self.pretty { ": " } else { ":" });
                    self.tai(val, depth + 1)?;
                }
                if !kv.is_empty() {
                    self.dong(depth);
                }
                self.out.push('}');
            }
            // Bản ghi `Error` dựng sẵn (VD-222 điểm 4): in JSON `{"message": …, …}`.
            Value::Record(r) if crate::value::ten_hien_thi(&r.name) == "Error" => {
                let fs = &r.fields;
                let trong: std::collections::BTreeMap<&str, &Value> =
                    fs.iter().map(|(n, v)| (n.as_str(), v)).collect();
                self.out.push('{');
                self.mo(depth);
                self.chuoi("message");
                self.out.push_str(if self.pretty { ": " } else { ":" });
                match trong.get("message") {
                    Some(Value::Str(t)) => self.chuoi(t),
                    Some(other) => self.tai(other, depth + 1)?,
                    None => self.out.push_str("\"\""),
                }
                for extra in ["source", "span"] {
                    if let Some(v) = trong.get(extra) {
                        self.out.push(',');
                        self.mo(depth);
                        self.chuoi(extra);
                        self.out.push_str(if self.pretty { ": " } else { ":" });
                        self.tai(v, depth + 1)?;
                    }
                }
                self.dong(depth);
                self.out.push('}');
            }
            Value::Record(r) => {
                let fs = &r.fields;
                self.out.push('{');
                for (i, (f, val)) in fs.iter().enumerate() {
                    if i > 0 {
                        self.out.push(',');
                    }
                    self.mo(depth);
                    self.chuoi(f);
                    self.out.push_str(if self.pretty { ": " } else { ":" });
                    self.tai(val, depth + 1)?;
                }
                if !fs.is_empty() {
                    self.dong(depth);
                }
                self.out.push('}');
            }
            // **VD-204 (1)**: `Option`/`Result` thật — biến thể dựng sẵn của enum `Option`/`Result`.
            // `None` ⇒ `null`; `Some(x)` ⇒ encode `x`; `Result` ⇒ `{"ok": v}` / `{"err": e}`.
            Value::Enum(e) if e.enum_name == "Option" && e.variant == "None" => {
                self.out.push_str("null")
            }
            Value::Enum(e)
                if e.enum_name == "Option" && e.variant == "Some" && e.args.len() == 1 =>
            {
                self.tai(e.args.get(0).expect("độ dài 1"), depth)?
            }
            Value::Enum(e) if e.enum_name == "Result" && e.variant == "Ok" && e.args.len() == 1 => {
                self.out.push('{');
                self.mo(depth);
                self.chuoi("ok");
                self.out.push_str(if self.pretty { ": " } else { ":" });
                self.tai(e.args.get(0).expect("độ dài 1"), depth + 1)?;
                self.dong(depth);
                self.out.push('}');
            }
            Value::Enum(e)
                if e.enum_name == "Result" && e.variant == "Err" && e.args.len() == 1 =>
            {
                self.out.push('{');
                self.mo(depth);
                self.chuoi("err");
                self.out.push_str(if self.pretty { ": " } else { ":" });
                self.tai(e.args.get(0).expect("độ dài 1"), depth + 1)?;
                self.dong(depth);
                self.out.push('}');
            }
            // **VD-222 (điểm 4)** — `Json` enum thật: in đúng JSON cho cả 6 biến thể.
            Value::Enum(e) if e.enum_name == "Json" => {
                let ag = e.args.as_slice();
                match e.variant.as_str() {
                    "Null" => self.out.push_str("null"),
                    "Bool" => {
                        if matches!(ag.first(), Some(Value::Bool(true))) {
                            self.out.push_str("true");
                        } else {
                            self.out.push_str("false");
                        }
                    }
                    "Num" => match ag.first() {
                        Some(Value::Int(n)) => self.so_nguyen(*n),
                        Some(Value::Float(f)) => self.so_float(*f)?,
                        _ => self.out.push_str("null"),
                    },
                    "Str" => {
                        if let Some(Value::Str(t)) = ag.first() {
                            self.chuoi(t);
                        } else {
                            self.out.push_str("\"\"");
                        }
                    }
                    "Arr" => {
                        if let Some(Value::List(xs)) = ag.first() {
                            self.out.push('[');
                            for (i, x) in xs.iter().enumerate() {
                                if i > 0 {
                                    self.out.push(',');
                                }
                                self.mo(depth);
                                self.tai(x, depth + 1)?;
                            }
                            if !xs.is_empty() {
                                self.dong(depth);
                            }
                            self.out.push(']');
                        } else {
                            self.out.push_str("[]");
                        }
                    }
                    "Obj" => {
                        if let Some(Value::Map(kv)) = ag.first() {
                            self.out.push('{');
                            for (i, (k, val)) in kv.iter().enumerate() {
                                if i > 0 {
                                    self.out.push(',');
                                }
                                self.mo(depth);
                                match k {
                                    Value::Str(t) | Value::Path(t) => self.chuoi(t),
                                    other => self.chuoi(&other.show()),
                                }
                                self.out.push_str(if self.pretty { ": " } else { ":" });
                                self.tai(val, depth + 1)?;
                            }
                            if !kv.is_empty() {
                                self.dong(depth);
                            }
                            self.out.push('}');
                        } else {
                            self.out.push_str("{}");
                        }
                    }
                    _ => self.out.push_str("null"),
                }
            }
            Value::Enum(e) => {
                let (var, args) = (&e.variant, &e.args);
                self.out.push('{');
                self.mo(depth);
                self.chuoi("variant");
                self.out.push_str(if self.pretty { ": " } else { ":" });
                self.chuoi(var);
                self.out.push(',');
                self.mo(depth);
                self.chuoi("value");
                self.out.push_str(if self.pretty { ": " } else { ":" });
                match args.len() {
                    0 => self.out.push_str("null"),
                    1 => self.tai(args.get(0).expect("độ dài 1"), depth + 1)?,
                    _ => {
                        self.out.push('[');
                        for (i, a) in args.iter().enumerate() {
                            if i > 0 {
                                self.out.push(',');
                            }
                            self.mo(depth + 1);
                            self.tai(a, depth + 2)?;
                        }
                        self.dong(depth + 1);
                        self.out.push(']');
                    }
                }
                self.dong(depth);
                self.out.push('}');
            }
            Value::Range(a, b, _) => {
                self.out.push('{');
                self.mo(depth);
                self.chuoi("range");
                self.out.push_str(if self.pretty { ": " } else { ":" });
                self.out.push('[');
                self.so_nguyen(*a);
                self.out.push(',');
                self.so_nguyen(*b);
                self.out.push(']');
                self.dong(depth);
                self.out.push('}');
            }
            // **ST-789**: handle không phải dữ liệu JSON. `json.encode` (strict) từ chối
            // `chan`/`stream`/`task` để không mất dữ liệu im lặng; `cap` vẫn `null` có chủ đích
            // (không lộ kind/root — xem `security_it::cap_khong_lo`). `json` không nghiêm
            // (LSP/CLI) giữ `null` best-effort cho mọi handle.
            Value::Chan(_) | Value::Stream(_) | Value::Task(_) => {
                if self.strict {
                    return Err(MSG_HANDLE);
                }
                self.out.push_str("null");
            }
            Value::Cap(_) => self.out.push_str("null"),
            // Hàm/closure không mã hoá được ⇒ `null` (không panic).
            _ => self.out.push_str("null"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Value;

    fn enc(v: &Value) -> String {
        let mut s = String::new();
        json_impl(v, false, &mut s, false).expect("không nghiêm không lỗi");
        s
    }

    fn enc_pretty(v: &Value) -> String {
        let mut s = String::new();
        json_impl(v, true, &mut s, false).expect("không nghiêm không lỗi");
        s
    }

    /// **ST-858**: `so_nguyen` viết tay phải khớp `Display` cho biên `i64::MIN/MAX`, 0, số
    /// âm; `Size`/`Duration`/`Range` dùng chung.
    #[test]
    fn so_nguyen_bien_i64_khop_display() {
        for n in [
            0i64,
            1,
            -1,
            9,
            10,
            -10,
            99,
            100,
            -100,
            1234567890,
            i64::MIN,
            i64::MAX,
        ] {
            assert_eq!(enc(&Value::Int(n)), n.to_string(), "Int {n}");
        }
        assert_eq!(enc(&Value::Size(0)), "0");
        assert_eq!(enc(&Value::Duration(-42)), "-42");
        assert_eq!(
            enc(&Value::Range(i64::MIN, i64::MAX, false)),
            r#"{"range":[-9223372036854775808,9223372036854775807]}"#
        );
    }

    /// Cây hỗn hợp: map giữ thứ tự chèn, list, None, Result, record, Range, enum lạ.
    fn cay_mau() -> Value {
        Value::map(vec![
            (Value::Str("b".into()), Value::Int(2)),
            (
                Value::Str("a".into()),
                Value::list(vec![
                    Value::Str("x\"y\\z\n".into()),
                    Value::Float(1.5),
                    Value::none(),
                    Value::ok(Value::Int(7)),
                    Value::err(Value::Str("hỏng".into())),
                ]),
            ),
            (
                Value::Str("r".into()),
                Value::record("Diem", vec![("x".into(), Value::Int(1))]),
            ),
            (Value::Str("range".into()), Value::Range(1, 5, false)),
        ])
    }

    #[test]
    fn strict_bang_khong_nghiem_cho_cay_hop_le() {
        let v = cay_mau();
        let a = enc(&v);
        let mut s = String::new();
        json_impl(&v, false, &mut s, true).unwrap();
        assert_eq!(a, s, "một bộ mã hoá, hai cửa phải cho cùng byte");
        assert_eq!(enc_pretty(&v).replace(['\n', ' '], ""), a);
    }

    #[test]
    fn strict_tu_choi_nan_inf_long_sau() {
        for bad in [
            Value::Float(f64::NAN),
            Value::Float(f64::INFINITY),
            Value::Percent(f64::NEG_INFINITY),
            Value::list(vec![
                Value::Int(1),
                Value::map(vec![(Value::Str("k".into()), Value::Float(f64::NAN))]),
            ]),
        ] {
            let mut s = String::new();
            let e = json_impl(&bad, false, &mut s, true).expect_err("phải từ chối");
            assert_eq!(e, MSG_NAN);
        }
    }

    #[test]
    fn khong_nghiem_in_null_cho_so_khong_huu_han() {
        assert_eq!(enc(&Value::Float(f64::NAN)), "null");
        assert_eq!(enc(&Value::Percent(f64::INFINITY)), "null");
    }

    #[test]
    fn chuoi_escape_khop_esc() {
        for s in [
            "",
            "abc",
            "a\"b\\c",
            "dòng1\n\t\r\u{1}\u{1f}",
            "Tiếng Việt có dấu: ă â đ ê ô ơ ư 😀",
        ] {
            let want = format!("\"{}\"", crate::json::esc(s));
            assert_eq!(enc(&Value::Str(s.into())), want, "{s:?}");
        }
    }

    #[test]
    fn encode_sau_bien_511_512_va_khong_nghiem_null() {
        // 511 list lồng + lá Int = 512 lần gọi `tai` ⇒ trọn vẹn.
        let mut v = Value::Int(1);
        for _ in 0..511 {
            v = Value::list(vec![v]);
        }
        let want = format!("{}1{}", "[".repeat(511), "]".repeat(511));
        assert_eq!(enc(&v), want);
        assert_eq!(enc_pretty(&v).replace(['\n', ' '], ""), want);
        let mut s = String::new();
        json_impl(&v, false, &mut s, true).unwrap();
        assert_eq!(s, want);
        std::mem::forget(v);

        // 512 list lồng + lá Int = 513 lần gọi ⇒ strict Err, không nghiêm thay lá bằng null.
        let mut v = Value::Int(1);
        for _ in 0..512 {
            v = Value::list(vec![v]);
        }
        let mut s = String::new();
        assert_eq!(json_impl(&v, false, &mut s, true), Err(MSG_SAU));
        assert_eq!(
            enc(&v),
            format!("{}null{}", "[".repeat(512), "]".repeat(512))
        );
        std::mem::forget(v);
    }

    #[test]
    fn encode_sau_vuot_tran_deep_va_some_long() {
        let mut deep = Value::Int(1);
        for _ in 0..100_000 {
            deep = Value::list(vec![deep]);
        }
        let mut s = String::new();
        assert_eq!(json_impl(&deep, false, &mut s, true), Err(MSG_SAU));
        let mut s2 = String::new();
        json_impl(&deep, false, &mut s2, false).unwrap();
        assert_eq!(s2.matches('[').count(), MAX_ENCODE_DEPTH);
        assert_eq!(s2.matches(']').count(), MAX_ENCODE_DEPTH);
        assert!(s2.contains("null"));
        std::mem::forget(deep);

        let mut some = Value::Int(1);
        for _ in 0..100_000 {
            some = Value::some(some);
        }
        let mut s = String::new();
        assert_eq!(json_impl(&some, false, &mut s, true), Err(MSG_SAU));
        let mut s2 = String::new();
        json_impl(&some, false, &mut s2, false).unwrap();
        assert_eq!(s2, "null");
        std::mem::forget(some);
    }

    #[test]
    fn roundtrip_decode_encode() {
        let v = cay_mau();
        let s = enc(&v);
        let back = crate::json::decode(&s).expect("decode lại phải được");
        // `Range`/record/enum thành object theo quy ước; chỉ cần encode lần hai **ổn định**.
        assert_eq!(
            enc(&back),
            s,
            "encode(decode(encode(v))) phải bằng encode(v)"
        );
    }
}
