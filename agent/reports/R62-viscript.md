<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R62 — Báo cáo ViScript (Sóng 128 · SHA-512/HMAC-SHA512)

- **Round:** R62
- **HEAD:** `cc615a62`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-442a..b` trên `plan/std-crypto512` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 128 bổ sung `crypto.sha512`, `crypto.sha512_bytes`, `crypto.hmac_sha512` dùng
`sha2` sẵn có. Hex thường (128 ký tự); HMAC theo RFC 2104 với block 128 byte, key
>128 byte được băm SHA-512 trước. API-STD 255 → **258**.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; 1 ca CLI parity interp ≡ VM cho cả 3 hàm.

## 3. Thay đổi

- **`crypto.sha512(str) -> str`** — digest SHA-512 hex thường.
- **`crypto.sha512_bytes(list[int]) -> Result[str, Error]`** — byte 0..=255; sai kiểu/
  ngoài biên ⇒ `Err` dữ liệu.
- **`crypto.hmac_sha512(key, msg) -> str`** — RFC 2104, IPAD/OPAD 128 byte.
- **Wiring**: registry 3 hàm; dispatch `crypto.rs`; `MODULES` giữ 20.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows gate: **PASS**.

## 5. Ghi chú

- Vector khoá: SHA-512("abc") và HMAC-SHA512("key", "The quick brown fox…") đã test.
- Không thêm `sha384`/`sha224`; nếu cần có thể làm sóng sau vì `sha2` hỗ trợ sẵn.

## 6. Việc tiếp theo

- **Sóng 129 `plan/release-v020`**: bump workspace `0.1.1 → 0.2.0`, nhãn cache
  `v020`, CHANGELOG/README/SPEC/COMPAT/VISUP/VSIX; sau đó mới tag/Release.
