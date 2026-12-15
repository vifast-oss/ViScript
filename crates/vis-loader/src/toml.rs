// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026)** — parser TOML nhỏ, thuần Rust (0 phụ thuộc ngoài).
//!
//! Dùng chung cho `vis.toml` (`vis-pkg`) và `vis.lock` v4 (`lock_meta`): đủ bảng `[a.b]`,
//! mảng bảng `[[package]]`, mảng nhiều dòng, bảng nội tuyến, chuỗi có escape (`\"`, `\\`,
//! `\n`, `\r`, `\t`, `\uXXXX`, `\UXXXXXXXX`), chuỗi literal `'…'`, bool và số nguyên; comment
//! cuối dòng ngoài chuỗi. Không hỗ trợ float/ngày giờ — cấu hình ViScript không dùng.

use std::collections::BTreeMap;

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

/// **ST-890** — trần lồng giá trị (mảng/bảng nội tuyến), cùng tinh thần `JSON_MAX_DEPTH=64`.
const MAX_DO_SAU: usize = 64;
/// **ST-890** — trần số đoạn trong một đường khoá chấm (`a.b.c…`).
const MAX_DO_DAI_DUONG: usize = 64;
/// **ST-1093** — trần tổng số giá trị/node TOML (chặn khuếch đại RAM từ vis.lock/vis.toml 16 MiB).
const MAX_NODE: usize = 1_000_000;

/// Phân tích toàn bộ văn bản TOML thành bảng gốc.
pub fn parse(src: &str) -> Result<Table, String> {
    let mut p = P {
        s: src,
        i: 0,
        line: 1,
        node: 0,
    };
    let mut root = Table::new();
    let mut cur = Cur::Tbl(Vec::new());
    loop {
        p.bo_qua_ws_va_comment();
        if p.het() {
            break;
        }
        // bỏ xuống dòng giữa các câu
        let mut co = false;
        while let Some(c) = p.peek() {
            if c == '\n' || c == '\r' {
                p.bump();
                co = true;
            } else if c == ' ' || c == '\t' {
                p.bump();
            } else if c == '#' {
                p.bo_comment();
            } else {
                break;
            }
        }
        if co {
            p.bo_qua_ws_va_comment();
        }
        if p.het() {
            break;
        }
        if p.peek() == Some('[') {
            p.mo_dau_bang(&mut root, &mut cur)?;
        } else {
            let duong = p.doc_key_path()?;
            p.bo_qua_hspace();
            p.expect('=', "`=` sau khoá")?;
            p.bo_qua_hspace();
            let v = p.doc_val(0)?;
            p.bo_qua_hspace();
            if p.peek() == Some('#') {
                p.bo_comment();
            }
            if !p.het() && p.peek() != Some('\n') && p.peek() != Some('\r') {
                return Err(p.loi("còn ký tự lạ sau giá trị"));
            }
            let bang = cur.bang_mut(&mut root)?;
            chen_duong(bang, &duong, v).map_err(|e| p.loi(&e))?;
        }
    }
    Ok(root)
}

enum Cur {
    Tbl(Vec<String>),
    Arr(Vec<String>, usize),
}

impl Cur {
    fn bang_mut<'a>(&self, root: &'a mut Table) -> Result<&'a mut Table, String> {
        match self {
            Cur::Tbl(p) => di_bang(root, p),
            Cur::Arr(p, idx) => {
                let Some((last, cha)) = p.split_last() else {
                    return Err("bảng mảng rỗng".to_string());
                };
                let cha = di_bang(root, cha)?;
                let Some(Val::Arr(ds)) = cha.get_mut(last) else {
                    return Err(format!("`{last}` không phải mảng bảng"));
                };
                match ds.get_mut(*idx) {
                    Some(Val::Tbl(el)) => Ok(el),
                    _ => Err("phần tử mảng không phải bảng".to_string()),
                }
            }
        }
    }
}

