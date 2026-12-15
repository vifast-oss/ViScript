// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 134 (VD-532)** — `std.args`: phân tích tham số dòng lệnh **thuần**, không host.
//!
//! `parse(argv, spec)` trả `Json.Obj` dạng
//! `{"positionals": Arr[Str], "flags": Obj{name: Bool}, "values": Obj{name: Num|Str}}`;
//! `help(program, spec)` trả chuỗi hướng dẫn **tất định** theo đúng thứ tự `spec`.
//!
//! # Ngữ pháp spec
//!
//! `long ("|" short)? ":" kind ("=" default)?`
//!
//! - `long`: bắt đầu bằng chữ cái ASCII, sau đó `[A-Za-z0-9_-]`.
//! - `short`: đúng **một** ký tự ASCII chữ/số.
//! - `kind`: `flag` | `str` | `int` | `float`.
//! - `default`: với `flag` chỉ `true`/`false`; `int` parse `i64`; `float` parse `f64`
//!   **hữu hạn**; `str` nhận nguyên văn (kể cả `=`/dấu cách). Tách `:` rồi `=` ở lần
//!   xuất hiện **đầu tiên**.
//!
//! # Quy tắc parse
//!
//! - `--` lần đầu dừng phân tích; mọi token sau (kể cả `--`) là vị trí.
//! - `--long`, `--long=value`, `--long value`; `-s`, `-sVALUE`, `-s value`;
//!   gộp cờ ngắn `-abc`; short cần giá trị kết thúc nhóm và lấy phần còn lại của token
//!   (nếu có) hoặc token kế tiếp.
//! - Option lặp: cờ giữ `true`, có giá trị **last-wins**.
//! - Token bắt đầu `-` không khớp short đã khai báo nhưng parse được `i64`/`f64`
//!   (vd `-5`, `-1.5`) ⇒ **vị trí**; còn lại ⇒ lỗi "tuỳ chọn ngắn không rõ".
//! - `--flag=...` ⇒ lỗi; thiếu giá trị (hết argv hoặc token kế là `--`) ⇒ lỗi.
//! - `--x=` với `str` ⇒ chuỗi rỗng hợp lệ; `int`/`float` ⇒ lỗi.

use crate::value::Value;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Flag,
    Str,
    Int,
    Float,
}

struct Opt {
    long: String,
    short: Option<char>,
    kind: Kind,
    default: Option<String>,
}

fn spec_loi(raw: &str, msg: impl AsRef<str>) -> String {
    format!("spec `{raw}`: {}", msg.as_ref())
}

fn parse_specs(list: &[String]) -> Result<Vec<Opt>, String> {
    let mut out: Vec<Opt> = Vec::with_capacity(list.len());
    let mut longs = std::collections::HashSet::new();
    let mut shorts = std::collections::HashSet::new();
    for raw in list {
        let (names, rest) = raw
            .split_once(':')
            .ok_or_else(|| spec_loi(raw, "thiếu `:` giữa tên và kiểu"))?;
        let (kind_txt, default) = match rest.split_once('=') {
            Some((k, d)) => (k, Some(d.to_string())),
            None => (rest, None),
        };
        let kind = match kind_txt {
            "flag" => Kind::Flag,
            "str" => Kind::Str,
            "int" => Kind::Int,
            "float" => Kind::Float,
            other => return Err(spec_loi(raw, format!("kiểu `{other}` không hợp lệ"))),
        };
        let mut parts = names.split('|');
        let long = parts.next().unwrap_or("");
        if long.is_empty()
            || !long.starts_with(|c: char| c.is_ascii_alphabetic())
            || !long
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Err(spec_loi(
                raw,
                "tên dài phải bắt đầu bằng chữ cái ASCII và chỉ chứa `[A-Za-z0-9_-]`",
            ));
        }
        let short = match parts.next() {
            Some(s) => {
                let mut it = s.chars();
                let c = it.next().ok_or_else(|| spec_loi(raw, "short rỗng"))?;
                if it.next().is_some() || !c.is_ascii_alphanumeric() {
                    return Err(spec_loi(raw, "short phải là đúng một ký tự ASCII chữ/số"));
                }
                Some(c)
            }
            None => None,
        };
        if parts.next().is_some() {
            return Err(spec_loi(raw, "quá hai tên (dài|ngắn)"));
        }
        if !longs.insert(long.to_string()) {
            return Err(spec_loi(raw, format!("trùng tên dài `{long}`")));
        }
        if let Some(c) = short {
            if !shorts.insert(c) {
                return Err(spec_loi(raw, format!("trùng short `-{c}`")));
            }
        }
        if let Some(d) = default.as_deref() {
            match kind {
                Kind::Flag => {
                    if d != "true" && d != "false" {
                        return Err(spec_loi(raw, "default của `flag` phải là `true`/`false`"));
                    }
                }
                Kind::Int => {
                    d.parse::<i64>()
                        .map_err(|_| spec_loi(raw, format!("default `{d}` không phải int")))?;
                }
                Kind::Float => {
                    let f = d
                        .parse::<f64>()
                        .map_err(|_| spec_loi(raw, format!("default `{d}` không phải float")))?;
                    if !f.is_finite() {
                        return Err(spec_loi(raw, "default float phải hữu hạn"));
                    }
                }
                Kind::Str => {}
            }
        }
        out.push(Opt {
            long: long.to_string(),
            short,
            kind,
            default,
        });
    }
    Ok(out)
}

