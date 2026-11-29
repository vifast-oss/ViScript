<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-384d — Hồ sơ Go/No-Go Sóng 73 trình A0 / người dùng chốt tag

> **Vai trò**: Builder Agent 2, lane **docs-only**, worktree `/home/ps/viswt/st384d`, nhánh `plan/st384d`, nền brief `main` **adc1d621**. Disjoint với `ST-384a/b/c` — **0 dòng** `crates/`, `vis-host-linux/`, `bin/`, `test/`. Không đụng repo chính, không merge/push, không tag.
> **Giới hạn quyền (`VD-430 §4` / `VD-429 §4` / `VD-419`)**: Builder **chỉ lập hồ sơ và đề xuất**. **KHÔNG tự tag**, **KHÔNG tự mở `ST-309`**, **KHÔNG tự tuyên bố thoát `VD-289`**, **KHÔNG đuổi hash HEAD** (`VD-419 §2.3`). Quyết định cuối thuộc **A0 / người dùng** (§6).
> **Nguồn HEAD (`VD-419 §2.3`)**: cấm gõ hash `HEAD` cứng vào kết luận. HEAD lấy bằng `git rev-parse --short HEAD` tại thời điểm viết: worktree `st384d` = **`b298adb4`**, `main` = **`adc1d621`**. Các mã khác (`1e77db0c`, `b298adb4`, `47b22d5e`, `d8c18958`, `e72a9432`, `1d9e9288`, `d104bb94`, …) là **hash lịch sử đã chốt** trong `DECISIONS.md`/`JOURNAL/`/`git log`, không phải HEAD đang chạy theo.
> **Căn cứ**: `VD-430` (mở Sóng 73 — FIX 2 lỗi harness), `VD-429` (chốt Sóng 72 — No-Go tạm **2/4**), `VD-428`, `VD-419 §2.3/§2.4/§4`, `ST-383c` (4 tiêu chí Sóng 72), `ST-383d` (hồ sơ Sóng 72), `ST-381c`, `SO-NO.md §8`.

## 1. Kiểm tra điều kiện tiên quyết: `ST-384a/b/c` đã commit chưa?

**Kết luận: CHƯA — ghi "chờ kết quả Sóng 73, giữ No-Go 2/4 như `VD-429`". KHÔNG tự nâng Go.**

- `git -C /home/ps/ViScript log --oneline -5` tại thời điểm viết (chỉ đọc, không đụng repo chính):
  - `adc1d621` — `[ST-00] QUEUE: them 4 hang ST-384a..d (Song 73)` (**commit QUEUE duy nhất**, không có mã/bằng chứng của a/b/c).
  - `b298adb4` — `[ST-00] VD-429: chot Song 72 (No-Go 2/4) + VD-430 mo Song 73 (FIX 2 loi harness)`.
  - `1e77db0c` — `[REVIEW] merge ST-383a journal: full gate 3OS (DO, loi harness)` (merge cuối Sóng 72).
  - `7cdc16d0` — `[REVIEW] merge ST-383b journal: bench yen tinh (khong hoi quy)`.
  - `38d86744` — `[REVIEW] merge ST-383d journal: ho so Go/No-Go cuoi`.
- `git -C /home/ps/ViScript log --oneline --all --grep='ST-384'` chỉ trả về đúng commit QUEUE `adc1d621` — **không** có commit review nào mang `ST-384a`/`ST-384b`/`ST-384c`.
- `git worktree list`: 4 worktree `st384a/b/c/d` **đều ở `b298adb4`** (tip nhánh `plan/st384a/b/c/d` cùng HEAD); `git status` của lane này sạch trước khi viết. `agent/QUEUE.md` liệt kê `ST-384a/b/c/d` ở trạng thái **READY** — **không** hàng nào `DONE`.
- **Hệ quả bắt buộc** (`VD-430 §1/§4`): ghi **"chờ kết quả Sóng 73, giữ No-Go 2/4 như `VD-429`"**. Dù Sóng 72 đã có bằng chứng tươi đầy đủ, **exit code thật sau 2 fix harness** và **bảng 4 tiêu chí cập nhật của `ST-384c`** vẫn chưa có — không đổi trạng thái hồ sơ khi thiếu bằng chứng tươi mới. Bảng §2 vì thế giữ nguyên số thật đã chốt tại `VD-429` và đánh dấu rõ ô đang chờ Sóng 73.

