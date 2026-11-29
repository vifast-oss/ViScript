<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-382d — Hồ sơ Go/No-Go + 4 tiêu chí thoát `VD-289` sau Sóng 71

> **Vai trò**: Builder Agent 2, lane **docs-only**, worktree `/home/ps/viswt/st382d`, nhánh `plan/st382d`. Disjoint với `ST-382a/b/c` — **0 dòng** `crates/`, `vis-host-linux/`, `bin/`, `test/`. Không đụng repo chính, không merge/push, không tag.
> **Giới hạn quyền (`VD-426` §4 / `VD-419`)**: Builder **chỉ lập hồ sơ**. **KHÔNG tự tag**, **KHÔNG tự mở `ST-309`**, **KHÔNG tự đóng/sửa sổ nợ**, **KHÔNG tự tuyên bố thoát `VD-289`**, **KHÔNG đuổi hash HEAD**. Mọi hash dẫn lại ở đây là hash **lịch sử đã chốt** trong `DECISIONS.md`/`JOURNAL/`; HEAD hiện hành chỉ lấy bằng `git rev-parse --short HEAD` tại thời điểm viết (`63c48f29`).
> **Căn cứ**: `VD-425` (chốt Sóng 70 — No-Go tạm 2/4 + lỗi rustdoc 3-OS thật), `VD-426` (mở Sóng 71 `ST-382a/b/c/d`), `ST-381c` (4 tiêu chí thoát), `ST-381d` (hồ sơ Go/No-Go trước đó), `VD-419 §4`, `SO-NO.md §8`.

## 1. KIỂM TRA ĐIỀU KIỆN TIÊN QUYẾT: fix `ST-382a` đã landed vào `main` chưa?

**Kết luận: CHƯA landed.**

- `git -C /home/ps/ViScript log --oneline -3` tại thời điểm viết:
  - `63c48f29` — `[ST-00] QUEUE: them 4 hang ST-382a..d (Song 71)` (**commit QUEUE duy nhất**, không có mã fix).
  - `bb631b8e` — `[ST-00] VD-425: chot Song 70 (No-Go 2/4, loi rustdoc 3-OS) + VD-426 mo Song 71`.
  - `79b8fdfb` — `[REVIEW] merge ST-381b journal: 1 chu ky da nen (3-OS)`.
- `agent/QUEUE.md` liệt kê cả 4 hàng `ST-382a/b/c/d` ở trạng thái **READY** — **không** hàng nào `DONE`, không có merge review nào của Sóng 71.
- Không có journal `st382a/b/c-*.md` trên `main` lẫn trên các worktree của Sóng 71. Bằng chứng duy nhất hiện có là 2 log **repro thử nghiệm** ngoài repo:
  - `/home/ps/vislogs/st382a-repro.log`: `RUSTDOCFLAGS=-D warnings cargo doc` trên crate mô phỏng `cfg=windows` ⇒ **5 link hỏng**, `EXIT_CODE=101`.
  - `/home/ps/vislogs/st382a-repro-after.log`: bản sửa **trong `/tmp/opencode/st382a-repro`** ⇒ `EXIT_CODE=0`. Đây là **bằng chứng ý tưởng sửa**, không phải fix đã vào `main`, cũng **không phải** verify thật trên `mps`/`psvn`.
- **Hệ quả bắt buộc** (theo lệnh): ghi **"chờ kết quả Sóng 71, giữ No-Go tạm 2/4 như `VD-425`"**. **KHÔNG tự nâng lên Go** dù repro-after xanh — khoảng cách giữa "sửa được trong crate mô phỏng" và "3-OS sạch trên mã đã merge" vẫn là bằng chứng tươi chưa có.

> **Ghi chú nền (minh bạch)**: worktree lúc nhận nhiệm vụ đang ở `bb631b8e` (trước commit QUEUE). Tôi đã **fast-forward nhánh `plan/st382d` (0 commit của riêng lane) lên nền `63c48f29` như brief** rồi mới chạy cổng — không đụng, không merge, không push vào repo chính. `git rev-parse --short HEAD` sau đó = `63c48f29`. Không gõ cứng hash HEAD vào kết luận, không chạy theo commit mới của lane khác (`VD-419 §2.3`).

## 2. Bảng 4 tiêu chí thoát `VD-289` — trạng thái THẬT sau Sóng 71 (tại thời điểm viết)