fn json_than(v: Value) -> Value {
    match v {
        Value::Int(n) => Value::enum_val("Json", "Num", vec![Value::Int(n)]),
        Value::Float(f) => Value::enum_val("Json", "Num", vec![Value::Float(f)]),
        Value::Str(s) => Value::enum_val("Json", "Str", vec![Value::Str(s)]),
        Value::Bool(b) => Value::enum_val("Json", "Bool", vec![Value::Bool(b)]),
        other => other,
    }
}

fn json_obj(pairs: Vec<(String, Value)>) -> Value {
    Value::enum_val(
        "Json",
        "Obj",
        vec![Value::map(
            pairs.into_iter().map(|(k, v)| (Value::Str(k), v)).collect(),
        )],
    )
}

fn json_num(v: &str, name: &str, kind: Kind) -> Result<Value, String> {
    match kind {
        Kind::Int => v
            .parse::<i64>()
            .map(Value::Int)
            .map_err(|_| format!("tuỳ chọn `{name}` cần số nguyên, được `{v}`")),
        Kind::Float => {
            let f = v
                .parse::<f64>()
                .map_err(|_| format!("tuỳ chọn `{name}` cần số thực, được `{v}`"))?;
            if !f.is_finite() {
                return Err(format!("tuỳ chọn `{name}` cần số thực hữu hạn, được `{v}`"));
            }
            Ok(Value::Float(f))
        }
        Kind::Str => Ok(Value::Str(v.to_string())),
        Kind::Flag => unreachable!("flag không đi qua json_num"),
    }
}

fn default_value(o: &Opt) -> Option<Value> {
    let d = o.default.as_deref()?;
    Some(match o.kind {
        Kind::Flag => Value::Bool(d == "true"),
        Kind::Str => Value::Str(d.to_string()),
        Kind::Int => Value::Int(d.parse().expect("đã validate")),
        Kind::Float => Value::Float(d.parse().expect("đã validate")),
    })
}

fn so_am(s: &str) -> bool {
    s.parse::<i64>().is_ok() || s.parse::<f64>().is_ok_and(|f| f.is_finite())
}