fn di_bang<'a>(root: &'a mut Table, path: &[String]) -> Result<&'a mut Table, String> {
    let mut t = root;
    for p in path {
        let next = t.entry(p.clone()).or_insert_with(|| Val::Tbl(Table::new()));
        match next {
            Val::Tbl(b) => t = b,
            _ => return Err(format!("`{p}` không phải bảng")),
        }
    }
    Ok(t)
}

fn chen_duong(t: &mut Table, path: &[String], v: Val) -> Result<(), String> {
    if path.is_empty() {
        return Err("khoá rỗng".to_string());
    }
    let mut cur = t;
    for k in &path[..path.len() - 1] {
        let next = cur
            .entry(k.clone())
            .or_insert_with(|| Val::Tbl(Table::new()));
        match next {
            Val::Tbl(b) => cur = b,
            _ => return Err(format!("`{k}` không phải bảng")),
        }
    }
    let last = &path[path.len() - 1];
    if cur.contains_key(last) {
        return Err(format!("khoá `{last}` lặp lại"));
    }
    cur.insert(last.clone(), v);
    Ok(())
}

struct P<'a> {
    s: &'a str,
    i: usize,
    line: usize,
    node: usize,
}

impl P<'_> {
    fn het(&self) -> bool {
        self.i >= self.s.len()
    }

    fn peek(&self) -> Option<char> {
        self.s[self.i..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.i += c.len_utf8();
        if c == '\n' {
            self.line += 1;
        }
        Some(c)
    }

    fn loi(&self, m: &str) -> String {
        format!("TOML dòng {}: {m}", self.line)
    }

    fn expect(&mut self, c: char, mo_ta: &str) -> Result<(), String> {
        if self.peek() == Some(c) {
            self.bump();
            Ok(())
        } else {
            Err(self.loi(&format!("cần {mo_ta}")))
        }
    }

    fn bo_qua_hspace(&mut self) {
        while matches!(self.peek(), Some(' ') | Some('\t')) {
            self.bump();
        }
    }

    fn bo_comment(&mut self) {
        while let Some(c) = self.peek() {
            if c == '\n' {
                break;
            }
            self.bump();
        }
    }

    fn bo_qua_ws_va_comment(&mut self) {
        loop {
            match self.peek() {
                Some(' ') | Some('\t') | Some('\r') | Some('\n') => {
                    self.bump();
                }
                Some('#') => self.bo_comment(),
                _ => break,
            }
        }
    }

    fn mo_dau_bang(&mut self, root: &mut Table, cur: &mut Cur) -> Result<(), String> {
        self.expect('[', "`[`")?;
        let la_mang = if self.peek() == Some('[') {
            self.bump();
            true
        } else {
            false
        };
        self.bo_qua_hspace();
        let duong = self.doc_key_path()?;
        self.bo_qua_hspace();
        self.expect(']', "`]` đóng bảng")?;
        if la_mang {
            self.expect(']', "`]]` đóng mảng bảng")?;
        }
        // khoảng trắng + comment cuối dòng
        self.bo_qua_hspace();
        if self.peek() == Some('#') {
            self.bo_comment();
        }
        if !self.het() && self.peek() != Some('\n') && self.peek() != Some('\r') {
            return Err(self.loi("còn ký tự lạ sau tiêu đề bảng"));
        }
        if la_mang {
            if duong.is_empty() {
                return Err(self.loi("tên bảng rỗng"));
            }
            let cha = &duong[..duong.len() - 1];
            let ten = &duong[duong.len() - 1];
            let bang_cha = di_bang(root, cha).map_err(|e| self.loi(&e))?;
            let muc = bang_cha
                .entry(ten.clone())
                .or_insert_with(|| Val::Arr(Vec::new()));
            let Val::Arr(ds) = muc else {
                return Err(self.loi(&format!("`{ten}` không phải bảng mảng")));
            };
            self.dem_node()?;
            ds.push(Val::Tbl(Table::new()));
            *cur = Cur::Arr(duong.clone(), ds.len() - 1);
        } else {
            // **ST-1097**: tiêu đề bảng thường `[a]` cũng tạo node — đếm để trần tổng node kín.
            self.dem_node()?;
            let bang_cha = di_bang(root, &duong).map_err(|e| self.loi(&e))?;
            let _ = bang_cha;
            *cur = Cur::Tbl(duong);
        }
        Ok(())
    }

    fn doc_key_path(&mut self) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        loop {
            self.bo_qua_hspace();
            let k = self.doc_key_don()?;
            out.push(k);
            if out.len() > MAX_DO_DAI_DUONG {
                return Err(self.loi("đường khoá lồng quá sâu (tối đa 64 đoạn)"));
            }
            self.bo_qua_hspace();
            if self.peek() == Some('.') {
                self.bump();
                continue;
            }
            break;
        }
        Ok(out)
    }

    fn doc_key_don(&mut self) -> Result<String, String> {
        match self.peek() {
            Some('"') => self.doc_chuoi_basic(false),
            Some('\'') => self.doc_chuoi_literal(false),
            Some(c) if c.is_ascii_alphanumeric() || c == '_' || c == '-' => {
                let mut s = String::new();
                while let Some(c) = self.peek() {
                    if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                        s.push(c);
                        self.bump();
                    } else {
                        break;
                    }
                }
                Ok(s)
            }
            Some(c) => Err(self.loi(&format!("khoá không hợp lệ tại `{c}`"))),
            None => Err(self.loi("thiếu khoá")),
        }
    }

    fn dem_node(&mut self) -> Result<(), String> {
        self.node += 1;
        if self.node > MAX_NODE {
            return Err(self.loi(&format!("TOML vượt trần {MAX_NODE} node")));
        }
        Ok(())
    }

    fn doc_val(&mut self, sau: usize) -> Result<Val, String> {
        if sau > MAX_DO_SAU {
            return Err(self.loi("giá trị lồng quá sâu (tối đa 64 tầng)"));
        }
        self.dem_node()?;
        match self.peek() {
            Some('"') => {
                if self.s[self.i..].starts_with("\"\"\"") {
                    Ok(Val::Str(self.doc_chuoi_basic(true)?))
                } else {
                    Ok(Val::Str(self.doc_chuoi_basic(false)?))
                }
            }
            Some('\'') => {
                if self.s[self.i..].starts_with("'''") {
                    Ok(Val::Str(self.doc_chuoi_literal(true)?))
                } else {
                    Ok(Val::Str(self.doc_chuoi_literal(false)?))
                }
            }
            Some('[') => self.doc_mang(sau),
            Some('{') => self.doc_bang_noi_tuyet(sau),
            Some('t') if self.s[self.i..].starts_with("true") => {
                for _ in 0..4 {
                    self.bump();
                }
                self.kiem_ranh_tu()?;
                Ok(Val::Bool(true))
            }
            Some('f') if self.s[self.i..].starts_with("false") => {
                for _ in 0..5 {
                    self.bump();
                }
                self.kiem_ranh_tu()?;
                Ok(Val::Bool(false))
            }
            Some(c) if c == '-' || c == '+' || c.is_ascii_digit() => self.doc_so(),
            Some(c) => Err(self.loi(&format!("giá trị không hợp lệ tại `{c}`"))),
            None => Err(self.loi("thiếu giá trị")),
        }
    }

    fn kiem_ranh_tu(&self) -> Result<(), String> {
        match self.peek() {
            None => Ok(()),
            Some(c) if c.is_ascii_whitespace() || c == ',' || c == ']' || c == '}' || c == '#' => {
                Ok(())
            }
            Some(c) => Err(self.loi(&format!("ký tự `{c}` dính sau giá trị"))),
        }
    }

    fn doc_so(&mut self) -> Result<Val, String> {
        let mut s = String::new();
        if matches!(self.peek(), Some('+') | Some('-')) {
            s.push(self.bump().unwrap());
        }
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '_' {
                s.push(c);
                self.bump();
            } else {
                break;
            }
        }
        self.kiem_ranh_tu()?;
        if s.is_empty() || s == "+" || s == "-" {
            return Err(self.loi("số không hợp lệ"));
        }
        // **ST-1116**: cùng luật TOML/ST-1069 với parser core — `_` phải giữa hai chữ số,
        // không 0 đứng đầu (sau dấu); parser này chỉ nhận số nguyên thập phân.
        for (i, c) in s.char_indices() {
            if c == '_' {
                let truoc = s[..i]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_ascii_digit());
                let sau = s[i + 1..]
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_digit());
                if !truoc || !sau {
                    return Err(self.loi("gạch dưới `_` phải nằm giữa hai chữ số"));
                }
            }
        }
        let sach: String = s.chars().filter(|c| *c != '_').collect();
        let chu_so = sach.trim_start_matches(['+', '-']);
        if chu_so.len() > 1 && chu_so.starts_with('0') {
            return Err(self.loi("số nguyên không được có 0 đứng đầu"));
        }
        sach.parse::<i64>()
            .map(Val::Int)
            .map_err(|e| self.loi(&format!("số `{s}` không hợp lệ: {e}")))
    }

    fn doc_mang(&mut self, sau: usize) -> Result<Val, String> {
        self.expect('[', "`[`")?;
        let mut ds = Vec::new();
        loop {
            self.bo_qua_ws_va_comment();
            if self.peek() == Some(']') {
                self.bump();
                break;
            }
            let v = self.doc_val(sau + 1)?;
            ds.push(v);
            self.bo_qua_ws_va_comment();
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(']') => {
                    self.bump();
                    break;
                }
                Some(c) => return Err(self.loi(&format!("cần `,` hoặc `]` trong mảng, gặp `{c}`"))),
                None => return Err(self.loi("mảng chưa đóng")),
            }
        }
        Ok(Val::Arr(ds))
    }

    fn doc_bang_noi_tuyet(&mut self, sau: usize) -> Result<Val, String> {
        self.expect('{', "`{`")?;
        let mut t = Table::new();
        loop {
            self.bo_qua_ws_va_comment();
            if self.peek() == Some('}') {
                self.bump();
                break;
            }
            let duong = self.doc_key_path()?;
            self.bo_qua_hspace();
            self.expect('=', "`=` trong bảng nội tuyến")?;
            self.bo_qua_hspace();
            let v = self.doc_val(sau + 1)?;
            chen_duong(&mut t, &duong, v).map_err(|e| self.loi(&e))?;
            self.bo_qua_ws_va_comment();
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some('}') => {
                    self.bump();
                    break;
                }
                Some(c) => {
                    return Err(self.loi(&format!(
                        "cần `,` hoặc `}}` trong bảng nội tuyến, gặp `{c}`"
                    )))
                }
                None => return Err(self.loi("bảng nội tuyến chưa đóng")),
            }
        }
        Ok(Val::Tbl(t))
    }

    fn doc_chuoi_basic(&mut self, ba_nhay: bool) -> Result<String, String> {
        if ba_nhay {
            for _ in 0..3 {
                self.bump();
            }
            // **ST-1167**: chỉ nuốt LF/CRLF sau mở triple quote, không nuốt CR đơn.
            if self.s[self.i..].starts_with("\r\n") {
                self.bump();
                self.bump();
            } else if self.peek() == Some('\n') {
                self.bump();
            }
        } else {
            self.bump();
        }
        let mut out = String::new();
        loop {
            match self.peek() {
                None => return Err(self.loi("chuỗi chưa đóng")),
                Some('"') => {
                    if ba_nhay {
                        if self.s[self.i..].starts_with("\"\"\"") {
                            for _ in 0..3 {
                                self.bump();
                            }
                            // cho phép 1–2 dấu " sát trước khi đóng (TOML cho phép tối đa 2)
                            return Ok(out);
                        }
                        out.push(self.bump().unwrap());
                    } else {
                        self.bump();
                        return Ok(out);
                    }
                }
                Some('\\') => {
                    self.bump();
                    let Some(e) = self.bump() else {
                        return Err(self.loi("escape cụt"));
                    };
                    match e {
                        'b' => out.push('\u{8}'),
                        't' => out.push('\t'),
                        'n' => out.push('\n'),
                        'f' => out.push('\u{c}'),
                        'r' => out.push('\r'),
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        'u' | 'U' => {
                            let n = if e == 'u' { 4 } else { 8 };
                            let mut ma = String::new();
                            for _ in 0..n {
                                match self.bump() {
                                    Some(c) if c.is_ascii_hexdigit() => ma.push(c),
                                    _ => return Err(self.loi("escape unicode không hợp lệ")),
                                }
                            }
                            let cp = u32::from_str_radix(&ma, 16)
                                .map_err(|_| self.loi("escape unicode không hợp lệ"))?;
                            let ch = char::from_u32(cp)
                                .ok_or_else(|| self.loi("escape unicode ngoài miền"))?;
                            out.push(ch);
                        }
                        _ => return Err(self.loi(&format!("escape lạ `\\{e}`"))),
                    }
                }
                Some('\n') if !ba_nhay => return Err(self.loi("chuỗi xuống dòng trái phép")),
                Some(c)
                    if (c < '\u{20}' && c != '\t' && c != '\n' && c != '\r') || c == '\u{7f}' =>
                {
                    return Err(self.loi("chuỗi chứa ký tự điều khiển"))
                }
                Some('\r') if !ba_nhay => return Err(self.loi("chuỗi xuống dòng trái phép")),
                Some('\r') if !self.s[self.i + 1..].starts_with('\n') => {
                    return Err(self.loi("chuỗi chứa CR đơn"))
                }
                Some(_) => out.push(self.bump().unwrap()),
            }
        }
    }

    fn doc_chuoi_literal(&mut self, ba_nhay: bool) -> Result<String, String> {
        let delim = if ba_nhay { "'''" } else { "'" };
        for _ in 0..delim.len() {
            self.bump();
        }
        if ba_nhay {
            // **ST-1167**: chỉ nuốt LF/CRLF sau mở triple quote, không nuốt CR đơn.
            if self.s[self.i..].starts_with("\r\n") {
                self.bump();
                self.bump();
            } else if self.peek() == Some('\n') {
                self.bump();
            }
        }
        let mut out = String::new();
        loop {
            if self.s[self.i..].starts_with(delim) {
                for _ in 0..delim.len() {
                    self.bump();
                }
                return Ok(out);
            }
            match self.peek() {
                None => return Err(self.loi("chuỗi literal chưa đóng")),
                Some('\n') if !ba_nhay => return Err(self.loi("chuỗi literal xuống dòng")),
                Some(c)
                    if (c < '\u{20}' && c != '\t' && c != '\n' && c != '\r') || c == '\u{7f}' =>
                {
                    return Err(self.loi("chuỗi literal chứa ký tự điều khiển"))
                }
                Some('\r') if !ba_nhay => return Err(self.loi("chuỗi literal xuống dòng")),
                Some('\r') if !self.s[self.i + 1..].starts_with('\n') => {
                    return Err(self.loi("chuỗi literal chứa CR đơn"))
                }
                Some(_) => out.push(self.bump().unwrap()),
            }
        }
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
    fn tu_choi_loi() {
        assert!(parse("a = \"x\n").is_err());
        assert!(parse("a = 1\na = 2\n").is_err());
        assert!(parse("[a\n").is_err());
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
        let dotted = format!("{}b = 1\n", "a.".repeat(100));
        let e = parse(&dotted).unwrap_err();
        assert!(e.contains("đường khoá"), "{e}");
        let header = format!("[{}]\nx = 1\n", vec!["a"; 100].join("."));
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
        let mut p = P {
            s: "[a]\n",
            i: 0,
            line: 1,
            node: MAX_NODE,
        };
        let mut root = Table::new();
        let mut cur = Cur::Tbl(Vec::new());
        let e2 = p.mo_dau_bang(&mut root, &mut cur).unwrap_err();
        assert!(e2.contains("trần"), "{e2}");
    }
}