> **Ghi chú nền (minh bạch)**: worktree nhận nhiệm vụ đúng nền brief `b298adb4` (tip `plan/st384d`); **không** fast-forward lên `adc1d621` của `main` vì brief chỉ yêu cầu đọc log `main`, không đụng repo chính. `adc1d621` chỉ khác `b298adb4` ở commit QUEUE thêm 4 hàng `ST-384a..d`; không đổi baseline **3989**, không đổi sổ nợ. Trên nền worktree `b298adb4`, `check_report.py --all` cho **632 hàng**; trên `main` `adc1d621` cho **636 hàng** (632 + 4 hàng mới) — con số **636** ở bảng cổng là số thật trên nền đã chốt, không gõ lại từ brief.

## 2. Bảng 4 tiêu chí thoát `VD-289` — trạng thái THẬT đã chốt tại `VD-429` (chờ Sóng 73)

| # | Tiêu chí | Trạng thái | Bằng chứng / trích dẫn (số thật) |
|---|---|---|---|
| **1** | Sổ `SO-NO.md` giữ **`0 mở`** | **ĐẠT** ✅ | `agent/SO-NO.md §8`: **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng** — kiểm: `0 + 195 + 16 + 3 + 1 = 215`. Chốt `VD-403`, giữ nguyên qua `VD-422`/`VD-423`/`VD-425`/`VD-427`/`VD-429`. Lane này **không** đụng sổ, không đóng/add nợ. |
| **2** | **`≥3/4` luồng mã thật trên 2 sóng liên tiếp** (`VD-419 §2.4`) | **ĐẠT** ✅ | Sóng 70 `VD-425`: **3/4** (bench A/B `ST-381a`, chu kỳ đa nền `ST-381b`, audit/fix `ST-381b/c`, docs `ST-381c/d`). Sóng 71 `VD-427`: **≥3/4** (4 merge `d 9a3aa466 → c bf3c7fcf → b feedc463 → a e72a9432`; `ST-382a` FIX thật 5 intra-doc link). Sóng 72 `VD-429`: 4 lane **landed** (4 merge `c 0d6a0298 → d 38d86744 → b 7cdc16d0 → a 1e77db0c`) — A0 chốt rõ *"(2) ≥3/4 luồng mã 2 sóng ✓"*. **Sóng 73** có 4 lane (`a` fix `mps`, `b` fix `psvn`, `c` re-verify, `d` hồ sơ này) nhưng **a/b/c chưa commit** ⇒ **không cộng thêm**, cũng **không làm mất** tư cách đã đạt. Không tính log repro `/tmp` hay crate mô phỏng thành luồng mã. |
| **3** | **full gate 3-OS tươi** (gate/clippy/rustdoc sạch, **exit 0 thật trên cả 3 OS**, cùng `H_code`) | **CHƯA ĐẠT** ❌ — *2 lỗi harness đã xác định* | `VD-429 §1` (bằng chứng tươi Sóng 72): `ps` gate/targets/WASI **exit 0**, baseline **3989 passed / 4 skipped**, `GATE_RC=0`. **`mps` gate exit 1**: `vm_main_argv::argv_dau_cap_sau` — `VS0604 thiếu cap[Dir]` cho `/var/folders/…` (macOS symlink → `/private/var/folders`), interp↔VM **không lệch**. **`psvn` gate exit 1**: dừng `--- release: FAIL` (11 mục) — `vis-release` dùng `python3 os.path.realpath` trả `C:\tmp\...`, không khớp rule `/*` ⇒ từ chối. fmt/clippy/**rustdoc**/rules/DAG/toolchain **đều xanh cả 3 máy** ⇒ fix `ST-382a` có hiệu lực. **2 ca đỏ là lỗi harness đa nền, KHÔNG do fix `ST-382a`, KHÔNG phải lệch `H_code`**; đã restore `mps`/`psvn` về HEAD cũ, `DIRTY=0`. `VD-430` giao `ST-384a/b` fix thật + `ST-384c` re-verify 1 chu kỳ, ghi exit code thật từ tệp `.exit` mỗi máy — **chưa có log/exit code mới** ⇒ tiêu chí 3 vẫn là điểm nghẽn. |
| **4** | **bench không hồi quy** | **ĐẠT** ✅ (kèm caveat trung thực — theo `VD-429 §3`) | `ST-383b` (`VD-429 §2`): A `st379b-vis-A` (sha `1d9e9288…`) vs B `d8c18958` (sha `d104bb94…`, trùng B của `ST-381a`), **6 lượt đan xen A1..B3** pin `taskset -c 6`, `--runs 5`, loadavg phẳng **`1.42 → 1.43`** (không spike như `ST-381a`). **10 ca: 0 ca hồi quy > +1%**, 2 ca `−1,4%`/`−2,3%` (1 ms ≈ độ phân giải), 8 ca `|Δ| ≤ 1%`. Kết luận trung thực: **không có bằng chứng hồi quy**, nhưng cũng **không tuyên bố cải thiện có ý nghĩa** — `vis-diff 100k lech=0`. |

