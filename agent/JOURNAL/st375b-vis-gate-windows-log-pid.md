<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-375b — Hardening `bin/vis-gate-windows:36` (VD-412) — **FIX BOUNDED**

Agent 2 (Builder) · **2026-11-29** · Sóng 64 / `VD-412` · lane **W2**, disjoint với
`ST-375a/c/d` · worktree `/home/ps/viswt/st375b`, nhánh `plan/st375b`, nền `main` **`e3a70831`**.
Checkout ban đầu là `adcfb945` (1 commit trước nền đề bài); nhánh chưa có commit riêng ⇒
`git reset --hard e3a70831` theo tiền lệ `ST-374b`. **Không** đụng repo chính `/home/ps/ViScript`,
**không** merge/push/tag, **không** đổi sổ (`QUEUE.md`, `DECISIONS.md`, `SO-NO.md`), **không** đụng
`docs/SPEC*`, **không** đụng `bin/vis-host-suite` (lane `ST-375a`), **không tự đóng nợ** (A0-owned).

## 1. Quyết định phạm vi: bounded ⇒ tự sửa (không HOLD)

Đề bài cho phép tự sửa nếu **≤1 tệp + thêm `$$`/`mktemp` vào tên path + 0 đổi hành vi cổng +
0 API/SPEC**. Kiểm chứng trước khi sửa:

| Tiêu chí | Kết quả |
|---|---|
| Số tệp đổi | **1** — `bin/vis-gate-windows` (dòng 36 + 2 dòng comment giải thích) |
| Đổi logic cổng | **0** — `MODE`, HEAD guard (exit 3/6), `body` quick/full, `--require-clean`, `exit` không đổi |
| Đổi API/SPEC | **0** — không crate, không test, không `.rs`, không `docs/SPEC*` |
| Env override | **giữ nguyên** — `${VIS_GATE_WINDOWS_LOG:-…}` vẫn thắng; `$$` nằm hoàn toàn trong nhánh default |
| Tác dụng | chỉ đổi **tên tệp log mặc định** khi người dùng không set `VIS_GATE_WINDOWS_LOG` |

Dòng trước/sau:

```bash
# trước
LOG="${VIS_GATE_WINDOWS_LOG:-/tmp/vis-gate-windows-${MODE#--}-$(date -u +%Y%m%dT%H%M%SZ).log}"
# sau  (ST-375b)
LOG="${VIS_GATE_WINDOWS_LOG:-/tmp/vis-gate-windows-${MODE#--}-$(date -u +%Y%m%dT%H%M%SZ)-$$.log}"
```

## 2. Repro / verify — 2 tiến trình cùng 1 giây

Phương pháp: chèn một lệnh `date` giả vào đầu `PATH`, in cố định `20261129T000000Z`, rồi chạy
**2 tiến trình `--quick --dry-run` đồng thời**; trích token `--log <path>` từ mỗi dòng dry-run.
Kịch bản "trước" chạy bản gốc lấy từ `git show HEAD:bin/vis-gate-windows` (nền `e3a70831`, chưa
sửa), kịch bản "sau" chạy bản đã vá. Script repro: `/home/ps/vislogs/st375b-tmp/repro.sh`.

| Kịch bản | PID 1 / PID 2 | path log 1 / path log 2 | Kết quả |
|---|---|---|---|
| **Trước fix** | 3402527 / 3402528 | `/tmp/vis-gate-windows-quick-20261129T000000Z.log` (cả 2) | **COLLISION** — trùng tên |
| **Sau fix** | 3402555 / 3402556 | `…-20261129T000000Z-3402555.log` / `…-20261129T000000Z-3402556.log` | **DISTINCT** — hết va chạm |

Guard bổ sung (đều PASS, chi tiết trong log repro):

- `PID_SUFFIX_OK=yes` — hậu tố đúng bằng PID của từng tiến trình (`$$` được vỡ lúc chạy).
- `OVERRIDE_OK=yes` — `VIS_GATE_WINDOWS_LOG=/custom/override.log` vẫn cho đúng path, **không** bị
  chèn PID vào override.
- `bash -n bin/vis-gate-windows`: **OK**.
- Đồng hồ thật, 2 mode: `quick → …-…Z-3402585.log`, `full → …-…Z-3402592.log` (đều có PID).

## 3. Cổng & vệ sinh

- `./vis-dev gate --fast` = **PASS**, **3973 run / 3973 passed (4 skipped)** — khớp baseline
  `VD-409/410/411`: `Summary [  68.543s] 3973 tests run: 3973 passed, 4 skipped`;
  `GATE_RC=0`, **không retry**. UTC `02:31:13Z → 02:35:25Z` (~4m12s). Log
  `/home/ps/vislogs/st375b-gate-fast.log` · sha256 xem §4.
- Tự chọn cargo: `vis-dev: cargo trên PATH quá cũ (1.93.1)` → `/home/ps/.cargo/bin/cargo`
  **1.100.0**. `fmt: OK`, `clippy: OK`; `L0 test: OK`.
- Điều kiện: `CARGO_BUILD_JOBS=2`, `TMPDIR=/home/ps/vislogs/st375b-tmp` (riêng, ngoài repo).
  **Không** chạy `vis-diff` (script cổng, không chạm compiler/runtime/VM), không soak/fuzz/3×
  full gate (`VD-289`).
- **R8: 39/40** tệp `.rs` cấp 1 (`crates/*/tests/` + `vis-host-linux/tests/`);
  `crates/vis-cli/tests` cấp 1 = **8/15** — không thêm tệp test binary nào.
- Đĩa trước **12 GB** → sau gate **8,1 GB** — vẫn **> ngưỡng dừng 5 GB** (`df -h /home/ps`).

## 4. Log & sha256

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st375b-repro.log` | `3a1890817b0bf6573244948579579584a15b88f2adf88c8337a2cab859a15894` |
| `/home/ps/vislogs/st375b-gate-fast.log` | `cad6343e5e5a8ecfcb8e7dcd6d11e16f2653312e3750bec366c6efa15d268603` |

## 5. Bàn giao Agent 0

1. **Đã sửa** `bin/vis-gate-windows:36` — hardening đúng phạm vi ST-374b §5.3 (tùy chọn),
   repro trước/sau chứng minh triệt tiêu va chạm cùng giây; gate xanh 3973/3973.
2. **Không tự đóng nợ**, không sửa `QUEUE.md` (hàng `ST-375b` vẫn `READY` cho A0 chốt), không
   đụng `ST-375a` (`bin/vis-host-suite`) dù cùng lớp race path tạm.
3. Lưu ý khi chốt: đây chỉ là **tên log mặc định**; mọi lần chạy cổng thực tế đều đặt
   `VIS_GATE_WINDOWS_LOG` nên output/log SHA của gate không đổi bởi patch này.

## 6. Tệp đổi & commit

`bin/vis-gate-windows` (3 dòng: 1 comment 2 dòng + 1 dòng `LOG`) +
`agent/JOURNAL/st375b-vis-gate-windows-log-pid.md` (mới). **0** test, **0** dep, **0** sổ/docs.
Commit: `[ST-375b] fix: them PID vao ten log mac dinh vis-gate-windows`.