| # | Tiêu chí | Trạng thái | Bằng chứng / trích dẫn |
|---|---|---|---|
| **1** | Sổ `SO-NO.md` giữ **`0 mở`** | **ĐẠT** ✅ | `agent/SO-NO.md §8`: **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng** (chốt `VD-403`, giữ nguyên qua `VD-422`/`VD-423`/`VD-425`). Lane này **không** đụng sổ, không đóng/add nợ. |
| **2** | **`≥3/4` luồng mã thật trên 2 sóng liên tiếp** | **ĐẠT** ✅ (kèm caveat lịch sử) | Sóng 68 `VD-422`: **3/4** (automation `cargo doc -D warnings` vào `bin/vis-dev`; VM `CallBuiltin` pre-resolved, gate `3974`, diff `lech=0`; worker reuse có **đo thật** `5,39×`/`6,77×` — measurement/HOLD, **không đạt** mục tiêu `≤1,8×`; `SPEC.md §12` đồng bộ). Sóng 69 `VD-423`: **4/4**, 3 FIX thật `int()`/`float()` + `Shape.Circle(r)` + LSP completion, baseline `3974 → 3989`. **Sóng 71** có 3 luồng mã đang mở (`ST-382a` fix, `ST-382b` audit, `ST-382c` re-verify) + `ST-382d` docs — **chưa landed** nên **không cộng thêm** vào đếm số, cũng **không làm mất** tư cách đã đạt của 2 sóng trước. Không tính repro `/tmp` thành luồng mã. |
| **3** | **gate / clippy / rustdoc sạch trên 3 OS** | **CHƯA ĐẠT** ❌ | `ps` (Linux): Sóng 70 gate **3989 passed / 4 skipped**, `GATE_RC=0`, rustdoc đã khoá cứng trong `bin/vis-dev` (`VD-422`). `mps` (macOS) / `psvn` (Windows): `ST-381b` ghi **exit 1** do **5 intra-doc link hỏng** trong `vis-host-linux/src/lib.rs` (`Probe::Co`/`Khong`/`KhongRo`, `probe`, `sandbox`) — crate `#![cfg(target_os="linux")]` nên item bị cfg loại trên Darwin/MINGW, `-D warnings` biến thành lỗi; cả 2 log mang `HEAD=2b79b257`, `DIRTY=0` ⇒ **lỗi mã thật, không phải lệch `H_code`** (`VD-425 §2`). `ST-382a` fix **chưa landed**; `ST-382c` **chưa có log re-verify 3-OS tươi**. Bằng chứng xanh 3-OS gần nhất vẫn là `VD-307` (trước Sóng 68–69) — không đủ cho mã hiện hành. |
| **4** | **bench không hồi quy** | **CHƯA ĐẠT** ❌ | `ST-381a` (`VD-425 §1`) có nền A thật (`st379b-vis-A`, sha `1d9e9288…`, dựng từ `ea850c59`) và B (`2b79b257`, sha `d104bb94…`), 4 lượt đan xen + lượt pin CPU; **kết quả nhiễu**: Δ đảo chiều giữa các lượt (writebench interp `+37,5%` lượt chính, `−56%` lượt pin), load `2,63 → 9,75`. Kết luận trung thực: **không đo được khác biệt có ý nghĩa** — KHÔNG tuyên bố cải thiện, cũng KHÔNG khẳng định hồi quy. Tiêu chí "không hồi quy" vì thế **chưa được chứng minh** bằng số sạch. `vis-diff 100k lech=0`; gap hiệu năng đã biết `ST-379c` worker reuse (`5,39×`/`6,77×` > `1,8×`) là nợ đo được, không phải hồi quy do sửa. |

**Tổng: 2/4 đạt — y hệt `VD-425`.** Sóng 71 **chưa làm thay đổi con số nào** vì fix chưa landed và chưa có log re-verify/bench mới. Tiêu chí 3 và 4 vẫn là điểm nghẽn; đây là **khoảng trống bằng chứng tươi**, không phải khẳng định hệ thống hỏng vĩnh viễn.

## 3. Trạng thái hiện hành (snapshot — không gõ hash HEAD cứng)

