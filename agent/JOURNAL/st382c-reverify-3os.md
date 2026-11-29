<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-382c — Re-verify 3-OS sau fix ST-382a (VD-426 §3) — Builder Agent 2 (2026-11-29)

Chạy trên worktree `/home/ps/viswt/st382c`, nhánh `plan/st382c`, HEAD
`bb631b8ece31e4a7e336e215028adaa785b3945d`, nền `main`
`63c48f29d0cbf1f13f3b5204514a374c9e46b781` (commit `[ST-00]` QUEUE thêm 4 hàng
`ST-382a..d`). Lane **journal-only**, disjoint với a/b/d: **KHÔNG** đụng `crates/`,
`bin/`, docs, sổ, `QUEUE.md`; **KHÔNG** merge/push/tag; **KHÔNG** mở `ST-309`;
**KHÔNG** soak 4h/24h, fuzz 8h hay lặp 3× full gate (VD-289 — đang ở chế độ Phát triển
Kiến trúc).

Mọi log nằm ngoài repo: `/home/ps/vislogs/st382c-*.log`; sidecar `<log>.sha256` =
`sha256sum` **toàn tệp**. Cột SHA256 trong bảng là giá trị sidecar đó. Exit code đọc từ
dòng chốt `# [exit=N]` do chính runner ghi vào cuối log (không suy từ `$?` của lệnh gọi).
Toolchain do `vis-dev` tự chọn `/home/ps/.cargo/bin/cargo` **1.100.0** (cargo `/usr/bin`
1.93.1 trên PATH bị từ chối), `CARGO_BUILD_JOBS=2`.

## Trạng thái fix ST-382a tại thời điểm đo — trung thực

- `git -C /home/ps/ViScript log --oneline -3`: đỉnh `main` vẫn là `63c48f29` (**KHÔNG** có
  commit fix). Fix `765137e7c9db9742503d8189e5e812498a0b0116`
  (`[ST-382a] fix: doc-link vis-host-linux song OS`, 1 tệp `vis-host-linux/src/lib.rs`,
  `+4 −4`) chỉ tồn tại trên `refs/heads/plan/st382a` (lane a) — **CHƯA landed vào `main`**,
  cũng **KHÔNG có trong HEAD `bb631b8e` của lane này**.
- Vì vậy **chu kỳ gate/targets/wasm dưới đây chạy trên nền `bb631b8e` (trước khi fix
  landed)**. Đây là **baseline đối chiếu**, KHÔNG phải re-verify sau fix, và **KHÔNG** được
  dùng để tuyên bố 3-OS sạch cho bản đã fix.
- Bằng chứng cross-OS cho **chính fix** đã do ST-382a thu thập riêng — xem mục
  "Cross-check" bên dưới. Lane này **không tự chạy lại** gate/targets/wasm trên `mps`/`psvn`
  vì fix chưa landed; chỉ làm `--check` để ghi nhận kết nối.

## Bảng exit code thật (log của lane c)

| # | Máy / kiểm | Lệnh | Kết quả thật | Exit | Log | SHA256 (toàn tệp) |
|---|---|---|---|---|---|---|
| 1 | `ps` Linux · gate | `./vis-dev gate --fast` | **PASS** — fmt OK, clippy OK, `--- rustdoc: OK` (dòng 147), `--- luật R1..R10: OK`, toolchain/release/build/doc-examples OK, `Summary 3989 tests run: 3989 passed, 4 skipped`, `--- L0 test: OK` | **0** | `st382c-gate-fast.log` | `2e6357d85a17eef651d9ddfddfb25e9ddb8192dd24a438989aaef36f087eff7b` |
| 2 | `ps` Linux · targets | `./bin/vis-targets` | **PASS** — `vis-dag-check OK` 23 crate / 5 tầng / 0 cạnh cấm; core `PASS=47 EXPECTED_RED=0 FAIL=0`; sqlite `PASS=45 EXPECTED_RED=2 FAIL=0` | **0** | `st382c-targets.log` | `c63d4734cb7abcf001fd549e46068bc7123c263ca1df4e85364d1a2bb1b5295c` |
| 3 | `ps` Linux · WASI | `./bin/vis-targets --wasm` | **PASS** — sem `total=525 eligible=390 chay=390 excluded=135 pass=390 fail=0 coverage=100.0% target=85%`; suite **28 ca, 0 hỏng, runtime=node**; conformance **400 ca × 2 engine (373 `.out` + 27 `.trap`), 0 hỏng** | **0** | `st382c-wasm.log` | `d756e6b4ef4684cca248424cfcae24f9f9b9008cd562ddc6b0ca5c08e471a0a7` |
| 4 | `mps` macOS · connectivity | `bin/vis-remote mps --check` | **OK** — `.exit` của `true`=0 / `false`=1 đọc từ tệp trên máy đích, `vis-remote: --check OK`. **Chỉ chẩn đoán kết nối; KHÔNG chạy gate/targets/wasm** (fix chưa landed) ⇒ kết quả re-verify trên `mps` = **CHỜ** | **0** | `st382c-mps-check.log` | `79c60059babfa5772cb1eba8fb3eb13f669cb81e694b9f1ff22ea4d1d4ad491f` |
| 5 | `psvn` Windows · connectivity | `bin/vis-remote psvn --check` | **OK** — `.exit` của `true`=0 / `false`=1 đọc từ tệp trên máy đích, `vis-remote: --check OK`. **Chỉ chẩn đoán kết nối; KHÔNG chạy gate/targets/wasm** (fix chưa landed) ⇒ kết quả re-verify trên `psvn` = **CHỜ** | **0** | `st382c-psvn-check.log` | `d8ebb692c7616cc6bc610bfe5d1005ca7a623e7a5e336cb0061d46369ba7991a` |