**Tổng**: giữ đầu đề **No-Go tạm 2/4 như `VD-429`**. Sóng 73 **chưa làm thay đổi con số nào** vì `ST-384a/b/c` chưa commit, chưa có exit code thật sau 2 fix harness. `VD-429 §3` ghi (1) ✓, (2) ✓, (3) ✗, (4) ✓ nhưng nhấn mạnh *"tiêu chí tổng chưa đủ 4/4"* và giữ đầu đề 2/4 (vì (3) còn đỏ và (4) chỉ là "không đo được khác biệt có ý nghĩa"); lane này **không tự đếm lại thành 3/4** để thuận lợi cho Go. Điểm nghẽn duy nhất là tiêu chí 3 — **2 lỗi harness đã xác định và đang được sửa trong Sóng 73**, không phải khẳng định hệ thống hỏng vĩnh viễn.

## 3. Trạng thái hiện hành (snapshot — không gõ hash HEAD cứng)

- **`ST-309`**: **`BLOCKED`** — `QUEUE.md` ghi *"TẠM DỪNG VÔ THỜI HẠN (`VD-289`, 2026-11-24) … Chỉ mở lại khi kiến trúc hoàn tất và người dùng quyết định phát hành."* Lane này **giữ nguyên**, **không** chuyển trạng thái, **không** tự mở.
- **Tag**: **KHÔNG có `v0.6.0`, KHÔNG có `v1.0.0-rc1`**. Tag phát hành gần nhất `v0.5.5`. `Cargo.toml = 0.6.0` đã sẵn nhưng chưa ai tag. Lane này **không tag**.
- **Sổ nợ**: **0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng = 215** (`SO-NO.md §8`, kiểm chém trực tiếp ở §2). Không đóng nợ, không thêm số nợ.
- **Baseline test**: **3989 passed / 4 skipped**, `GATE_RC=0` (`VD-429`, Sóng 72); R8 **39/40**; report-check **38 báo cáo / 636 hàng QUEUE** (trên `main` `adc1d621`). Lane docs-only này **không chạy cargo/gate/vis-diff**.
- **Sóng 73**: `VD-430` mở `ST-384a/b/c/d`. `a` (fix `mps` cap[Dir]), `b` (fix `psvn` realpath), `c` (re-verify 3-OS) là 3 lane còn lại — **đều READY/chưa landed**; `d` là hồ sơ này.
- **Chế độ**: `VD-289` / `VD-419` tiếp diễn — không soak 4h/24h, không fuzz 8h, không lặp 3× full gate, không tuyên bố phát hành. HEAD worktree lấy bằng `git rev-parse --short HEAD` = `b298adb4`; HEAD `main` = `adc1d621`; **không đuổi HEAD** (`VD-419 §2.3`).

## 4. Hai lựa chọn trình A0 / người dùng

### Lựa chọn A — **Go** (chỉ khi đủ 4/4 bằng chứng tươi)

**Điều kiện tiên quyết (phải có trước khi chọn — hiện CHƯA có)**:

