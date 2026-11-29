<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-385c — Phiếu quyết định A0 / người dùng (Sóng 74) + khuyến nghị trung thực

> **Vai trò**: Builder Agent 2, lane **docs-only**, worktree `/home/ps/viswt/st385c`, nhánh `plan/st385c`. Disjoint với `ST-385a/b/d` — **0 dòng** `crates/`, `vis-host-linux/`, `bin/`, `test/`. Không đụng repo chính, không merge/push/tag.
> **Giới hạn quyền (`VD-432 §3` / `VD-431 §5` / `VD-419`)**: Builder **chỉ lập phiếu và đề xuất**. **KHÔNG tự tag**, **KHÔNG tự chuyển `ST-309` khỏi `BLOCKED`**, **KHÔNG tự đóng/add nợ**, **KHÔNG tự tuyên bố phát hành**, **KHÔNG tự điền ô trả lời**. Quyết định cuối thuộc **A0 / người dùng** (§5).
> **Nguồn HEAD (`VD-419 §2.3`)**: cấm gõ hash cứng. HEAD hiện hành chỉ lấy bằng `git rev-parse --short HEAD` tại thời điểm viết; giá trị lấy động ghi trong log cổng §6. Nền worktree đã `git merge --ff-only` từ tip `main` theo brief (trước đó 0 commit riêng của lane) — không chạy theo commit của lane khác. `v0.6.0` / `v1.0.0-rc1` ở dưới là **tên tag đề xuất**, không phải hash.
> **Căn cứ**: `VD-432 §3` (giao `ST-385c`), `VD-431` (chốt Sóng 73 — **4/4 tiêu chí thoát `VD-289` đạt trên bằng chứng**), journal `quyet-dinh-a0-2026-11-29-vd431.md`, `VD-419 §2.3/§2.4/§4`, `ST-381c`, `ST-383b`, `ST-384a/b/c/d`, `SO-NO.md §8`, `agent/QUEUE.md` (hàng `ST-309`, `ST-385a..d`).

## 1. Bối cảnh — từ 2/4 lên 4/4 trên bằng chứng tươi

`VD-429` (Sóng 72) giữ **No-Go tạm 2/4** vì tiêu chí (3) full gate 3-OS đỏ do 2 lỗi harness và tiêu chí (4) bench nhiễu. `VD-430` giao Sóng 73 sửa 2 lỗi harness thật; `VD-431` chốt Sóng 73 với **4 merge landed** và xác nhận **4/4 tiêu chí thoát `VD-289` đạt trên bằng chứng**. Căn cứ trích nguyên từ `VD-431 §4` (Builder lane này **không tự chạy lại** gate/bench, chỉ trích dẫn):

| # | Tiêu chí thoát `VD-289` | Trạng thái | Bằng chứng đã chốt (`VD-431 §4`) |
|---|---|---|---|
| **1** | Sổ `SO-NO.md` giữ **`0 mở`** | **ĐẠT** ✅ | **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng** (`0+195+16+3+1=215`). Giữ nguyên qua các sóng; lane này không đụng sổ. |
| **2** | **`≥3/4` luồng mã thật trên 2 sóng liên tiếp** | **ĐẠT** ✅ | Sóng 68 **3/4**, Sóng 69 **4/4**, Sóng 70/71/72 **≥3/4**; Sóng 73 có **2 FIX mã thật** (`mps` `cap[Dir]` symlink, `psvn` `vis-release` realpath) + 2 journal. Không tính log repro hay crate mô phỏng thành luồng mã. |
| **3** | **full gate 3-OS tươi** (exit 0 thật, rustdoc/release OK, cùng `H_code`) | **ĐẠT** ✅ | `ps` **3989 passed / 4 skipped**, `GATE_RC=0`; `mps` **3960 passed / 3 skipped**, exit **0** đọc từ tệp `.exit` đích; `psvn` **3903 passed / 3 skipped**, exit **0**, `release: PASS` đọc từ tệp `.exit` đích. Gate cây gộp fresh `rustdoc: OK` + `release: OK` (`VD-431`). |
| **4** | **bench không hồi quy** | **ĐẠT** ✅ (kèm caveat trung thực) | `ST-383b` 10 ca đan xen, pin CPU, loadavg phẳng **`1.42 → 1.43`**, **0 ca hồi quy > +1%**; `vis-diff 100k lech=0`. Kết luận đúng là **"không có bằng chứng hồi quy"**, **không** tuyên bố cải thiện có ý nghĩa. |

