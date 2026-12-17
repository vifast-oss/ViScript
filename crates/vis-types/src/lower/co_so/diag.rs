// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1242** — helper phát chẩn đoán của `Lowerer` (tách khỏi `co_so.rs` giữ trần dòng).

use super::Lowerer;
use vis_syntax::{Diagnostic, Span};

impl<'a> Lowerer<'a> {
    /// **ST-1242** — chẩn đoán dùng câu chuẩn của sổ mã (đã đủ 5 ngữ qua `render_chi_tiet`).
    pub(crate) fn diag_canon(&mut self, code: &'static vis_diag::Code, span: Span) {
        let (line, col) = self.pos(span);
        self.diags.push(Diagnostic {
            code,
            message: code.message_vi.to_string(),
            span,
            line,
            col,
            suggestion: None,
            msg_id: None,
            args: Vec::new(),
        });
    }

    /// **ST-1242** — chép chẩn đoán có sẵn `MsgId`/args (giữ metadata dịch).
    pub(crate) fn diag_msg_msgid(
        &mut self,
        code: &'static vis_diag::Code,
        msg: String,
        span: Span,
        id: vis_diag::MsgId,
        args: Vec<String>,
    ) {
        let (line, col) = self.pos(span);
        self.diags.push(Diagnostic {
            code,
            message: msg,
            span,
            line,
            col,
            suggestion: None,
            msg_id: Some(id),
            args,
        });
    }

    /// **ST-1242** — chẩn đoán Tier-1 có mẫu catalog 5 ngữ (dựng `message` tiếng Việt từ mẫu).
    pub(crate) fn diag_mau(
        &mut self,
        code: &'static vis_diag::Code,
        key: &'static str,
        span: Span,
        args: &[String],
    ) {
        let (line, col) = self.pos(span);
        let msg =
            vis_diag::msg_catalog_vi(key, args).unwrap_or_else(|| code.message_vi.to_string());
        self.diags.push(Diagnostic {
            code,
            message: msg,
            span,
            line,
            col,
            suggestion: None,
            msg_id: vis_diag::catalog_id(key).map(vis_diag::MsgId::Catalog),
            args: args.to_vec(),
        });
    }

    /// **ST-825** — chẩn đoán tầng hạ có `MsgId`/`args` cho renderer đa ngữ.
    pub(crate) fn diag_msg(
        &mut self,
        code: &'static vis_diag::Code,
        msg: impl Into<String>,
        span: Span,
        id: vis_diag::MsgId,
        args: Vec<String>,
    ) {
        let (line, col) = self.pos(span);
        self.diags.push(Diagnostic {
            code,
            message: msg.into(),
            span,
            line,
            col,
            suggestion: None,
            msg_id: Some(id),
            args,
        });
    }
}
