<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-381d — Hồ sơ Go/No-Go mở lại `ST-309` (`v0.6.0` → `v1.0.0-rc1`)

> **Vai trò**: Builder Agent 2, lane **docs-only**, worktree `plan/st381d` (nền `main` theo `VD-424`), disjoint với `ST-381a/b/c`. Không merge/push, không đụng repo chính.
> **Giới hạn quyền (`VD-424` §4 / `VD-419`)**: Builder **chỉ lập hồ sơ**. **KHÔNG tự tag**, **KHÔNG tự chuyển `ST-309` khỏi `BLOCKED`**, **KHÔNG tự đóng/sửa sổ nợ**, **KHÔNG tự tuyên bố thoát `VD-289`**. Mọi quyết định thuộc A0/người dùng (xem §6).
> **Nguồn HEAD (`VD-419` §2.3)**: cấm gõ hash `HEAD` cứng vào tài liệu — thời điểm đọc dùng `git rev-parse --short HEAD`. Các mã commit xuất hiện dưới đây chỉ là mã **lịch sử đã chốt** trong `DECISIONS.md`/`JOURNAL/` (`VD-422`, `VD-423`), **không phải HEAD hiện hành**.

## 1. Câu hỏi trình A0/người dùng

Có nên mở lại `ST-309` và chốt tag **`v0.6.0`** (khớp `Cargo.toml = 0.6.0`), rồi chạy 1 chu kỳ ngắn cắt **`v1.0.0-rc1`** ngay bây giờ hay không?

Căn cứ: `VD-424` §4 (mở Sóng 70 `ST-381a..d`), `VD-424` §3 (`ST-381c` — rà soát 4 tiêu chí thoát `VD-289`), `VD-419` §4 (`ACTIVE.md` §4), `VD-423` (chốt Sóng 69), `VD-403` (sổ 0 mở).

## 2. Bốn tiêu chí thoát `VD-289` — bảng đối chiếu (`VD-424` §3/`§4` ← `ST-381c` ← `VD-419` §4)

| # | Tiêu chí (theo `VD-424` §3 / `ST-381c`) | Trạng thái hiện hành | Bằng chứng | Đạt? |
|---|---|---|---|---|
| **1** | **Sổ `SO-NO.md` giữ `0 mở`** | **ĐẠT** | `SO-NO.md` §8: `215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng` (chốt `VD-403`, giữ nguyên qua `VD-422`/`VD-423`). Lane này **không** đụng sổ. | ✅ |
| **2** | **`≥ 3/4` luồng mã thật trên 2 sóng liên tiếp** | **ĐẠT** (kèm caveat) | Sóng 68 (`VD-422`): 4 luồng — (a) tự động hoá `cargo doc -D warnings` vào `bin/vis-dev`, (b) VM `CallBuiltin` pre-resolved (gate `3974`, `vis-diff 100k lech=0`, micro `−13,5%`/`−6,1%`), (c) worker reuse có **đo thật** `5,39×`/`6,77×`, (d) `SPEC.md` §12 đồng bộ; A0 chốt *"Luật `VD-419` §2.4 đạt"*. Sóng 69 (`VD-423`): **4/4 luồng mã thật**, 3 FIX thật `int()`/`float()` + `Shape.Circle(r)` + LSP completion, baseline `3974 → 3989`. **Caveat trung thực**: luồng (c) Sóng 68 là **measurement/HOLD**, **không đạt** mục tiêu `≤ 1,8×` — A0 vẫn tính là luồng "tối ưu đo được", không phải fix cải thiện. | ✅ |
| **3** | **gate/clippy/rustdoc sạch trên 3 OS** | **CHƯA ĐỦ BẰNG CHỨNG MỚI** — chờ `ST-381b` | `ps` (Linux): gate **3989 passed / 4 skipped**, `GATE_RC=0` (`VD-423`), rustdoc đã **khoá cứng** trong `bin/vis-dev` (`VD-422`), `R8 39/40`, `0 unsafe`. `psvn` (Windows) / `mps` (macOS): lần xanh **cuối cùng ghi nhận tại `VD-307`/`ST-316c`** — `psvn` 3863 test / 0 fail, `mps` 3913/3913 — nhưng trên **mã cũ trước Sóng 68–69**. Chưa có log 3-OS/chạy lại trên cùng `H_code` hiện hành (đây chính là việc `ST-381b`). **Không được tuyên bố 3-OS xanh trên mã mới khi chưa có log tươi.** → Ánh xạ `ACTIVE.md` §4 tiêu chí 4 (*"Sóng 70 Pre-Freeze 3-OS + WASI PASS 100% trên cùng `H_code`"*) cũng **chưa đạt**. | ❌ (pending) |
| **4** | **bench không hồi quy** | **CHƯA CÓ SỐ ĐO MỚI** — chờ `ST-381a` | Bằng chứng cũ: `VD-307` bench A/B `Δmed = Δp90 = 0,0 %`; `VD-422` micro `−13,5 %`/`−6,1 %` cho riêng VM dispatch. `VD-424` §1 yêu cầu `ST-381a` chạy `bin/vis-bench` release **so nền trước Sóng 68** và ghi số trung thực (nếu nhiễu phải nói rõ). Tại thời điểm lập hồ sơ này, lane `ST-381a` chưa có log bench A/B toàn diện trên cùng `H_code` hiện hành. | ❌ (pending) |