**Hệ quả bắt buộc và giới hạn**: 4/4 là **điều kiện ĐỦ để trình A0 ký**, **không phải lệnh tự tag**. `VD-431 §5` nghiêm cấm Builder tự tag / tự mở `ST-309`; `VD-432 §5` nhắc lại. Phiếu này chỉ chuyển quyền quyết định lên A0/người dùng.

## 2. Trạng thái hiện hành (snapshot — không gõ hash HEAD cứng)

- **`ST-309`**: **`BLOCKED`** — QUEUE ghi *"TẠM DỪNG VÔ THỜI HẠN (`VD-289`, 2026-11-24) … Chỉ mở lại khi kiến trúc hoàn tất và người dùng quyết định phát hành."* Lane này **giữ nguyên**, không chuyển trạng thái.
- **Tag**: **KHÔNG có `v0.6.0`, KHÔNG có `v1.0.0-rc1`**; tag phát hành gần nhất **`v0.5.5`**. `Cargo.toml = 0.6.0` đã sẵn nhưng chưa ai tag. Lane này **không tag**.
- **Sổ nợ**: **0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng = 215** (`SO-NO.md §8`). Không đóng nợ, không thêm số nợ.
- **Baseline/cổng**: gate **3989 passed / 4 skipped**, `GATE_RC=0`; R8 **39/40**; report-check **38 báo cáo / 640 hàng QUEUE phủ đủ** (trên nền brief đã có 4 hàng `ST-385a..d`); `./vis-dev rules` OK. Lane docs-only **không chạy cargo/gate/vis-diff**.
- **Sóng 74**: `VD-432` mở `ST-385a/b/c/d` — (a) gom bằng chứng 4/4, (b) phương án phát hành, (c) phiếu này, (d) ACTIVE/ROADMAP "sẵn sàng trình Go, chờ A0". **Cả 4 READY trên QUEUE**, không hàng nào tự chuyển `DONE`.
- **Chế độ**: `VD-289` / `VD-419` tiếp diễn — không soak 4h/24h, không fuzz 8h, không lặp 3× full gate, không tuyên bố phát hành. HEAD lấy động bằng `git rev-parse --short HEAD` (`VD-419 §2.3`), **không** chạy theo lane khác.

## 3. Hai lựa chọn trình A0 / người dùng

### Lựa chọn A — **Go có điều kiện** (đã đủ 4/4 bằng chứng, chờ ký)

**Nội dung**: A0/người dùng ký quyết định phát hành dựa trên 4/4 bằng chứng tươi tại §1, theo trình tự (Builder **không** tự làm bước nào):

1. A0 commit riêng `[ST-00]`, tách biệt commit `[ST-###]` theo `VD-279`.
2. Tag **`v0.6.0`** khớp `Cargo.toml = 0.6.0`.
3. Chạy **1 chu kỳ ngắn** cắt **`v1.0.0-rc1`**; xác nhận exit thật như đã chốt, **không** mở lại soak 24h/fuzz 8h/3× full gate (`VD-289`).
4. **Chỉ sau khi tag xong** mới chuyển `ST-309` `BLOCKED → DONE` và cập nhật QUEUE / sổ / `ACTIVE.md` / `STATE.md` / `ROADMAP.md`.
5. Xác nhận **16 mục VS3 hoãn sang `v1.1+` / VS4** (`VD-419 §5`) — không mở task `FIX có điều kiện VS3` lặp lại khi chưa có ADR đổi API/SPEC riêng (`VD-419 §2`).

**Điều kiện/rủi ro cần A0 cân nhắc trước khi ký**:

