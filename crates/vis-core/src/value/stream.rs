// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-412b (ADR-014 Pha 3A)** — `stream[T]` lười (lazy), 0 unsafe.
//!
//! **ST-1386 (0.13-3b/ADR-036)** — mở rộng bộ adapter lười: `flat_map`, `take_while`,
//! `drop_while`, `enumerate`, `chain`, `zip` (cùng các bộ tiêu thụ `fold`/`any`/`all`/`find`/
//! `last`/`nth`). Trạng thái từng op nằm trong `StreamOp`; `chain`/`zip` giữ bản sao riêng
//! (`Box<VisStream>`) để không chia sẻ/không tạo chu trình `Rc` và vẫn kéo lười từng bước.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use super::{Value, VisList};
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
        items: Rc<VisList>,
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
    Take {
        left: usize,
    },
    Skip {
        left: usize,
    },
    /// **ST-1386** — bung mỗi phần tử thành `list[U]` rồi phát lần lượt; giữ `cur`/`idx` để kéo lười.
    /// **ST-1423 (VD-1020)** — `inner` giữ `Value::Stream` khi callback trả `stream[U]` để bung lười
    /// (chỉ kéo đúng 1 phần tử/lần, không vật chất hoá; hết inner thì xoá về `None` và kéo phần tử
    /// kế tiếp của nguồn ngoài).
    FlatMap {
        f: Value,
        cur: Rc<VisList>,
        idx: usize,
        inner: Option<Value>,
    },
    /// **ST-1386** — phát tới phần tử đầu tiên predicate sai (gồm cả phần tử đó không phát).
    TakeWhile {
        f: Value,
        stopped: bool,
    },
    /// **ST-1386** — bỏ phần đầu còn đúng predicate; phần tử đầu sai được phát nguyên và tắt cờ.
    DropWhile {
        f: Value,
        dropping: bool,
    },
    /// **ST-1386** — bọc `(chỉ số, phần tử)` dạng `list` 2 phần tử (cùng mã hoá `list.enumerate`).
    Enumerate {
        next: i64,
    },
    /// **ST-1386** — nối nguồn khác sau khi nguồn hiện tại cạn; `other` là bản sao độc lập.
    Chain {
        other: Box<VisStream>,
        upstream_done: bool,
    },
    /// **ST-1386** — ghép cặp theo vị trí, dừng ở bên ngắn hơn; cặp là `list` 2 phần tử.
    Zip {
        other: Box<VisStream>,
        done: bool,
    },
}

#[derive(Debug, Clone)]
pub struct VisStream {
    pub src: StreamSrc,
    pub ops: Vec<StreamOp>,
    pub done: bool,
}