**Đối chiếu chéo với `ACTIVE.md` §4 (`VD-419`)**: tiêu chí 1 (sổ `0 mở`) ✅; tiêu chí 2 (Sóng 68+69 `DONE`, `gate --fast` PASS, `vis-diff 100k lech=0`, rustdoc khoá cứng, `SPEC.md` §12 đồng bộ) ✅; tiêu chí 3 (`R40` nộp + `check_report.py --all` PASS) ✅ — `ST-380d` `DONE` (`VD-423`), **38 báo cáo / 620 hàng QUEUE**, cổng lane này tái kiểm PASS (§7); tiêu chí 4 (Pre-Freeze 3-OS + WASI trên cùng `H_code`) ❌ pending. **Hai cách gọi đều cho cùng một kết luận: 2/4 đạt, 2/4 chờ bằng chứng tươi.**

## 3. Trạng thái hiện hành (snapshot — không ghi hash HEAD cứng)

- **`ST-309`**: **`BLOCKED`** — `QUEUE.md` ghi *"TẠM DỪNG VÔ THỜI HẠN (`VD-289`, 2026-11-24) … Chỉ mở lại khi kiến trúc hoàn tất và người dùng quyết định phát hành."* Lane này **giữ nguyên**, không chuyển trạng thái.
- **Sổ nợ**: **0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng = 215** (`SO-NO.md` §8, `VD-403`). Không đóng nợ, không thêm số nợ mới.
- **Baseline test**: **3989 passed / 4 skipped** (`VD-423`, gate fresh cuối Sóng 69). HEAD hiện hành lấy bằng `git rev-parse --short HEAD` (**không gõ cứng** — `VD-419` §2.3).
- **Tag**: **KHÔNG có `v0.6.0` cũng không có `v1.0.0-rc1`**. Tag phát hành gần nhất là `v0.5.5`; `Cargo.toml = 0.6.0` đã sẵn, nhưng chưa ai tag. Lane này **không tag**.
- **Báo cáo**: `R40-viscript.{md,json,.json.license}` đã nộp (`ST-380d` `DONE`, `VD-423`); `check_report.py --all` `PASS` (38 báo cáo / 620 hàng QUEUE) — tái kiểm ở §7.
- **Sóng 70**: `VD-424` mở `ST-381a/b/c/d`. Lane này là **`ST-381d` (W4, docs-only)**; `ST-381a` (bench), `ST-381b` (3-OS/WASI), `ST-381c` (rà tiêu chí) là các lane khác — **không đụng, không thay thế kết quả**.
- **Chế độ**: `VD-289` / `VD-419` tiếp diễn — không soak 4h/24h, không fuzz 8h, không lặp 3× full gate, không tuyên bố phát hành.

## 4. Hai lựa chọn

### Lựa chọn A — **Go** (chỉ khi đủ 4/4)

**Điều kiện tiên quyết (phải có trước khi chọn)**: `ST-381a` nộp log bench A/B release trên `H_code` hiện hành so nền trước Sóng 68, số đo trung thực (nếu nhiễu nói rõ) và **không hồi quy**; `ST-381b` nộp log + sha của 1 chu kỳ `ps` gate + `bin/vis-targets` + WASI `400×2`, và (nếu có máy) `psvn`/`mps` — **cùng `H_code`**; `check_report.py --all` vẫn `PASS`; `./vis-dev rules` OK.

**Trình tự khi A0/người dùng ký Go** (Builder **không** tự làm bước nào):
1. A0 commit riêng `[ST-00]` (docs/chốt), tách biệt commit `[ST-###]` (`VD-279`).
2. Tag **`v0.6.0`** khớp `Cargo.toml = 0.6.0`, rồi chạy 1 chu kỳ ngắn cắt **`v1.0.0-rc1`**.
3. Chỉ **sau khi tag xong**, A0/người dùng mới chuyển `ST-309` `BLOCKED → DONE` và cập nhật sổ/QUEUE/`ACTIVE.md`/`STATE.md`/`ROADMAP.md`.

