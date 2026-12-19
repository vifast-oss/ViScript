// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1380 (ADR-039/ADR-041)** — `std/shell`: helper thuần Rust (0 unsafe, không dependency)
//! cho argv an toàn POSIX + Windows; **không** chạy shell, **không** nội suy `$x`.
//!
//! - `shell.quote_posix(s)`: chuỗi rỗng ⇒ `''`; chỉ ký tự an toàn
//!   `[A-Za-z0-9_@%+=:,./-]` ⇒ nguyên văn; còn lại bọc nháy đơn, `'` ⇒ `'\''`.
//! - `shell.quote_windows(s)`: thuật toán `CommandLineToArgvW`/MSVCRT — bọc `"..."` khi rỗng
//!   hoặc chứa space/tab/newline/CR/quote; nhân đôi backslash trước `"` và cuối chuỗi khi bọc.
//! - `shell.join_posix(args)`/`shell.join_windows(args)`: quote từng phần tử rồi nối bằng một
//!   dấu cách; danh sách rỗng ⇒ chuỗi rỗng.
//! - `shell.split_posix(line)`: tokenize nhẹ theo POSIX sh — `'...'` nguyên văn, `"..."` nhận
//!   `\"`, `\\`, `\$`, `` \` `` (backslash trước ký tự khác giữ nguyên cả hai), backslash ngoài
//!   quote thoát ký tự kế. Khoảng trắng tách token: space/tab/newline/CR (CR để nhận dòng
//!   Windows). **Không** thực hiện expansion/command substitution: `$x`, backtick, `$(...)`,
//!   `;|&` đều là ký tự văn bản (toán tử shell không được diễn giải).
//! - `shell.split_windows(line)`: nghịch đảo của `quote_windows` theo luật `CommandLineToArgvW`
//!   (space/tab ngoài quote tách token; cặp backslash chẵn/lẻ trước `"`).
//!
//! **Từ chối NUL**: mọi hàm trả `Err(Error)` dữ liệu khi gặp `\0` (argv POSIX/Windows không chứa
//! NUL). Quote/join cũng trả `Err` khi kết quả vượt trần `STR_MAX_BYTES` (10^7 byte).
//! **Giới hạn đã biết**: `split_posix` không xử lý line-continuation (`\<newline>`), không tách
//! toán tử `;|&<>()`, không xử lý glob/`~`/biến; `split_windows` chỉ tách space/tab (không tách
//! xuống dòng, giống `CommandLineToArgvW`). `quote_windows` theo chuẩn `CommandLineToArgvW`/
//! MSVCRT cho `CreateProcess` (không phải escaping của `cmd.exe`; không ghép chuỗi vào shell).
//! Cả hai hàm split chỉ phân tích chuỗi do người gọi cung cấp — an toàn thực thi đến từ việc
//! truyền thẳng `argv` cho tiến trình, không qua shell.

use super::super::*;

/// Ký tự an toàn POSIX — không cần quote khi đứng trọn chuỗi khác rỗng.
fn an_toan_posix(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(c, '_' | '@' | '%' | '+' | '=' | ':' | ',' | '.' | '/' | '-')
}

fn loi_nul(ten: &str, vi_tri: Option<usize>) -> String {
    match vi_tri {
        Some(i) => format!("`{ten}`: phần tử {i} chứa ký tự NUL (U+0000) — argv không chứa NUL"),
        None => format!("`{ten}`: chuỗi chứa ký tự NUL (U+0000) — argv không chứa NUL"),
    }
}

fn kiem_tran(ten: &str, len: usize) -> Result<(), String> {
    if len > MAX_STR_BYTES {
        Err(format!(
            "`{ten}`: kết quả quá lớn ({len} byte > {MAX_STR_BYTES})"
        ))
    } else {
        Ok(())
    }
}

/// Quote một đối số theo POSIX shell (`sh`/`bash`/`dash`).
pub(crate) fn quote_posix(s: &str, ten: &str) -> Result<String, String> {
    if s.contains('\0') {
        return Err(loi_nul(ten, None));
    }
    if s.is_empty() {
        return Ok("''".to_string());
    }
    if s.chars().all(an_toan_posix) {
        return Ok(s.to_string());
    }
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        if c == '\'' {
            // Đóng quote, chèn `\'` ngoài quote, mở quote lại.
            out.push_str("'\\''");
        } else {
            out.push(c);
        }
    }
    out.push('\'');
    kiem_tran(ten, out.len())?;
    Ok(out)
}

