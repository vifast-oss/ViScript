// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-304** — phím logic cho raw mode; không phụ thuộc terminal.

use std::collections::VecDeque;
use std::io::{self, Read};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    /// `Ctrl-J`: chèn xuống dòng (khác Enter gửi dòng).
    Newline,
    Tab,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    Up,
    Down,
    WordLeft,
    WordRight,
    CtrlC,
    CtrlR,
    Esc,
}

/// Giải mã một buffer byte (dùng cho test/PTY giả).
pub fn parse_keys(input: &[u8]) -> Vec<Key> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < input.len() {
        let b = input[i];
        if b == 0x1b {
            if i + 2 < input.len() && (input[i + 1] == b'[' || input[i + 1] == b'O') {
                let (key, used) = escape(&input[i..]);
                out.push(key);
                i += used;
            } else {
                out.push(Key::Esc);
                i += 1;
            }
            continue;
        }
        let key = match b {
            0x03 => Some(Key::CtrlC),
            0x12 => Some(Key::CtrlR),
            0x01 => Some(Key::Home),
            0x05 => Some(Key::End),
            0x7f | 0x08 => Some(Key::Backspace),
            b'\r' => Some(Key::Enter),
            b'\n' => Some(Key::Newline),
            b'\t' => Some(Key::Tab),
            0x00..=0x1f => None,
            _ => {
                let n = utf8_len(b);
                if i + n <= input.len() {
                    if let Ok(s) = std::str::from_utf8(&input[i..i + n]) {
                        if let Some(c) = s.chars().next() {
                            out.push(Key::Char(c));
                        }
                        i += n;
                        continue;
                    }
                }
                i += 1;
                continue;
            }
        };
        if let Some(k) = key {
            out.push(k);
        }
        i += 1;
    }
    out
}

fn utf8_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else if b >> 3 == 0b11110 {
        4
    } else {
        1
    }
}

fn escape(s: &[u8]) -> (Key, usize) {
    // `s` bắt đầu bằng ESC.
    if s.len() >= 3 && (s[1] == b'[' || s[1] == b'O') {
        match s[2] {
            b'A' => return (Key::Up, 3),
            b'B' => return (Key::Down, 3),
            b'C' => return (Key::Right, 3),
            b'D' => return (Key::Left, 3),
            b'H' => return (Key::Home, 3),
            b'F' => return (Key::End, 3),
            _ => {}
        }
    }
    if s.starts_with(b"\x1b[3~") {
        return (Key::Delete, 4);
    }
    if s.starts_with(b"\x1b[1;5D") {
        return (Key::WordLeft, 6);
    }
    if s.starts_with(b"\x1b[1;5C") {
        return (Key::WordRight, 6);
    }
    (Key::Esc, 1)
}

/// **ST-1260** — bộ đọc phím giữ lại byte không thuộc chuỗi CSI sau ESC (vd `\x1bX`) để lần
/// đọc kế tiếp không nuốt mất phím; `read_key` công khai giữ chữ ký cũ.
pub(crate) struct KeyReader {
    pending: VecDeque<u8>,
}

impl KeyReader {
    pub(crate) fn new() -> Self {
        Self {
            pending: VecDeque::new(),
        }
    }

    fn doc_byte<R: Read>(&mut self, r: &mut R) -> io::Result<Option<u8>> {
        if let Some(b) = self.pending.pop_front() {
            return Ok(Some(b));
        }
        let mut b = [0u8; 1];
        if r.read(&mut b)? == 0 {
            Ok(None)
        } else {
            Ok(Some(b[0]))
        }
    }

    pub(crate) fn read<R: Read>(&mut self, r: &mut R) -> io::Result<Option<Key>> {
        let Some(first) = self.doc_byte(r)? else {
            return Ok(None);
        };
        if first == 0x1b {
            let mut seq = vec![0x1b];
            let Some(x) = self.doc_byte(r)? else {
                return Ok(Some(Key::Esc));
            };
            seq.push(x);
            if seq[1] == b'[' || seq[1] == b'O' {
                // Đọc tới ký tự kết thúc CSI (`A`..`Z`, `~`) — tối đa 6 byte.
                while seq.len() < 6 {
                    let Some(x) = self.doc_byte(r)? else {
                        break;
                    };
                    seq.push(x);
                    if seq.len() >= 3 && (x.is_ascii_alphabetic() || x == b'~') {
                        break;
                    }
                }
            } else {
                // Esc đơn lẻ theo sau là ký tự thường (vd `\x1bX`): trả Esc và trả byte kia về
                // hàng chờ để lần sau đọc thành Char('X'), không bỏ mất.
                self.pending.push_front(seq[1]);
                return Ok(Some(Key::Esc));
            }
            let keys = parse_keys(&seq);
            return Ok(keys.into_iter().next());
        }
        let n = utf8_len(first);
        let mut buf = vec![first];
        for _ in 1..n {
            let Some(x) = self.doc_byte(r)? else {
                break;
            };
            buf.push(x);
        }
        Ok(parse_keys(&buf).into_iter().next())
    }
}

/// Đọc một phím từ terminal đã raw. `None` = EOF.
pub fn read_key<R: Read>(r: &mut R) -> io::Result<Option<Key>> {
    KeyReader::new().read(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// **ST-1260** — ESC + ký tự thường không nuốt ký tự; chuỗi CSI vẫn đọc nguyên.
    #[test]
    fn st1260_esc_khong_nuot_ky_tu_sau_va_csi_van_dung() {
        let mut r = KeyReader::new();
        let mut c = Cursor::new(b"\x1bX\x1b[D".to_vec());
        assert_eq!(r.read(&mut c).unwrap(), Some(Key::Esc));
        assert_eq!(r.read(&mut c).unwrap(), Some(Key::Char('X')));
        assert_eq!(r.read(&mut c).unwrap(), Some(Key::Left));
        assert_eq!(r.read(&mut c).unwrap(), None);
    }
}
