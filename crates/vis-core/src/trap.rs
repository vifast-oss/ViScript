// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-310a (VD-285)** — trap/abort runtime dùng chung.
//!
//! Chuyển **nguyên văn** từ `vis-interp/src/frame/core.rs` (khai báo) và
//! `vis-interp/src/interp.rs::pos` (tính dòng/cột) để `Value` (biến thể `Task`) và các trait
//! host có thể nằm ở `vis-core` mà không phụ thuộc ngược.

use vis_diag::{Code, MsgId};
use vis_syntax::{Diagnostic, Span};

use crate::value::{Pending, Value};

/// Lỗi runtime kèm `span`.
#[derive(Debug, Clone)]
pub struct Trap {
    pub code: &'static Code,
    pub msg: String,
    pub span: Span,
    /// Mẫu câu đa ngữ (ST-825); `None` ⇒ renderer dùng `code.message(lang)`.
    pub msg_id: Option<MsgId>,
    /// Tham số theo đúng thứ tự của `msg_id`.
    pub args: Vec<String>,
}

impl Trap {
    pub fn new(code: &'static Code, msg: impl Into<String>, span: Span) -> Self {
        Self {
            code,
            msg: msg.into(),
            span,
            msg_id: None,
            args: Vec::new(),
        }
    }

    /// **ST-1242** — dựng trap từ mẫu catalog 5 ngữ (câu Vi dựng từ mẫu + args).
    pub fn mau(code: &'static Code, key: &'static str, span: Span, args: &[String]) -> Self {
        let msg =
            vis_diag::msg_catalog_vi(key, args).unwrap_or_else(|| code.message_vi.to_string());
        Self {
            code,
            msg,
            span,
            msg_id: vis_diag::catalog_id(key).map(MsgId::Catalog),
            args: args.to_vec(),
        }
    }

    /// Gắn mẫu câu + tham số để web/CLI dịch được cả phần chi tiết.
    pub fn dich(mut self, id: MsgId, args: impl IntoIterator<Item = String>) -> Self {
        self.msg_id = Some(id);
        self.args = args.into_iter().collect();
        self
    }

    /// Chẩn đoán có **`line`/`col` thật** từ `span` + văn bản (VD-46).
    pub fn to_diag(&self, text: &str) -> Diagnostic {
        let (line, col) = pos(text, self.span);
        Diagnostic {
            code: self.code,
            message: self.msg.clone(),
            span: self.span,
            line,
            col,
            suggestion: None,
            msg_id: self.msg_id,
            args: self.args.clone(),
        }
    }
}

/// **ST-1242** — trap từ mẫu catalog (tiện cho emitter `trap_mau(...)`).
pub fn trap_mau(code: &'static Code, key: &'static str, span: Span, args: &[String]) -> Abort {
    Abort::Trap(Trap::mau(code, key, span, args))
}

/// Dừng chương trình: lỗi runtime, hoặc `return`/`?` trả sớm.
#[derive(Debug)]
pub enum Abort {
    Trap(Trap),
    Ret(Value),
    /// **ST-267/VD-251 (chỉ đường test/frame)**: frame hiện tại phải treo tại `await`.
    /// Runtime mặc định (`frame.enabled == false`) không bao giờ phát ra biến thể này.
    Pending(Pending),
}

pub type R<T> = Result<T, Abort>;

/// Vị trí `dòng:cột` (cột đếm theo **Unicode scalar**, bắt đầu từ 1 — §2.4) từ `span` + văn bản.
pub fn pos(text: &str, span: Span) -> (u32, u32) {
    let mut line = 1u32;
    let mut col = 1u32;
    for (i, c) in text.char_indices() {
        if i >= span.start {
            break;
        }
        match c {
            '\n' => {
                line += 1;
                col = 1;
            }
            // ST-13b (mục 7): tab = **4 cột** (SPEC/VD-12), không phải 1.
            '\t' => col += 4,
            _ => col += 1,
        }
    }
    (line, col)
}