- Tag là **hành động có thể đảo ngược bằng xoá tag nhưng không đảo ngược được thông báo phát hành** — chỉ làm khi A0/người dùng ký rõ (Q1/Q2).
- Bench §1 chỉ chứng minh **"không hồi quy"**, **không** chứng minh "cải thiện có ý nghĩa" — Q5 phải được đọc đúng, không ghi nhầm thành tối ưu hiệu năng.
- `v1.0.0-rc1` ngay sau `v0.6.0` là chu kỳ ngắn theo `VD-419 §4`; nếu A0 muốn giãn cách/đổi tên, cần ghi rõ tại Q2/Q6 thay vì Builder tự quyết.
- Chuyển `ST-309` sang `DONE` **sau** tag, không trước — tránh trạng thái "đã xong nợ nhưng chưa có tag phát hành" (`VD-431 §5`).

### Lựa chọn B — **Giữ nguyên** (chưa ký, chưa tag, `ST-309` vẫn `BLOCKED`)

**Nội dung**: ghi nhận 4/4 bằng chứng đã đạt nhưng **chưa phát hành**; `ST-309` giữ `BLOCKED`, không tag, sổ giữ `0 mở / 195 đóng / 16 / 3 / 1`, chế độ `VD-289` tiếp diễn. A0/người dùng ký sau tại phiếu §5.

**Lý do ủng hộ**: tránh tự ý chuyển sang phát hành khi quyền này thuộc A0/người dùng (`VD-431 §5`); nếu A0 muốn kèm điều kiện bổ sung (ví dụ yêu cầu làm rõ 16 VS3 hoặc đổi lịch), giữ nguyên là mặc định an toàn.

**Chi phí phải nói rõ**: 4/4 bằng chứng tươi đã có và không còn điểm nghẽn kỹ thuật; giữ nguyên chỉ trì hoãn chu kỳ phát hành, **không** tăng thêm bằng chứng. Đây không phải "No-Go vì hệ thống hỏng" như `VD-429` — mà là **chờ chữ ký**.

## 4. Khuyến nghị trung thực

> **Khuyến nghị: Chọn A — "Go có điều kiện (đã đủ 4/4 bằng chứng, chờ ký)".**

- 4/4 tiêu chí thoát `VD-289` **đã đạt trên bằng chứng tươi** (`VD-431 §4`): sổ 0 mở; ≥3/4 luồng mã thật liên tiếp; full gate 3-OS exit thật 3989/3960/3903, rustdoc/release OK; bench 0/10 ca hồi quy >+1%, load phẳng 1.43.
- Điều kiện duy nhất còn lại là **chữ ký của A0/người dùng** — Builder **không tự tag, không tự mở `ST-309`, không tự điền phiếu**.
- Khuyến nghị này **kèm 3 lưu ý trung thực**: (1) bench là "không đo được khác biệt có ý nghĩa" ⇒ chỉ đọc là "không hồi quy", không phải "cải thiện"; (2) 16 mục VS3 vẫn hoãn `v1.1+`, không tự đóng; (3) `ST-309` chỉ chuyển `DONE` **sau khi** tag xong.
- Đây là **đề xuất của Builder, không phải quyết định**. Nếu A0/người dùng chọn B hoặc hoãn, phiếu §5 vẫn để trống để A0 điền hướng dẫn riêng.

## 5. Phiếu quyết định A0 / người dùng — **ô trả lời để trống, tự điền**

> Khoanh vào ô hoặc điền vào chỗ trống. **Mỗi câu là quyết định độc lập.** Builder không tự điền thay, không tự tag, không tự mở `ST-309`. Ghi chú "(khuyến nghị)" chỉ là định hướng đọc, **không** phải ô đã chọn.

- **Q1 — Có tag `v0.6.0` không?** (khớp `Cargo.toml = 0.6.0`; sau commit `[ST-00]` riêng)
  `[ ]` **Có** · `[ ]` **Không, giữ nguyên chưa tag** · `[ ]` **Khác / hoãn tới mốc khác**: ..................................................

- **Q2 — Sau `v0.6.0` có cắt tiếp `v1.0.0-rc1` trong chu kỳ ngắn không?**
  `[ ]` **Có** (1 chu kỳ ngắn, không soak/fuzz dài theo `VD-289`) · `[ ]` **Không / giãn cách**: ..............................................................

