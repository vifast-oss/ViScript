<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-556` · **HOÀN TẤT SÓNG 158 `ST-472a..b` · `map.insert` · API-STD 317/26 module · `884` QUEUE · SÓNG 159 SECURITY ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 0. Nhắc việc BẮT BUỘC mỗi vòng: subagent (`VD-511`, `AGENTS.md` §7)

### 0.1 Trạng thái fleet (cập nhật mỗi sóng, không xoá dòng)

| Model | Session đang chạy | Ghi chú |
|---|---|---|
| `opencode-go/subq-savant-1.4-free` | dead code `ses_da32b737dffelxMlfO4diEBIUf` | S158 design `ses_da3351474...` **không trả kịp** (ghi nợ) · P0 repro `ses_da32b737b...` **DONE** — async_net reachable, worker/VM không · API consistency **DONE** — P1 `fs.walk` |
| `opencode-go/iceman-contributor-free` | — | S158 Iceman **DONE** — thiết kế OK · fs.walk repro **DONE** (P1 tái lập) · list perf **DONE** (P1 `unique`) · security/docs/examples/tests/errors **DONE** |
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
| **`main`** | commit chốt `[ST-00]` `VD-556` | **ỔN ĐỊNH** | Sóng 158 ghép `--ff-only` từ `plan/std-map-insert`; `ST-472a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-map-insert`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 1165 dòng** (R1 cứng 1500), `BLOCK_COUNT = 31`, `API-STD = 317`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 158 đã hoàn tất (`VD-556` — map.insert)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-556`) · [`reports/R92-viscript.md`](reports/R92-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-472a`** | **DONE** | `map.insert(m,k,v)` upsert: khoá cũ giữ vị trí, khoá mới nối cuối, CoW; route sở hữu; API-STD 317/26. |
| **`ST-472b`** | **DONE** | Tài liệu API-STD 317/26 + `map.insert`; `VD-556` + 884 hàng QUEUE. |

- **API-STD**: 316 → **317 hàm**, 26 module; `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- **Test**: 2 test parity + sửa test cũ `w24_map_insert_parity`; psvn **4341/4341**, smoke **48/48**.
- **Subagent**: Iceman xác nhận thiết kế OK; subq design audit **không trả kịp** (ghi nợ); P0 triage: async_net reachable, worker/VM không.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): **chỉ model free OpenCode Go** — `opencode-go/subq-savant-1.4-free` + `opencode-go/iceman-contributor-free`, chỉ đọc; phiên chính implement/merge.
- **Sóng 159 (`plan/std-security-walk`, đang chạy)**: vá P1 `fs.walk/glob/list` lọc `.`/`..` (`mo.rs:636/665`) + async_net `Poll/Waker` trả `Result`; `forbid(unsafe_code)` 12 crate; docs `VS0204`/mã ngoài sổ.
- **Sóng 160 dự kiến**: docs drift/API consistency, test `VS0415`/`VS0205`, perf `list.unique`/`frequency`/`group_by`, mã ngoài sổ. Chi tiết: `/tmp/opencode/audit-fleet/BACKLOG.md`.
