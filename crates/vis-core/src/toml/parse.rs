// SPDX-License-Identifier: MIT OR Apache-2.0
//! Parser TOML subset — tách khỏi `mod.rs` để giữ R1.

use std::collections::{BTreeMap, HashSet};

use super::Node;

/// Dấu phân cách khoá chuẩn hoá — không xuất hiện trong key thực dụng; tránh nhập nhằng
/// với `.` nằm trong key chuỗi (`"a.b" = 1`).
const SEP: char = '\u{1}';
/// **ST-893** — trần lồng giá trị và số đoạn đường khoá (cùng bậc JSON 128).
use crate::limits::{
    TOML_MAX_DEPTH as MAX_DO_SAU, TOML_MAX_KEY_PATH as MAX_DO_DAI_DUONG, TOML_MAX_NODES as MAX_NODE,
};

#[derive(Default)]
struct Ctx {
    /// Khoá chuẩn của mọi tiêu đề `[bảng]` đã gặp — trùng ⇒ lỗi (TOML 1.0).
    headers: HashSet<String>,
    /// Tiền tố bảng inline (và mảng chứa bảng inline) — **cấm** mở rộng bằng tiêu đề.
    sealed: HashSet<String>,
}

pub(super) fn parse(src: &str) -> Result<Node, String> {
    let mut p = Parser {
        s: src.as_bytes(),
        i: 0,
        node: 0,
    };
    let mut root = BTreeMap::new();
    let mut ctx = Ctx::default();
    let mut current: Vec<String> = Vec::new();
    loop {
        p.skip_ws_nl_comments();
        if p.eof() {
            break;
        }
        if p.peek() == b'[' {
            let array = p.starts_with(b"[[");
            p.i += if array { 2 } else { 1 };
            let path = p.parse_key_path()?;
            p.dem_node()?;
            p.skip_ws();
            if array {
                p.expect(b']')?;
                p.expect(b']')?;
                insert_array_table(&mut root, &path, &ctx.sealed)?;
            } else {
                p.expect(b']')?;
                let key = check_header(&root, &path, &ctx)?;
                let _ = table_mut(&mut root, &path)?;
                ctx.headers.insert(key);
            }
            p.skip_ws();
            if !p.eof() && p.peek() != b'\n' && p.peek() != b'\r' && p.peek() != b'#' {
                return Err(p.err("ký tự thừa sau tiêu đề bảng"));
            }
            current = path;
        } else {
            let key = p.parse_key_path()?;
            p.skip_ws();
            p.expect(b'=')?;
            p.skip_ws();
            let val = p.parse_value(0)?;
            let mut full = current.clone();
            full.extend(key);
            insert_value(&mut root, &full, val, &mut ctx.sealed)?;
            p.skip_ws();
            if !p.eof() && p.peek() != b'\n' && p.peek() != b'\r' && p.peek() != b'#' {
                return Err(p.err("ký tự thừa sau giá trị"));
            }
        }
    }
    Ok(Node::Table(root))
}

/// Dựng khoá chuẩn (có chỉ số phần tử mảng bảng) cho đường dẫn; đồng thời trả về
/// loại nút cuối nếu đã tồn tại.
fn canon_key<'a>(root: &'a BTreeMap<String, Node>, path: &[String]) -> (String, Option<&'a Node>) {
    let mut cur: Option<&BTreeMap<String, Node>> = Some(root);
    let mut key = String::new();
    let mut last_node: Option<&Node> = None;
    for seg in path {
        if !key.is_empty() {
            key.push(SEP);
        }
        match cur {
            Some(t) => match t.get(seg) {
                Some(Node::Arr(xs)) => {
                    let idx = xs.len().saturating_sub(1);
                    key.push_str(&format!("{seg}[{idx}]"));
                    last_node = xs.last();
                    cur = match xs.last() {
                        Some(Node::Table(next)) => Some(next),
                        _ => None,
                    };
                }
                Some(node) => {
                    key.push_str(seg);
                    last_node = Some(node);
                    cur = match node {
                        Node::Table(next) => Some(next),
                        _ => None,
                    };
                }
                None => {
                    key.push_str(seg);
                    last_node = None;
                    cur = None;
                }
            },
            None => {
                key.push_str(seg);
                last_node = None;
            }
        }
    }
    (key, last_node)
}