### Lựa chọn B — **No-Go** (giữ nguyên trạng thái)

**Nội dung**: Tiếp tục giữ `ST-309` **`BLOCKED`**, **không tag**, không tuyên bố thoát `VD-289`. Hoàn tất Sóng 70 (`ST-381a` bench A/B + `ST-381b` 3-OS/WASI trên cùng `H_code`), rồi lập lại hồ sơ này với đủ 4/4 bằng chứng tươi để A0/người dùng chốt lại.

**Lý do**: tiêu chí 3 và 4 **chưa có bằng chứng trên mã hiện hành** — bằng chứng 3-OS/WASI/bench đang là của `VD-307`/`VD-422` (trước Sóng 68–69). Chuyển tag lúc này sẽ tuyên bố "3-OS sạch + bench không hồi quy" mà không có log tươi, trái `VD-424` §2 và `VD-419` §2.3.

## 5. Khuyến nghị trung thực

> **Khuyến nghị: Chọn B — No-Go tạm thời (defer có điều kiện), không phải từ chối phát hành vĩnh viễn.**

- 2/4 tiêu chí đã đạt và kiểm chứng được (sổ `0 mở`; ≥3/4 luồng mã thật hai sóng liên tiếp + `R40`/report-check).
- 2/4 còn lại (3-OS/WASI tươi, bench A/B toàn diện) **thuộc phạm vi `ST-381a`/`ST-381b`**, chưa có kết quả trong dữ liệu Builder đang có. Đây là **khoảng trống bằng chứng**, không phải khẳng định hệ thống hỏng.
- Vì vậy: **chưa Go lúc này**; Go ngay khi `ST-381a` + `ST-381b` bổ sung log tươi và A0/người dùng ký. Đây là **đề xuất**, không phải quyết định — quyết định nằm ở §6.

## 6. Phiếu trả lời A0 / người dùng (để trống — tự điền)

> Khoanh vào một ô mỗi câu; mỗi câu là quyết định độc lập. Builder không tự điền thay.

- **Q1 — Chốt tag**: [ ] **A. Go** (sau khi `ST-381a`/`ST-381b` bổ sung bằng chứng tươi) · [ ] **B. No-Go**, giữ `BLOCKED` tới Sóng 70 hoàn tất *(khuyến nghị hiện tại)* · [ ] **C. Hoãn tới mốc khác**: ........................................
- **Q2 — Đánh giá 4 tiêu chí**: [ ] **A. Đồng ý** 2/4 đạt, 2/4 chờ `ST-381a/b` · [ ] **B. Điều chỉnh**: ........................................
- **Q3 — Người thực hiện tag**: [ ] **A. A0 tự tag** `v0.6.0` → 1 chu kỳ ngắn → `v1.0.0-rc1` · [ ] **B. Uỷ quyền** (cần `VD` mới): ........................ · [ ] **C. Khác**: ........................
- **Q4 — `ST-309`**: [ ] **A. Giữ `BLOCKED`** tới khi A0 chuyển sau tag · [ ] **B. Chuyển theo hướng dẫn riêng**: ........................
- **Q5 — Sổ nợ**: [ ] **A. Giữ nguyên** `0 mở / 195 đóng / 16 VS3 / 3 / 1`, không đóng thêm · [ ] **B. Yêu cầu rà soát riêng**: ........................
- **Q6 — Ghi chú / điều kiện kèm của A0**: ..................................................................................
- **Ngày chốt**: ........................  · **Người chốt**: ........................

## 7. Phạm vi lane & cổng đã chạy

- **Phạm vi**: **1 tệp docs-only** — `agent/JOURNAL/st381d-go-no-go-st309.md`. **0 tệp** `crates/`/`bin/`/`test/`, **0** `docs/SPEC*.md`, **0** thay đổi `QUEUE.md`/`SO-NO.md`/`R40`, **0** tag, **0** merge/push, không đụng repo chính.
- **Cổng (theo lệnh lane; KHÔNG chạy cargo/gate/vis-diff)** — log tại `/home/ps/vislogs/st381d-*.log`:
  - `./vis-dev rules` → `RC=0`, `--- rules: OK` (`st381d-rules.log`).
  - `python3 test/report/check_report.py --all` → `RC=0`, `report-check: PASS (38 báo cáo, 620 hàng QUEUE phủ đủ)` (`st381d-report-check.log`).
  - `git diff --check` → `RC=0`, không output (`st381d-diff-check.log`).
- **Đĩa**: kiểm trước khi làm = **17 G trống** (> ngưỡng dừng 5 G theo lệnh) ⇒ **không** HOLD vì disk.
- **Commit**: `[ST-381d] journal: ho so Go/No-Go ST-309` ( duy nhất, trên `plan/st381d`; **không** push).