- **`ST-309`**: **`BLOCKED`** — giữ nguyên. Lane này **không** chuyển trạng thái, **không** mở lại.
- **Tag**: **KHÔNG có `v0.6.0`, KHÔNG có `v1.0.0-rc1`**. `Cargo.toml = 0.6.0` đã sẵn nhưng chưa ai tag. Tag phát hành gần nhất `v0.5.5`.
- **Sổ nợ**: **0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng = 215** (`SO-NO.md §8`). Không đóng nợ, không thêm số nợ.
- **Baseline test**: **3989 passed / 4 skipped** (`VD-425`, Sóng 70); R8 **39/40**. Lane docs-only này **không chạy cargo/gate/vis-diff**.
- **Sóng 71**: `VD-426` mở `ST-382a/b/c/d`. `a`(fix rustdoc) / `b`(audit cfg-gated crate) / `c`(re-verify 3-OS) là 3 lane mã; `d` là lane docs này. **Chưa lane nào DONE/merge** — chờ kết quả.
- **Chế độ**: `VD-289` / `VD-419` tiếp diễn — không soak 4h/24h, không fuzz 8h, không lặp 3× full gate, không tuyên bố phát hành. `HEAD` tại thời điểm viết lấy bằng `git rev-parse --short HEAD` = `63c48f29`; **không đuổi HEAD**.

## 4. Hai lựa chọn trình A0 / người dùng

### Lựa chọn A — **Go** (chỉ khi đủ 4/4)

**Điều kiện tiên quyết (phải có trước khi chọn — hiện CHƯA có)**:

1. `ST-382a` fix **landed vào `main`** (commit review thật, không phải repro trong `/tmp`) với log exit code thật.
2. `ST-382c` nộp log + sha của **1 chu kỳ re-verify 3-OS trên cùng `H_code` hiện hành**: `ps` gate + `vis-targets` + WASI, và (`mps`/`psvn` nếu có máy) — **`exit 0` thật trên cả 3 OS**, rustdoc `-D warnings` sạch; nếu vẫn exit 1 ⇒ giữ No-Go (`VD-426 §3`).
3. `ST-382b` nộp audit cfg-gated crate, không còn ca tương tự chưa xử lý (hoặc có đề xuất A0 rõ ràng).
4. Tiêu chí 4 được bổ sung **số A/B sạch** (hoặc A0 chấp nhận "nhiễu ⇒ không hồi quy" như một kết luận có kiểm soát) — hiện chưa có.
5. `check_report.py --all` vẫn `PASS`; `./vis-dev rules` OK.

**Trình tự khi A0/người dùng ký Go** (Builder **không** tự làm bước nào): A0 commit riêng `[ST-00]` tách biệt commit `[ST-###]` (`VD-279`) → tag **`v0.6.0`** khớp `Cargo.toml = 0.6.0` → chạy 1 chu kỳ ngắn cắt **`v1.0.0-rc1`** → **chỉ sau khi tag xong** mới chuyển `ST-309` `BLOCKED → DONE` và cập nhật sổ/QUEUE/`ACTIVE.md`/`STATE.md`/`ROADMAP.md`.

### Lựa chọn B — **No-Go** (giữ nguyên trạng thái)

**Nội dung**: chờ kết quả Sóng 71; giữ **`ST-309 = BLOCKED`**, **không tag**, không tuyên bố thoát `VD-289`; giữ **No-Go tạm 2/4 như `VD-425`**. Khi `ST-382a/b/c` nộp đủ bằng chứng tươi, lập lại hồ sơ này với 4/4 để A0/người dùng chốt.

**Lý do**: fix `ST-382a` **chưa landed**; repro-after chỉ là mô phỏng trong `/tmp`, **chưa** chứng minh `mps`/`psvn` sạch trên mã hiện hành; bench vẫn nhiễu. Tag lúc này sẽ tuyên bố "3-OS sạch + bench không hồi quy" mà **không có log tươi**, trái `VD-426 §4` và `VD-419 §2.3`.

## 5. Khuyến nghị trung thực

> **Khuyến nghị: Chọn B — No-Go tạm (defer có điều kiện), chờ kết quả Sóng 71. KHÔNG tự nâng lên Go.**

- **2/4** tiêu chí đạt và kiểm chứng được (sổ `0 mở`; ≥3/4 luồng mã thật hai sóng liên tiếp + `R40`/report-check).
- **2/4** còn lại (3-OS sạch, bench không hồi quy) **thuộc phạm vi `ST-382a/b/c`** — đang chạy, **chưa landed/chưa có log tươi**. Repro-after xanh của `ST-382a` là tín hiệu tốt nhưng **không đủ** để đổi trạng thái hồ sơ.
- Đây là **đề xuất**, không phải quyết định. Quyết định nằm ở §6 và thuộc A0/người dùng. Không phải từ chối phát hành vĩnh viễn — Go ngay khi đủ 4/4 bằng chứng tươi và A0 ký.

