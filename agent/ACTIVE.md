<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-555` · **HOÀN TẤT SÓNG 157 `ST-471a..c` · hardening P1 · API-STD 316/26 module · `882` QUEUE · SÓNG 158 MAP.INSERT ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 0. Nhắc việc BẮT BUỘC mỗi vòng: subagent (`VD-511`, `AGENTS.md` §7)

### 0.1 Trạng thái fleet (cập nhật mỗi sóng, không xoá dòng)

| Model | Session đang chạy | Ghi chú |
|---|---|---|
| `opencode-go/subq-savant-1.4-free` | API consistency `ses_da35147a2ffe3ArzhZJxz060uv` · dead code `ses_da3470a5cffe2hGD7ftJ8EEQLK` | S156 audit/recon **DONE** — 2 P1 · R1–R9 `ses_da3470a5eff...` **DONE** — 0 P0/P1; 12 crate thiếu `forbid(unsafe_code)`, 2 file >1000 dòng mềm |
| `opencode-go/iceman-contributor-free` | security `ses_da3523b0dffeEfZ3ihbPWvxfF0` · docs `ses_da3523b0cffeuvq21SfRRCJMoE` | examples **DONE** (P1 smoke) · tests `ses_da3470a59...` **DONE** (2 P0 coverage) · errors `ses_da3470a55...` **DONE** (4 mã ngoài sổ) · S156 Iceman **DONE — không P0/P1** |
| `opencode/*` + `beam-contributor` | **không dùng** | Chỉ đạo 2026-12-10: **chỉ model free của OpenCode Go**; kết quả cũ parity/perf của `opencode/iceman-free` giữ làm tham chiếu (`/tmp/opencode/audit-fleet/{parity,perf}.md`) |

### 0.2 Checklist mỗi vòng

- [ ] **Chỉ dùng model free `opencode-go`**: `opencode-go/subq-savant-1.4-free` + `opencode-go/iceman-contributor-free`; **không** dùng `opencode/*`, Beam hay model trả phí.
- [ ] **Trước khi viết mã**: mở **cặp đối chiếu** (**subq + Iceman**) chạy **song song**, chỉ đọc; prompt phải có repo/nhánh/HEAD, baseline đo được, danh sách tệp, bất biến repo, định dạng đầu ra.
- [ ] **Fleet nền**: luôn giữ **≥2 session/model free**; session xong ⇒ mở task khác cùng model ngay; báo cáo đầy đủ ở `/tmp/opencode/audit-fleet/`, chỉ trả summary **≤20 dòng**.
- [ ] **Trước khi chọn sóng**: chạy **recon API gap** (1 subagent) để không lặp hàm đã có; ghi ứng viên + `file:line` + ước tính %/rủi ro.
- [ ] **Trước khi merge**: đối chiếu Beam ↔ Iceman; mâu thuẫn ⇒ phiên chính tự A/B bằng `target/debug/vis` + test đích; **không tin báo cáo suông**.
- [ ] **Khi tạo `R<n>`/`VD`**: ghi session ID + kết luận subagent vào báo cáo để vòng sau không quên.
- **Miễn trừ**: chỉ task cơ học nhỏ (sửa import, `fmt`, gom bảng) — ghi rõ "miễn subagent (`VD-511`)" trong commit/báo cáo.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-555` | **ỔN ĐỊNH** | Sóng 157 ghép `--ff-only` từ `plan/std-hardening`; `ST-471a..c` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-hardening`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 316`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 157 đã hoàn tất (`VD-555` — hardening P1)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-555`) · [`reports/R91-viscript.md`](reports/R91-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-471a`** | **DONE** | Vá P1 tyck `list.reduce` (lambda `Fn2`: `VS0401`/`VS0412`) + runtime cùng kiểu acc (`VS0501`); 3 test reduce. |
| **`ST-471b`** | **DONE** | `map.invert` dùng `VisMap` O(n): 20k **1,16 s → 0,042 s**; `map.filter` `with_capacity`; 6 test biên. |
| **`ST-471c`** | **DONE** | Docs semantics reduce/filter, `SPEC` 24→26 module; `VD-555` + 882 hàng QUEUE. |

- **API-STD**: giữ **316 hàm**, 26 module (không đổi chữ ký).
- **Test**: psvn **4339/4339**, smoke **48/48**; `vis-targets` lần đầu 2/400 WASI transient, rerun `0/400` + `EXIT=0`.
- **Subagent**: subq audit + Iceman + perf/parity xác nhận 2 P1; fleet R1–R9/test/error-codes đã xong (0 P0/P1 sản phẩm).

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 158 (`plan/std-map-insert`, đang chạy)**: `map.insert` (upsert; khoá cũ giữ vị trí, khoá mới nối cuối) → API-STD **317**/26; kèm sửa docs lệch nhỏ.
- **Sóng 159 dự kiến**: hardening backlog — `forbid(unsafe_code)` 12 crate, triage P0 security, test parity `VS0415`/`VS0205`, perf `list.unique`/`frequency`/`group_by`, mã ngoài sổ. Chi tiết: `/tmp/opencode/audit-fleet/`.
