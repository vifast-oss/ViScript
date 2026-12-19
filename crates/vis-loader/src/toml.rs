// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1237 (VD-929 0.9-A A2)** — cấu hình `vis.toml`/`vis.lock` dùng chung parser TOML của
//! `vis_core::toml` (một parser duy nhất; bản parse scalar tự cài ở đây đã xoá).
//!
//! Giữ kiểu [`Val`]/[`Table`] hẹp của tầng loader/pkg (không có `Float`): `vis_core::toml` hỗ
//! trợ float/hex/oct/bin theo TOML 1.0, nhưng cấu hình ViScript từ chối float (giữ bất biến
//! `Val` không Float); date/time (từ `ST-1393` core decode thành chuỗi canonical) nhận như `Str`. Hỗ trợ bảng `[a.b]`, mảng bảng
//! `[[package]]`, mảng nhiều dòng, bảng nội tuyến, chuỗi basic/literal/multiline có escape,
//! bool và số nguyên; comment cuối dòng ngoài chuỗi.

use std::collections::BTreeMap;

use vis_core::value::Value;

/// Giá trị TOML đã giải.
#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Str(String),
    Int(i64),
    Bool(bool),
    Arr(Vec<Val>),
    Tbl(Table),
}

/// Bảng TOML (khoá → giá trị, thứ tự tất định).
pub type Table = BTreeMap<String, Val>;

/// Phân tích toàn bộ văn bản TOML thành bảng gốc qua `vis_core::toml::decode` rồi chuyển
/// `Json` → [`Val`]; float bị từ chối để giữ hợp đồng `Val` cũ.
pub fn parse(src: &str) -> Result<Table, String> {
    let v = vis_core::toml::decode(src)?;
    match tu_value(&v)? {
        Val::Tbl(t) => Ok(t),
        _ => Err("TOML: gốc phải là bảng".to_string()),
    }
}