1. `ST-384a` landed: log + sha của **full gate thật trên `mps` exit 0** sau fix `cap[Dir]` cho symlink `/private/var/folders` — sync đúng `H_code`, exit đọc từ tệp `.exit` đích; **KHÔNG** đổi hành vi interp↔VM (đã parity), **KHÔNG** `#![allow]`.
2. `ST-384b` landed: log + sha của **`vis-release` + full gate trên `psvn` exit 0** sau fix path `C:\tmp\...` — exit thật từ `.exit`; **KHÔNG** nới rule bảo mật một cách không an toàn.
3. `ST-384c` landed: bảng 4 tiêu chí cập nhật theo a/b lên **4/4** bằng chứng tươi — **exit code THẬT từ tệp `.exit` mỗi máy**; nếu vẫn đỏ ⇒ báo A0, **KHÔNG giả xanh**, **KHÔNG tự nâng Go**, **KHÔNG đuổi hash HEAD** (`VD-430 §3`, `VD-419 §2.3`).
4. `check_report.py --all` vẫn `PASS` (38 báo cáo / 636 hàng QUEUE); `./vis-dev rules` OK; `git diff --check` OK.
5. **A0 / người dùng ký quyết định Go** — Builder không tự ký.

**Trình tự khi A0/người dùng ký Go** (Builder **không** tự làm bước nào): A0 commit riêng `[ST-00]` tách biệt commit `[ST-###]` (`VD-279`) → tag **`v0.6.0`** khớp `Cargo.toml = 0.6.0` → chạy 1 chu kỳ ngắn cắt **`v1.0.0-rc1`** → **chỉ sau khi tag xong** mới chuyển `ST-309` `BLOCKED → DONE` và cập nhật sổ/QUEUE/`ACTIVE.md`/`STATE.md`/`ROADMAP.md`.

### Lựa chọn B — **No-Go** (giữ nguyên trạng thái)

**Nội dung**: chờ kết quả Sóng 73; giữ **`ST-309 = BLOCKED`**, **không tag**, không tuyên bố thoát `VD-289`; **giữ No-Go 2/4 như `VD-429`** (cụ thể: (1) ✓, (2) ✓, (3) ✗ do 2 lỗi harness, (4) ✓ nhưng không đo được khác biệt có nghĩa). Khi `ST-384a/b/c` nộp đủ exit code thật sau fix, A0/người dùng chốt lại bằng phiếu §6.

**Lý do**: `ST-384a/b/c` **chưa landed** (§1); exit code thật trên cả 3 OS sau 2 fix harness **chưa có**. Tag lúc này sẽ tuyên bố "full gate 3-OS sạch" mà **không có log tươi mới**, trái `VD-430 §4` và `VD-419 §2.3`.

## 5. Khuyến nghị trung thực

> **Khuyến nghị: Chọn B — No-Go tạm 2/4 như `VD-429`, chờ kết quả Sóng 73. KHÔNG tự nâng lên Go.**

- **2/4** (đầu đề `VD-429`) đạt và kiểm chứng được: sổ `0 mở`; `≥3/4` luồng mã thật ba sóng liên tiếp (70/71/72) + bench không hồi quy + report-check `PASS` 38/636 + rules `OK`.
- Tiêu chí 3 vẫn **chưa đạt**: `mps`/`psvn` gate exit 1 do **2 lỗi harness đã xác định**, đang được fix ở `ST-384a/b` và re-verify ở `ST-384c` — **chưa có exit code thật mới**. Đây là **khoảng trống bằng chứng + lỗi mã/harness đã định vị**, không phải khẳng định hệ thống hỏng vĩnh viễn, cũng không phải lệch `H_code`.
- Đây là **đề xuất của Builder, không phải quyết định**. Quyết định cuối thuộc **A0 / người dùng** tại §6. Không phải từ chối phát hành vĩnh viễn — Go ngay khi đủ 4/4 bằng chứng tươi và A0 ký.

## 6. Phiếu trả lời A0 / người dùng (để trống — tự điền)

> Khoanh vào một ô mỗi câu; mỗi câu là quyết định độc lập. Builder không tự điền thay, không tự tag, không tự mở `ST-309`.

