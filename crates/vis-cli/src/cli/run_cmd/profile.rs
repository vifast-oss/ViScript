// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1390 (0.13-6d, ADR-040)** — báo cáo hồ sơ JSON một dòng cho `vis run --profile <tệp>`.
//!
//! Hợp đồng: chỉ ghi khi runtime **đã chạy** (lỗi đọc/parse/tyck/codegen hoặc `--dry` không
//! ghi); khoá cố định đúng thứ tự `schema_version`, `engine`, `steps`, `elapsed_us`,
//! `exit_code`, `stdout_bytes`, `stderr_bytes`, `functions`; không timestamp; `elapsed_us` là
//! micro-giây đồng hồ tường quanh đúng lời gọi runtime; `stderr_bytes` chỉ đếm dòng chẩn
//! đoán/trap của engine (không gồm TAP/`--time`/cảnh báo quyền); `functions` sắp theo byte tên.

use std::fmt::Write as _;

use crate::cli::run::ma_thoat_khi_loi;
use vis_core::json::esc::esc_into;

/// Kiểu chẩn đoán runtime mà `run_cmd` mang ra khỏi luồng chạy.
pub(super) type ChanDoan = (String, u32, u32, String, String);

pub(super) struct BaoCao {
    engine: &'static str,
    steps: u64,
    elapsed_us: u64,
    exit_code: i32,
    stdout_bytes: usize,
    stderr_bytes: usize,
    functions: Vec<(String, u64)>,
}

impl BaoCao {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tu_ket_qua(
        engine: &'static str,
        steps: usize,
        elapsed_us: Option<u128>,
        stdout: &str,
        diags: &[ChanDoan],
        exit_val: i32,
        functions: Vec<(String, u64)>,
    ) -> Self {
        let exit_code = if diags.is_empty() {
            exit_val
        } else {
            let ds: Vec<(String, u32, u32, String)> = diags
                .iter()
                .map(|(ma, line, col, msg, _)| (ma.clone(), *line, *col, msg.clone()))
                .collect();
            ma_thoat_khi_loi(&ds) as i32
        };
        let stderr_bytes = diags
            .iter()
            .map(|(ma, line, col, msg, tep)| {
                format!("{tep}:{line}:{col}: error {ma}: {msg}\n").len()
            })
            .sum();
        Self {
            engine,
            steps: steps as u64,
            elapsed_us: elapsed_us.unwrap_or(0).min(u64::MAX as u128) as u64,
            exit_code,
            stdout_bytes: stdout.len(),
            stderr_bytes,
            functions,
        }
    }

    /// JSON **một dòng** + newline, khoá cố định thứ tự.
    pub(super) fn thanh_json(&self) -> String {
        let mut s = String::with_capacity(192);
        s.push_str("{\"schema_version\":1,\"engine\":\"");
        s.push_str(self.engine);
        s.push_str("\",\"steps\":");
        let _ = write!(s, "{}", self.steps);
        s.push_str(",\"elapsed_us\":");
        let _ = write!(s, "{}", self.elapsed_us);
        s.push_str(",\"exit_code\":");
        let _ = write!(s, "{}", self.exit_code);
        s.push_str(",\"stdout_bytes\":");
        let _ = write!(s, "{}", self.stdout_bytes);
        s.push_str(",\"stderr_bytes\":");
        let _ = write!(s, "{}", self.stderr_bytes);
        s.push_str(",\"functions\":[");
        for (i, (ten, so)) in self.functions.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str("{\"name\":\"");
            esc_into(ten, &mut s);
            s.push_str("\",\"calls\":");
            let _ = write!(s, "{so}");
            s.push('}');
        }
        s.push_str("]}\n");
        s
    }
}

/// Ghi báo cáo ra `duong`; lỗi I/O ⇒ in stderr và trả `false` (caller thoát 2).
pub(super) fn ghi_ho_so(duong: &str, bc: &BaoCao) -> bool {
    match std::fs::write(duong, bc.thanh_json()) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("vis run: không ghi được hồ sơ `{duong}`: {e}");
            false
        }
    }
}
