<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-385a — Bảng bằng chứng 4/4 tiêu chí thoát `VD-289` (VD-432 §1 · Sóng 74)

> **Vai trò**: Builder Agent 2, lane **docs-only**, worktree `/home/ps/viswt/st385a`, nhánh `plan/st385a`, nền brief `main` **8871dca2**. **0 dòng** `crates/`, `vis-host-linux/`, `bin/`, `test/`, `docs/SPEC*.md`. Không đụng repo chính, **không merge/push/tag**, **không mở `ST-309`**.
> **Giới hạn quyền (`VD-432 §1` / `VD-431` / `VD-419`)**: lane này **chỉ tổng hợp bằng chứng đã chốt vào 1 bảng**. **KHÔNG tự tag**, **KHÔNG tự chuyển `ST-309`**, **KHÔNG tự tuyên bố thoát `VD-289` thay A0**. Việc ký Go/No-Go và tag thuộc **A0 / người dùng**.
> **Nguồn HEAD (`VD-419 §2.3`)**: cấm gõ hash `HEAD` cứng vào kết luận. HEAD lấy bằng `git rev-parse --short HEAD` **tại thời điểm viết**: worktree `st385a` = `105f5c25`, `main` = `8871dca2`. Các mã khác trong tệp (`f354867f`, `1e77db0c`, `47b22d5e`, `adc1d621`, `d8c18958`, …) là **hash lịch sử đã chốt** trong `DECISIONS.md` / `JOURNAL/` / log verify; **không** chạy theo HEAD của lane khác.
> **Căn cứ**: `VD-431` (chốt Sóng 73 — 4/4 trên bằng chứng tươi), `VD-429` (Sóng 72), `VD-427` (Sóng 71), `VD-425` (Sóng 70); log verify `final-s73/gate-fresh.log`, `st383b-bench-yen-tinh.md`, `st384a-mps-gate-after.log`, `st384b-psvn-release-after.log` (cùng tệp `.exit` đích); `agent/SO-NO.md §8`.

## 1. Phạm vi tổng hợp & nguồn bằng chứng

Lane này **không đo lại, không chạy lại gate 3-OS, không sửa mã**. Toàn bộ số liệu dưới đây là **bản đã chốt** bởi A0 tại `VD-431`, chỉ được đối chiếu lại với log thật trước khi gom vào một bảng:

| Nhóm bằng chứng | Nguồn (đường dẫn thật) | Vai trò |
|---|---|---|
| Chốt A0 Sóng 73 | `agent/JOURNAL/quyet-dinh-a0-2026-11-29-vd431.md` | tuyên bố 4/4, giữ bất biến |
| Chốt A0 Sóng 72/71/70 | `quyet-dinh-a0-2026-11-29-vd429.md`, `-vd427.md`, `-vd425.md` | lịch sử tiêu chí (2/4 → 4/4) |
| Sổ nợ | `agent/SO-NO.md §8` | đếm `215 = 0/195/16/3/1` |
| Full gate `ps` | `/home/ps/vislogs/final-s73/gate-fresh.log` | 3989/3989, `GATE_RC=0` |
| Full gate `mps` | `/home/ps/vislogs/st384a-mps-gate-after.log` + `st384a-mps-gate-after-exit.log` | 3960/3, exit từ `.exit` đích |
| Full gate + release `psvn` | `/home/ps/vislogs/st384b-psvn-release-after.log` + `st384b-psvn-exit-read.log` + `st384b-psvn-release-check.log` | 3903/3, `release: PASS`, exit từ `.exit` đích |
| Bench A/B yên tĩnh | `agent/JOURNAL/st383b-bench-yen-tinh.md` (`VD-428 §2`) | 0 ca hồi quy `>+1%`, load 1,43 |

## 2. Bảng 4 tiêu chí thoát `VD-289` — bằng chứng tươi đã chốt tại `VD-431`

