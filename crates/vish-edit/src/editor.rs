// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-304** — state machine soạn dòng: đa dòng/thụt lề, history, tìm mờ, Ctrl-C.

use crate::completion::{prefix_range, Candidate};
use crate::history::History;
use crate::key::Key;
use crate::render::render_cst;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Continue,
    /// Enter: gửi nguyên buffer cho caller.
    Submit(String),
    /// Ctrl-C: caller thoát 130.
    Cancel,
}

#[derive(Debug, Clone)]
pub struct Editor {
    buffer: String,
    cursor: usize,
    history: History,
    /// `None` = đang ở draft; `Some(i)` = đang xem entry i.
    hist_index: Option<usize>,
    draft: String,
    search: Option<String>,
    /// Tín hiệu completion tạm cho `run.rs`: `None` không có; `Some([])` chuông;
    /// `Some(names)` liệt kê ứng viên.
    completion_notice: Option<Vec<String>>,
}

impl Editor {
    pub fn new(history: History) -> Self {
        Self {
            buffer: String::new(),
            cursor: 0,
            history,
            hist_index: None,
            draft: String::new(),
            search: None,
            completion_notice: None,
        }
    }

    pub fn text(&self) -> &str {
        &self.buffer
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn history_mut(&mut self) -> &mut History {
        &mut self.history
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
        self.cursor = 0;
        self.hist_index = None;
        self.draft.clear();
        self.search = None;
        self.completion_notice = None;
    }

    /// Lấy tín hiệu completion tạm (chuông/liệt kê) rồi xoá nó.
    pub fn take_completion_notice(&mut self) -> Option<Vec<String>> {
        self.completion_notice.take()
    }

    pub fn render(&self) -> String {
        let body = render_cst(&self.buffer);
        match &self.search {
            Some(q) => format!("{} {body}", crate::render::dim(&format!("[tìm: {q}]"))),
            None => body,
        }
    }

    pub fn feed(&mut self, key: Key) -> Action {
        self.feed_with(key, None::<&mut fn(&str, usize) -> Vec<Candidate>>)
    }

    /// Như [`Editor::feed`] nhưng phím Tab gọi `completer(buffer, cursor)` khi có; không có
    /// completer (hoặc đang ở vị trí thụt lề) giữ hành vi cũ chèn 4 khoảng trắng.
    pub fn feed_with<F: FnMut(&str, usize) -> Vec<Candidate>>(
        &mut self,
        key: Key,
        mut completer: Option<&mut F>,
    ) -> Action {
        self.completion_notice = None;
        if let Some(q) = self.search.as_mut() {
            match key {
                Key::CtrlC | Key::Esc => self.search = None,
                Key::Backspace => {
                    q.pop();
                }
                Key::Enter => {
                    if let Some(first) = self.history.fuzzy(q).first() {
                        self.buffer = (*first).to_string();
                        self.cursor = self.buffer.len();
                    }
                    self.search = None;
                }
                Key::Char(c) => q.push(c),
                _ => {}
            }
            return Action::Continue;
        }
        match key {
            Key::CtrlC => return Action::Cancel,
            Key::CtrlR => {
                self.search = Some(String::new());
                return Action::Continue;
            }
            Key::Char(c) => {
                self.chen(&c.to_string());
                self.hist_index = None;
            }
            Key::Tab => {
                let o_thut = {
                    let line_start = self.buffer[..self.cursor]
                        .rfind('\n')
                        .map(|i| i + 1)
                        .unwrap_or(0);
                    self.buffer[line_start..self.cursor]
                        .chars()
                        .all(|c| c == ' ' || c == '\t')
                };
                if let (Some(f), false) = (completer.as_mut(), o_thut) {
                    let (s, e) = prefix_range(&self.buffer, self.cursor);
                    let pfx = &self.buffer[s..e];
                    let mut cands = f(&self.buffer, self.cursor);
                    cands.sort_by(|a, b| a.text.cmp(&b.text));
                    cands.dedup_by(|a, b| a.text == b.text);
                    if cands.is_empty() {
                        self.completion_notice = Some(Vec::new());
                    } else if cands.len() == 1 {
                        let t = &cands[0].text;
                        if t == pfx {
                            self.completion_notice = Some(Vec::new());
                        } else {
                            self.buffer.replace_range(s..e, t);
                            self.cursor = s + t.len();
                            self.hist_index = None;
                        }
                    } else {
                        let texts: Vec<&str> = cands.iter().map(|c| c.text.as_str()).collect();
                        let mut lcp = texts[0].to_string();
                        for t in &texts[1..] {
                            let mut k = 0usize;
                            while k < lcp.len()
                                && k < t.len()
                                && lcp.as_bytes()[k] == t.as_bytes()[k]
                            {
                                k += 1;
                            }
                            lcp.truncate(k);
                        }
                        while !lcp.is_char_boundary(lcp.len()) {
                            lcp.pop();
                        }
                        if lcp.len() > pfx.len() {
                            self.buffer.replace_range(s..e, &lcp);
                            self.cursor = s + lcp.len();
                            self.hist_index = None;
                        } else {
                            self.completion_notice =
                                Some(texts.into_iter().map(str::to_string).collect());
                        }
                    }
                } else {
                    self.chen("    ");
                    self.hist_index = None;
                }
            }
            Key::Enter => return Action::Submit(self.buffer.clone()),
            Key::Newline => {
                let line_start = self.buffer[..self.cursor]
                    .rfind('\n')
                    .map(|i| i + 1)
                    .unwrap_or(0);
                let line = &self.buffer[line_start..self.cursor];
                let indent: String = line
                    .chars()
                    .take_while(|c| *c == ' ' || *c == '\t')
                    .collect();
                let extra = if line.trim_end().ends_with(':') {
                    "    "
                } else {
                    ""
                };
                self.chen(&format!("\n{indent}{extra}"));
                self.hist_index = None;
            }
            Key::Backspace => {
                if self.cursor > 0 {
                    let p = self.prev();
                    self.buffer.replace_range(p..self.cursor, "");
                    self.cursor = p;
                    self.hist_index = None;
                }
            }
            Key::Delete => {
                if self.cursor < self.buffer.len() {
                    let n = self.next();
                    self.buffer.replace_range(self.cursor..n, "");
                    self.hist_index = None;
                }
            }
            Key::Left => self.cursor = self.prev(),
            Key::Right => self.cursor = self.next(),
            Key::Home => {
                self.cursor = self.buffer[..self.cursor]
                    .rfind('\n')
                    .map(|i| i + 1)
                    .unwrap_or(0);
            }
            Key::End => {
                self.cursor = self.buffer[self.cursor..]
                    .find('\n')
                    .map(|i| self.cursor + i)
                    .unwrap_or(self.buffer.len());
            }
            Key::WordLeft => self.cursor = self.word_left(),
            Key::WordRight => self.cursor = self.word_right(),
            Key::Up => self.history_up(),
            Key::Down => self.history_down(),
            Key::Esc => {}
        }
        Action::Continue
    }

    fn chen(&mut self, s: &str) {
        self.buffer.insert_str(self.cursor, s);
        self.cursor += s.len();
    }

    fn prev(&self) -> usize {
        self.buffer[..self.cursor]
            .chars()
            .next_back()
            .map(|c| self.cursor - c.len_utf8())
            .unwrap_or(0)
    }

    fn next(&self) -> usize {
        self.buffer[self.cursor..]
            .chars()
            .next()
            .map(|c| self.cursor + c.len_utf8())
            .unwrap_or(self.buffer.len())
    }

    fn word_left(&self) -> usize {
        let mut i = self.cursor;
        while i > 0 {
            let p = self.buffer[..i].chars().next_back().unwrap();
            if p.is_whitespace() {
                i -= p.len_utf8();
            } else {
                break;
            }
        }
        while i > 0 {
            let p = self.buffer[..i].chars().next_back().unwrap();
            if p.is_alphanumeric() || p == '_' {
                i -= p.len_utf8();
            } else {
                break;
            }
        }
        i
    }

    fn word_right(&self) -> usize {
        let mut i = self.cursor;
        while i < self.buffer.len() {
            let c = self.buffer[i..].chars().next().unwrap();
            if c.is_alphanumeric() || c == '_' {
                i += c.len_utf8();
            } else {
                break;
            }
        }
        while i < self.buffer.len() {
            let c = self.buffer[i..].chars().next().unwrap();
            if c.is_whitespace() {
                i += c.len_utf8();
            } else {
                break;
            }
        }
        i
    }

    fn history_up(&mut self) {
        if self.history.entries().is_empty() {
            return;
        }
        let i = match self.hist_index {
            None => {
                self.draft = self.buffer.clone();
                self.history.entries().len() - 1
            }
            Some(0) => 0,
            Some(i) => i - 1,
        };
        self.hist_index = Some(i);
        self.buffer = self.history.entries()[i].clone();
        self.cursor = self.buffer.len();
    }

    fn history_down(&mut self) {
        let Some(i) = self.hist_index else {
            return;
        };
        if i + 1 < self.history.entries().len() {
            self.hist_index = Some(i + 1);
            self.buffer = self.history.entries()[i + 1].clone();
        } else {
            self.hist_index = None;
            self.buffer = self.draft.clone();
        }
        self.cursor = self.buffer.len();
    }
}