- **Q3 — Có chuyển `ST-309` từ `BLOCKED` sang `DONE` không?** (chỉ **sau khi** tag xong)
  `[ ]` **Có, sau khi tag `v0.6.0`** · `[ ]` **Không, giữ `BLOCKED`** · `[ ]` **Khác**: ...............................................................

- **Q4 — Có xác nhận 16 mục VS3 hoãn sang `v1.1+` / VS4 không?** (`VD-419 §5`)
  `[ ]` **Xác nhận hoãn** (không mở `FIX có điều kiện VS3` lặp khi chưa có ADR riêng) · `[ ]` **Không / điều chỉnh**: ..............................................

- **Q5 — Có chấp nhận kết luận bench "không đo được khác biệt có ý nghĩa" là "không hồi quy" không?** (`ST-383b`: 0/10 ca >+1%, load 1.42→1.43)
  `[ ]` **Chấp nhận** (không tuyên bố cải thiện) · `[ ]` **Không / yêu cầu đo thêm**: ..................................................

- **Q6 — Lịch trình phát hành cụ thể** (ngày tag `v0.6.0`, ngày cắt `v1.0.0-rc1`, người thực hiện, điều kiện kèm của A0/người dùng):
  ......................................................................................................................................................
  ......................................................................................................................................................

- **Ngày chốt**: ................................  · **Người chốt (A0/người dùng)**: ................................

## 6. Phạm vi lane & cổng đã chạy

| Lệnh | Kết quả | Log |
|---|---|---|
| `./vis-dev rules` (trong worktree `st385c`) | **OK** (`--- rules: OK`, `RC=0`) | `/home/ps/vislogs/st385c-rules.log` |
| `python3 test/report/check_report.py --all` | **PASS — 38 báo cáo / 640 hàng QUEUE phủ đủ**, `RC=0` | `/home/ps/vislogs/st385c-report-check.log` |
| `git diff --check` (sau `git add -N` để soi cả tệp journal mới) | **OK** (`RC=0`, không whitespace error) | `/home/ps/vislogs/st385c-git-diff-check.log` |

- Trước khi fast-forward, nền worktree là tip `plan/st385c` cũ (chưa có 4 hàng `ST-385a..d`); sau `git merge --ff-only` từ tip `main` theo brief, `check_report.py --all` cho **640 hàng** — con số thật trên nền đã chốt, không gõ lại từ brief.
- `git rev-parse --short HEAD` chạy động tại thời điểm viết, không gõ hash cứng vào tệp này (`VD-419 §2.3`).
- Không chạy soak/fuzz/3× full gate (`VD-289` chế độ phát triển kiến trúc); không tự khởi động `psvn`/`mps`; không chạy cargo/gate/vis-diff trong lane docs-only này.
- **Đĩa**: `df -h /home/ps` = **17 G trống** (> ngưỡng dừng 5 G theo lệnh) ⇒ **không** HOLD vì disk.

## 7. Bất biến

- **1 tệp docs-only** — `agent/JOURNAL/st385c-phieu-quyet-dinh.md`. **0 tệp** `crates/`, `vis-host-linux/`, `bin/`, `test/`, `docs/SPEC*.md`.
- **0** thay đổi `QUEUE.md` / `SO-NO.md` / `ACTIVE.md` / `ROADMAP.md` / `R40`; **0** merge/push; **0** tag; **0** mở `ST-309`; **0** điền ô phiếu; không đụng repo chính.
- **KHÔNG** tự tag `v0.6.0`/`v1.0.0-rc1`, **KHÔNG** tự chuyển `ST-309`, **KHÔNG** tự đóng 16 VS3, **KHÔNG** tự tuyên bố phát hành, **KHÔNG** đuổi hash HEAD (`VD-419 §2.3`).
- Mọi con số trong tệp (`3989`/`3960`/`3903`, `1.42 → 1.43`, `0 ca > +1%`, `38/640`, `215 = 0/195/16/3/1`) là **số thật đã chốt** trích từ `VD-431`/`ST-383b`/`SO-NO.md §8`/cổng §6 — không bịa, không gõ hash cứng.
- Commit duy nhất trên `plan/st385c`: `[ST-385c] journal: phieu quyet dinh A0` (**không** push).
