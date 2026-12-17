// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — test `st238` tách cơ cấu từ `run_cmd.rs`.
use super::*;

#[test]
fn probe_khong_nuot_loi_cu_phap() {
    let bad = "fn main(:\n    print(\"x\")\n";
    assert_eq!(
        kiem_cu_phap_probe("bad.vis", bad, Mode::Script, Lang::Vi),
        Some(ExitCode::from(2)),
        "tệp sai cú pháp ⇒ exit 2"
    );
    let ok = "fn main():\n    print(\"x\")\n";
    assert_eq!(
        kiem_cu_phap_probe("ok.vis", ok, Mode::Script, Lang::Vi),
        None,
        "tệp hợp lệ ⇒ tiếp tục probe"
    );
}