| # | Tiêu chí | Kết quả | Bằng chứng (số thật / trích dẫn) |
|---|---|---|---|
| **1** | Sổ `SO-NO.md` giữ **`0 mở`** | **ĐẠT** ✅ | `agent/SO-NO.md §8`: **215 = 0 mở / 195 đóng / 16 chuyển VS3 / 3 không làm / 1 điều hướng**; kiểm `0 + 195 + 16 + 3 + 1 = 215`. Giữ nguyên qua `VD-403` → `VD-422`/`VD-423`/`VD-425`/`VD-427`/`VD-429` → `VD-431`. Lane này **không** đụng sổ, không đóng/add nợ. |
| **2** | **`≥3/4` luồng mã thật trên 2 sóng liên tiếp** (`VD-419 §2.4`) | **ĐẠT** ✅ | **Sóng 72** (`VD-429`): 4 lane landed — 4 merge `c 0d6a0298` → `d 38d86744` → `b 7cdc16d0` → `a 1e77db0c`; A0 chốt rõ *"(2) ≥3/4 luồng mã 2 sóng ✓"*. **Sóng 73** (`VD-431`): 4 merge `d 08d9da9d`, `c 313437f2`, `b 5195441c`, `a f354867f`, gồm **2 FIX THẬT đa nền**. Hai sóng liên tiếp đều `≥3/4` (thực tế 4/4); trước đó Sóng 70 `VD-425` 3/4, Sóng 71 `VD-427` `≥3/4`. Không tính log repro `/tmp` hay crate mô phỏng thành luồng mã. |
| **3** | **full gate 3-OS tươi** (gate/clippy/rustdoc sạch trên 3 OS, exit thật, cùng `H_code`) | **ĐẠT** ✅ — *2 lỗi harness đã sửa thật, restore sạch* | **`ps`**: `final-s73/gate-fresh.log` — `--- fmt: OK`, `--- clippy: OK`, `--- rustdoc: OK`, `--- release: OK`, **3989 passed / 4 skipped**, `GATE_RC=0`. **`mps`**: `st384a-mps-gate-after.log` — **3960 passed / 3 skipped**, `vis-dev gate --fast: PASS`; exit đọc từ tệp `.exit` đích `/Users/mps/vislogs/vis-remote-20261129T044634Z-983311.log.exit` = **`0`** (`st384a-mps-gate-after-exit.log`: `REMOTE_EXIT_FILE=0`), sha log `88d410cc485d5d442b7a83fcb9a1bcb85030b68fdac09b72402a002cda7921fa`. **`psvn`**: `st384b-psvn-release-after.log` — **3903 passed / 3 skipped**, gate `PASS`; exit từ `/c/Users/ps/vislogs/vis-remote-20261129T044832Z-1028649.log.exit` = **`0`**, `DOT_EXIT_SHA=9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`, sha log `ed3cb96cbc6fe764ccb29818dd11ed70fb0000955ee874df75b20ca09feca361`; **`st384b-psvn-release-check.log`: `# release: PASS`, `RELEASE_TEST_RC=0`**. FIX thật: `bin/vis-dev` TMPDIR canonicalize trên Darwin (mps 101 → 0, không vá test), `bin/vis-release` `vis_release_canon()` `C:\`→`/c/` chung 3 đường (psvn 11 mục sai → PASS, không nới rule). `mps`/`psvn` đã restore sạch (`VD-431`); `ssh_rc` chỉ để chẩn đoán, **không** phải bằng chứng — exit lấy từ `.exit`. |
| **4** | **bench không hồi quy** (kèm caveat trung thực) | **ĐẠT** ✅ | `ST-383b` (`VD-428 §2` / `VD-431 §6`): A `st379b-vis-A` sha `1d9e9288…` vs B `d8c18958` sha `d104bb94…` (trùng B của `ST-381a`), **6 lượt đan xen A1..B3**, pin `taskset -c 6`, `--runs 5`, loadavg phẳng **`1.42 → 1.43`** (không spike `2,63 → 9,75` như `ST-381a`). Tổng hợp 10 ca runtime: **0 ca `Δ > +1%`**, 2 ca `−1,4%`/`−2,3%` (đúng 1 ms ≈ độ phân giải đồng hồ), 8 ca `|Δ| ≤ 1%`; wall_time chênh `≤1,2%`, dấu trộn lẫn. Kết luận trung thực: **không có bằng chứng hồi quy**, nhưng **cũng không tuyên bố cải thiện có ý nghĩa** — "trên bench tổng hợp này không đo được khác biệt có nghĩa giữa A và B"; `vis-diff 100k lech=0`. |

**Tổng: 4/4 đạt** — đúng như lời `VD-431` line 6: *"4/4 tiêu chí thoát VD-289 ĐẠT trên bằng chứng"*. Lane này **ghi lại** con số đó, **không tự nâng Go**, không tự tuyên bố thoát thay A0.

## 3. Diễn giải nhất quán với lịch sử tiêu chí

- `VD-425` (Sóng 70) và `VD-427` (Sóng 71): **2/4** — (1) ✓, (2) ✓, (3) ✗, (4) ✗. `VD-429` (Sóng 72): đầu đề vẫn **2/4** dù (4) đã có số sạch, vì (3) còn đỏ do **2 lỗi harness đa nền** (mps `argv_dau_cap_sau` thiếu `cap[Dir]` cho symlink `/private/var/folders`; psvn `vis-release` realpath trả `C:\tmp\...` bị rule `/*` từ chối) — fmt/clippy/**rustdoc**/rules xanh cả 3 máy ⇒ **không phải lỗi fix `ST-382a`, không lệch `H_code`**.
- `VD-430`/`VD-431` (Sóng 73): sửa 2 lỗi harness **thật** + re-verify ⇒ (3) chuyển ✅ từ exit code thật trong `.exit`; (4) đã ✅ từ `ST-383b`. Đây là **lấp khoảng trống bằng chứng tươi**, không phải thay đổi ngưỡng hay nới rule.
- `ST-384d` từng giữ **No-Go tạm 2/4** vì `ST-384a/b/c` chưa landed tại thời điểm viết — bảng §2 ở đây dùng **kết quả sau khi landed** (`VD-431`), không chèn cảm tính.