/// Phân tích `argv` theo `spec`; lỗi spec/argv ⇒ `Err` (dispatch đổi thành `Err(Error)`).
pub fn parse(argv: &[String], spec: &[String]) -> Result<Value, String> {
    let opts = parse_specs(spec)?;
    let mut positionals: Vec<Value> = Vec::new();
    let mut flags: Vec<(String, bool)> = opts
        .iter()
        .filter(|o| o.kind == Kind::Flag)
        .map(|o| (o.long.clone(), matches!(o.default.as_deref(), Some("true"))))
        .collect();
    let mut values: Vec<(String, Value)> = opts
        .iter()
        .filter(|o| o.kind != Kind::Flag)
        .filter_map(|o| default_value(o).map(|v| (o.long.clone(), v)))
        .collect();

    let mut i = 0usize;
    let mut het_tuy_chon = false;
    while i < argv.len() {
        let tok = &argv[i];
        if het_tuy_chon {
            positionals.push(Value::Str(tok.clone()));
            i += 1;
            continue;
        }
        if tok == "--" {
            het_tuy_chon = true;
            i += 1;
            continue;
        }
        if let Some(rest) = tok.strip_prefix("--") {
            let (name, attached) = match rest.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (rest, None),
            };
            let o = opts
                .iter()
                .find(|o| o.long == name)
                .ok_or_else(|| format!("tuỳ chọn không rõ `--{name}`"))?;
            if o.kind == Kind::Flag {
                if attached.is_some() {
                    return Err(format!("cờ `--{name}` không nhận giá trị"));
                }
                if let Some(f) = flags.iter_mut().find(|(n, _)| n == name) {
                    f.1 = true;
                }
            } else {
                let v = match attached {
                    Some(v) => v,
                    None => {
                        if i + 1 >= argv.len() || argv[i + 1] == "--" {
                            return Err(format!("tuỳ chọn `--{name}` thiếu giá trị"));
                        }
                        i += 1;
                        argv[i].clone()
                    }
                };
                let val = json_num(&v, name, o.kind)?;
                set_value(&mut values, name, val);
            }
            i += 1;
            continue;
        }
        if tok.len() > 1 && tok.starts_with('-') {
            let chars: Vec<char> = tok.chars().collect();
            let first = chars[1];
            let co_short = opts.iter().any(|o| o.short == Some(first));
            if !co_short && so_am(tok) {
                positionals.push(Value::Str(tok.clone()));
                i += 1;
                continue;
            }
            let mut j = 1usize;
            let mut an_them = false;
            while j < chars.len() {
                let c = chars[j];
                let o = opts
                    .iter()
                    .find(|o| o.short == Some(c))
                    .ok_or_else(|| format!("tuỳ chọn ngắn không rõ `-{c}`"))?;
                if o.kind == Kind::Flag {
                    if let Some(f) = flags.iter_mut().find(|(n, _)| *n == o.long) {
                        f.1 = true;
                    }
                    j += 1;
                    continue;
                }
                let con_lai: String = chars[j + 1..].iter().collect();
                let v = if !con_lai.is_empty() {
                    con_lai
                } else {
                    if i + 1 >= argv.len() || argv[i + 1] == "--" {
                        return Err(format!("tuỳ chọn `-{c}` thiếu giá trị"));
                    }
                    an_them = true;
                    argv[i + 1].clone()
                };
                let val = json_num(&v, &o.long, o.kind)?;
                set_value(&mut values, &o.long, val);
                j = chars.len();
            }
            if an_them {
                i += 1;
            }
            i += 1;
            continue;
        }
        positionals.push(Value::Str(tok.clone()));
        i += 1;
    }

    Ok(json_obj(vec![
        (
            "positionals".to_string(),
            Value::enum_val(
                "Json",
                "Arr",
                vec![Value::list(
                    positionals.into_iter().map(json_than).collect(),
                )],
            ),
        ),
        (
            "flags".to_string(),
            json_obj(
                flags
                    .into_iter()
                    .map(|(n, b)| (n, json_than(Value::Bool(b))))
                    .collect(),
            ),
        ),
        (
            "values".to_string(),
            json_obj(values.into_iter().map(|(n, v)| (n, json_than(v))).collect()),
        ),
    ]))
}

fn set_value(values: &mut Vec<(String, Value)>, name: &str, v: Value) {
    if let Some(slot) = values.iter_mut().find(|(n, _)| n == name) {
        slot.1 = v;
    } else {
        values.push((name.to_string(), v));
    }
}

fn mo_ta(kind: Kind) -> &'static str {
    match kind {
        Kind::Flag => "",
        Kind::Str => "<chuỗi>",
        Kind::Int => "<số nguyên>",
        Kind::Float => "<số thực>",
    }
}

