// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 133 (VD-530)** — TOML subset thực dụng, 0 dependency.
//!
//! Hỗ trợ: bảng `[a.b]`, mảng bảng `[[a]]`, dotted key, key trần/chuỗi, string
//! basic/literal + multiline cơ bản, integer thập phân/hex/oct/bin có `_`, float
//! (kể cả `inf`/`nan`), bool, array (trailing comma), inline table, comment.
//! **ST-1375/ST-1393**: hỗ trợ offset date-time RFC 3339, local date-time, local date, local
//! time TOML dưới dạng chuỗi chuẩn hoá (`Json.Str`); encode chuỗi ngày/giờ hợp lệ không quote.
//! Decode trả enum dựng sẵn `Json`; encode chỉ nhận root `Obj`, `Null` ⇒ lỗi.

mod encode;
mod parse;

use std::collections::BTreeMap;

use crate::value::{EnumArgs, Name, Value};

/// Cây TOML trung gian — tách khỏi `Value` để parser/encoder độc lập, dễ test.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Node {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Arr(Vec<Node>),
    Table(BTreeMap<String, Node>),
}

/// Giải mã TOML thành `Json` (root luôn `Obj`).
pub fn decode(src: &str) -> Result<Value, String> {
    let node = parse::parse(src)?;
    Ok(node_to_value(node))
}

/// Mã hoá `Json` thành TOML; root phải là `Obj`, `Null`/kiểu lạ ⇒ lỗi.
pub fn encode(v: &Value) -> Result<String, String> {
    encode::encode(v)
}

pub(super) fn json_parts(v: &Value) -> Option<(&str, &[Value])> {
    match v.as_enum() {
        Some((e, variant, args)) if e == "Json" => Some((variant, args)),
        _ => None,
    }
}

/// **ST-1458 (0.16-4A)** — tên `Json` nội bộ hoá một lần/thread (như `json::TEN_JSON`), tránh
/// tra `NAME_CACHE` cho từng nút khi chuyển cây TOML sang `Value`.
struct TenJson {
    json: Name,
    num: Name,
    bool_: Name,
    str_: Name,
    arr: Name,
    obj: Name,
}

thread_local! {
    static TEN_JSON: TenJson = TenJson {
        json: Name::new("Json"),
        num: Name::new("Num"),
        bool_: Name::new("Bool"),
        str_: Name::new("Str"),
        arr: Name::new("Arr"),
        obj: Name::new("Obj"),
    };
}

/// Chuyển cây TOML **tiêu thụ** (`Node` theo giá trị) sang `Value` enum `Json`: bỏ clone
/// `String`/`BTreeMap` trung gian khi decode; giữ nguyên hình dạng/kết quả như trước.
fn node_to_value(n: Node) -> Value {
    TEN_JSON.with(|ten| node_to_value_ten(n, ten))
}

