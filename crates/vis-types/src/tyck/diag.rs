// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1242** — helper phát chẩn đoán của `Checker` (tách khỏi `tyck/mod.rs` giữ trần dòng).

use super::Checker;
use vis_syntax::{Diagnostic, Span};

impl<'a> Checker<'a> {
    // ----- chẩn đoán + tiện ích -----

    /// **B5c (VD-764)** — như [`Self::diag`] nhưng kèm gợi ý sửa máy đọc được cho LSP.
    /// **ST-825** — như [`Self::diag`] nhưng gắn `MsgId` + `args` cho renderer đa ngữ.
    pub(crate) fn diag_msg(
        &mut self,
        code: &'static vis_diag::Code,
        msg: impl Into<String>,
        span: Span,
        id: vis_diag::MsgId,
        args: Vec<String>,
    ) {
        self.diags.push(Diagnostic {
            code,
            message: msg.into(),
            span,
            line: 0,
            col: 0,
            suggestion: None,
            msg_id: Some(id),
            args,
        });
    }

    /// **ST-1242** — chẩn đoán dùng câu chuẩn của sổ mã (đã đủ 5 ngữ qua `render_chi_tiet`).
    pub(crate) fn diag_canon(&mut self, code: &'static vis_diag::Code, span: Span) {
        self.diags.push(Diagnostic {
            code,
            message: code.message_vi.to_string(),
            span,
            line: 0,
            col: 0,
            suggestion: None,
            msg_id: None,
            args: Vec::new(),
        });
    }

    /// **ST-1242** — chẩn đoán Tier-1 có mẫu catalog 5 ngữ; `message` tiếng Việt dựng từ mẫu.
    pub(crate) fn diag_mau(
        &mut self,
        code: &'static vis_diag::Code,
        key: &'static str,
        span: Span,
        args: &[String],
    ) {
        let msg =
            vis_diag::msg_catalog_vi(key, args).unwrap_or_else(|| code.message_vi.to_string());
        self.diags.push(Diagnostic {
            code,
            message: msg,
            span,
            line: 0,
            col: 0,
            suggestion: None,
            msg_id: vis_diag::catalog_id(key).map(vis_diag::MsgId::Catalog),
            args: args.to_vec(),
        });
    }

    /// **ST-1242** — như `diag_mau` kèm gợi ý sửa máy đọc được.
    pub(crate) fn diag_goi_y_mau(
        &mut self,
        code: &'static vis_diag::Code,
        key: &'static str,
        span: Span,
        suggestion: Option<Box<vis_syntax::Suggestion>>,
        args: &[String],
    ) {
        let msg =
            vis_diag::msg_catalog_vi(key, args).unwrap_or_else(|| code.message_vi.to_string());
        self.diags.push(Diagnostic {
            code,
            message: msg,
            span,
            line: 0,
            col: 0,
            suggestion,
            msg_id: vis_diag::catalog_id(key).map(vis_diag::MsgId::Catalog),
            args: args.to_vec(),
        });
    }

    /// **ST-825** — gắn `MsgId`/`args` cho chẩn đoán **vừa phát** (dùng sau `diag_goi_y`).
    pub(crate) fn gan_msg(&mut self, id: vis_diag::MsgId, args: Vec<String>) {
        if let Some(d) = self.diags.last_mut() {
            d.msg_id = Some(id);
            d.args = args;
        }
    }
}
