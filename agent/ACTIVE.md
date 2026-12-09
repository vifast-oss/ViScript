<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-554` · **HOÀN TẤT SÓNG 156 `ST-470a..b` · `map.filter` · API-STD 316/26 module · `879` QUEUE · SÓNG 157 HARDENING ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 0. Nhắc việc BẮT BUỘC mỗi vòng: subagent (`VD-511`, `AGENTS.md` §7)

### 0.1 Trạng thái fleet (cập nhật mỗi sóng, không xoá dòng)

| Model | Session đang chạy | Ghi chú |
|---|---|---|
| `opencode-go/subq-savant-1.4-free` | API consistency `ses_da35147a2ffe3ArzhZJxz060uv` | S156 audit `ses_da3667b05ffe9yeXK2WArWJJMj` **DONE** — 2 P1 (reduce tyck, invert O(n²)) · recon `ses_da3667b04ffefHoarITnQCNcLV` **DONE** — S158 `map.insert` |
| `opencode-go/iceman-contributor-free` | security `ses_da3523b0dffeEfZ3ihbPWvxfF0` · docs `ses_da3523b0cffeuvq21SfRRCJMoE` | examples `ses_da35147a1ffe1cJC2kuZmXRfbP` **DONE** — P1 csv-join/bao-cao-lop thiếu smoke · S156 Iceman `ses_da36c15bbffeCFE57ppGxwPBpC` **DONE — không P0/P1** |
| `opencode/iceman-free` | — | parity `ses_da3523b0affeGPJPCgpgoFWBZe` **DONE** (5 P1/P2 test gap) · perf `ses_da3523b05ffefLVL4IOhaQzH25` **DONE** — [P1] `map.invert` O(n²); xem `/tmp/opencode/audit-fleet/{parity,perf}.md` |
| `opencode/seaglass-alpha-free`, `flint-40b-free`, `hy4-flash-free`, `deepseek-v4.1-flash-free`, `tidepool-alpha-free` | **0** | hết quota free / model unavailable — thử lại sau, không mở tràn |
| `opencode-go/beam-contributor` | **0** | cancelled/unavailable — dùng subq thay |

### 0.2 Checklist mỗi vòng

- [ ] **Trước khi viết mã**: mở **cặp đối chiếu** (Beam + Iceman, hoặc **subq + Iceman** khi Beam chết) chạy **song song**, chỉ đọc; prompt phải có repo/nhánh/HEAD, baseline đo được, danh sách tệp, bất biến repo, định dạng đầu ra.
  - **Model thiếu quota/unavailable** ⇒ thay bằng model **free còn quota** (`opencode-go/iceman-contributor-free` hoặc `opencode-go/subq-savant-1.4-free`), ghi rõ trong `R<n>`; **không** bỏ cặp đối chiếu, không hạ chuẩn.
- [ ] **Fleet nền**: luôn giữ **≥2 session/model free còn quota**; session xong ⇒ mở task khác cùng model ngay; báo cáo đầy đủ ở `/tmp/opencode/audit-fleet/`, chỉ trả summary **≤20 dòng**.
- [ ] **Trước khi chọn sóng**: chạy **recon API gap** (1 subagent) để không lặp hàm đã có; ghi ứng viên + `file:line` + ước tính %/rủi ro.
- [ ] **Trước khi merge**: đối chiếu Beam ↔ Iceman; mâu thuẫn ⇒ phiên chính tự A/B bằng `target/debug/vis` + test đích; **không tin báo cáo suông**.
- [ ] **Khi tạo `R<n>`/`VD`**: ghi session ID + kết luận subagent vào báo cáo để vòng sau không quên.
- **Miễn trừ**: chỉ task cơ học nhỏ (sửa import, `fmt`, gom bảng) — ghi rõ "miễn subagent (`VD-511`)" trong commit/báo cáo.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-554` | **ỔN ĐỊNH** | Sóng 156 ghép `--ff-only` từ `plan/std-map-filter`; `ST-470a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-map-filter`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 316`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 156 đã hoàn tất (`VD-554` — map.filter)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-554`) · [`reports/R90-viscript.md`](reports/R90-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-470a`** | **DONE** | `map.filter(m, f)` (lambda 2 tham số trả `bool`, giữ thứ tự, trap `VS0501`) + `Ty::Fn2Bool`; API-STD 316/26. |
| **`ST-470b`** | **DONE** | Tài liệu API-STD 316/26 + `map.filter`; VD-554 + 879 hàng QUEUE. |

- **API-STD**: 315 → **316 hàm**, 26 module; `stdid_tests` 316; `stdlib_ty` 316; `api_dong_bang` 3/3.
- **Test**: 2 test parity interp ≡ VM (lọc, rỗng, khoá `int`, trap trả `int`); 8/8 cổng tại `06968065` (psvn 4334/4334, smoke 48/48).
- **Subagent**: Iceman + subq audit xác nhận `map.filter` không P0/P1; 2 P1 của S153/S154 (invert O(n²), reduce tyck) chuyển S157 hardening.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 157 (`plan/std-hardening`, đang chạy)**: vá P1 `list.reduce` (tyck ràng buộc kiểu trả lambda với `init`) + P1 `map.invert` (dựng `VisMap`, O(n²)→O(n)) + `with_capacity`/test biên cho `map.filter`; API-STD giữ 316/26.
- **Sóng 158 dự kiến (recon subq `ses_da3667b04...`)**: `map.insert` (upsert; khoá cũ giữ vị trí, khoá mới nối cuối) → API-STD **317**/26; kèm sửa docs lệch (`SPEC.md` 24→26 module, bảng sugar `list`/`map`/`str`, `set` 8→10 method). Chi tiết: `/tmp/opencode/audit-fleet/recon-api.md`.
