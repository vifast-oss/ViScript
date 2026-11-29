<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (`VD-289` / `VD-419`, 2026-11-29)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-419`** — Điều chỉnh Kế hoạch Hậu-0-Nợ-Mở) · Nhật ký: [`JOURNAL/quyet-dinh-a0-2026-11-29-vd419.md`](JOURNAL/quyet-dinh-a0-2026-11-29-vd419.md) · Bản lưu lịch sử Sóng 4–12 (`VD-142`): [`archive/state/ACTIVE-2026-11-28.md`](archive/state/ACTIVE-2026-11-28.md).
> **Lưu ý nguồn HEAD**: Không ghi hash `HEAD` dễ cũ vào tài liệu này (`VD-419` §2.3); dùng `git rev-parse --short HEAD` làm nguồn sự thật.

## 1. Trạng thái Hiện hành (Nền tảng Đã Đạt)

- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK, 0 cạnh cấm) + `vis-host-wasm`; **~121k LOC**; **0 `unsafe`** (R2); R1..R10 PASS (**0 tệp > 1.000 dòng**, max `vm_frame.rs` 958); **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch** (727 link, 0 hỏng — `VD-417`).
- **Kiểm thử & Đa nền tảng**: Gate **3.973 passed / 4 skipped** (`VD-397`..`VD-417`); **3-OS Tier 1 xanh** (`ps` Linux, `psvn` Windows 3.863/0, `mps` macOS 3.913/0 — `VD-307`); WASI `400×2` / sem `390/390` (`VD-413`).
- **Sổ nợ [`SO-NO.md`](SO-NO.md)**: **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng** (`VD-403`). Các bản vá lớn gần nhất: `#66` cache LSP `ThanhVien` (`55,73× → 1,28×`, `VD-390`), `#9` map `Var(1)` (`VD-392`), `#99` `Span.file_id` VBC1 (`VD-397`), 3 fix race script cổng (`VD-411`/`VD-413`).
- **Sóng đang chạy**: Sóng 67 **DONE** (`VD-420`), Sóng 68 **DONE** (`VD-422`, gate **3974**), Sóng 69 **DONE** (`VD-423`, gate **3989**), Sóng 70 **DONE** (`VD-425`, gate **3989**, No-Go tạm 2/4), Sóng 71 **DONE** (`VD-427`, gate **3989**), Sóng 72 **DONE** (`VD-429`, gate **3989**), Sóng 73 **DONE** (`VD-431`, gate **3989** — 2 FIX thật đa nền: mps cap[Dir] + psvn vis-release; **4/4 tiêu chí thoát VD-289 đạt**), Sóng 74 **DONE** (`VD-432`, `ST-385a..d`: hồ sơ Go lập xong, trình A0/người dùng). Baseline test **3989**.
- **Trạng thái phát hành: SẴN SÀNG TRÌNH GO — CHỜ A0/NGƯỜI DÙNG QUYẾT** (`VD-432` §4). Cả **4/4 tiêu chí thoát `VD-289` đạt trên bằng chứng** (`VD-431`: sổ `0 mở`; `≥3/4` luồng mã thật 2 sóng liên tiếp; full gate 3-OS tươi `ps`/`mps`/`psvn` exit thật; bench không hồi quy). Builder **KHÔNG tự tag** `v0.6.0`/`v1.0.0-rc1`, **KHÔNG tự mở `ST-309`** (giữ `BLOCKED`), **KHÔNG đuổi hash `HEAD`** (`VD-419` §2.3 — dùng `git rev-parse --short HEAD` khi cần). Chi tiết: [`JOURNAL/st385d-active-roadmap-san-sang-go.md`](JOURNAL/st385d-active-roadmap-san-sang-go.md).

## 2. Lệnh Vận hành Bắt buộc (`VD-419` §2 — Chấm dứt Vòng lặp 0-ROI)

1. **CẤM mở task VS3-HOLD lặp** dạng *"FIX có điều kiện ≤ 6 tệp, 0 API công khai đổi"* trên 16 mục VS3 (`#12`, `#33`, `#43`, `#71`, `#72`, `#83`, `#109a`, `#113`–`#120`, `#127`, `#143`). Các mục này hoãn chính thức sang `v1.1+`/VS4 tới khi có ADR riêng.
2. **CẤM mở `ST-XXXc` kiểm rustdoc thủ công theo từng nhóm 3 crate** — thay bằng 1 bước CI vĩnh viễn trong `bin/vis-dev` (`ST-379a`).
3. **CẤM mở `ST-XXXd` chỉ để cập nhật hash `HEAD` stale** trong `agent/{ACTIVE,STATE,ROADMAP}.md`.
4. **Ngưỡng giá trị Sóng**: Từ Sóng 68 trở đi, mỗi Sóng phải có **≥ 3/4 luồng** tạo mã sản phẩm, test thật, tối ưu hiệu năng đo được, hoặc tự động hoá cổng.

## 3. Lộ trình Trọng tâm — Sóng 68 → 70 (`ST-379`..`ST-381`, Đề cương `VD-419`)

