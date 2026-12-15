// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-412b (ADR-014 Pha 3A)** — `stream[T]` lười (lazy), 0 unsafe.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use super::Value;
use crate::host::LineReader;

/// **ST-874 (VD-898)** — con trỏ dùng chung tới reader dòng của host (giữ `StreamSrc: Clone`).
#[derive(Clone)]
pub struct SharedLineReader(pub Rc<RefCell<Box<dyn LineReader>>>);

impl std::fmt::Debug for SharedLineReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SharedLineReader")
    }
}

/// **ST-874 (VD-898)** — trạng thái bộ phân tích CSV lười (một dòng/CSV record, hỗ trợ field
/// có quote kéo dài nhiều dòng). Đặt trong `vis-core` để `StreamSrc` clone/debug được.
#[derive(Debug, Clone, Default)]
pub struct CsvStreamState {
    pub in_quotes: bool,
    pub sau_quote: bool,
    pub field: String,
    pub row: Vec<String>,
    pub co_du_lieu: bool,
    pub ket_thuc_bang_newline: bool,
    pub bo_bom_xong: bool,
    pub vua_cr: bool,
    pub rows: VecDeque<Vec<String>>,
}

#[derive(Debug, Clone)]
pub enum StreamSrc {
    List {
        items: Rc<Vec<Value>>,
        idx: usize,
    },
    Set {
        items: Rc<super::VisSet>,
        idx: usize,
    },
    Range {
        cur: i64,
        end: i64,
        inclusive: bool,
    },
    /// **ST-874 (VD-898)** — dòng từ `fs.read_lines_stream`/`proc.spawn` (nhãn lỗi nguồn).
    Lines {
        reader: SharedLineReader,
        label: &'static str,
    },
    /// **ST-874 (VD-898)** — NDJSON lười: giải mã `Json` từng dòng của stream con.
    JsonLines {
        inner: Rc<RefCell<VisStream>>,
        line_no: usize,
        done: bool,
    },
    /// **ST-874 (VD-898)** — CSV lười: gom record (kể cả quote nhiều dòng) từ stream dòng.
    CsvRows {
        inner: Rc<RefCell<VisStream>>,
        state: CsvStreamState,
        done: bool,
    },
}

#[derive(Debug, Clone)]
pub enum StreamOp {
    Map(Value),
    FilterMap(Value),
    Filter(Value),
    Take { left: usize },
    Skip { left: usize },
}

#[derive(Debug, Clone)]
pub struct VisStream {
    pub src: StreamSrc,
    pub ops: Vec<StreamOp>,
    pub done: bool,
}
