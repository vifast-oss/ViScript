<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R112 — Báo cáo ViScript (Sóng 179 · cài đặt mặc định dùng được + `--help` đúng chuẩn)

- **Round:** R112
- **HEAD:** `9dba0977`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-492a..b` trên `plan/std-help-install` — bắt đầu chuỗi thiết kế lại theo
  `MASTER-PLAN` (15 báo cáo review/redesign, **không GitHub Actions**, hạn chế soak dài,
  song song `ps`+`psvn`). API-STD giữ **317**/26, VBC1=2, `Value` 32 B, 0 dep mới.

## 1. Tóm tắt

Ba lỗi chặn người dùng thật được sửa trong một sóng:

1. **Installer mặc định 404:** `install.sh`/`install.ps1` kênh `stable` tải
   `releases/download/channel-stable.json` thiếu `<tag>` (đo trực tiếp: HTTP 404; bản ghim
   `v0.2.0` trả 302). Nay thử `channel-<kênh>.json` trước (tương thích mirror), hỏng thì phân
   giải qua `releases/latest/download/SHA256SUMS` rồi đi đường pin.
2. **`--help` sai chuẩn:** mọi lệnh con in usage ra stderr, exit 2. Nay `tro_giup` ở `main.rs`
   bắt `--help`/`-h`/`help` tới tham số vị trí đầu → in **stdout**, exit **0**; `run`/`fmt`/
   `check`/`test`/`explain` có usage riêng bản stdout. Đối số chương trình sau `--` không bị nuốt.
3. **Help `vis run` nói ngược mặc định:** ghi "mặc định: không siết" trong khi code mặc định
   bật siết (`siet = !no_strict_caps && !audit_caps`) — sửa văn bản cho khớp.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `vis --help` / `vis help` | exit 0, stdout 1.216 byte, stderr 0 |
| `vis fmt --help` | exit 0, stdout 2.251 byte |
| `vis run --help` | stdout chứa "mặc định: bật siết", không còn câu cũ |
| `vis run khong-ton-tai.vis -- --help` | exit 2 lỗi đọc tệp như cũ (không bị nuốt thành help) |
| `help_cli` (mới) | 3/3 PASS |
| 6 ca vistest ghim cũ (`--help` exit 2) | chuyển hợp đồng VD-576: stdout exit 0, đủ tên cờ trong usage test |
| `install_test.sh` | 47 ok, gồm ca mới 7d kênh stable qua latest (mock không có channel) |

## 3. Thay đổi

- `install.sh`, `install.ps1` — fallback kênh qua latest/SHA256SUMS.
- `crates/vis-cli/src/main.rs` — `tro_giup` + usage text/ok tách bạch.
- `cli/run.rs` (usage_run_ok + chữ siết), `cli/fmt.rs`, `cli/check.rs` (usage_*_ok),
  `vistest/run.rs` (usage_ok, `-h/--help` → usage_ok).
- Test: `cli_it/help_cli.rs` mới; cập nhật 6 ca vistest; `test/visup/install_test.sh` ca 7d.
- `agent/DECISIONS.md` — `VD-576`; `QUEUE` **927**; index **565**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- psvn `gate --fast`: **PASS** 4357/4357; smoke **78/78**; install_test trên psvn ghi riêng.

## 5. Kiểm chứng subagent

Review UX/release (`ses_da23ab961...`) phát hiện cả 3 lỗi trên bằng đo trực tiếp; phiên chính
tự kiểm chứng lại bằng curl + chạy nhị phân trước khi sửa.

## 6. Việc tiếp theo (MASTER-PLAN)

- **S180**: `docs/getting-started.md` (cài → chạy ví dụ đầu → mã thoát/lỗi thường gặp) +
  nối `vi-du-smoke` vào `gate --fast`.
- **S181**: chẩn đoán thật — `chan[T]()` thiếu đối số + phát `VS0508` không-Sendable.
- `mps` tạm bỏ qua (máy bận); macOS asset hoãn tới Pha phát hành local.
