<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R54 — Báo cáo ViScript (Sóng 120 · `std.rand`)

- **Round:** R54
- **HEAD:** `c3b3d337`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-434a..b` trên `plan/std-rand` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 120 thêm `std.rand` 8 hàm qua trait `RandHost`: `seeded`, `int`, `float`,
`bool`, `bytes`, `uuid`, `choice`, `shuffle`. PRNG là **Xoshiro256\*\*** mở seed
bằng SplitMix64, **tất định theo seed tường minh** (`rand.seeded(n)`), state nằm
trong host instance — không global/thread-local. Đây **không phải CSPRNG**:
`uuid` chỉ đúng hình thức v4, không dùng cho mật khẩu/token.

## 2. Kết quả A/B

Không đo hiệu năng (thêm host trait + dispatch, không chạm FastOp/VM/VBC1).
`vis-diff 100k lech=0` xác nhận hai engine tương đương; 1 ca CLI so interp ≡ VM
với cùng seed, và chạy interp hai lần để khoá tính tất định giữa process.

## 3. Thay đổi

- **`vis-core`**: `host/rand.rs` — `RandHost { seed(u64), next_u64(), fill_bytes(&mut [u8]) }`
  object-safe, `fill_bytes` mặc định lấy little-endian từ `next_u64`; `Host::rand()`
  mặc định `None` ⇒ `VS0604`.
- **`vis-host-native`**: `RandHostNative` — SplitMix64 mở rộng seed → 4×u64 rồi
  Xoshiro256\*\*; seed mặc định từ `SystemTime` + pid + bộ đếm `AtomicU64`.
- **`std.rand`**: `int(min,max)` khoảng **đóng**, rejection sampling (không lệch
  modulo), hỗ trợ cả `i64::MIN..=i64::MAX`; `float` lấy 53 bit mantissa ⇒ `[0,1)`;
  `bytes(n)` ≤ 1 MiB; `uuid` đặt bit version 4 + variant RFC 4122; `choice([])`
  trap `VS0501`; `shuffle` Fisher–Yates trả list mới.
- **Wiring**: `run_with_hosts_caps_sys` (interp) và `run_with_full_hosts_caps_sys`
  (VM) thêm tham số `rand`; CLI truyền `RandHostNative` cho đường sync. Async/worker
  `>1` không mang host ⇒ `VS0604` (cùng giới hạn `std.env`/`std.io`).
- **Test**: unit `st420a_tests` (seed cố định, `int(5,5)=5`, dải đầy đủ i64,
  `min>max` trap, float `[0,1)`, bytes đúng độ dài/miền, UUID đúng format/version/
  variant, choice/shuffle, thiếu host ⇒ `VS0604`); CLI parity `stdlib_it/rand.rs`.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (95.471 chương trình, 66,1 s).
- `./bin/vis-targets --wasm`: **PASS** (WASI conformance 400×2, 0 hỏng).
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows gate: **PASS lượt 1** (exit 0).

## 5. Ghi chú

- Seed ngầm từ thời gian chỉ dùng cho `RandHostNative::new()`; mọi test/parity đều
  gọi `rand.seeded(n)` trước khi lấy số.
- `rand.choice`/`rand.shuffle` dùng generic `Ty::Var(0)` như `list.reverse`, không
  thêm biến thể `Ty` mới.
- Không thêm `Option[T]`/`Result[T,E]` tổng quát; `choice([])` vì thế trap thay vì
  trả `None`.

## 6. Việc tiếp theo

- **Sóng 121 `plan/std-time-io`**: `time.sleep_ms` **sync-only** (guard frame async
  trả `Err` rõ, validate âm/cap) + `std.io.read_stdin` (cap 8 MiB). Hoãn `std.proc`
  async/spawn vì `exec.*`/`Ngoai` đã có MVP đồng bộ; timer động production là sóng riêng.