## 6. Phiếu trả lời A0 / người dùng (để trống — tự điền)

> Khoanh vào một ô mỗi câu; mỗi câu là quyết định độc lập. Builder không tự điền thay.

- **Q1 — Chốt Go/No-Go sau Sóng 71**: [ ] **A. Go** (chỉ sau khi `ST-382a/b/c` landed + re-verify 3-OS sạch + bench sạch) · [ ] **B. No-Go**, giữ No-Go tạm 2/4 như `VD-425` *(khuyến nghị hiện tại)* · [ ] **C. Hoãn tới mốc khác**: ........................................
- **Q2 — Đánh giá 4 tiêu chí**: [ ] **A. Đồng ý** 2/4 đạt, 2/4 chờ Sóng 71 landed · [ ] **B. Điều chỉnh**: ........................................
- **Q3 — Xử lý bằng chứng repro `/tmp` của `ST-382a`**: [ ] **A. Chỉ là tín hiệu**, không tính landed, chờ commit thật + re-verify *(khuyến nghị)* · [ ] **B. Chấp nhận** là bằng chứng đủ: ........................
- **Q4 — Người thực hiện tag (nếu Go)**: [ ] **A. A0 tự tag** `v0.6.0` → 1 chu kỳ ngắn → `v1.0.0-rc1` · [ ] **B. Uỷ quyền** (cần `VD` mới): ........................ · [ ] **C. Khác**: ........................
- **Q5 — `ST-309` / sổ nợ**: [ ] **A. Giữ `BLOCKED`** + sổ `0 mở / 195 đóng / 16 / 3 / 1`, không đóng thêm *(khuyến nghị)* · [ ] **B. Chuyển/điều chỉnh theo hướng dẫn riêng**: ........................
- **Q6 — Ghi chú / điều kiện kèm của A0**: ..................................................................................
- **Ngày chốt**: ........................  · **Người chốt**: ........................

## 7. Phạm vi lane & cổng đã chạy

| Lệnh | Kết quả | Log |
|---|---|---|
| `./vis-dev rules` | **OK** (`--- rules: OK`, `RC=0`) | `/home/ps/vislogs/st382d-rules.log` |
| `python3 test/report/check_report.py --all` | **PASS (38 báo cáo, 628 hàng QUEUE phủ đủ)**, `RC=0` | `/home/ps/vislogs/st382d-report-check.log` |
| `git diff --check` | **OK** (`RC=0`, không có whitespace error; working tree chỉ có 1 tệp journal mới) | `/home/ps/vislogs/st382d-git-diff-check.log` |

- Cổng chạy **sau** khi fast-forward lên nền `63c48f29` (brief). Trước đó trên `bb631b8e` cùng lệnh cho **624 hàng** (thiếu 4 hàng QUEUE `ST-382a..d`) — con số **628** ở bảng là số thật trên nền đã chốt, không gõ lại từ brief.
- Không chạy soak/fuzz/3× full gate (`VD-289` chế độ phát triển kiến trúc); không tự khởi động `psvn`/`mps`.
- **Đĩa**: `df -h /home/ps` = **15 G trống** (> ngưỡng dừng 5 G) ⇒ **không** HOLD vì disk.

## 8. Bất biến

- **1 tệp docs-only** — `agent/JOURNAL/st382d-go-no-go-song71.md`. **0 tệp** `crates/`, `vis-host-linux/`, `bin/`, `test/`, `docs/SPEC*.md`.
- **0** thay đổi `QUEUE.md` / `SO-NO.md` / `R40`; **0** merge/push; **0** tag; không đụng repo chính.
- **KHÔNG** tự mở `ST-309`, **KHÔNG** tự nâng Go, **KHÔNG** đuổi hash HEAD (`VD-419 §2.3`).
- Mọi hash lịch sử trong tệp (`79b8fdfb`, `bb631b8e`, `2b79b257`, `ea850c59`, `1d9e9288`, `d104bb94`, …) được trích từ `DECISIONS.md`/`JOURNAL/`; HEAD hiện hành lấy bằng `git rev-parse --short HEAD` (`63c48f29`).
- Commit duy nhất trên `plan/st382d`: `[ST-382d] journal: Go/No-Go sau Song 71` (**không** push).