/// Quote một đối số theo luật `CommandLineToArgvW`/MSVCRT của Windows.
pub(crate) fn quote_windows(s: &str, ten: &str) -> Result<String, String> {
    if s.contains('\0') {
        return Err(loi_nul(ten, None));
    }
    let can_quote = s.is_empty()
        || s.chars()
            .any(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '"'));
    if !can_quote {
        return Ok(s.to_string());
    }
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    let mut n_bs = 0usize;
    for c in s.chars() {
        match c {
            '\\' => n_bs += 1,
            '"' => {
                // 2n+1 backslash trước quote ⇒ n backslash + quote văn bản.
                for _ in 0..(n_bs * 2 + 1) {
                    out.push('\\');
                }
                out.push('"');
                n_bs = 0;
            }
            other => {
                for _ in 0..n_bs {
                    out.push('\\');
                }
                n_bs = 0;
                out.push(other);
            }
        }
    }
    // Backslash cuối đứng trước dấu đóng quote phải nhân đôi.
    for _ in 0..(n_bs * 2) {
        out.push('\\');
    }
    out.push('"');
    kiem_tran(ten, out.len())?;
    Ok(out)
}

/// Nối `args` đã quote POSIX bằng dấu cách; rỗng ⇒ chuỗi rỗng.
pub(crate) fn join_posix(args: &[String], ten: &str) -> Result<String, String> {
    let mut out = String::new();
    for (i, a) in args.iter().enumerate() {
        if a.contains('\0') {
            return Err(loi_nul(ten, Some(i)));
        }
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&quote_posix(a, ten)?);
        kiem_tran(ten, out.len())?;
    }
    Ok(out)
}

/// Nối `args` đã quote Windows bằng dấu cách; rỗng ⇒ chuỗi rỗng.
pub(crate) fn join_windows(args: &[String], ten: &str) -> Result<String, String> {
    let mut out = String::new();
    for (i, a) in args.iter().enumerate() {
        if a.contains('\0') {
            return Err(loi_nul(ten, Some(i)));
        }
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&quote_windows(a, ten)?);
        kiem_tran(ten, out.len())?;
    }
    Ok(out)
}

/// Tokenize nhẹ dòng lệnh theo POSIX sh — không expansion/command substitution.
pub(crate) fn split_posix(line: &str, ten: &str) -> Result<Vec<String>, String> {
    if line.contains('\0') {
        return Err(loi_nul(ten, None));
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_token = false;
    let mut it = line.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            // IFS mặc định POSIX (space/tab/newline) + CR để nhận dòng Windows.
            ' ' | '\t' | '\n' | '\r' => {
                if in_token {
                    out.push(std::mem::take(&mut cur));
                    in_token = false;
                }
            }
            '\'' => {
                in_token = true;
                let mut dong = false;
                for x in it.by_ref() {
                    if x == '\'' {
                        dong = true;
                        break;
                    }
                    cur.push(x);
                }
                if !dong {
                    return Err(format!("`{ten}`: thiếu dấu nháy đơn đóng (`'...'`)"));
                }
            }
            '"' => {
                in_token = true;
                let mut dong = false;
                while let Some(x) = it.next() {
                    match x {
                        '"' => {
                            dong = true;
                            break;
                        }
                        '\\' => match it.next() {
                            Some(e @ ('"' | '\\' | '$' | '`')) => cur.push(e),
                            Some(other) => {
                                cur.push('\\');
                                cur.push(other);
                            }
                            None => {
                                return Err(format!(
                                    "`{ten}`: dấu nháy kép đóng (`\"...\"`) chưa hoàn tất"
                                ));
                            }
                        },
                        other => cur.push(other),
                    }
                }
                if !dong {
                    return Err(format!("`{ten}`: thiếu dấu nháy kép đóng (`\"...\"`)"));
                }
            }
            '\\' => match it.next() {
                Some(x) => {
                    in_token = true;
                    cur.push(x);
                }
                None => {
                    return Err(format!("`{ten}`: dấu `\\` cuối chuỗi chưa hoàn tất"));
                }
            },
            other => {
                in_token = true;
                cur.push(other);
            }
        }
    }
    if in_token {
        out.push(cur);
    }
    Ok(out)
}

