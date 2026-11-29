<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Cổng định kỳ VD-289 — Song 64 (VD-412), Builder Agent 2 (2026-11-29)

Chạy tuần tự trên worktree `/home/ps/viswt/st375c`, nhánh `plan/st375c`, HEAD
`adcfb9452e01030fd168644e0c5e291b23e5cc05` (`[ST-00] VD-411: chot Song 63 ... + VD-412 mo Song 64`).
Lane journal-only, disjoint với a/b/d. Không soak/fuzz/3× full gate (VD-289); không tự đóng nợ;
không đụng sổ/`QUEUE.md`; không merge/push.

| # | Kiểm | Lệnh | Kết quả | Exit | Log | SHA256 (phần output) |
|---|---|---|---|---|---|---|
| 1 | clippy fresh, không cache | `CARGO_TARGET_DIR=/home/ps/vistmp/s64-clippy-fresh CARGO_BUILD_JOBS=2 TMPDIR=/home/ps/vistmp/tmp cargo clippy --workspace --all-targets -- -D warnings` | **0 warning thật** — 89 dòng `Checking/Compiling` thật (69 `Checking` + 20 `Compiling`), `Finished ... in 24.27s` | **0** | `/home/ps/vislogs/periodic-s64-clippy-fresh.log` | `49f70357d8c3c16397783d14a3f2e27c244f2807eb53bdf0a2b86d4b4f5484f7` |
| 2 | vis-targets | `./bin/vis-targets` | exit 0 — `vis-dag-check OK` 23 crate / 5 tầng / 0 cạnh cấm; core 20/20 `PASS` (windows-msvc), wasm32 17 `PASS` + `vis-cli EXPECTED_RED`; sqlite `PASS=45 EXPECTED_RED=2 FAIL=0` | **0** | `/home/ps/vislogs/periodic-s64-targets.log` | `f5d9add4b31f70017783e62bcc0db683898b9b3fa430e0b23710b3e194b5be18` |
| 3 | WASI smoke (đo lại) | `./bin/vis-targets --wasm` | exit 0 — sem `total=525 eligible=390 chay=390 pass=390 fail=0 coverage=100.0% target=85%`; suite `28 ca, 0 hỏng, runtime=node`; conformance `400 ca x 2 engine (373 .out + 27 .trap), 0 hỏng` | **0** | `/home/ps/vislogs/periodic-s64-wasm.log` | `945bc635fa2fa7b404580f1a580b3437c23abbf5552dc090691ab0a0cfd058b3` |

Mỗi log có dòng `EXIT_CODE=...` ở cuối phần output và dòng `SHA256(phan output, truoc dong nay)=...`
chốt ngay sau; sidecar `<log>.sha256` cùng giá trị (hash của phần output, trước dòng chốt).

## Ghi chú trung thực

- Bước 1 dùng target dir **riêng, sạch** (`/home/ps/vistmp/s64-clippy-fresh`, ban đầu trống) ⇒ không phải
  cache hit: có 89 dòng `Checking/Compiling` thật và thời gian 24.27s, không phải `Finished 0.0xs`.
  Từ khoá `warnings` xuất hiện đúng 1 lần — đó là cờ `-D warnings` trong dòng lệnh được echo, **không**
  phải warning của compiler. Toolchain cargo/rustc 1.100.0, `CARGO_BUILD_JOBS=2`, `TMPDIR` riêng.
- Bước 2 là CHECK chéo, không phải chạy thật trên Windows/wasm; hàng `coverage-note` nhắc rõ
  WASI **`eligible only`**, KHÔNG tuyên bố full support. Các dòng `vis-wasm-*` ở bước 2 là số liệu
  lần đo trước (2026-11-27) — số đo lại của lượt này nằm ở bước 3.
- Không soak 4h/24h, không fuzz 8h, không lặp 3× full gate (VD-289 — đang ở chế độ Phát triển Kiến trúc).
- Disk: đầu 13 G, sau 8.1 G (> ngưỡng dừng 5 G). Target dir riêng `/home/ps/vistmp/s64-clippy-fresh`
  có thể xoá để lấy lại đĩa nếu cần; không xoá trong lượt này vì vẫn an toàn.
- Không tag; `ST-309` vẫn BLOCKED. Không sửa sổ/`QUEUE.md`/mã nguồn.
