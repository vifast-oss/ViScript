<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-385d — Cập nhật ACTIVE/ROADMAP: sẵn sàng trình Go, chờ A0

> **Vai trò**: Builder Agent 2, lane **docs-only**, worktree `/home/ps/viswt/st385d`, nhánh `plan/st385d`, nền brief `main` (theo brief; không gõ hash cứng — `VD-419` §2.3). Disjoint với `ST-385a/b/c` — **0 dòng** `crates/`, `vis-host-linux/`, `bin/`, `test/`, `docs/SPEC*.md`. Không đụng repo chính, không merge/push/tag.
> **Giới hạn quyền (`VD-432` §4 / `VD-431` §4 / `VD-419`)**: Builder **chỉ cập nhật tài liệu điều khiển**. **KHÔNG tự tag** `v0.6.0`/`v1.0.0-rc1`, **KHÔNG tự mở `ST-309`**, **KHÔNG tự tuyên bố phát hành** — quyết định cuối thuộc **A0 / người dùng**.
> **Nguồn HEAD (`VD-419` §2.3)**: cấm gõ hash `HEAD` cứng vào tài liệu. HEAD lấy bằng `git rev-parse --short HEAD` khi cần; không chạy theo commit của lane khác, không đuổi hash.
> **Căn cứ**: `VD-431` (chốt Sóng 73, **4/4 tiêu chí thoát `VD-289` đạt trên bằng chứng**), `VD-432` (mở Sóng 74 `ST-385a..d`, §4 giao `ST-385d` cập nhật ACTIVE/ROADMAP), `VD-429`, `VD-419 §2.3/§4`, `SO-NO.md §8`.

## 1. Việc đã làm (2 tệp điều khiển + journal này)

| Tệp | Thay đổi |
|---|---|
| `agent/ACTIVE.md` | Dòng **"Sóng đang chạy"**: thêm **Sóng 74 `DONE`** (`VD-432`, `ST-385a..d`), dọn bỏ 3 câu lặp `ST-309 BLOCKED / chưa tag` cũ; thêm dòng trạng thái **"SẴN SÀNG TRÌNH GO — CHỜ A0/NGƯỜI DÙNG QUYẾT"** (4/4 đạt; không tự tag, không mở `ST-309`, không đuổi HEAD). Thêm một dòng **cập nhật `VD-432`** vào §4 "Tiêu chí Thoát `VD-289`". |
| `agent/ROADMAP.md` | Đầu đề khối hiện hành đổi thành `VD-432` — Sóng 74 `DONE`, sẵn sàng trình Go. Thêm bullet trạng thái Sóng 74 (4/4 bằng chứng; `ps`/`mps`/`psvn` exit thật; bench 0 hồi quy; không tag/không mở `ST-309`/không đuổi HEAD). **Khối lịch sử Sóng 4–21 (`VD-142`) giữ nguyên văn.** |
| `agent/JOURNAL/st385d-active-roadmap-san-sang-go.md` | Journal này. |

**Không đụng**: `agent/QUEUE.md`, `agent/STATE.md`, `agent/SO-NO.md`, `agent/DECISIONS.md`, `agent/reports/**`, `docs/SPEC*.md`, `crates/**`, `bin/**`, `test/**`. **0 merge / 0 push / 0 tag / 0 mở `ST-309` / 0 đụng repo chính.**

## 2. Trạng thái được ghi (số liệu lịch sử giữ nguyên)

- **Sóng 74 `DONE`** (`VD-432`, `ST-385a..d`): hồ sơ Go lập xong; **4/4 tiêu chí thoát `VD-289` đạt trên bằng chứng** theo `VD-431`:
  1. sổ `SO-NO.md` **0 mở** (`215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng`, giữ nguyên từ `VD-403`);
  2. **`≥3/4` luồng mã thật** 2 sóng liên tiếp (Sóng 68–73, Sóng 73 gồm 2 FIX thật đa nền);
  3. **full gate 3-OS tươi** — `ps` **3989/3989 (4 skip)**, `mps` **3960/3**, `psvn` **3903/3**, exit thật từ tệp `.exit`, rustdoc/release OK;
  4. **bench không hồi quy** — `ST-383b` 10 ca, 0 ca > +1%, load phẳng 1.43.
- Baseline test **3989**. R8 **39/40**. Số liệu lịch sử `VD-142` (các khối dated trong `ROADMAP.md`) **không sửa**.
- **Bất biến phát hành**: `ST-309` **giữ `BLOCKED`**; **không có tag mới** (`v0.6.0` / `v1.0.0-rc1` do A0/người dùng quyết); Builder không tự thực hiện tag hay chu kỳ cắt rc. Chế độ vẫn là `VD-289` phát triển kiến trúc — không soak dài, không fuzz 8h, không lặp 3× full gate.

## 3. Cổng đã chạy

| Lệnh | Kết quả | Log |
|---|---|---|
| `./vis-dev rules` (trong worktree `st385d`) | **OK** (`--- rules: OK`, `RC=0`) | `/home/ps/vislogs/st385d-rules.log` |
| `python3 test/report/check_report.py --all` (trong worktree `st385d`) | **PASS** (`RC=0`) — **38 báo cáo / 636 hàng QUEUE phủ đủ** trên nền brief này | `/home/ps/vislogs/st385d-report-check.log` |
| `git diff --check` (sau `git add -N` để soi cả tệp journal mới) | **OK** (`RC=0`, không whitespace error) | `/home/ps/vislogs/st385d-git-diff-check.log` |

> **Ghi chú minh bạch về con số report-check**: brief ghi `38/640`; trên nền worktree này `QUEUE.md` có **636** hàng (kết thúc ở `ST-384d`, **chưa có** 4 hàng `ST-385a..d` — lane này bị cấm đụng QUEUE). `check_report.py --all` vẫn **PASS** (38 báo cáo phủ đủ mọi hàng QUEUE hiện có). Số **640** là số sau khi 4 hàng `ST-385a..d` được thêm qua commit `[ST-00]` điều phối; Builder không tự thêm, không tự gõ lại con số đó vào docs. Không chạy soak/fuzz/3× full gate (`VD-289`); không tự khởi động `psvn`/`mps`; không chạy cargo/gate/vis-diff trong lane docs-only này.
> **Đĩa**: `df -h /home/ps/viswt/st385d` = **17 G trống** (> ngưỡng dừng 5 G theo lệnh) ⇒ **không** HOLD vì disk.

## 4. Bất biến

- **3 tệp docs-only** — `agent/ACTIVE.md`, `agent/ROADMAP.md`, journal này. **0 tệp** `crates/`, `vis-host-linux/`, `bin/`, `test/`, `docs/SPEC*.md`, `QUEUE.md`, `SO-NO.md`, `DECISIONS.md`, `STATE.md`, `reports/`.
- **0** merge/push/tag; **0** mở `ST-309`; **0** đụng repo chính; **0** hash `HEAD` gõ cứng vào tài liệu (`VD-419` §2.3).
- Mọi hash/số trong tệp là số liệu lịch sử đã chốt (`VD-431`, `VD-432`, sổ nợ, baseline 3989) trích từ `DECISIONS.md`/`JOURNAL/`; HEAD hiện hành chỉ lấy bằng `git rev-parse --short HEAD`, **không** gõ vào kết luận, **không** chạy theo commit của lane khác.
- Commit duy nhất trên `plan/st385d`: `[ST-385d] docs: san sang trinh Go, cho A0` (**không** push).