## 4. Snapshot hiện hành (không gõ hash HEAD cứng)

- **`ST-309`**: **`BLOCKED`** — lane này **giữ nguyên**, không chuyển trạng thái. **`Tag`**: **KHÔNG** có `v0.6.0` / `v1.0.0-rc1`; `Cargo.toml = 0.6.0` đã sẵn nhưng chưa ai tag. Lane này **không tag**.
- **Sổ nợ**: **0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng = 215** (`SO-NO.md §8`, kiểm lại ở §2 dòng 1). Không đóng nợ, không thêm số nợ.
- **Baseline test**: **3989 passed / 4 skipped**, `GATE_RC=0` (`VD-431`); 3-OS `ps 3989 / mps 3960 / psvn 3903`, exit `0` thật từ `.exit`; R8 **39/40**; report-check **38 báo cáo / 640 hàng QUEUE** trên `main` (`8871dca2`).
- **Chế độ**: `VD-289` / `VD-419` tiếp diễn — **không** soak 4h/24h, **không** fuzz 8h, **không** lặp 3× full gate, **không** tuyên bố phát hành.
- **Đĩa**: `df -h /home/ps` = **17 G trống** (> ngưỡng dừng 5 G) ⇒ **không** HOLD vì disk.

## 5. Cổng đã chạy (lane docs-only)

| Lệnh | Kết quả | Log |
|---|---|---|
| `./vis-dev rules` (trong worktree `st385a`, HEAD `105f5c25`) | **OK** (`--- rules: OK`, `RC=0`) | `/home/ps/vislogs/st385a-rules.log` |
| `python3 test/report/check_report.py --all` (trên `main` `8871dca2` — nguồn QUEUE đã chốt 640 hàng) | **PASS — 38 báo cáo / 640 hàng QUEUE phủ đủ**, `RC=0` | `/home/ps/vislogs/st385a-report-check.log` |
| `python3 test/report/check_report.py --all` (trên worktree `105f5c25`, để đối chiếu) | **PASS — 38 báo cáo / 636 hàng**, `RC=0` (nền worktree chưa có 4 hàng `ST-385a..d` của `main`) | `/home/ps/vislogs/st385a-report-check-worktree.log` |
| `git diff --check` (sau `git add -N` để soi cả tệp journal mới) | **OK** (`RC=0`, không whitespace error) | `/home/ps/vislogs/st385a-git-diff-check.log` |

- Cổng `check_report.py --all` chạy trên `main` vì QUEUE nguồn sự thật tại `8871dca2` đã có 4 hàng `ST-385a..d` (**640**); trên nền worktree `105f5c25` cùng lệnh cho **636** — **640 là số thật trên nền đã chốt**, không gõ lại từ brief. Cả 2 lượt chỉ đọc, không đụng repo chính.
- Không chạy soak/fuzz/3× full gate (`VD-289` chế độ Phát triển Kiến trúc); không tự khởi động `psvn`/`mps`; không chạy cargo/gate/vis-diff trong lane docs-only này.
- `git add -N` chỉ để soi whitespace của tệp mới; tệp được commit riêng ở cuối lane.

## 6. Bất biến

- **1 tệp docs-only** — `agent/JOURNAL/st385a-bang-chung-4-4.md`. **0 tệp** `crates/`, `vis-host-linux/`, `bin/`, `test/`, `docs/SPEC*.md`. Không đụng `QUEUE.md` / `SO-NO.md` / `R40`.
- **0** merge/push/tag; **0** mở/chuyển `ST-309`; **KHÔNG** tự nâng Go, **KHÔNG** tự tuyên bố thoát `VD-289` thay A0; **KHÔNG** đuổi hash HEAD (`VD-419 §2.3`).
- Hash lịch sử trong tệp (`f354867f`, `1e77db0c`, `08d9da9d`, `313437f2`, `5195441c`, `0d6a0298`, `38d86744`, `7cdc16d0`, `47b22d5e`, `adc1d621`, `d8c18958`, `1d9e9288`, `d104bb94`, …) trích từ `DECISIONS.md`/`JOURNAL/`/log; **HEAD hiện hành lấy bằng `git rev-parse --short HEAD`** (`105f5c25` worktree, `8871dca2` main) — **không** gõ cứng vào kết luận.
- Commit duy nhất trên `plan/st385a`: `[ST-385a] journal: bang chung 4/4` (**không** push).
