// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — xuất kết quả cuối của `vis run` tách cơ cấu từ `run_cmd.rs`.

use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn xuat_cuoi(
    loi_codegen: bool,
    tap: bool,
    tep: &str,
    stdout: &str,
    diags: &[(String, u32, u32, String, String)],
    steps: usize,
    exit_val: i32,
    thoi_gian_us: Option<u128>,
    do_thoi_gian: bool,
) -> ExitCode {
    if loi_codegen {
        if tap {
            eprintln!("not ok 1 - {} (codegen)", crate::cli::bundle::ten_hien(tep));
        }
        return ExitCode::from(1);
    }
    if !xuat_stdout(stdout) {
        return ExitCode::from(2);
    }
    if diags.is_empty() {
        if tap {
            eprintln!(
                "ok 1 - {} (steps={})",
                crate::cli::bundle::ten_hien(tep),
                steps
            );
        }
        // **VD-270**: dòng thời gian là **dòng cuối** trên stderr, sau cả dòng TAP `ok`.
        in_thoi_gian(do_thoi_gian, thoi_gian_us);
        ExitCode::from(exit_val as u8)
    } else {
        for (ma, line, col, msg, tep_that) in diags {
            eprintln!("{tep_that}:{line}:{col}: error {ma}: {msg}");
        }
        if tap {
            eprintln!(
                "not ok 1 - {} ({}, steps={})",
                crate::cli::bundle::ten_hien(tep),
                diags[0].0,
                steps
            );
        }
        // **VD-270**: trap/lỗi **lúc chạy** ⇒ runtime đã chạy ⇒ vẫn in dòng thời gian, sau TAP.
        in_thoi_gian(do_thoi_gian, thoi_gian_us);
        // `ma_thoat_khi_loi` có chữ ký cũ (4-tuple); bỏ trường tên tệp trước khi gọi.
        let ma_loi: Vec<(String, u32, u32, String)> = diags
            .iter()
            .map(|(ma, line, col, msg, _)| (ma.clone(), *line, *col, msg.clone()))
            .collect();
        ExitCode::from(ma_thoat_khi_loi(&ma_loi))
    }
}
