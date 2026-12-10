<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R109 — Báo cáo ViScript (Sóng 175 · mở rộng smoke ví dụ)

- **Round:** R109
- **HEAD:** `e1a093cf`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-489a..b` trên `plan/std-smoke-vidu` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Audit P1 test coverage: smoke `test/vi-du-smoke.sh` phủ 48 ca (24 kịch bản × 2 engine), còn
**8/18 ví dụ chưa có ca nào** (`bao-cao-lop, cli-chao, csv-join, danh-sach, don-vi, ham, test,
xin-chao`) và `cli-chao` chỉ có positive.

Sóng 175 thêm:

1. Helper `expect_fail` — đòi **exit ≠ 0** + chuỗi lỗi ở stdout **hoặc** stderr.
2. 15 kịch bản mới × 2 engine (`interp`, `vm`): `bao-cao-lop` 2, `danh-sach` 2, `don-vi` 2,
   `ham` 2, `xin-chao` 1, `cli-chao` 3 positive + 2 lỗi âm (`thiếu --ten`, `tham số lạ`),
   `csv-join` 1 help.
3. Smoke tổng: **48 → 78 ca**, phủ **17/18** ví dụ (còn `test.vis` chạy bằng `vis test`, ngoài
   phạm vi `vis run`).

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `cli-chao --ten Minh --so-lan 1` | exit 0, `Xin chào Minh!` |
| `cli-chao --ten Minh --nga` | exit 0, `XIN CHÀO MINH!` |
| `cli-chao --giup` | exit 0, usage có `--ten TEN` |
| `cli-chao` thiếu `--ten` | exit 101, `thiếu tham số bắt buộc --ten` |
| `cli-chao --khong-co` | exit 101, `tham số lạ: '--khong-co'` |
| `csv-join` không đối số | exit 0, `cần đúng 3 tham số` |
| 7 ví dụ còn lại | grep stdout đúng |
| `test/vi-du-smoke.sh` | **78/78 PASS** cả hai engine |

## 3. Thay đổi

- `test/vi-du-smoke.sh` — helper `expect_fail` + 15 kịch bản mới.
- `agent/DECISIONS.md` — `VD-573`; `QUEUE` **921**; index **562**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4353/4353; smoke **78/78**.

## 5. Kiểm chứng subagent (`VD-511`)

- Không cần cặp subagent: bổ sung kịch bản smoke cơ học, đúng ngoại lệ `VD-511`.

## 6. Việc tiếp theo

- Đọc kết quả fuzz mutate 120 phút (~09:30 ICT), ghi `FUZZM_EXIT` + `sha256` cuối.
- Sóng kế: tiếp tục backlog P1/P2 (`/tmp/opencode/audit-fleet/BACKLOG.md`).