/// `true` nếu bất kỳ tiền tố chuẩn nào của `key` nằm trong `sealed`.
fn blocked_by_sealed(key: &str, sealed: &HashSet<String>) -> bool {
    let mut acc = String::new();
    for part in key.split(SEP) {
        if !acc.is_empty() {
            acc.push(SEP);
        }
        acc.push_str(part);
        if sealed.contains(&acc) {
            return true;
        }
    }
    false
}

fn check_header(
    root: &BTreeMap<String, Node>,
    path: &[String],
    ctx: &Ctx,
) -> Result<String, String> {
    let (key, _) = canon_key(root, path);
    if blocked_by_sealed(&key, &ctx.sealed) {
        return Err(format!(
            "bảng `{}` là inline table nên không thể mở rộng",
            path.join(".")
        ));
    }
    if ctx.headers.contains(&key) {
        return Err(format!("bảng `{}` được định nghĩa hai lần", path.join(".")));
    }
    // Nút cuối **thô** (chưa đi vào phần tử mảng): `[a]` sau `[[a]]` là sai.
    let mut cur = Some(root);
    let mut raw_last: Option<&Node> = None;
    for (i, seg) in path.iter().enumerate() {
        let Some(t) = cur else {
            raw_last = None;
            break;
        };
        let found = t.get(seg);
        if i + 1 == path.len() {
            raw_last = found;
            break;
        }
        cur = match found {
            Some(Node::Table(next)) => Some(next),
            Some(Node::Arr(xs)) => match xs.last() {
                Some(Node::Table(next)) => Some(next),
                _ => None,
            },
            _ => None,
        };
    }
    if matches!(raw_last, Some(Node::Arr(_))) {
        return Err(format!(
            "`{}` là mảng bảng, không thể mở bằng tiêu đề `[..]`",
            path.join(".")
        ));
    }
    Ok(key)
}

fn insert_value(
    root: &mut BTreeMap<String, Node>,
    full: &[String],
    val: Node,
    sealed: &mut HashSet<String>,
) -> Result<(), String> {
    let (last, parents) = full.split_last().ok_or("khoá rỗng")?;
    let key = {
        let (k, _) = canon_key(root, full);
        k
    };
    if blocked_by_sealed(&key, sealed) {
        return Err(format!(
            "không thể ghi vào bảng inline `{}`",
            full.join(".")
        ));
    }
    let table = table_mut(root, parents)?;
    if table.contains_key(last) {
        return Err(format!("khoá trùng `{last}`"));
    }
    if matches!(val, Node::Table(_) | Node::Arr(_)) {
        sealed.insert(key);
    }
    table.insert(last.clone(), val);
    Ok(())
}

fn table_mut<'a>(
    root: &'a mut BTreeMap<String, Node>,
    path: &[String],
) -> Result<&'a mut BTreeMap<String, Node>, String> {
    let mut cur = root;
    for seg in path {
        if !cur.contains_key(seg) {
            cur.insert(seg.clone(), Node::Table(BTreeMap::new()));
        }
        match cur.get_mut(seg).expect("vừa chèn") {
            Node::Table(t) => cur = t,
            Node::Arr(xs) => match xs.last_mut() {
                Some(Node::Table(t)) => cur = t,
                _ => return Err(format!("`{seg}` không phải bảng")),
            },
            _ => return Err(format!("`{seg}` đã là giá trị, không phải bảng")),
        }
    }
    Ok(cur)
}