/// Nghịch đảo của [`quote_windows`] theo luật `CommandLineToArgvW` (space/tab tách token).
pub(crate) fn split_windows(line: &str, ten: &str) -> Result<Vec<String>, String> {
    if line.contains('\0') {
        return Err(loi_nul(ten, None));
    }
    let cs: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < cs.len() {
        while i < cs.len() && (cs[i] == ' ' || cs[i] == '\t') {
            i += 1;
        }
        if i >= cs.len() {
            break;
        }
        let mut tok = String::new();
        let mut trong_quote = false;
        while i < cs.len() {
            let c = cs[i];
            if !trong_quote && (c == ' ' || c == '\t') {
                break;
            }
            if c == '\\' {
                let mut n = 0usize;
                while i < cs.len() && cs[i] == '\\' {
                    n += 1;
                    i += 1;
                }
                if i < cs.len() && cs[i] == '"' {
                    for _ in 0..(n / 2) {
                        tok.push('\\');
                    }
                    if n % 2 == 1 {
                        // 2n+1 backslash + quote ⇒ quote văn bản, không đổi trạng thái quote.
                        tok.push('"');
                    } else {
                        // 2n backslash + quote ⇒ quote là dấu phân cách, đổi trạng thái.
                        trong_quote = !trong_quote;
                    }
                    i += 1;
                } else {
                    for _ in 0..n {
                        tok.push('\\');
                    }
                }
            } else if c == '"' {
                trong_quote = !trong_quote;
                i += 1;
            } else {
                tok.push(c);
                i += 1;
            }
        }
        if trong_quote {
            return Err(format!("`{ten}`: thiếu dấu nháy kép đóng (`\"...\"`)"));
        }
        out.push(tok);
    }
    Ok(out)
}

fn ds_chuoi_kq(
    name: &str,
    v: &Value,
    i: usize,
    span: Span,
) -> Result<Result<Vec<String>, String>, Abort> {
    let xs = danh_sach(name, v, i, span)?;
    let mut out = Vec::with_capacity(xs.len());
    for (j, x) in xs.iter().enumerate() {
        let Value::Str(s) = x else {
            return Ok(Err(format!(
                "`{name}`: phần tử {j} phải là `str`, được `{}`",
                x.show()
            )));
        };
        out.push(s.clone());
    }
    Ok(Ok(out))
}

