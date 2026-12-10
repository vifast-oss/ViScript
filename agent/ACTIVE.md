<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-575` · **HOÀN TẤT SÓNG 177 `ST-491a..b` · fmt --check không lộ path nội bộ · API-STD 317/26 module · `925` QUEUE · FUZZ MUTATE 120M EXIT=0 (39,1M CA, VI PHẠM 0)**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 0. Nhắc việc BẮT BUỘC mỗi vòng: subagent (`VD-511`, `AGENTS.md` §7)

### 0.1 Trạng thái fleet (cập nhật mỗi sóng, không xoá dòng)

| Model | Session đang chạy | Ghi chú |
|---|---|---|
| `opencode-go/subq-savant-1.4-free` | fast-path `map.insert` `ses_da313a7ceffeMwlqKw2ne6Rb3p` · tests `VS0415`/`VS0205` `ses_da313a7cdffeej9qzHc0QI4Spv` | S158 design `ses_da3351474...` **DONE** — **P1 `m = m.insert` O(n)/lần** · dead code **DONE** — P2 StdId/resolver/metadata · P0 repro **DONE** — async_net reachable, worker/VM không · API consistency/R1–R9 **DONE** |
| `opencode-go/iceman-contributor-free` | security recheck `ses_da313a7cbffetH5GGB9pS9f1AW` | docs recheck `ses_da313a7c9...` **DONE** (317/887/546 khớp) · S158 Iceman **DONE** · fs.walk repro **DONE** (đã vá S159) · list perf **DONE** · security/docs/examples/tests/errors **DONE** |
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
| **`main`** | commit chốt `[ST-00]` `VD-575` | **ỔN ĐỊNH** | Sóng 177 ghép `--ff-only` từ `plan/std-fmt-path`; `ST-491a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-fmt-path`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 1165 dòng** (R1 cứng 1500), `BLOCK_COUNT = 31`, `API-STD = 317`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 177 đã hoàn tất (`VD-575` — `fmt --check` không lộ path nội bộ)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-575`) · [`reports/R111-viscript.md`](reports/R111-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-491a`** | **DONE** | Cảnh báo `fmt --check` trỏ `` `vis fmt --indent-report` `` thay `agent/HOST-BAO-DAM.md`; test khẳng định không có `agent/`, có `--indent-report`. |
| **`ST-491b`** | **DONE** | `VD-575` + 925 QUEUE. |

- **API-STD**: giữ **317 hàm**, 26 module.
- **Test**: psvn **4354/4354**, smoke **78/78**; `check_canh_bao_khong_do` PASS.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): **chỉ model free OpenCode Go** — `opencode-go/subq-savant-1.4-free` + `opencode-go/iceman-contributor-free`, chỉ đọc; phiên chính implement/merge.
- **Cao điểm 08:00–11:00 ICT (đã xong)**: 5×`vis-diff` 100k `EXIT=0`, WASI `EXIT=0` (373 ca), fuzz verify 5M `EXIT=0`, fuzz mutate 120m `EXIT=0` — 39.137.052 ca, vi phạm 0; log + `sha256` (`19b458e0…`) tại `/home/ps/vislogs/highpeak-20261210/`.
- **Thiết kế lại toàn hệ thống (đang triển khai theo MASTER-PLAN)**: 15 báo cáo review + redesign tại `/tmp/opencode/audit-fleet/{review,redesign}-20261210/`; ràng buộc mới của chủ dự án: **không dùng GitHub Actions** — phát hành/cổng bằng script local + máy `ps`/`psvn`/`mps`. Pha 0 (dùng thật ngay): cài đặt `stable` hết 404, `--help` ra stdout exit 0, README 1 trang.