fn insert_array_table(
    root: &mut BTreeMap<String, Node>,
    path: &[String],
    sealed: &HashSet<String>,
) -> Result<(), String> {
    let (key, _) = canon_key(root, path);
    if blocked_by_sealed(&key, sealed) {
        return Err(format!(
            "`{}` là bảng inline, không thể thành mảng bảng",
            path.join(".")
        ));
    }
    let (last, parents) = path.split_last().ok_or("tên bảng rỗng")?;
    let raw = path.join("\u{1}");
    if blocked_by_sealed(&raw, sealed) {
        return Err(format!(
            "`{}` là bảng inline, không thể thành mảng bảng",
            path.join(".")
        ));
    }
    let table = table_mut(root, parents)?;
    match table.get_mut(last) {
        None => {
            table.insert(last.clone(), Node::Arr(vec![Node::Table(BTreeMap::new())]));
        }
        Some(Node::Arr(xs)) => {
            if xs.iter().any(|x| !matches!(x, Node::Table(_))) {
                return Err(format!("`{last}` là mảng không phải bảng"));
            }
            xs.push(Node::Table(BTreeMap::new()));
        }
        Some(_) => {
            return Err(format!(
                "`{last}` đã được định nghĩa, không thể thành mảng bảng"
            ))
        }
    }
    Ok(())
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
    node: usize,
}

