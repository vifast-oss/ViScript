// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-304/ST-310b** — vòng đọc một dòng thật (raw mode + render); API cho ViShell/`vis`.
//!
//! **ST-310b**: không tự phát CSI; mọi điều khiển con trỏ + SGR đi qua [`vish_term::Terminal`].
//! `read_line_from` nhận reader/writer bất kỳ để test bằng **PTY giả** (chuỗi byte) trên 3 OS.

use std::io::{self, BufRead, Read, Write};

use vish_term::{AnsiPosix, ColorMode, Terminal};

use crate::completion::Candidate;
use crate::editor::{Action, Editor};
use crate::history::History;
use crate::key::KeyReader;
use crate::term::RawMode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Line(String),
    /// Ctrl-C — caller nên thoát 130.
    Interrupted,
    /// EOF stdin.
    Eof,
}

/// **ST-1080** — kết quả đọc một dòng từ ống có trần.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineOng {
    Line(String),
    /// Dòng vượt trần — phần còn lại tới `\n`/EOF đã được xả khỏi luồng.
    QuaDai,
    Eof,
}

/// **ST-1080** — đọc một dòng từ ống tối đa `max` byte nội dung; dòng quá dài bị xả tới
/// newline kế tiếp (chunk 4 KiB) để lần đọc sau đồng bộ đúng dòng, không nạp cả dòng khổng lồ.
pub fn doc_dong_ong<R: BufRead>(input: &mut R, max: usize) -> io::Result<LineOng> {
    let mut raw = Vec::new();
    input
        .by_ref()
        .take(max.saturating_add(2) as u64)
        .read_until(b'\n', &mut raw)?;
    if raw.is_empty() {
        return Ok(LineOng::Eof);
    }
    let co_xuong = raw.ends_with(b"\n");
    let noi_dung = raw
        .strip_suffix(b"\n")
        .map_or(&raw[..], |b| b.strip_suffix(b"\r").unwrap_or(b));
    let qua = noi_dung.len() > max || (!co_xuong && raw.len() >= max.saturating_add(2));
    if qua && !co_xuong {
        loop {
            let mut bo = Vec::new();
            let n = input.by_ref().take(4096).read_until(b'\n', &mut bo)?;
            if n == 0 || bo.ends_with(b"\n") {
                break;
            }
        }
    }
    if qua {
        return Ok(LineOng::QuaDai);
    }
    String::from_utf8(raw)
        .map(LineOng::Line)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Đọc một dòng (có thể nhiều dòng bằng Ctrl-J) từ terminal. `prompt` ghi ra stderr để stdout
/// của chương trình không bị lẫn; trả `Line` khi Enter.
pub fn read_line(prompt: &str, history: History) -> io::Result<Outcome> {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let stderr = io::stderr();
    let mut err = stderr.lock();
    let mut history = history;
    read_line_from(&mut input, &mut err, prompt, &mut history)
}

/// Như [`read_line`] nhưng đọc/ghi trên reader/writer cho trước và giữ **lịch sử qua nhiều dòng**
/// (`&mut History`). Dùng cho `vis repl` (TTY thật) và test PTY giả.
///
/// Raw mode vẫn gắn với stdin thật (`RawMode::enable` no-op khi stdin không phải terminal).
pub fn read_line_from<R: Read, W: Write>(
    input: &mut R,
    err: &mut W,
    prompt: &str,
    history: &mut History,
) -> io::Result<Outcome> {
    read_line_impl(
        input,
        err,
        prompt,
        history,
        None::<fn(&str, usize) -> Vec<Candidate>>,
    )
}

/// Như [`read_line_from`] nhưng phím Tab gọi `completer(buffer, cursor)` (dùng cho `vis repl`).
pub fn read_line_from_with<R: Read, W: Write, F: FnMut(&str, usize) -> Vec<Candidate>>(
    input: &mut R,
    err: &mut W,
    prompt: &str,
    history: &mut History,
    completer: F,
) -> io::Result<Outcome> {
    read_line_impl(input, err, prompt, history, Some(completer))
}

fn read_line_impl<R: Read, W: Write, F: FnMut(&str, usize) -> Vec<Candidate>>(
    input: &mut R,
    err: &mut W,
    prompt: &str,
    history: &mut History,
    mut completer: Option<F>,
) -> io::Result<Outcome> {
    let _raw = RawMode::enable()?;
    // Terminal trên stderr: `vis` không được trộn prompt/echo vào stdout.
    let mut term = AnsiPosix::with_writer(err).with_color(ColorMode::Ansi16);
    let mut ed = Editor::new(history.clone());
    let mut keys = KeyReader::new();
    loop {
        term.clear_line()?;
        term.write(prompt)?;
        term.write(&ed.render())?;
        term.flush()?;
        let Some(key) = keys.read(input)? else {
            return Ok(Outcome::Eof);
        };
        match ed.feed_with(key, completer.as_mut()) {
            Action::Continue => {
                if let Some(names) = ed.take_completion_notice() {
                    if names.is_empty() {
                        term.write("\u{7}")?;
                    } else {
                        let n = names.len().min(20);
                        let mut dong = names[..n].join("  ");
                        if names.len() > 20 {
                            dong.push_str(&format!("  +{} nữa", names.len() - 20));
                        }
                        term.write_line(&dong)?;
                    }
                    term.flush()?;
                }
            }
            Action::Cancel => {
                term.write_line("")?;
                term.flush()?;
                return Ok(Outcome::Interrupted);
            }
            Action::Submit(line) => {
                history.add(&line)?;
                ed.clear();
                term.write_line("")?;
                term.flush()?;
                return Ok(Outcome::Line(line));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st1080_doc_dong_ong_tran_va_xa_dong_sau() {
        let mut r = io::Cursor::new(b"abc\ndef\n".to_vec());
        assert_eq!(
            doc_dong_ong(&mut r, 3).unwrap(),
            LineOng::Line("abc\n".into())
        );
        assert_eq!(
            doc_dong_ong(&mut r, 3).unwrap(),
            LineOng::Line("def\n".into())
        );
        assert_eq!(doc_dong_ong(&mut r, 3).unwrap(), LineOng::Eof);
        let mut r2 = io::Cursor::new(format!("{}\nprint(7)\n", "a".repeat(100)).into_bytes());
        assert_eq!(doc_dong_ong(&mut r2, 10).unwrap(), LineOng::QuaDai);
        assert_eq!(
            doc_dong_ong(&mut r2, 10).unwrap(),
            LineOng::Line("print(7)\n".into())
        );
        let mut r3 = io::Cursor::new(vec![b'x'; 20]);
        assert_eq!(doc_dong_ong(&mut r3, 10).unwrap(), LineOng::QuaDai);
        assert_eq!(doc_dong_ong(&mut r3, 10).unwrap(), LineOng::Eof);
    }
}
