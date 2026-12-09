<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R59 — Báo cáo ViScript (Sóng 125 · `url.parse` + `url.join`)

- **Round:** R59
- **HEAD:** `53c6c782`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-439a..b` trên `plan/std-url2` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 125 hoàn thiện `std.url`: `url.parse` tách URL thành map 7 thành phần
(`scheme/userinfo/host/port/path/query/fragment`, thiếu ⇒ chuỗi rỗng), `url.join`
ghép URL tương đối theo RFC 3986 §5.2 (merge path + remove dot segments). Base
không tuyệt đối ⇒ `Err` dữ liệu. Thêm `Ty::ResultMapStrErr` để giữ đúng kiểu
`Result[map[str,str], Error]`.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; 1 ca CLI so interp ≡ VM **từng byte**
cho parse/join, gồm cả ca base tương đối phải trả `Err`.

## 3. Thay đổi

- **`url.parse(str)`** — authority/userinfo/IPv6/port, `mailto:` không authority,
  `file:///path`; port không phải chữ số ⇒ `Err`; map 7 khoá cố định.
- **`url.join(base, rel)`** — RFC 3986 §5.2; đủ 23 ca chuẩn §5.4 trong unit test;
  base phải có scheme, nếu không ⇒ `Err` dữ liệu.
- **`Ty::ResultMapStrErr`** — `Result[map[str,str], Error]`; render `api_dong_bang`,
  nhóm “chỉ giá trị trả” `helper::kiem_arg`; `MODULES` giữ 19.
- **Wiring**: mở rộng `dispatch/url.rs` (không thêm tệp test cấp 1).

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS** (lượt 1 đỏ do `/tmp` đầy — test cũ để lại
  ~4,8 GB; đã dọn, lượt 2 PASS).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (95.471 chương trình, 67,0 s).
- `./bin/vis-targets --wasm`: **PASS** (chạy lại sau khi dọn `/tmp`).
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine (chạy lại).
- `psvn` Windows gate: **PASS** (exit 0).

## 5. Ghi chú

- `/tmp` là tmpfs ~7,2 GB; test `vis-up`/worker copy binary ~33 MB mỗi ca và chỉ dọn
  khi PASS. Khi cổng đỏ giữa chừng, rác tích tụ làm các cổng sau đỏ dây chuyền. Đã
  dọn 8.150 thư mục cũ; cần chạy `find /tmp -maxdepth 1 -name 'vs3-*' -mmin +10 -exec rm -rf {} +`
  trước mỗi chuỗi cổng dài.
- `url.parse` trả chuỗi rỗng cho thành phần thiếu (không phải `None`) để giữ
  `map[str,str]`; người dùng kiểm `== ""`.

## 6. Việc tiếp theo

- **Sóng 126 `plan/std-proc`**: `proc.run(cmd, args, stdin) -> Result[map[str,str], Error]`
  qua `Host::ngoai_day_du` sẵn có; map `{stdout, stderr, code, ok}`; timeout/allowlist
  do host quyết.
- Sau đó cân nhắc mốc **`v0.2.0`**.
