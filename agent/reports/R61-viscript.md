<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R61 — Báo cáo ViScript (Sóng 127 · QA debt + `time` duration)

- **Round:** R61
- **HEAD:** `1f8a3111`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-441a..b` trên `plan/qa-debt` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 127 dọn 3 nợ audit sau Sóng 126 và thêm 2 hàm duration:
`time.parse_duration` / `time.format_duration`. Test tempdir chuyển sang RAII
(`TamDir`), test đếm thread toàn process dời sang binary `worker_leak_it`
(process-isolated, có mutex), comment “167 hàm” cũ được thay bằng tra
`StdId::COUNT`/API-STD. `host_parity` 79 → **81** hàm.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; 1 ca CLI parity cho duration.

## 3. Thay đổi

- **QA debt**: comment 167 → tra cứu; `TamDir` RAII trong `tests/stdlib_it.rs`
  cho 7 ca mới; dời `vm_khong_tao_them_thread_sau_khi_join` sang `worker_leak_it`
  (mutex serialize, chờ 2 s).
- **`time.parse_duration(str)`**: `d/h/m/s/ms`, số nguyên không âm, khoảng trắng
  tuỳ ý; cộng có kiểm tràn; âm/thập phân/đơn vị lạ/vượt `i64` ⇒ `Err`.
- **`time.format_duration(int)`**: dạng gọn tất định (`0ms`, `1s500ms`,
  `1h1m1s1ms`); âm ⇒ `Err`.
- **Wiring**: registry 2 hàm; dispatch `time_json.rs`; API-STD 253 → **255**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (lượt 2 sau khi `host_parity` lên 81).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS** (lượt 2; lượt 1 flake 2 ca `vis_test` khi chạy
  song song, chạy đơn PASS).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows gate: **PASS** (lượt 2).

## 5. Ghi chú

- Flake `vis_test` (exit 1 khi toàn bộ suite chạy song song) là nợ test/cache của
  CLI, không phải duration; test đơn PASS. Cần điều tra nếu tái diễn.
- `parse_duration` không nhận số thập phân/âm; `format_duration` không rút gọn
  `0s` (ví dụ `1m` thay vì `1m0s`) — đã test.

## 6. Việc tiếp theo

- **Sóng 128 `plan/std-crypto512`**: `crypto.sha512`, `crypto.sha512_bytes`,
  `crypto.hmac_sha512` (dùng `sha2` sẵn có, không dep mới).
- Sau đó cân nhắc mốc **`v0.2.0`**.
