// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-870 (ADR-025)** — cảnh báo `VS0417` (`must_use`) và `VS0418` (`if let` irrefutable).
//! Tách riêng để giữ `tyck/mod.rs`/`stmt.rs` dưới trần R1-mềm.

use super::*;
use vis_hir::ty::Type;

/// Module `std.*` được coi là **thuần** (không IO/DB/mạng/tiến trình/đồng hồ/ngẫu nhiên):
/// bỏ kết quả của chúng là `VS0417`. Mọi module khác đi đường an toàn (không cảnh báo trừ
/// `Result`/`Option` theo quy tắc chung bên dưới).
const MOD_THUAN: &[&str] = &[
    "str", "list", "map", "path", "json", "math", "csv", "regex", "bytes", "toml", "ini", "semver",
    "url", "base64", "hash", "coll", "testing",
];

/// Module có tác dụng phụ/IO/đọc môi trường — **tuyệt đối không** cảnh báo kể cả trả
/// `Result`/`Option`.
const MOD_CO_TAC_DUNG_PHU: &[&str] = &[
    "fs", "net", "http", "sqlite", "proc", "env", "io", "term", "log", "sys", "os", "crypto",
    "time", "rand", "args",
];

impl<'a> Checker<'a> {
    /// Một câu lệnh `HStmt::Expr(call)` bị bỏ kết quả. Chỉ áp tập thuần/Result/Option, không
    /// cảnh báo ở biểu thức đuôi (`in_value`), trong `test fn`, hay khi `quiet`.
    pub(crate) fn kiem_canh_bao_must_use(&mut self, e: &HExpr, t: &Type) {
        if self.in_value || self.trong_test || self.quiet > 0 {
            return;
        }
        if t.is_error_or_unknown() || matches!(t, Type::Unit | Type::Never) {
            return;
        }
        let HExpr::Call { callee, .. } = e else {
            return;
        };
        if !self.goi_must_use(callee, t) {
            return;
        }
        self.diag_msg(
            MUST_USE,
            MUST_USE.message_vi,
            e.span(),
            vis_diag::MsgId::MustUse,
            vec![],
        );
    }

    fn kieu_nhan_nhanh(&self, e: &HExpr) -> Option<Type> {
        match e {
            HExpr::Var { sym: Some(s), .. } => self.env.get(*s as usize).and_then(|x| x.clone()),
            HExpr::Lit { ty, .. } => Some(ty.clone()),
            _ => None,
        }
    }

    fn la_kieu_thuann(&self, t: &Type) -> bool {
        matches!(
            t,
            Type::Str
                | Type::List(_)
                | Type::Set(_)
                | Type::Map(..)
                | Type::Bytes
                | Type::Opt(_)
                | Type::Result(..)
        )
    }

    fn goi_must_use(&self, callee: &HExpr, ret: &Type) -> bool {
        let la_opt_or_res = matches!(ret, Type::Opt(_) | Type::Result(..));
        match callee {
            HExpr::Var { name, sym, .. } => {
                if let Some(rest) = name.strip_prefix("std/") {
                    let n = rest.split('.').next().unwrap_or("");
                    if MOD_THUAN.contains(&n) {
                        return true;
                    }
                    if MOD_CO_TAC_DUNG_PHU.contains(&n) {
                        return false;
                    }
                    // Module chưa phân loại: chỉ cảnh báo khi bị đánh rơi Result/Option.
                    return la_opt_or_res;
                }
                if let Some(s) = sym {
                    let item = self.symbols.kind_of(*s) == Some(vis_hir::symbols::SymKind::Item);
                    let builtin =
                        self.symbols.kind_of(*s) == Some(vis_hir::symbols::SymKind::Builtin);
                    if builtin {
                        // Hàm dựng sẵn có side effect/IO/kiểm thử không cảnh báo.
                        return !matches!(
                            name.as_str(),
                            "print"
                                | "echo"
                                | "assert"
                                | "assert_eq"
                                | "assert_ne"
                                | "assert_err"
                                | "panic"
                                | "lines"
                                | "take"
                                | "ref"
                        );
                    }
                    // Hàm người dùng trả Result/Option bị bỏ rơi — hữu ích để bắt quên xử lý lỗi.
                    return la_opt_or_res && item;
                }
                // Closure/biến không có sym hoặc tên lạ: miễn cảnh báo (trừ `std.*` ở trên).
                false
            }
            HExpr::Field { base, name, .. } => {
                // Phương thức builtin trên container/primitive thuộc diện copy-on-write/thuần,
                // **trừ `push`** — `xs.push(v)` câu lệnh độc lập có ngữ nghĩa ghi ngược (VD-51/
                // ST-811), không phải bỏ giá trị.
                if let Some(t) = self.kieu_nhan_nhanh(base) {
                    if self.la_kieu_thuann(&t) && name != "push" {
                        return true;
                    }
                }
                // `str.trim(s)`/`list.sort(xs)` còn lại dạng Field nếu chưa chuyển std.* —
                // nhận theo tên module thuần khi base là tên trần.
                if let HExpr::Var {
                    name: base_name,
                    sym: None,
                    ..
                } = &**base
                {
                    if MOD_THUAN.contains(&base_name.as_str()) {
                        return true;
                    }
                    if MOD_CO_TAC_DUNG_PHU.contains(&base_name.as_str()) {
                        return false;
                    }
                }
                // Phương thức trên kiểu lạ/record: chỉ cảnh báo khi trả Result/Option.
                la_opt_or_res
            }
            _ => false,
        }
    }

    /// `VS0418`: pattern của `if let`/`while let` phủ hết kiểu biểu thức.
    pub(crate) fn canh_bao_if_let_irrefutable(&mut self, pat: &HPat, vt: &Type, span: Span) {
        if self.quiet > 0 || vt.is_error_or_unknown() || matches!(vt, Type::Never) {
            return;
        }
        if !self.pat_phu_het(pat, vt) {
            return;
        }
        self.diag_msg(
            IF_LET_IRREFUTABLE,
            IF_LET_IRREFUTABLE.message_vi,
            span,
            vis_diag::MsgId::IfLetIrrefutable,
            vec![],
        );
    }
}