fn tra_kq(kq: Result<String, String>) -> R<Value> {
    match kq {
        Ok(v) => Ok(Value::ok(Value::Str(v))),
        Err(m) => Ok(Value::err(Value::ban_ghi_error(m, None))),
    }
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::ShellQuotePosix => {
            let s = chuoi(name, &args[0], 0, span)?;
            tra_kq(quote_posix(s, name))
        }
        StdId::ShellQuoteWindows => {
            let s = chuoi(name, &args[0], 0, span)?;
            tra_kq(quote_windows(s, name))
        }
        StdId::ShellJoinPosix | StdId::ShellJoinWindows => {
            let ds = match ds_chuoi_kq(name, &args[0], 0, span)? {
                Ok(v) => v,
                Err(m) => return Ok(Value::err(Value::ban_ghi_error(m, None))),
            };
            let kq = if id == StdId::ShellJoinPosix {
                join_posix(&ds, name)
            } else {
                join_windows(&ds, name)
            };
            tra_kq(kq)
        }
        StdId::ShellSplitPosix | StdId::ShellSplitWindows => {
            let s = chuoi(name, &args[0], 0, span)?;
            let kq = if id == StdId::ShellSplitPosix {
                split_posix(s, name)
            } else {
                split_windows(s, name)
            };
            match kq {
                Ok(xs) => Ok(Value::ok(Value::list(
                    xs.into_iter().map(Value::Str).collect(),
                ))),
                Err(m) => Ok(Value::err(Value::ban_ghi_error(m, None))),
            }
        }
        _ => unreachable!("dispatch::shell::goi nhận nhầm `{name}`"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ds(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    fn ok_str(v: Value) -> String {
        match v {
            Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
                Value::Str(s) => s.clone(),
                other => panic!("Ok phải chứa str, được {other:?}"),
            },
            other => panic!("phải Ok(str), được {other:?}"),
        }
    }

    fn err_msg(v: Value) -> String {
        match v {
            Value::Enum(e) if e.variant == "Err" => match &e.args[0] {
                Value::Record(r) => r.fields[0].1.show(),
                other => panic!("Err phải chứa Error, được {other:?}"),
            },
            other => panic!("phải Err(Error), được {other:?}"),
        }
    }

    #[test]
    fn quote_posix_tat_ca_bien() {
        let t = "shell.quote_posix";
        assert_eq!(quote_posix("", t).unwrap(), "''");
        assert_eq!(
            quote_posix("abc_123-@%+=:,./", t).unwrap(),
            "abc_123-@%+=:,./"
        );
        assert_eq!(quote_posix("a b", t).unwrap(), "'a b'");
        assert_eq!(quote_posix("it's", t).unwrap(), "'it'\\''s'");
        assert_eq!(quote_posix("'", t).unwrap(), "''\\'''");
        assert_eq!(quote_posix("a\"b", t).unwrap(), "'a\"b'");
        assert_eq!(quote_posix("$(rm -rf /)", t).unwrap(), "'$(rm -rf /)'");
        assert_eq!(quote_posix("`id`", t).unwrap(), "'`id`'");
        assert_eq!(quote_posix("a\nb", t).unwrap(), "'a\nb'");
        assert_eq!(quote_posix("a;|&b", t).unwrap(), "'a;|&b'");
        assert_eq!(quote_posix("Tiếng Việt", t).unwrap(), "'Tiếng Việt'");
        let e = quote_posix("a\0b", t).unwrap_err();
        assert!(e.contains("NUL"), "{e}");
    }

    #[test]
    fn quote_windows_vectors() {
        let t = "shell.quote_windows";
        assert_eq!(quote_windows("", t).unwrap(), "\"\"");
        assert_eq!(quote_windows("abc", t).unwrap(), "abc");
        assert_eq!(quote_windows("a b", t).unwrap(), "\"a b\"");
        assert_eq!(quote_windows("a\tb", t).unwrap(), "\"a\tb\"");
        assert_eq!(quote_windows("a\nb", t).unwrap(), "\"a\nb\"");
        assert_eq!(quote_windows("a\"b", t).unwrap(), "\"a\\\"b\"");
        assert_eq!(quote_windows("a\\b", t).unwrap(), "a\\b");
        assert_eq!(quote_windows("a b\\", t).unwrap(), "\"a b\\\\\"");
        assert_eq!(quote_windows("a b\\\\", t).unwrap(), "\"a b\\\\\\\\\"");
        assert_eq!(quote_windows("a\\\"b", t).unwrap(), "\"a\\\\\\\"b\"");
        assert_eq!(quote_windows("Tiếng Việt", t).unwrap(), "\"Tiếng Việt\"");
        let e = quote_windows("a\0b", t).unwrap_err();
        assert!(e.contains("NUL"), "{e}");
    }

    #[test]
    fn split_posix_vectors() {
        let t = "shell.split_posix";
        assert_eq!(split_posix("", t).unwrap(), ds(&[]));
        assert_eq!(split_posix(" \t\r\n ", t).unwrap(), ds(&[]));
        assert_eq!(
            split_posix("'a b' \"c d\" e", t).unwrap(),
            ds(&["a b", "c d", "e"])
        );
        assert_eq!(split_posix("a\\ b", t).unwrap(), ds(&["a b"]));
        assert_eq!(split_posix("a'b c'd", t).unwrap(), ds(&["ab cd"]));
        assert_eq!(split_posix("''", t).unwrap(), ds(&[""]));
        assert_eq!(split_posix("\"\"", t).unwrap(), ds(&[""]));
        // Không expansion/command substitution: giữ nguyên văn bản.
        assert_eq!(
            split_posix("echo $x `id` $(whoami)", t).unwrap(),
            ds(&["echo", "$x", "`id`", "$(whoami)"])
        );
        assert_eq!(split_posix("\"$HOME\"", t).unwrap(), ds(&["$HOME"]));
        // Trong nháy kép: \" \\ \$ \` thoát; \q giữ nguyên cả hai; $ không mở rộng.
        assert_eq!(
            split_posix("\"a\\\"b\\\\c\\$d\\`e\\qf\"", t).unwrap(),
            ds(&["a\"b\\c$d`e\\qf"])
        );
        // Toán tử shell là ký tự văn bản, không tách token/diễn giải.
        assert_eq!(split_posix("a;b|c&d", t).unwrap(), ds(&["a;b|c&d"]));

        let e = split_posix("'abc", t).unwrap_err();
        assert!(e.contains("nháy đơn"), "{e}");
        let e = split_posix("\"abc", t).unwrap_err();
        assert!(e.contains("nháy kép"), "{e}");
        let e = split_posix("abc\\", t).unwrap_err();
        assert!(e.contains("cuối chuỗi"), "{e}");
        let e = split_posix("a\0b", t).unwrap_err();
        assert!(e.contains("NUL"), "{e}");
    }

    /// **ADR-041 (chống injection)**: ghép argv bằng `join_posix` rồi để `sh` tách lại phải ra
    /// đúng argv gốc, kể cả metachar `$()`, backtick, `;|&`, nháy và space.
    #[cfg(unix)]
    #[test]
    fn join_posix_khong_bi_injection_qua_sh() {
        use std::process::Command;
        let args = [
            "echo",
            "$(printf PWNED)",
            "`printf PWNED`",
            "; echo PWNED",
            "a|b",
            "a&b",
            "it's",
            "a b",
            "Tiếng Việt",
            "$HOME;$(id)",
        ];
        let ds: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let line = join_posix(&ds, "shell.join_posix").unwrap();
        let out = Command::new("/bin/sh")
            .arg("-c")
            .arg(format!("printf '%s\\n' {line}"))
            .output()
            .expect("chạy /bin/sh");
        assert!(out.status.success(), "sh lỗi: {:?}", out.status);
        let got = String::from_utf8_lossy(&out.stdout);
        let mong = format!("{}\n", args.join("\n"));
        assert_eq!(got, mong, "sh phải nhận đúng argv gốc (line={line:?})");
    }

    #[test]
    fn split_windows_vectors_va_roundtrip() {
        let t = "shell.split_windows";
        assert_eq!(split_windows("", t).unwrap(), ds(&[]));
        assert_eq!(split_windows("  a\tb  ", t).unwrap(), ds(&["a", "b"]));
        assert_eq!(split_windows("\"a b\" c", t).unwrap(), ds(&["a b", "c"]));
        assert_eq!(split_windows("\"a\\\"b\"", t).unwrap(), ds(&["a\"b"]));
        assert_eq!(split_windows("\"a b\\\\\"", t).unwrap(), ds(&["a b\\"]));
        assert_eq!(split_windows("\"\"", t).unwrap(), ds(&[""]));
        let e = split_windows("\"abc", t).unwrap_err();
        assert!(e.contains("nháy kép"), "{e}");
        let e = split_windows("a\0b", t).unwrap_err();
        assert!(e.contains("NUL"), "{e}");

        let corpus = [
            "",
            "abc",
            "a b",
            "a\tb",
            "a\nb",
            "a\"b",
            "a\\",
            "a b\\",
            "a\\\\b",
            "a\\\"b",
            "\"quoted\"",
            "Tiếng Việt có dấu",
            "$x;|&",
            "  leading and trailing  ",
        ];
        for s in corpus {
            let line = quote_windows(s, t).unwrap();
            assert_eq!(
                split_windows(&line, t).unwrap(),
                vec![s.to_string()],
                "round-trip quote_windows cho {s:?} (dòng {line:?})"
            );
        }
        let args = ds(&corpus);
        let line = join_windows(&args, "shell.join_windows").unwrap();
        assert_eq!(
            split_windows(&line, t).unwrap(),
            args,
            "round-trip join_windows/split_windows"
        );
    }

    #[test]
    fn join_posix_va_roundtrip() {
        let t = "shell.join_posix";
        assert_eq!(join_posix(&[], t).unwrap(), "");
        assert_eq!(
            join_posix(&ds(&["echo", "a b", "it's"]), t).unwrap(),
            "echo 'a b' 'it'\\''s'"
        );
        let e = join_posix(&ds(&["ok", "a\0b"]), t).unwrap_err();
        assert!(e.contains("phần tử 1") && e.contains("NUL"), "{e}");

        let corpus = [
            "",
            "abc",
            "a b",
            "it's",
            "a\"b",
            "$(rm -rf /)",
            "`id`",
            "a\nb",
            "a;|&b",
            "Tiếng Việt",
            "back\\slash",
        ];
        let args = ds(&corpus);
        let line = join_posix(&args, t).unwrap();
        assert_eq!(
            split_posix(&line, "shell.split_posix").unwrap(),
            args,
            "round-trip join_posix/split_posix (dòng {line:?})"
        );
    }

    #[test]
    fn dispatch_tra_ok_va_err_du_lieu() {
        let span = Span::new(0, 0);
        let q = goi(StdId::ShellQuotePosix, &[Value::Str("a b".into())], span).unwrap();
        assert_eq!(ok_str(q), "'a b'");

        let qw = goi(StdId::ShellQuoteWindows, &[Value::Str("a\"b".into())], span).unwrap();
        assert_eq!(ok_str(qw), "\"a\\\"b\"");

        let jp = goi(
            StdId::ShellJoinPosix,
            &[Value::list(vec![
                Value::Str("echo".into()),
                Value::Str("a b".into()),
            ])],
            span,
        )
        .unwrap();
        assert_eq!(ok_str(jp), "echo 'a b'");

        let jw = goi(
            StdId::ShellJoinWindows,
            &[Value::list(vec![
                Value::Str("a".into()),
                Value::Str("b c".into()),
            ])],
            span,
        )
        .unwrap();
        assert_eq!(ok_str(jw), "a \"b c\"");

        let sp = goi(
            StdId::ShellSplitPosix,
            &[Value::Str("'a b' c".into())],
            span,
        )
        .unwrap();
        match sp {
            Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
                Value::List(xs) => {
                    let got: Vec<String> = xs
                        .iter()
                        .map(|v| match v {
                            Value::Str(s) => s.clone(),
                            other => panic!("phần tử phải str: {other:?}"),
                        })
                        .collect();
                    assert_eq!(got, ds(&["a b", "c"]));
                }
                other => panic!("Ok phải chứa list: {other:?}"),
            },
            other => panic!("phải Ok(list): {other:?}"),
        }

        let sw = goi(
            StdId::ShellSplitWindows,
            &[Value::Str("\"a b\" c".into())],
            span,
        )
        .unwrap();
        match sw {
            Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
                Value::List(xs) => {
                    let got: Vec<String> = xs
                        .iter()
                        .map(|v| match v {
                            Value::Str(s) => s.clone(),
                            other => panic!("phần tử phải str: {other:?}"),
                        })
                        .collect();
                    assert_eq!(got, ds(&["a b", "c"]));
                }
                other => panic!("Ok phải chứa list: {other:?}"),
            },
            other => panic!("phải Ok(list): {other:?}"),
        }

        // NUL ⇒ Err(Error) dữ liệu, không trap.
        let e = goi(StdId::ShellQuotePosix, &[Value::Str("a\0b".into())], span).unwrap();
        assert!(err_msg(e).contains("NUL"));

        // Phần tử không phải str trong list ⇒ Err dữ liệu cho hàm Result.
        let e = goi(
            StdId::ShellJoinPosix,
            &[Value::list(vec![Value::Str("a".into()), Value::Int(1)])],
            span,
        )
        .unwrap();
        assert!(err_msg(e).contains("phải là `str`"));

        // Quote chưa đóng ⇒ Err dữ liệu.
        let e = goi(StdId::ShellSplitPosix, &[Value::Str("'abc".into())], span).unwrap();
        assert!(err_msg(e).contains("nháy đơn"));
    }
}