fn tu_value(v: &Value) -> Result<Val, String> {
    let Some((ten_enum, ten_bien, args)) = v.as_enum() else {
        return Err("TOML: node không phải Json".to_string());
    };
    if ten_enum.as_str() != "Json" {
        return Err("TOML: node không phải Json".to_string());
    }
    match ten_bien.as_str() {
        "Str" => match args.first() {
            Some(Value::Str(s)) => Ok(Val::Str(s.clone())),
            _ => Err("TOML: giá trị Str hỏng".to_string()),
        },
        "Num" => match args.first() {
            Some(Value::Int(i)) => Ok(Val::Int(*i)),
            Some(Value::Float(_)) => Err("TOML: số thực chưa hỗ trợ".to_string()),
            _ => Err("TOML: giá trị Num hỏng".to_string()),
        },
        "Bool" => match args.first() {
            Some(Value::Bool(b)) => Ok(Val::Bool(*b)),
            _ => Err("TOML: giá trị Bool hỏng".to_string()),
        },
        "Arr" => match args.first() {
            Some(Value::List(xs)) => {
                let mut out = Vec::with_capacity(xs.len());
                for x in xs.iter() {
                    out.push(tu_value(x)?);
                }
                Ok(Val::Arr(out))
            }
            _ => Err("TOML: giá trị Arr hỏng".to_string()),
        },
        "Obj" => match args.first() {
            Some(Value::Map(m)) => {
                let mut t = Table::new();
                for (k, v) in m.iter() {
                    let Value::Str(ks) = k else {
                        return Err("TOML: khoá bảng không phải chuỗi".to_string());
                    };
                    t.insert(ks.clone(), tu_value(v)?);
                }
                Ok(Val::Tbl(t))
            }
            _ => Err("TOML: giá trị Obj hỏng".to_string()),
        },
        _ => Err("TOML: biến thể Json lạ".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bang_mang_va_chuoi_co_dau_phay() {
        let t = parse(
            "# c\n[package]\nname = \"my-app\"\ndescription = \"a, b \\\"c\\\"\" # cuối\n\
             include = [\n  \"src/**\",\n  \"README.md\", # giúp\n]\n\
             [dependencies]\nweb = { version = \"^1.2.0\", path = \"../web\" }\n",
        )
        .unwrap();
        let Some(Val::Tbl(p)) = t.get("package") else {
            panic!("package")
        };
        assert_eq!(
            p.get("description"),
            Some(&Val::Str("a, b \"c\"".to_string()))
        );
        let Some(Val::Arr(a)) = p.get("include") else {
            panic!("include")
        };
        assert_eq!(a.len(), 2);
        let Some(Val::Tbl(d)) = t.get("dependencies") else {
            panic!("deps")
        };
        let Some(Val::Tbl(web)) = d.get("web") else {
            panic!("web")
        };
        assert_eq!(web.get("version"), Some(&Val::Str("^1.2.0".into())));
    }

    #[test]
    fn mang_bang_va_dotted_key() {
        let t = parse(
            "lock_version = 4\n[root]\ndeps = [\"a = a@1.0.0\"]\n\
             [[package]]\nname = \"a\"\nversion = \"1.0.0\"\n\
             [[package]]\nname = \"b\"\nversion = \"2.0.0\"\n\
             [workspace_member.app]\npath = \"app\"\n",
        )
        .unwrap();
        assert_eq!(t.get("lock_version"), Some(&Val::Int(4)));
        let Some(Val::Arr(ds)) = t.get("package") else {
            panic!("package arr")
        };
        assert_eq!(ds.len(), 2);
        let Some(Val::Tbl(w)) = t.get("workspace_member") else {
            panic!("wm")
        };
        let Some(Val::Tbl(app)) = w.get("app") else {
            panic!("app")
        };
        assert_eq!(app.get("path"), Some(&Val::Str("app".into())));
    }

    #[test]
    fn tu_choi_loi_va_float_date() {
        assert!(parse("a = \"x\n").is_err());
        assert!(parse("a = 1\na = 2\n").is_err());
        assert!(parse("[a\n").is_err());
        assert!(parse("x = 1.5\n").is_err(), "loader không hỗ trợ float");
        assert_eq!(
            parse("x = 1979-05-27\n").unwrap().get("x"),
            Some(&Val::Str("1979-05-27".to_string())),
            "date local decode thành chuỗi canonical (ST-1393)"
        );
    }

    #[test]
    fn st890_tran_do_sau_va_duong_khoa() {
        let mang = format!("x = {}{}", "[".repeat(5000), "]".repeat(5000));
        let e = parse(&mang).unwrap_err();
        assert!(e.contains("lồng quá sâu"), "{e}");
        let bang = format!(
            "x = {}{}",
            "{a=".repeat(200),
            "1".to_string() + &"}".repeat(200)
        );
        assert!(parse(&bang).is_err());
        let dotted = format!("{}b = 1\n", "a.".repeat(140));
        let e = parse(&dotted).unwrap_err();
        assert!(e.contains("đường khoá"), "{e}");
        let header = format!("[{}]\nx = 1\n", vec!["a"; 140].join("."));
        let e = parse(&header).unwrap_err();
        assert!(e.contains("đường khoá"), "{e}");
        let ok = format!("x = {}{}\n", "[".repeat(32), "]".repeat(32));
        assert!(parse(&ok).is_ok());
        let ok_inline = format!("x = {}1{}\n", "{a=".repeat(32), "}".repeat(32));
        assert!(parse(&ok_inline).is_ok());
    }

    #[test]
    fn st890_fuzz_toml_khong_panic() {
        let corpus = [
            "a = \"x\" # c\n[b]\nk = 1\narr = [1, 2, {x = \"y\"}]\n",
            "[[package]]\nname = \"a\"\nversion = \"1.0.0\"\n",
            "x = { a = [true, false], b = 'lit' }\n",
        ];
        let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
        for ca in 0..1500u32 {
            let mut v: Vec<u8> = corpus[(ca as usize) % corpus.len()].as_bytes().to_vec();
            let n = (s as usize) % 8 + 1;
            for _ in 0..n {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                let op = (s as usize) % 4;
                match op {
                    0 if !v.is_empty() => {
                        let i = (s as usize) % v.len();
                        let pat = b"[]{}\"'#=.\\\n abc0123";
                        v[i] = pat[((s >> 8) as usize) % pat.len()];
                    }
                    1 => {
                        let i = (s as usize) % (v.len() + 1);
                        let pat = b"[{=.\"\n#";
                        v.insert(i, pat[((s >> 8) as usize) % pat.len()]);
                    }
                    2 if !v.is_empty() => {
                        let i = (s as usize) % v.len();
                        v.remove(i);
                    }
                    _ => {
                        let i = (s as usize) % (v.len() + 1);
                        let n = ((s >> 16) as usize) % 8 + 1;
                        let pat = b"[]{}a=1\n";
                        for k in 0..n {
                            v.insert(i, pat[(k + (s as usize)) % pat.len()]);
                        }
                    }
                }
            }
            let text = String::from_utf8_lossy(&v).to_string();
            let r = std::panic::catch_unwind(|| parse(&text));
            assert!(r.is_ok(), "panic ca={ca} seed={} input={text:?}", s);
        }
    }

    #[test]
    fn st1160_toml_tu_choi_control_tho_va_cr_don() {
        for bad in [
            "a = \"x\u{1}y\"\n",
            "a = \"x\u{7f}y\"\n",
            "a = 'x\u{1}y'\n",
            "a = \"x\ry\"\n",
            "a = 'x\ry'\n",
            "a = \"\"\"\rx\"\"\"\n",
            "a = '''\rx'''\n",
        ] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
        assert!(parse("a = \"x\ty\"\n").is_ok());
        assert!(parse("a = \"\"\"x\r\ny\"\"\"\n").is_ok());
        assert!(parse("a = '''x\r\ny'''\n").is_ok());
    }

    #[test]
    fn st1116_so_nguyen_toml_kiem_gach_duoi_va_so_0_dung_dau() {
        for bad in [
            "x = 01", "x = -01", "x = +01", "x = 0_1", "x = 1_", "x = 1__2", "x = +_1",
        ] {
            assert!(parse(bad).is_err(), "phải từ chối `{bad}`");
        }
        for (good, mong) in [
            ("x = 0", 0i64),
            ("x = -0", 0),
            ("x = 1_000", 1000),
            ("x = -1_2", -12),
        ] {
            assert_eq!(
                parse(good).unwrap().get("x"),
                Some(&Val::Int(mong)),
                "{good}"
            );
        }
    }

    #[test]
    fn st1093_parser_tran_tong_node() {
        let mut s = String::from("a = [");
        for i in 0..=1_000_000 {
            if i > 0 {
                s.push(',');
            }
            s.push('0');
        }
        s.push(']');
        let e = parse(&s).unwrap_err();
        assert!(e.contains("trần"), "{e}");
        assert!(parse("a = [1, 2, 3]\n").is_ok());
    }
}