- **Q1 — Chốt Go/No-Go Sóng 73**: [ ] **A. Go** (chỉ sau `ST-384a/b/c` landed + full gate 3-OS exit 0 thật + 4/4) · [ ] **B. No-Go**, giữ 2/4 như `VD-429` *(khuyến nghị hiện tại)* · [ ] **C. Hoãn tới mốc khác**: ........................................
- **Q2 — Đánh giá 4 tiêu chí**: [ ] **A. Đồng ý** giữ đầu đề 2/4 như `VD-429`, (3) chờ fix harness Sóng 73 · [ ] **B. Điều chỉnh**: ........................................
- **Q3 — Bằng chứng full gate 3-OS sau fix (`ST-384a/b/c`)**: [ ] **A. Chờ exit code THẬT từ tệp `.exit` trên `ps`/`mps`/`psvn`**, không chấp nhận giả xanh hay doc-only thay full gate *(khuyến nghị)* · [ ] **B. Chấp nhận bằng chứng khác**: ........................
- **Q4 — Người thực hiện tag (nếu Go)**: [ ] **A. A0 tự tag** `v0.6.0` → 1 chu kỳ ngắn → `v1.0.0-rc1` · [ ] **B. Uỷ quyền** (cần `VD` mới): ........................ · [ ] **C. Khác**: ........................
- **Q5 — `ST-309` / sổ nợ**: [ ] **A. Giữ `BLOCKED`** + sổ `0 mở / 195 đóng / 16 / 3 / 1`, không đóng thêm *(khuyến nghị)* · [ ] **B. Chuyển/điều chỉnh theo hướng dẫn riêng**: ........................
- **Q6 — Ghi chú / điều kiện kèm của A0**: ..................................................................................
- **Ngày chốt**: ........................  · **Người chốt**: ........................

## 7. Phạm vi lane & cổng đã chạy

| Lệnh | Kết quả | Log |
|---|---|---|
| `./vis-dev rules` (trong worktree `st384d`) | **OK** (`--- rules: OK`, `RC=0`) | `/home/ps/vislogs/st384d-rules.log` |
| `python3 test/report/check_report.py --all` (trên `main` `adc1d621`) | **PASS — 38 báo cáo / 636 hàng QUEUE phủ đủ**, `RC=0` | `/home/ps/vislogs/st384d-report-check.log` |
| `git diff --check` (sau `git add -N` để soi cả tệp journal mới) | **OK** (`RC=0`, không whitespace error) | `/home/ps/vislogs/st384d-git-diff-check.log` |

- Cổng `check_report.py --all` chạy trên `main` vì QUEUE nguồn sự thật tại `adc1d621` đã có 4 hàng `ST-384a..d` (**636**); trên nền worktree `b298adb4` cùng lệnh cho **632** (`/home/ps/vislogs/st384d-report-check-worktree.log`) — **636 là số thật trên nền đã chốt**, không gõ lại từ brief.
- Không chạy soak/fuzz/3× full gate (`VD-289` chế độ phát triển kiến trúc); không tự khởi động `psvn`/`mps`; không chạy cargo/gate/vis-diff trong lane docs-only này.
- **Đĩa**: `df -h /home/ps` = **17 G trống** (> ngưỡng dừng 5 G theo lệnh) ⇒ **không** HOLD vì disk.

## 8. Bất biến

- **1 tệp docs-only** — `agent/JOURNAL/st384d-go-no-go-song73.md`. **0 tệp** `crates/`, `vis-host-linux/`, `bin/`, `test/`, `docs/SPEC*.md`.
- **0** thay đổi `QUEUE.md` / `SO-NO.md` / `R40`; **0** merge/push; **0** tag; **0** mở `ST-309`; không đụng repo chính.
- **KHÔNG** tự nâng Go, **KHÔNG** tự tag, **KHÔNG** tự mở `ST-309`, **KHÔNG** đuổi hash HEAD (`VD-419 §2.3`).
- Mọi hash lịch sử trong tệp (`adc1d621`, `b298adb4`, `1e77db0c`, `7cdc16d0`, `38d86744`, `47b22d5e`, `d8c18958`, `e72a9432`, `0d6a0298`, `9a3aa466`, `bf3c7fcf`, `feedc463`, `1d9e9288`, `d104bb94`, …) được trích từ `git log`/`DECISIONS.md`/`JOURNAL/`; HEAD hiện hành lấy bằng `git rev-parse --short HEAD` (`b298adb4` worktree, `adc1d621` main) — **không** gõ cứng vào kết luận, **không** chạy theo commit của lane khác.
- Commit duy nhất trên `plan/st384d`: `[ST-384d] journal: Go/No-Go Song 73` (**không** push).