fn node_to_value_ten(n: Node, ten: &TenJson) -> Value {
    let dong = |bien: &Name, args: EnumArgs| Value::enum_tu(ten.json.clone(), bien.clone(), args);
    match n {
        Node::Str(s) => dong(&ten.str_, EnumArgs::One(Value::Str(s))),
        Node::Int(i) => dong(&ten.num, EnumArgs::One(Value::Int(i))),
        Node::Float(f) => dong(&ten.num, EnumArgs::One(Value::Float(f))),
        Node::Bool(b) => dong(&ten.bool_, EnumArgs::One(Value::Bool(b))),
        Node::Arr(xs) => {
            let ds = xs.into_iter().map(|x| node_to_value_ten(x, ten)).collect();
            dong(&ten.arr, EnumArgs::One(Value::list(ds)))
        }
        Node::Table(t) => {
            let kv = t
                .into_iter()
                .map(|(k, v)| (Value::Str(k), node_to_value_ten(v, ten)))
                .collect();
            dong(&ten.obj, EnumArgs::One(Value::map(kv)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dec(s: &str) -> Value {
        decode(s).expect("TOML hợp lệ")
    }

    fn show(v: &Value) -> String {
        v.show()
    }

    #[test]
    fn bang_long_dotted_va_scalar() {
        let v = dec(r#"
            title = "ViScript"
            [server]
            host = "127.0.0.1"
            port = 8080
            [server.tls]
            enabled = false
            user.name = "a"
            "#);
        let s = show(&v);
        assert!(s.contains("\"title\": Str(ViScript)"), "{s}");
        assert!(s.contains("\"port\": Num(8080)"), "{s}");
        assert!(s.contains("\"enabled\": Bool(false)"), "{s}");
        assert!(s.contains("\"name\": Str(a)"), "{s}");
    }

    #[test]
    fn array_bang_va_inline_table() {
        let v = dec(r#"
            [[fruit]]
            name = "apple"
            [fruit.physical]
            color = "red"
            [[fruit]]
            name = "banana"
            [fruit.physical]
            color = "yellow"
            point = { x = 1, y = 2 }
            tags = ["a", "b",]
            "#);
        let s = show(&v);
        assert!(s.contains("Str(apple)"), "{s}");
        assert!(s.contains("Str(banana)"), "{s}");
        assert!(s.contains("Str(yellow)"), "{s}");
        assert!(s.contains("\"x\": Num(1)"), "{s}");
        assert!(s.contains("\"tags\": Arr("), "{s}");
    }

    #[test]
    fn string_escape_multiline_va_so() {
        let v = dec(r#"
            esc = "a\tb\nc\u0041"
            lit = 'C:\raw'
            multi = """
hello
world"""
            hex = 0x10
            oct = 0o10
            bin = 0b10
            f = 1.5e2
            inf = -inf
            nanv = nan
            "#);
        let s = show(&v);
        assert!(s.contains("cA"), "{s}");
        assert!(s.contains("C:\\raw"), "{s}");
        assert!(s.contains("hello"), "{s}");
        assert!(s.contains("Num(16)"), "{s}");
        assert!(s.contains("Num(8)"), "{s}");
        assert!(s.contains("Num(2)"), "{s}");
        assert!(s.contains("Num(150)"), "{s}");
        assert!(s.contains("Num(-inf)"), "{s}");
    }

    #[test]
    fn comment_va_trung_khoa_loi() {
        assert!(decode("# chi co comment\n").is_ok());
        assert!(decode("a = 1\na = 2\n").is_err());
        assert!(decode("a = 1\n[a]\nb = 2\n").is_err());
        assert!(decode("a = 1979-02-29\n").is_err());
        assert!(decode("a = \"chua dong\n").is_err());
    }

    #[test]
    fn tieu_de_trung_va_inline_khong_mo_rong() {
        // Tiêu đề bảng trùng — TOML 1.0 cấm.
        assert!(decode("[a]\nx = 1\n[a]\ny = 2\n").is_err());
        assert!(decode("[a.b]\nx = 1\n[a.b]\ny = 2\n").is_err());
        // Bảng inline là "đóng" — không mở rộng bằng tiêu đề.
        assert!(decode("a = {b = 1}\n[a.c]\nx = 2\n").is_err());
        assert!(decode("a = [{b = 1}]\n[[a]]\nx = 2\n").is_err());
        // Dotted key tạo bảng ngầm vẫn được mở rộng bằng bảng con (TOML 1.0).
        assert!(decode("a.b = 1\n[a.c]\nd = 2\n").is_ok());
        // Số nguyên có 0 đứng đầu — sai chuẩn.
        assert!(decode("a = 007\n").is_err());
        assert!(decode("a = 0\nb = 0x10\nc = 0o7\nd = 0b11\n").is_ok());
        // Mảng bảng lặp lại hợp lệ, `[a]` sau `[[a]]` thì không.
        assert!(decode("[[a]]\nx = 1\n[[a]]\nx = 2\n").is_ok());
        assert!(decode("[[a]]\nx = 1\n[a]\ny = 2\n").is_err());
    }

    #[test]
    fn encode_round_trip() {
        let src = r#"
            title = "ViScript"
            [server]
            host = "127.0.0.1"
            port = 8080
            [server.tls]
            enabled = false
            nums = [1, 2, 3]
        "#;
        let v = dec(src);
        let out = encode(&v).expect("encode");
        let v2 = decode(&out).expect("decode lai");
        assert!(v.eq_value(&v2), "round-trip khác:\n{out}");
        assert!(out.contains("[server]"), "{out}");
        assert!(out.contains("[server.tls]"), "{out}");
    }

    #[test]
    fn st893_tran_do_sau_toml_va_fuzz() {
        let mang = format!("a = {}{}\n", "[".repeat(1000), "]".repeat(1000));
        let e = decode(&mang).unwrap_err();
        assert!(e.contains("lồng quá sâu"), "{e}");
        let inline = format!("a = {}1{}\n", "{b=".repeat(1000), "}".repeat(1000));
        let e = decode(&inline).unwrap_err();
        assert!(e.contains("lồng quá sâu"), "{e}");
        let dotted = format!("{}b = 1\n", "a.".repeat(1000));
        let e = decode(&dotted).unwrap_err();
        assert!(e.contains("quá sâu"), "{e}");
        let header = format!("[{}]\nx = 1\n", vec!["a"; 1000].join("."));
        let e = decode(&header).unwrap_err();
        assert!(e.contains("quá sâu"), "{e}");
        assert!(decode(&format!("a = {}{}\n", "[".repeat(32), "]".repeat(32))).is_ok());
        let corpus = [
            "a = 1\n[b]\nc = [\"x\", {y = true}]\n",
            "[[fruit]]\nname = \"apple\"\n[fruit.x]\ny = 2\n",
            "s = \"\"\"multi\nline\"\"\"\nz = 0x10\n",
        ];
        let mut s: u64 = 0xA1B2_C3D4_E5F6_0718;
        for ca in 0..1200u32 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let mut v = corpus[(ca as usize) % corpus.len()].as_bytes().to_vec();
            let n = (s as usize) % 5 + 1;
            for _ in 0..n {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                if v.is_empty() {
                    break;
                }
                let i = (s as usize) % v.len();
                match (s as usize) % 3 {
                    0 => {
                        let pat = b"[]{}\"=.\\#\n abc0123";
                        v[i] = pat[((s >> 8) as usize) % pat.len()];
                    }
                    1 => {
                        let pat = b"[]{}\"=\n#";
                        v.insert(i, pat[((s >> 8) as usize) % pat.len()]);
                    }
                    _ => {
                        v.remove(i);
                    }
                }
            }
            let text = String::from_utf8_lossy(&v).to_string();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| decode(&text)));
            assert!(r.is_ok(), "panic ca={ca} input={text:?}");
        }
    }

    #[test]
    fn encode_null_va_root_sai_loi() {
        let null = crate::value::Value::enum_val("Json", "Null", Vec::new());
        assert!(encode(&null).is_err());
        let scalar = crate::value::Value::Int(1);
        assert!(encode(&scalar).is_err());
    }
    #[test]
    fn st1160_toml_tu_choi_control_tho_va_cr_don() {
        for bad in [
            "x = \"a\u{1}b\"\n",
            "x = \"a\u{7f}b\"\n",
            "x = 'a\u{1}b'\n",
            "x = \"\"\"a\u{1}b\"\"\"\n",
            "x = '''a\u{1}b'''\n",
            "x = \"a\rb\"\n",
            "x = 'a\rb'\n",
            "x = \"\"\"a\rb\"\"\"\n",
            "x = '''a\rb'''\n",
            "x = \"\"\"\ra\"\"\"\n",
            "x = '''\ra'''\n",
        ] {
            assert!(
                decode(bad).is_err(),
                "TOML phải từ chối control/CR: {bad:?}"
            );
        }
        assert!(decode("x = \"a\tb\"\n").is_ok());
        assert!(decode("x = \"\"\"a\nb\"\"\"\n").is_ok());
        assert!(decode("x = \"\"\"a\r\nb\"\"\"\n").is_ok());
        assert!(decode("x = '''a\r\nb'''\n").is_ok());
    }

    #[test]
    fn st1174_escape_dong_tu_choi_cr_don() {
        assert!(decode("x = \"\"\"a\\\rabc\"\"\"\n").is_err());
        assert!(decode("x = \"\"\"a\\\n\rabc\"\"\"\n").is_err());
        assert!(decode("x = \"\"\"a\\\r\n   abc\"\"\"\n").is_ok());
        assert!(decode("x = \"\"\"a\\\n \t\r\n abc\"\"\"\n").is_ok());
    }

    #[test]
    fn st1157_toml_tu_choi_dau_cong_trong_radix_va_escape() {
        for bad in ["0x+10", "0o+7", "0b+1", "0x++1", "0o+_7", "0b+1_0"] {
            assert!(
                decode(&format!("x = {bad}\n")).is_err(),
                "TOML phải từ chối `{bad}`"
            );
        }
        for bad in ["x = \"\\u+041\"\n", "x = \"\\U+0000041\"\n"] {
            assert!(decode(bad).is_err(), "TOML phải từ chối {bad:?}");
        }
        assert!(decode("x = \"\\u0041\"\n").is_ok());
    }

    #[test]
    fn st1375_offset_datetime_rfc3339_decode_encode() {
        let v = dec("when = 2026-12-01T07:00:00+07:00\nend = 1979-05-27t00:32:00.123z\n");
        let s = show(&v);
        assert!(
            s.contains("\"when\": Str(2026-12-01T07:00:00+07:00)"),
            "{s}"
        );
        assert!(s.contains("\"end\": Str(1979-05-27T00:32:00.123Z)"), "{s}");
        for bad in [
            "when = 2023-02-29T00:00:00Z\n",
            "when = 1979-05-27T07:32:00+0700\n",
            "when = 1979-02-29\n",
            "when = 07:61:00\n",
        ] {
            assert!(decode(bad).is_err(), "phải từ chối {bad:?}");
        }
        let o = |k: &str, s: &str| {
            Value::enum_val(
                "Json",
                "Obj",
                vec![Value::map(vec![(
                    Value::Str(k.into()),
                    Value::enum_val("Json", "Str", vec![Value::Str(s.into())]),
                )])],
            )
        };
        // **ST-1393**: local date-time/date/time hợp lệ ⇒ chuẩn hoá chuỗi (T giữa ngày-giờ).
        let loc = dec("dt = 1979-05-27 07:32:00.123\nd = 1979-05-27\nt = 07:32:00\n");
        let ls = show(&loc);
        assert!(ls.contains("\"dt\": Str(1979-05-27T07:32:00.123)"), "{ls}");
        assert!(ls.contains("\"d\": Str(1979-05-27)"), "{ls}");
        assert!(ls.contains("\"t\": Str(07:32:00)"), "{ls}");
        let loc_val = o("dt", "1979-05-27T07:32:00.123");
        let loc_out = encode(&loc_val).expect("encode local date-time");
        assert_eq!(loc_out, "dt = 1979-05-27T07:32:00.123\n");
        let d_val = o("d", "1979-05-27");
        assert_eq!(encode(&d_val).unwrap(), "d = 1979-05-27\n");
        let t_val = o("t", "07:32:00");
        assert_eq!(encode(&t_val).unwrap(), "t = 07:32:00\n");

        let dt = o("when", "1979-05-27T07:32:00Z");
        let out = encode(&dt).expect("encode date-time");
        assert_eq!(out, "when = 1979-05-27T07:32:00Z\n");
        assert!(dt.eq_value(&decode(&out).expect("decode lại")));
        let thuong = o("when", "hello");
        let out2 = encode(&thuong).expect("encode chuỗi thường");
        assert_eq!(out2, "when = \"hello\"\n");
    }

    #[test]
    fn parse_number_tu_choi_dau_va_gach_duoi_sai() {
        for bad in [
            "--0x10", "+-0x10", "-0x10", "+0x10", "-0o10", "-0b10", "1_", "1__2", "_1", "0x_1",
            "0x1_", "1_.5", "1._5", "1_e2", "--inf", "+-1", "1_a", "01.5", "01e2", "00.5", "1.",
            ".5", "1.e2", ".5e2", "+01.5", "1..5", "1e", "e5",
        ] {
            assert!(
                decode(&format!("x = {bad}\n")).is_err(),
                "TOML phải từ chối `{bad}`"
            );
        }
        for good in [
            "1_000",
            "0xdead_beef",
            "0o7_7",
            "0b1_0",
            "1_0.5",
            "1e-5",
            "-inf",
            "+1",
            "0.5",
            "0e1",
            "-0.5",
            "+0.5",
            "1E+2",
            "1e02",
        ] {
            assert!(
                decode(&format!("x = {good}\n")).is_ok(),
                "TOML phải nhận `{good}`"
            );
        }
    }
}