| Sóng | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **68** | **W1 · `ST-379a`** | `bin/vis-dev`, `test/fixtures/**` | Đưa `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` vào `bin/vis-dev` (`do_check`); tự động khoá rustdoc vĩnh viễn (triệt tiêu mọi task `ST-XXXc` thủ công). |
| **68** | **W2 · `ST-379b`** | `crates/vis-vm/src/vm/{mod.rs,exec.rs,host.rs}` (trừ `worker.rs`) | Pre-resolve `CallBuiltin(u32)` → `Vec<ResolvedBuiltin>` (`Std(StdId)` + internal tag) 1 lần trong `Vm::new`; **0 đổi VBC1/API-STD**; `vis-diff 100k lech=0` + bench A/B. |
| **68** | **W3 · `ST-379c`** | `crates/vis-vm/src/vm/worker.rs`, `crates/vis-interp/src/frame/worker.rs` | Tái sử dụng instance `Vm`/`Interp` theo worker thread (P2b-3/4, `ST-291` follow-up) thay vì dựng mới mỗi task; mục tiêu batch 10k **`≤ 1,8×` W=1**; `worker_leak_it` + `st317b` + `vis-diff 100k lech=0`. |
| **68** | **W4 · `ST-379d`** | `docs/SPEC.md`, `test/doc-examples/**` | Đồng bộ `docs/SPEC.md` §12 với mã thật (bỏ các mục đã xong: chữ ký `main` `ST-321a`, `#9`/`#66`/`#99`), chốt ranh giới `v1.0` vs `v1.1+`; giữ R10 + `doc-examples` PASS. |
| **69** | **W1 · `ST-380a`** | `crates/vis-types/**`, `vis-runtime/**`, `vis-vm/**`, `tests/lang_it/**` | Ép kiểu lõi `int(x)` / `float(x)` (`int`/`float`/`bool`, không nhận `str` vì đã có `str.parse_*` ⇒ không trap ngầm); parity interp≡VM + `vis-diff 100k lech=0`. |
| **69** | **W2 · `ST-380b`** | `crates/vis-syntax/**`, `crates/vis-types/**`, `tests/lang_it/**` | Pattern enum có tiền tố `Shape.Circle(r)` trong `match`/`if let`/`while let` (tương thích ngược 100% với `Circle(r)`), kiểm phủ đầy đủ, parity interp≡VM + `vis-diff 100k lech=0`. |
| **69** | **W3 · `ST-380c`** | `crates/vis-lsp/src/features/goi_y.rs`, `crates/vis-lsp/tests/lsp_it/**` | Tiếp nối `#65`: completion sau `.` cho phương thức dựng sẵn `std.str`/`list`/`map` từ nguồn duy nhất `vis_hir::stdlib::FUNCS` + `impl` cho type alias/enum; `lsp_it` xanh. |
| **69** | **W4 · `ST-380d`** | `agent/reports/R40-viscript.{md,json,.json.license}` | Nộp báo cáo **`R40`** phủ 100% hàng `QUEUE.md` mới sau `R39` (386 → hiện hành); `python3 test/report/check_report.py --all` PASS. |
| **70** | **W1..W4 · `ST-381a..d`** | Khung Cao điểm 0-LLM (`VD-287`) | Bench A/B toàn diện + **Pre-Freeze 3-OS** (`ps` + `psvn` + `mps` + WASI `400×2` trên cùng `H_code`) + cập nhật `CHANGELOG.md`/`README.md` + hồ sơ Go/No-Go mở lại `ST-309`. |

## 4. Tiêu chí Thoát `VD-289` & Mốc `v0.6.0` → `v1.0.0-rc1`

Thay cho *"tạm dừng vô thời hạn"*, **`ST-309` đủ điều kiện mở lại** ngay khi đạt đủ 4 tiêu chí:
1. `SO-NO.md` giữ **`0 mở`** (đã đạt từ `VD-403`).
2. **Sóng 68 + Sóng 69 `DONE`** (`gate --fast` PASS, `vis-diff 100k lech=0`, rustdoc khoá cứng trong `bin/vis-dev`, `SPEC.md` §12 đồng bộ).
3. **`R40-viscript.{md,json}`** đã nộp và `check_report.py --all` PASS.
4. **Sóng 70 Pre-Freeze 3-OS + WASI** PASS 100% trên cùng `H_code` → trình A0/người dùng chốt tag **`v0.6.0`** (khớp `Cargo.toml = 0.6.0`), rồi chạy 1 chu kỳ ngắn cắt **`v1.0.0-rc1`**.

**Cập nhật `VD-432` (Sóng 74 `DONE`)**: 4 tiêu chí trên **đạt 4/4 trên bằng chứng** (`VD-431`; chi tiết ở §1). Hồ sơ Go đã lập xong — **sẵn sàng trình, chờ A0/người dùng**. Builder **không tự tag** `v0.6.0`/`v1.0.0-rc1`, **không tự chuyển `ST-309`** khỏi `BLOCKED`; quyết định phát hành thuộc A0/người dùng. Không đuổi hash `HEAD` (`VD-419` §2.3).

**Danh sách HOÃN chính thức sang `v1.1+` / VS4** (không mở sóng tranh chấp): 16 mục VS3 trong `SO-NO.md`, `ref[T]`/`weak[T]`, `dyn Trait`, `stream`/`Future` lười, `datetime`/`instant`, `vis.toml`/MVS/`sum.vifast.org`, `vis.lock` parent-walk (`#31`).

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS; thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) cho lát chạm compiler/runtime/VM; thêm `bin/vis-bench` A/B cho lát tối ưu hiệu năng (`ST-379b`/`ST-379c`).
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI** (mọi test mới vào `tests/<domain>/` + `#[path]`), R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)**: merge xong dọn worktree + nhánh local (`-d`) + `origin` trong 24h; ≤ 8 worktree; `CARGO_BUILD_JOBS=3 CARGO_PROFILE_DEV_DEBUG=0`; đĩa trống > 10 GB.
- **Khung giờ DeepSeek (`VD-287`, `AGENTS.md` §5)**: Thấp điểm (`04:00–06:00`, `10:00–01:00 UTC` + cuối tuần) chạy Sóng 68–69 viết mã thật; Cao điểm (`01:00–04:00`, `06:00–10:00 UTC` T2–T6) **0-LLM**, chỉ chạy Sóng 70 3-OS gate / WASI / `vis-diff` / `vis-bench`.
