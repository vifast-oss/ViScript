<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R58 — Báo cáo ViScript (Sóng 124 · `std.regex`)

- **Round:** R58
- **HEAD:** `bbd21c08`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-438a..b` trên `plan/std-regex` — không đổi VBC1, `Value` 32 B,
  0 `unsafe` trong mã repo; **một** dependency ngoài mới theo ADR `VD-521`.

## 1. Tóm tắt

Sóng 124 thêm `std.regex` 7 hàm qua `regex-lite 0.1.9`: `is_valid`, `is_match`,
`find`, `find_all`, `replace_first`, `replace_all`, `split`. Đây là ngoại lệ
dependency **duy nhất** sau `v0.1.1` (đã ghi trong `ROADMAP`, nay chốt bằng ADR
`VD-521`): thư viện thuần Rust, 0 `unsafe`, engine tuyến tính chống ReDoS, license
MIT/Apache-2.0.

## 2. Kết quả A/B

Không đo hiệu năng (không chạm FastOp/VM/VBC1). `vis-diff 100k lech=0`; 1 ca CLI
so interp ≡ VM **từng byte** cho cả 7 hàm. Mẫu biên dịch lại mỗi lời gọi — ghi nợ
cache 1-entry nếu benchmark sau này cho thấy đau.

## 3. Thay đổi

- **`regex-lite = 0.1.9`** trong `vis-runtime`; `Cargo.lock` chỉ thêm đúng crate này
  (không kéo crate bắc cầu khác).
- **API**: 7 hàm; mẫu hỏng ⇒ `Err(Error)` **dữ liệu** (trừ `is_valid` trả `false`).
  `find` trả `Result[str?, Error]`; `find_all`/`split` trả `Result[list[str], Error]`.
  `replace_*` dùng cú pháp `$1`/`${name}` của thư viện; `split` giữ đoạn rỗng ở biên.
  Chưa mở `captures`/named groups để giữ sóng nhỏ.
- **Wiring**: registry + `MODULES` 18 → **19**; dispatch mới `dispatch/regex.rs`.
- **Test**: unit (mẫu hỏng ở mọi hàm, find/find_all/replace/split, Unicode) + CLI
  parity `stdlib_it/regex.rs`; `stdid_tests` 250; `api_dong_bang` 3/3.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (commit cuối `bbd21c08` sau khi sửa fmt).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS** (lượt 1 flake test đếm thread `23→35` do test
  song song; chạy đơn PASS, lượt 2 toàn bộ PASS).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (95.471 chương trình, 94,5 s).
- `./bin/vis-targets --wasm`: **PASS** (WASI conformance 400×2, 0 hỏng).
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows gate: **PASS** (exit 0, sau khi sync commit fmt).

## 5. Ghi chú

- Flake `vm_khong_tao_them_thread_sau_khi_join` là **nhiễu toàn process** khi nhiều test
  song song tạo thread; test đơn luôn PASS. Đây là nợ test cần làm bền (serialize hoặc
  đo theo pool), không phải lỗi regex.
- Chưa cache regex; mỗi lời gọi biên dịch lại. Nếu cần, sóng sau thêm cache 1-entry
  theo mẫu (thread-local) mà không đổi API.

## 6. Việc tiếp theo

- **Sóng 125 `plan/std-url2`**: `url.parse` (map thành phần) + `url.join` (RFC 3986),
  thêm `Ty::ResultMapStrErr`.
- Sau đó cân nhắc `std.proc` MVP và mốc **`v0.2.0`**.