Các số ở rows 1–3 khớp baseline `ST-381b`/VD-425 (`3989/3989`, core `47/0/0`, sqlite
`45/2/0`, WASI sem `390/390`, suite `28/28`, conformance `400×2`) — nhất quán với việc
lane này chạy trên cùng nền `bb631b8e`. `vis-targets` là **CHECK biên dịch chéo**, không
chạy thật trên Windows/wasm; `coverage-note` nhắc WASI **`eligible only`**, KHÔNG tuyên
bố full support.

## Cross-check: bằng chứng doc cross-OS của ST-382a (không phải của lane c)

Bảng dưới trích **log có sẵn của lane a**, lane này chỉ đọc để đối chiếu — không tạo ra,
không sửa. Đây là phần duy nhất hiện có bằng chứng doc **sau fix** trên cả 3 OS.

| OS | Log (lane a) | Lệnh | Exit thật | Dòng chốt |
|---|---|---|---|---|
| `ps` Linux | `st382a-doc-ps.log` | `RUSTDOCFLAGS='-D warnings' cargo doc -p vis-host-linux --no-deps` (crate thật trong `/home/ps/viswt/st382a`) | **0** | `EXIT_CODE=0` (dòng 20); `Finished dev profile` + `Generated …/vis_host_linux/index.html` |
| `mps` macOS | `st382a-doc-mps.log` | `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps` qua `vis-remote mps`, crate **tái dựng từ source đã fix** trong temp (`vis-host-linux-xos`) | **0** | `vis-remote-exit=0` (dòng 49), `[exit=0]` (dòng 54); exit đọc từ tệp `.exit` trên máy đích |
| `psvn` Windows | `st382a-doc-psvn.log` | `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps` qua `vis-remote psvn`, crate **tái dựng từ source đã fix** trong temp (`vis-host-linux-xos`) | **0** | `vis-remote-exit=0` (dòng 53), `[exit=0]` (dòng 58); exit đọc từ tệp `.exit` trên máy đích |

## Ghi chú trung thực / caveat

1. **KHÔNG tuyên bố 3-OS sạch cho chu kỳ re-verify của lane c.** Rows 1–3 là baseline trên
   `bb631b8e` (trước fix landed); rows 4–5 chỉ là connectivity check. Fix đang ở
   `plan/st382a`, chưa trên `main`.
2. Bằng chứng doc cross-OS exit 0 ở mục Cross-check là của **ST-382a**, thu riêng. Trên
   `mps`/`psvn` ST-382a dùng **crate tái dựng trong temp từ nội dung `lib.rs` đã fix**
   (vì máy từ xa không có worktree đó), không phải chạy `vis-dev gate --fast`/
   `vis-targets` thật trên hai máy này. Không được đọc là "đã re-verify full gate 3 OS".
3. **KHÔNG tự tuyên bố đủ 4/4 tiêu chí thoát `VD-289`.** VD-425 ghi tiêu chí (4) bench
   chưa đáp ứng; tiêu chí (3) chỉ có bằng chứng doc cross-OS từ lane a, chưa có chu kỳ
   gate/targets/wasm 3 OS sau khi fix landed. Việc cập nhật hồ sơ Go/No-Go thuộc `ST-382d`.
4. `check_report.py --all` trong **worktree này** in `PASS (38 báo cáo, 624 hàng QUEUE phủ
   đủ)` — vì HEAD `bb631b8e` chưa có commit QUEUE `63c48f29` (hàng `ST-382a..d` thêm 4 ⇒
   `main` in `628`). Cả hai đều **PASS**; không sửa `QUEUE.md` trong lane journal-only này.
5. Đĩa: đầu **17 G** → cuối **9,7 G** (> ngưỡng dừng 5 G); không dừng, không `cargo clean`.
   Không soak, không fuzz, không 3× full gate.
6. **Bất biến**: KHÔNG tag, `ST-309` giữ BLOCKED; KHÔNG merge/push; KHÔNG đụng mã/docs/sổ/
   `QUEUE.md`/`bin/` của lane khác; chỉ thêm journal này + log ngoài repo.

## Cổng

- `./vis-dev rules` → `--- rules: OK` (exit 0).
- `python3 test/report/check_report.py --all` → **PASS** (38 báo cáo, 624 hàng QUEUE phủ
  đủ trong HEAD `bb631b8e`; `main` 628 hàng).
- `git diff --check` → sạch (exit 0).
- Commit: `[ST-382c] journal: re-verify 3-OS`.
