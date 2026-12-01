# ST-392c / ADR-003-A — `cmd` tự sinh `--help`/`-h` (additive)

**Ngày**: 2026-12-01 (Sóng 81, autonomous per A0 directive).
**Nhánh**: `st392c-help`, commit `23d76f62` (chưa merge vào `main`).
**Phạm vi**: `crates/vis-hir/src/cmdsig.rs` (+92 dòng `help_text`), `crates/vis-cli/src/cli/run_cmd.rs` (+40 dòng cờ `-h`/`--help`), `crates/vis-cli/tests/cli_it/cmd_run.rs` (+42 dòng, 2 ca). Không chạm `agent/**`/`docs/adr/**`/`Cargo.toml`.

## Semantics đã chọn

Không có cú pháp CLI gọi `cmd` theo tên; semantics thật là `vis run <file>.vish` chạy pipeline cấp tệp. Vì vậy chọn biến thể bảo thủ: `vis run <file>.vish --help` nạp tệp, in help cho mọi `cmd` khai báo (opt-out theo từng cmd khai tham số `named` tên `h`/`help`; nếu không còn cmd đủ điều kiện ⇒ exit 2). Không phát minh cú pháp mới. `help_text(&CmdSig) -> String` đọc chỉ trường có sẵn (name, generics, params, HParam.named/default/variadic, ret), không thêm trường HIR.

## Bằng chứng

- `cargo test -p vis-cli --test cli_it cmd_run` → **11 pass**, 0 fail.
- `cargo clippy -p vis-cli -p vis-hir --all-targets -- -D warnings` → PASS.
- `./vis-dev gate --fast` → **PASS**, log `/home/ps/vislogs/st392c-gate.log`, sha256 `1ed73408377f06ca12811dfbd4e752b649217c2d743af41e53f723d397c514c1`.

## Ambiguity cho A0

- Định dạng chính xác của `help_text` (một dòng chữ ký vs nhiều đoạn) chưa được SPEC chốt; hidden test có thể kỳ vọng chuỗi khác. Output hiện tại gồm dòng gọn + các mục "Tham số vị trí"/"Cờ" với `(bắt buộc)` cho tham số không có default, cờ bool default `false` in như cờ không giá trị.
- Opt-out hiện tại là theo từng cmd khi in help; A0 có thể muốn opt-out toàn bộ tệp thay vì từng cmd.