/// Sinh hướng dẫn dùng **tất định** theo thứ tự `spec`; spec sai ⇒ `"Lỗi spec: …"`.
pub fn help(program: &str, spec: &[String]) -> String {
    let opts = match parse_specs(spec) {
        Ok(o) => o,
        Err(e) => return format!("Lỗi spec: {e}\n"),
    };
    let mut trai: Vec<String> = Vec::with_capacity(opts.len());
    let mut phai: Vec<String> = Vec::with_capacity(opts.len());
    for o in &opts {
        let ten = match o.short {
            Some(c) => format!("-{c}, --{}", o.long),
            None => format!("    --{}", o.long),
        };
        let mt = mo_ta(o.kind);
        let mut left = ten;
        if !mt.is_empty() {
            left.push(' ');
            left.push_str(mt);
        }
        trai.push(left);
        let mut right = String::new();
        if let Some(d) = &o.default {
            match o.kind {
                Kind::Flag => {
                    if d == "true" {
                        right.push_str("(mặc định: có)");
                    }
                }
                _ => {
                    right.push_str("(mặc định: ");
                    right.push_str(d);
                    right.push(')');
                }
            }
        }
        phai.push(right);
    }
    let rong = trai.iter().map(|s| s.chars().count()).max().unwrap_or(0);
    let mut out = format!("Cách dùng: {program} [TÙY CHỌN] [ĐỐI SỐ]\n\nTùy chọn:\n");
    if opts.is_empty() {
        out.push_str("  (không có)\n");
        return out;
    }
    for (l, r) in trai.iter().zip(phai.iter()) {
        out.push_str("  ");
        out.push_str(l);
        if !r.is_empty() {
            let pad = rong - l.chars().count() + 2;
            out.push_str(&" ".repeat(pad));
            out.push_str(r);
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sv(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn obj(v: &Value) -> &crate::value::VisMap {
        let Some((e, variant, args)) = v.as_enum() else {
            panic!("không phải enum");
        };
        assert_eq!(e, "Json");
        assert_eq!(variant, "Obj");
        match &args[0] {
            Value::Map(m) => m,
            other => panic!("Obj cần map, được {}", other.show()),
        }
    }

    fn get<'a>(v: &'a Value, k: &str) -> &'a Value {
        obj(v).get_str(k).unwrap_or_else(|| panic!("thiếu `{k}`"))
    }

    fn arr(v: &Value) -> &[Value] {
        match v {
            Value::List(xs) => xs,
            other => panic!("cần list, được {}", other.show()),
        }
    }

    fn strs(v: &Value) -> Vec<String> {
        let Some((en, var, a)) = v.as_enum() else {
            panic!("cần Json.Arr, được {}", v.show());
        };
        assert!(
            en == "Json" && var == "Arr",
            "cần Json.Arr, được {en}.{var}"
        );
        arr(&a[0])
            .iter()
            .map(|x| {
                let Some((_, var, a)) = x.as_enum() else {
                    panic!("phần tử phải là Json.Str");
                };
                assert_eq!(var, "Str");
                match a.first() {
                    Some(Value::Str(s)) => s.clone(),
                    other => panic!("cần str, được {other:?}"),
                }
            })
            .collect()
    }

    fn flag(v: &Value, k: &str) -> bool {
        let node = get(get(v, "flags"), k);
        let Some((en, var, a)) = node.as_enum() else {
            panic!("flag `{k}` không phải Json: {}", node.show());
        };
        assert_eq!(en, "Json");
        assert_eq!(var, "Bool");
        match a.first() {
            Some(Value::Bool(b)) => *b,
            other => panic!("flag `{k}`: {other:?}"),
        }
    }

    fn val<'a>(v: &'a Value, k: &str) -> &'a Value {
        get(get(v, "values"), k)
    }

    #[test]
    fn parse_long_short_gop_va_vi_tri() {
        let spec = sv(&[
            "verbose|v:flag",
            "port|p:int=80",
            "out|o:str",
            "mode:str=fast",
        ]);
        let argv = sv(&[
            "-v",
            "in.txt",
            "--port=8080",
            "-ofile.txt",
            "--mode",
            "slow",
            "x",
            "-q",
        ]);
        let e = parse(&argv, &spec).unwrap_err();
        assert!(e.contains("`-q`"), "{e}");

        let argv = sv(&[
            "-v",
            "in.txt",
            "--port=8080",
            "-ofile.txt",
            "--mode",
            "slow",
            "x",
            "--",
            "--port",
        ]);
        let r = parse(&argv, &spec).unwrap();
        assert_eq!(strs(get(&r, "positionals")), sv(&["in.txt", "x", "--port"]));
        assert!(flag(&r, "verbose"));
        assert_eq!(val(&r, "port").show(), "Num(8080)");
        assert_eq!(val(&r, "out").show(), "Str(file.txt)");
        assert_eq!(val(&r, "mode").show(), "Str(slow)");
    }

    #[test]
    fn mac_dinh_va_last_wins() {
        let spec = sv(&["v|v:flag", "port|p:int=80", "m:str"]);
        let r = parse(
            &sv(&["-v", "--port", "1", "-p", "2", "--m=a", "--m", "b"]),
            &spec,
        )
        .unwrap();
        assert!(flag(&r, "v"));
        assert_eq!(val(&r, "port").show(), "Num(2)");
        assert_eq!(val(&r, "m").show(), "Str(b)");
    }

    #[test]
    fn loi_long_short_thieu_gia_tri_va_kieu() {
        let spec = sv(&["p|p:int", "f:flag", "s:str", "x:float"]);
        assert!(parse(&sv(&["--zzz"]), &spec).unwrap_err().contains("--zzz"));
        assert!(parse(&sv(&["-z"]), &spec).unwrap_err().contains("-z"));
        assert!(parse(&sv(&["--p"]), &spec).unwrap_err().contains("thiếu"));
        assert!(parse(&sv(&["-p", "--"]), &spec)
            .unwrap_err()
            .contains("thiếu"));
        assert!(parse(&sv(&["--p=x"]), &spec)
            .unwrap_err()
            .contains("số nguyên"));
        assert!(parse(&sv(&["--f=true"]), &spec)
            .unwrap_err()
            .contains("không nhận"));
        assert!(parse(&sv(&["--x", "inf"]), &spec)
            .unwrap_err()
            .contains("hữu hạn"));
        assert!(parse(&sv(&["--x="]), &spec)
            .unwrap_err()
            .contains("số thực"));
        let r = parse(&sv(&["--s="]), &spec).unwrap();
        assert_eq!(val(&r, "s").show(), "Str()");
    }

    #[test]
    fn so_am_va_token_giong_short() {
        let spec = sv(&["n|n:int", "five|5:flag"]);
        // `-5` khớp short `5` đã khai báo ⇒ là cờ, không phải vị trí.
        let r = parse(&sv(&["-5"]), &spec).unwrap();
        assert!(flag(&r, "five"));
        // Không khai báo short số ⇒ số âm là vị trí.
        let spec2 = sv(&["n|n:int"]);
        let r = parse(&sv(&["-5", "-1.5", "-n", "-3"]), &spec2).unwrap();
        assert_eq!(strs(get(&r, "positionals")), sv(&["-5", "-1.5"]));
        assert_eq!(val(&r, "n").show(), "Num(-3)");
        // **ST-1068**: `-inf`/`-nan`/`-1e999` không phải số hữu hạn ⇒ không được coi là số âm.
        for bad in ["-inf", "-nan", "-1e999", "-infinity"] {
            assert!(
                parse(&sv(&[bad]), &spec2).is_err(),
                "`{bad}` phải bị từ chối như tuỳ chọn ngắn lạ, không nuốt thành positional"
            );
        }
    }

    #[test]
    fn gop_short_ket_thuc_boi_option_can_gia_tri() {
        let spec = sv(&["a|a:flag", "b|b:flag", "p|p:int"]);
        let r = parse(&sv(&["-abp8080"]), &spec).unwrap();
        assert!(flag(&r, "a"));
        assert!(flag(&r, "b"));
        assert_eq!(val(&r, "p").show(), "Num(8080)");
        let r = parse(&sv(&["-abp", "9"]), &spec).unwrap();
        assert_eq!(val(&r, "p").show(), "Num(9)");
        assert!(parse(&sv(&["-ap"]), &spec).unwrap_err().contains("thiếu"));
    }

    #[test]
    fn spec_sai_tra_loi() {
        assert!(parse(&sv(&[]), &sv(&["abc"]))
            .unwrap_err()
            .contains("thiếu `:`"));
        assert!(parse(&sv(&[]), &sv(&["a:bool"]))
            .unwrap_err()
            .contains("kiểu"));
        assert!(parse(&sv(&[]), &sv(&["1a:flag"]))
            .unwrap_err()
            .contains("chữ cái"));
        assert!(parse(&sv(&[]), &sv(&["a|xy:flag"]))
            .unwrap_err()
            .contains("short"));
        assert!(parse(&sv(&[]), &sv(&["a|x|y:flag"]))
            .unwrap_err()
            .contains("quá hai"));
        assert!(parse(&sv(&[]), &sv(&["a:flag", "a:str"]))
            .unwrap_err()
            .contains("trùng tên dài"));
        assert!(parse(&sv(&[]), &sv(&["a|x:flag", "b|x:flag"]))
            .unwrap_err()
            .contains("trùng short"));
        assert!(parse(&sv(&[]), &sv(&["a:int=x"]))
            .unwrap_err()
            .contains("int"));
        assert!(parse(&sv(&[]), &sv(&["a:flag=yes"]))
            .unwrap_err()
            .contains("true"));
        assert!(parse(&sv(&[]), &sv(&["a:float=inf"]))
            .unwrap_err()
            .contains("hữu hạn"));
    }

    #[test]
    fn help_golden_va_spec_rong() {
        let spec = sv(&["verbose|v:flag", "port|p:int=8080", "mode:str=fast"]);
        let h = help("vis", &spec);
        assert_eq!(
            h,
            "Cách dùng: vis [TÙY CHỌN] [ĐỐI SỐ]\n\nTùy chọn:\n  -v, --verbose\n  -p, --port <số nguyên>  (mặc định: 8080)\n      --mode <chuỗi>      (mặc định: fast)\n"
        );
        assert_eq!(
            help("prog", &[]),
            "Cách dùng: prog [TÙY CHỌN] [ĐỐI SỐ]\n\nTùy chọn:\n  (không có)\n"
        );
        assert!(help("vis", &sv(&["bad"])).starts_with("Lỗi spec: "));
    }
}