impl<'a> Parser<'a> {
    fn dem_node(&mut self) -> Result<(), String> {
        self.node += 1;
        if self.node > MAX_NODE {
            return Err(self.err(&format!("TOML vượt trần {MAX_NODE} node")));
        }
        Ok(())
    }
    fn eof(&self) -> bool {
        self.i >= self.s.len()
    }
    fn peek(&self) -> u8 {
        self.s.get(self.i).copied().unwrap_or(0)
    }
    fn starts_with(&self, p: &[u8]) -> bool {
        self.s[self.i..].starts_with(p)
    }
    fn err(&self, msg: &str) -> String {
        format!("TOML không hợp lệ ở byte {}: {msg}", self.i)
    }
    fn expect(&mut self, b: u8) -> Result<(), String> {
        if self.peek() == b {
            self.i += 1;
            Ok(())
        } else {
            Err(self.err(&format!("cần `{}`", b as char)))
        }
    }
    fn skip_ws(&mut self) {
        while matches!(self.peek(), b' ' | b'\t') {
            self.i += 1;
        }
    }
    fn skip_comment(&mut self) {
        if self.peek() == b'#' {
            while !self.eof() && self.peek() != b'\n' {
                self.i += 1;
            }
        }
    }
    fn skip_ws_nl_comments(&mut self) {
        loop {
            self.skip_ws();
            match self.peek() {
                b'\n' | b'\r' => self.i += 1,
                b'#' => self.skip_comment(),
                _ => break,
            }
        }
    }
    fn parse_key_path(&mut self) -> Result<Vec<String>, String> {
        let mut out = vec![self.parse_key()?];
        loop {
            self.skip_ws();
            if self.peek() != b'.' {
                break;
            }
            self.i += 1;
            self.skip_ws();
            if out.len() >= MAX_DO_DAI_DUONG {
                return Err(self.err("đường khoá lồng quá sâu (tối đa 128 đoạn)"));
            }
            out.push(self.parse_key()?);
        }
        Ok(out)
    }
    fn parse_key(&mut self) -> Result<String, String> {
        self.skip_ws();
        match self.peek() {
            b'"' => {
                self.i += 1;
                self.parse_basic_body(false)
            }
            b'\'' => {
                self.i += 1;
                self.parse_literal_body(false)
            }
            _ => {
                let start = self.i;
                while matches!(self.peek(), b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-') {
                    self.i += 1;
                }
                if self.i == start {
                    return Err(self.err("cần key"));
                }
                String::from_utf8(self.s[start..self.i].to_vec())
                    .map_err(|_| self.err("key không UTF-8"))
            }
        }
    }
    fn parse_value(&mut self, sau: usize) -> Result<Node, String> {
        if sau > MAX_DO_SAU {
            return Err(self.err("giá trị lồng quá sâu (tối đa 128 tầng)"));
        }
        self.dem_node()?;
        self.skip_ws_nl_comments();
        if self.peek().is_ascii_digit() {
            if let Some(kq) = self.thu_ngay_gio_toml()? {
                return Ok(Node::Str(kq));
            }
        }
        match self.peek() {
            b'"' => {
                if self.starts_with(b"\"\"\"") {
                    self.i += 3;
                    self.parse_basic_body(true).map(Node::Str)
                } else {
                    self.i += 1;
                    self.parse_basic_body(false).map(Node::Str)
                }
            }
            b'\'' => {
                if self.starts_with(b"'''") {
                    self.i += 3;
                    self.parse_literal_body(true).map(Node::Str)
                } else {
                    self.i += 1;
                    self.parse_literal_body(false).map(Node::Str)
                }
            }
            b'[' => self.parse_array(sau + 1),
            b'{' => self.parse_inline_table(sau + 1),
            b't' => {
                self.word("true")?;
                Ok(Node::Bool(true))
            }
            b'f' => {
                self.word("false")?;
                Ok(Node::Bool(false))
            }
            _ => self.parse_number(),
        }
    }
    /// **ST-1393**: đọc scalar ngày/giờ TOML (kể cả local date-time có dấu cách giữa ngày và giờ)
    /// trước khi rơi xuống `parse_number`; trả `None` nếu không khớp dạng ngày/giờ.
    fn thu_ngay_gio_toml(&mut self) -> Result<Option<String>, String> {
        let b = self.s;
        let start = self.i;
        let has =
            |at: usize, pat: &[u8]| b.len() >= at + pat.len() && &b[at..at + pat.len()] == pat;
        let digit = |at: usize| b.get(at).is_some_and(u8::is_ascii_digit);
        let la_ngay = has(start, b"")
            && digit(start)
            && digit(start + 1)
            && digit(start + 2)
            && digit(start + 3)
            && b.get(start + 4) == Some(&b'-')
            && digit(start + 5)
            && digit(start + 6)
            && b.get(start + 7) == Some(&b'-')
            && digit(start + 8)
            && digit(start + 9);
        let la_gio = digit(start)
            && digit(start + 1)
            && b.get(start + 2) == Some(&b':')
            && digit(start + 3)
            && digit(start + 4)
            && b.get(start + 5) == Some(&b':')
            && digit(start + 6)
            && digit(start + 7);
        let mut end;
        if la_ngay {
            end = start + 10;
            let co_gio = self
                .s
                .get(end)
                .is_some_and(|c| matches!(c, b'T' | b't' | b' '))
                && digit(end + 1)
                && digit(end + 2)
                && self.s.get(end + 3) == Some(&b':');
            if co_gio {
                end += 1;
                end += 8;
                if self.s.get(end) == Some(&b'.') && digit(end + 1) {
                    end += 1;
                    while digit(end) {
                        end += 1;
                    }
                }
                if self.s.get(end).is_some_and(|c| matches!(c, b'Z' | b'z')) {
                    end += 1;
                } else if self.s.get(end).is_some_and(|c| matches!(c, b'+' | b'-'))
                    && digit(end + 1)
                    && digit(end + 2)
                    && self.s.get(end + 3) == Some(&b':')
                    && digit(end + 4)
                    && digit(end + 5)
                {
                    end += 6;
                }
            }
        } else if la_gio {
            end = start + 8;
            if self.s.get(end) == Some(&b'.') && digit(end + 1) {
                end += 1;
                while digit(end) {
                    end += 1;
                }
            }
        } else {
            return Ok(None);
        }
        let raw = std::str::from_utf8(&self.s[start..end])
            .map_err(|_| self.err("ngày/giờ không UTF-8"))?;
        match crate::timeval::normalize_toml_datetime(raw) {
            Some(Ok(canon)) => {
                self.i = end;
                Ok(Some(canon))
            }
            Some(Err(e)) => Err(self.err(&format!("date/time không hợp lệ ({e})"))),
            None => Ok(None),
        }
    }
    fn word(&mut self, w: &str) -> Result<(), String> {
        if self.starts_with(w.as_bytes()) {
            self.i += w.len();
            Ok(())
        } else {
            Err(self.err("từ khoá không hợp lệ"))
        }
    }
    fn parse_array(&mut self, sau: usize) -> Result<Node, String> {
        self.expect(b'[')?;
        let mut out = Vec::new();
        loop {
            self.skip_ws_nl_comments();
            if self.peek() == b']' {
                self.i += 1;
                break;
            }
            out.push(self.parse_value(sau)?);
            self.skip_ws_nl_comments();
            match self.peek() {
                b',' => {
                    self.i += 1;
                }
                b']' => {
                    self.i += 1;
                    break;
                }
                _ => return Err(self.err("cần `,` hoặc `]` trong array")),
            }
        }
        Ok(Node::Arr(out))
    }
    fn parse_inline_table(&mut self, sau: usize) -> Result<Node, String> {
        self.expect(b'{')?;
        let mut map = BTreeMap::new();
        loop {
            self.skip_ws_nl_comments();
            if self.peek() == b'}' {
                self.i += 1;
                break;
            }
            let key = self.parse_key_path()?;
            self.skip_ws();
            self.expect(b'=')?;
            self.skip_ws();
            let val = self.parse_value(sau)?;
            insert_inline(&mut map, &key, val)?;
            self.skip_ws_nl_comments();
            match self.peek() {
                b',' => {
                    self.i += 1;
                }
                b'}' => {
                    self.i += 1;
                    break;
                }
                _ => return Err(self.err("cần `,` hoặc `}` trong inline table")),
            }
        }
        Ok(Node::Table(map))
    }
    fn parse_number(&mut self) -> Result<Node, String> {
        let start = self.i;
        while !self.eof()
            && !matches!(
                self.peek(),
                b' ' | b'\t' | b'\r' | b'\n' | b',' | b']' | b'}' | b'#'
            )
        {
            self.i += 1;
        }
        let raw =
            std::str::from_utf8(&self.s[start..self.i]).map_err(|_| self.err("số không UTF-8"))?;
        // **ST-1069**: chỉ tối đa một dấu đầu; hex/oct/bin không nhận dấu; `_` chỉ giữa hai chữ số.
        let sau_dau = raw.strip_prefix(['+', '-']).unwrap_or(raw);
        if sau_dau.is_empty() {
            return Err(self.err("cần giá trị"));
        }
        if sau_dau.starts_with(['+', '-']) {
            return Err(self.err("số có nhiều dấu đầu"));
        }
        let co_dau = sau_dau.len() != raw.len();
        let la_hex = sau_dau.starts_with("0x");
        let la_oct = sau_dau.starts_with("0o");
        let la_bin = sau_dau.starts_with("0b");
        if co_dau && (la_hex || la_oct || la_bin) {
            return Err(self.err("số hex/octal/nhị phân không nhận dấu"));
        }
        let hop_chu_so = |c: char| {
            if la_hex {
                c.is_ascii_hexdigit()
            } else if la_oct {
                matches!(c, '0'..='7')
            } else if la_bin {
                matches!(c, '0' | '1')
            } else {
                c.is_ascii_digit()
            }
        };
        for (i, c) in sau_dau.char_indices() {
            if c == '_' {
                let truoc = sau_dau[..i].chars().next_back().is_some_and(hop_chu_so);
                let sau = sau_dau[i + 1..].chars().next().is_some_and(hop_chu_so);
                if !truoc || !sau {
                    return Err(self.err("gạch dưới `_` phải nằm giữa hai chữ số"));
                }
            }
        }
        let t = raw.replace('_', "");
        if t.is_empty() {
            return Err(self.err("cần giá trị"));
        }
        let neg = t.starts_with('-');
        let body = t.trim_start_matches(['+', '-']);
        if body.eq_ignore_ascii_case("inf") || body.eq_ignore_ascii_case("nan") {
            let f = if body.eq_ignore_ascii_case("inf") {
                f64::INFINITY
            } else {
                f64::NAN
            };
            return Ok(Node::Float(if neg { -f } else { f }));
        }
        // **ST-1393**: ngày/giờ TOML đã được `thu_ngay_gio_toml` xử lý ở `parse_value`.
        // **ST-1157**: from_str_radix nhận dấu `+`; kiểm đúng tập chữ số của cơ số.
        if let Some(rest) = body.strip_prefix("0x") {
            if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(self.err("số hex không hợp lệ"));
            }
            return i64::from_str_radix(rest, 16)
                .map(|n| Node::Int(if neg { -n } else { n }))
                .map_err(|_| self.err("số hex không hợp lệ"));
        }
        if let Some(rest) = body.strip_prefix("0o") {
            if rest.is_empty() || !rest.bytes().all(|b| (b'0'..=b'7').contains(&b)) {
                return Err(self.err("số octal không hợp lệ"));
            }
            return i64::from_str_radix(rest, 8)
                .map(|n| Node::Int(if neg { -n } else { n }))
                .map_err(|_| self.err("số octal không hợp lệ"));
        }
        if let Some(rest) = body.strip_prefix("0b") {
            if rest.is_empty() || !rest.bytes().all(|b| b == b'0' || b == b'1') {
                return Err(self.err("số nhị phân không hợp lệ"));
            }
            return i64::from_str_radix(rest, 2)
                .map(|n| Node::Int(if neg { -n } else { n }))
                .map_err(|_| self.err("số nhị phân không hợp lệ"));
        }
        let is_float = body.contains('.') || body.contains(['e', 'E']);
        if !is_float
            && body.len() > 1
            && body.starts_with('0')
            && body.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(self.err("số nguyên không được có 0 đứng đầu"));
        }
        if is_float {
            // **ST-1115** (TOML 1.0): float phải có `float-int-part` hợp lệ (không `.5`, không
            // `1.`, không 0 đứng đầu) và exponent/fraction chỉ gồm chữ số.
            let exp_pos = body.find(['e', 'E']);
            let (mant, exp) = match exp_pos {
                Some(i) => (&body[..i], Some(&body[i + 1..])),
                None => (body, None),
            };
            let (int_part, frac) = match mant.split_once('.') {
                Some((a, b)) => {
                    if b.contains('.') {
                        return Err(self.err("số thực không hợp lệ"));
                    }
                    (a, Some(b))
                }
                None => (mant, None),
            };
            let hop_int = !int_part.is_empty()
                && int_part.bytes().all(|b| b.is_ascii_digit())
                && !(int_part.len() > 1 && int_part.starts_with('0'));
            let hop_frac =
                frac.is_none_or(|b| !b.is_empty() && b.bytes().all(|b| b.is_ascii_digit()));
            let hop_exp = match exp {
                None => true,
                Some(e) => {
                    let e = e.strip_prefix(['+', '-']).unwrap_or(e);
                    !e.is_empty() && e.bytes().all(|b| b.is_ascii_digit())
                }
            };
            if !hop_int || !hop_frac || !hop_exp {
                return Err(self.err("số thực không hợp lệ"));
            }
            t.parse::<f64>()
                .map(Node::Float)
                .map_err(|_| self.err("số thực không hợp lệ"))
        } else {
            t.parse::<i64>()
                .map(Node::Int)
                .map_err(|_| self.err("số nguyên không hợp lệ"))
        }
    }
    fn parse_basic_body(&mut self, multi: bool) -> Result<String, String> {
        let mut out = Vec::new();
        if multi {
            // **ST-1167**: chỉ nuốt newline mở đầu hợp lệ (LF/CRLF), không nuốt CR đơn.
            if self.peek() == b'\n' {
                self.i += 1;
            } else if self.peek() == b'\r' && self.s.get(self.i + 1) == Some(&b'\n') {
                self.i += 2;
            }
        }
        loop {
            if self.eof() {
                return Err(self.err("chuỗi chưa đóng"));
            }
            if multi && self.starts_with(b"\"\"\"") {
                self.i += 3;
                break;
            }
            if !multi && self.peek() == b'"' {
                self.i += 1;
                break;
            }
            let b = self.peek();
            if b == b'\\' {
                self.i += 1;
                self.escape(&mut out, multi)?;
            } else {
                // **ST-1160**: TOML 1.0 cấm control thô trừ tab; multiline chỉ cho LF/CRLF.
                let hop = b == b'\t'
                    || (multi && b == b'\n')
                    || (multi && b == b'\r' && self.s.get(self.i + 1) == Some(&b'\n'));
                if !hop && (b < 0x20 || b == 0x7f) {
                    return Err(self.err("chuỗi chứa ký tự điều khiển/newline không hợp lệ"));
                }
                out.push(b);
                self.i += 1;
            }
        }
        String::from_utf8(out).map_err(|_| self.err("chuỗi không UTF-8"))
    }
    fn parse_literal_body(&mut self, multi: bool) -> Result<String, String> {
        let mut out = Vec::new();
        if multi {
            // **ST-1167**: chỉ nuốt newline mở đầu hợp lệ (LF/CRLF), không nuốt CR đơn.
            if self.peek() == b'\n' {
                self.i += 1;
            } else if self.peek() == b'\r' && self.s.get(self.i + 1) == Some(&b'\n') {
                self.i += 2;
            }
        }
        loop {
            if self.eof() {
                return Err(self.err("chuỗi literal chưa đóng"));
            }
            if multi && self.starts_with(b"'''") {
                self.i += 3;
                break;
            }
            if !multi && self.peek() == b'\'' {
                self.i += 1;
                break;
            }
            let b = self.peek();
            // **ST-1160**: cùng luật control với basic string.
            let hop = b == b'\t'
                || (multi && b == b'\n')
                || (multi && b == b'\r' && self.s.get(self.i + 1) == Some(&b'\n'));
            if !hop && (b < 0x20 || b == 0x7f) {
                return Err(self.err("chuỗi literal chứa ký tự điều khiển không hợp lệ"));
            }
            out.push(b);
            self.i += 1;
        }
        String::from_utf8(out).map_err(|_| self.err("chuỗi literal không UTF-8"))
    }
    fn escape(&mut self, out: &mut Vec<u8>, multi: bool) -> Result<(), String> {
        let b = self.peek();
        self.i += 1;
        match b {
            b'b' => out.push(0x08),
            b't' => out.push(b'\t'),
            b'n' => out.push(b'\n'),
            b'f' => out.push(0x0c),
            b'r' => out.push(b'\r'),
            b'"' => out.push(b'"'),
            b'\\' => out.push(b'\\'),
            b'/' => out.push(b'/'),
            b'u' | b'U' => {
                let n = if b == b'u' { 4 } else { 8 };
                if self.i + n > self.s.len() {
                    return Err(self.err("escape unicode cụt"));
                }
                let hex = std::str::from_utf8(&self.s[self.i..self.i + n])
                    .map_err(|_| self.err("escape unicode không UTF-8"))?;
                if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(self.err("escape unicode không hợp lệ"));
                }
                let cp = u32::from_str_radix(hex, 16)
                    .map_err(|_| self.err("escape unicode không hợp lệ"))?;
                let ch =
                    char::from_u32(cp).ok_or_else(|| self.err("escape unicode ngoài scalar"))?;
                let mut buf = [0u8; 4];
                out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                self.i += n;
            }
            b'\n' | b'\r' if multi => {
                // **ST-1174**: CR trong line-continuation chỉ hợp lệ khi là CRLF; cấm CR đơn.
                if b == b'\r' {
                    if self.peek() != b'\n' {
                        return Err(self.err("escape dòng chứa CR đơn"));
                    }
                    self.i += 1;
                }
                loop {
                    match self.peek() {
                        b' ' | b'\t' | b'\n' => self.i += 1,
                        b'\r' => {
                            if self.s.get(self.i + 1) != Some(&b'\n') {
                                return Err(self.err("escape dòng chứa CR đơn"));
                            }
                            self.i += 2;
                        }
                        _ => break,
                    }
                }
            }
            _ => return Err(self.err("escape không hợp lệ")),
        }
        Ok(())
    }
}

fn insert_inline(
    map: &mut BTreeMap<String, Node>,
    path: &[String],
    val: Node,
) -> Result<(), String> {
    let (last, parents) = path.split_last().ok_or("khoá inline rỗng")?;
    let mut cur = map;
    for seg in parents {
        if !cur.contains_key(seg) {
            cur.insert(seg.clone(), Node::Table(BTreeMap::new()));
        }
        match cur.get_mut(seg).expect("vừa chèn") {
            Node::Table(t) => cur = t,
            _ => return Err(format!("`{seg}` không phải bảng")),
        }
    }
    if cur.contains_key(last) {
        return Err(format!("khoá trùng `{last}`"));
    }
    cur.insert(last.clone(), val);
    Ok(())
}
