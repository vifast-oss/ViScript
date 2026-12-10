<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R111 — Báo cáo ViScript (Sóng 177 · `fmt --check` không lộ path nội bộ)

- **Round:** R111
- **HEAD:** `d4694751`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-491a..b` trên `plan/std-fmt-path` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Audit P1 UX: cảnh báo `vis fmt --check` trên `.vish` lệch thụt lề trỏ tài liệu **nội bộ repo**
`agent/HOST-BAO-DAM.md` — người dùng cuối không có tệp này.

Sóng 177:

1. Đổi thông điệp sang hướng dẫn người dùng: ``xem `vis fmt --indent-report` ``.
2. Khẳng định trong test `check_canh_bao_khong_do`: stderr **không** chứa `agent/` và **có**
   `--indent-report`.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `fmt --check` trên `.vish` lệch | exit 0, stderr cảnh báo, stdout rỗng |
| stderr chứa `agent/` | **không** |
| stderr chứa `--indent-report` | **có** |
| `check_canh_bao_khong_do` | PASS |

## 3. Thay đổi

- `crates/vis-cli/src/cli/fmt.rs` — thông điệp cảnh báo trỏ `vis fmt --indent-report`.
- `crates/vis-cli/tests/cli_it/fmt_indent.rs` — 2 assertion mới.
- `agent/DECISIONS.md` — `VD-575`; `QUEUE` **925**; index **564**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4354/4354; smoke **78/78**.

## 5. Kiểm chứng subagent (`VD-511`)

- Không cần cặp subagent: 1 chuỗi thông điệp + 2 assertion, đúng ngoại lệ task cơ học nhỏ.

## 6. Việc tiếp theo

- **Fuzz mutate 120 phút — EXIT=0** (`2026-12-10T02:30:51Z`): tổng **39.137.052** ca đột biến;
  decode từ chối 24.010.053, verify từ chối 1.098.376, chạy được 14.028.623, **vi phạm 0**,
  ca lâu nhất 44,5 giây, 7.201 giây. Log `/home/ps/vislogs/highpeak-20261210/run.log`;
  `run.log.sha256` = `19b458e0…9784` (hash trước dòng `HIGHPEAK DONE` cuối; sha toàn tệp
  hiện tại `671b52e1…efb1`). Cùng đợt cao điểm: 5×`vis-diff` 100k `EXIT=0`, WASI conformance
  `EXIT=0` (373 ca), fuzz verify 5M `EXIT=0`.
- Rà backlog hợp nhất 15 báo cáo review/thiết kế lại: `MASTER-PLAN` tại
  `/tmp/opencode/audit-fleet/redesign-20261210/` (không dùng GitHub Actions theo quyết định
  chủ dự án 2026-12-10).
