<!-- conversation_id: 2e06da37-c525-4c48-86fe-c09794e0284e | duration: 1074.564855713s | usage: {"input_tokens": 67692, "output_tokens": 39082, "thinking_tokens": 18237, "cache_read_tokens": 86260, "total_tokens": 106774} -->

# Quyết định Đính chính Mốc Phát hành `v0.8.0` & Hiệu chỉnh Lộ trình sang `v0.9.0`

---

## 1. Xác nhận thực tế & Phiên bản đích

1. **`v0.8.0` ĐÃ PHÁT HÀNH**: 3 nguồn sự thật cấp cao hơn sổ agent (`AGENTS.md §1`) đều khớp nhau:
   - Annotated tag `v0.8.0` tại commit `ffe0a462` (`2026-12-17 03:39:45 +0900`).
   - `CHANGELOG.md` (`## v0.8.0 — 2026-12-17`, 4 host + VSIX + `visup` ký Ed25519).
   - `docs/COMPATIBILITY.md` (*bản phát hành công khai hiện hành là `v0.8.0`*).
   - **Bất biến**: tuyệt đối không retag/xoá/ghi đè `v0.8.0` (và `v0.1.0..v0.7.0`).
2. **Phiên bản đích của lộ trình kế tiếp = `v0.9.0`** *(không chọn `v0.8.1`, chưa chọn `v1.0.0`)*:
   - **Không chọn `v0.8.1`**: lộ trình còn các thay đổi cấp minor & bề mặt công khai (`check --json` schema v2, `vis completion`, `vis fix`, `vis test` reporters/filter, `vis bench --compare`, `vis add/remove/update --dry-run/verify`, phủ `MsgId` 100% + xoá fallback rời, chuẩn hoá error model stdlib). `v0.8.1` chỉ để dự phòng cho hotfix thuần sửa lỗi nếu phát sinh trên `v0.8.0`.
   - **Chưa chọn `v1.0.0`**: vẫn còn nợ kiến trúc nền tảng (`O_NONBLOCK`/parser trùng, ~20 tệp `src/` sát 980–995 dòng, `MsgId` mới phủ `34/59` mã `API-CODES`). Vai trò "bản sạch nợ & đóng băng tiền-1.0" chuyển từ `v0.8.0` sang **`v0.9.0`**.

---

## 2. Nguyên nhân gốc rễ & Nhóm sổ cần sửa ngay

**Nguyên nhân**: Commit phát hành `ffe0a462` đã cập nhật `CHANGELOG.md`, `docs/COMPATIBILITY.md` và gắn tag `v0.8.0`, nhưng chưa đồng bộ nhóm sổ agent (`ACTIVE.md`, `ROADMAP.md`, `STATE.md`, `KE-HOACH-PHAT-HANH-VA-TOI-UU.md`), khiến vòng khởi động đọc từ `ACTIVE.md` bị lệch một phiên bản.

**6 sổ cần đồng bộ ngay trong 1 commit `[ST-00]`**:
1. `agent/DECISIONS.md` — ghi `VD-930` đính chính `VD-929` (xem mục 3).
2. `agent/ACTIVE.md` — đổi mốc hiện hành từ `v0.7.0 Latest` → **`v0.8.0` ĐÃ PHÁT HÀNH (`ffe0a462`, 2026-12-17)**; đặt đích sóng hiện hành là **`v0.9.0` (`0.9-A`..`0.9-E`)**.
3. `agent/ROADMAP.md` — chuyển `v0.8.0` sang trạng thái đã phát hành (ghi nhận các phần đã có trong `ST-1213..1229`); mở mục tiêu kế tiếp là **`v0.9.0`**.
4. `agent/STATE.md` — cập nhật chỉ mục phiên bản hiện hành `v0.8.0` và `VD` mới nhất `VD-930`.
5. `agent/KE-HOACH-PHAT-HANH-VA-TOI-UU.md` (§4c) — đổi đích `v0.8.0` → **`v0.9.0`**, nâng `W0` thành **Delta Audit `v0.8.0` → `v0.9.0`**, đánh dấu rõ phần đã có trong `v0.8.0`.
6. `agent/QUEUE.md` — đổi nhãn các mục mới theo `VD-929` từ `0.8-*` sang `0.9-*`; giữ `W0` làm cổng kiểm chứng trước khi quyết định đóng `DONE` hay thu hẹp delta cho `ST-950b`, `ST-972` và các ST trùng phạm vi `ST-1213..1229`.

---

## 3. Hiệu chỉnh `VD-929`

- **Không xoá lịch sử / không `git commit --amend`**: giữ nguyên vết kiểm toán ADR.
- **Thêm `VD-930` (2026-12-17)** — *Đính chính mốc `v0.8.0` đã phát hành (`ffe0a462`) & chuyển đích lộ trình `VD-929` sang `v0.9.0`*:
  - Chốt `v0.8.0` là bản phát hành hiện hành, không retag.
  - Chuyển toàn bộ kế hoạch `VD-929` (`W0..Wn`) sang đích **`v0.9.0`** (`0.9-A`..`0.9-E`), sau `v0.9.0` mới đóng băng tiến tới `v1.0.0`.
  - Bắt buộc chạy **`W0 Delta Audit`** trên `git log v0.7.0..v0.8.0` và mã nguồn tại `HEAD` để loại bỏ những phần đã xong trong `v0.8.0` trước khi mở code.
- Thêm **1 dòng chú thích** ngay đầu mục `VD-929`: `> [Đính chính bởi VD-930: v0.8.0 đã phát hành tại ffe0a462; kế hoạch này chuyển đích sang v0.9.0 và lọc phần đã hoàn tất ở v0.8.0 trong W0.]`

---

## 4. Điều chỉnh Kế hoạch `W0..W11` theo những gì `v0.8.0` đã làm

| Đợt | Hiện trạng sau `v0.8.0` (theo bằng chứng) | Điều chỉnh cho `v0.9.0` |
|---|---|---|
| **`W0`** | Chưa chạy | **Mở rộng thành `W0 — Delta Audit v0.8.0 → v0.9.0`**: đối chiếu `git log v0.7.0..v0.8.0` (`ST-1213..1229`) + mã tại `HEAD` với `W1b`, `W2`, `W5`, `W6`, `W7`, cộng thêm kiểm MSRV `File::lock()` và `wc -l` nhóm `goi.rs`. |
| **`W1a`** (`fsio` Cụm 1 + `gioi_han`) | `O_NONBLOCK` vẫn lặp ở >10 file (`vis-cli`, `vish-edit`, `vis-loader`, `vis-host-native`) | **GIỮ NGUYÊN** (`0.9-A`). |
| **`W1b`** (Xoá `vis pkg` shim) | `CHANGELOG` xác nhận **`vis pkg` shim đã dọn**, `path.is_abs` đã bỏ | **LOẠI BỎ khỏi kế hoạch mặc định**; `W0` chỉ grep xác nhận sạch hoàn toàn (nếu sót vết nhỏ thì gộp vào cleanup nhẹ). |
| **`W2`** (`fsio` Cụm 2 + Store Lock) | `v0.8.0` đã có store lock, nhưng `loader`/`host-native` vẫn lặp `O_NONBLOCK` | **GIỮ phần di trú `fsio`**; phần Store Lock đổi thành **kiểm tra & vá khuyết** (chỉ sửa nếu thiếu khóa quanh `GC`/`publish` hoặc thiếu atomic dir publish). |
| **`W3`** (Parser/Validator 1 nguồn) & **`W4`** (Chia tệp ~990 dòng) | Chưa hợp nhất parser; còn ~20 tệp `src/` `973–995` dòng | **GIỮ NGUYÊN** làm trọng tâm Sóng **`0.9-A`**. |
| **`W5`** (`ST-950b` `proc.spawn`) | `v0.8.0` đã có **`proc.spawn_with`** | **CHỜ `W0` ĐỐI CHIẾU DELTA**: kiểm 5 tiêu chí trên `proc.spawn_with` (`timeout` tổng, `idle_timeout` theo dòng stdout, `stderr` 3 chế độ chống deadlock 8 MiB, kill nhóm tiến trình + reap trên 3 OS kể cả `take(n)`, mã lỗi ổn định + `ADR-031 §2`). Đủ → đóng `ST-950b` DONE; thiếu → chỉ vá delta trên chính `proc.spawn_with`, không tạo API thứ 3. |
| **`W6`** (`ST-972` HTTP/1.1 server) | `v0.8.0` đã có **HTTP/1.1 keep-alive + chunked** | **CHỜ `W0` ĐỐI CHIẾU DELTA**: kiểm 5 tiêu chí trên `vis-http` (pipelining tuần tự có trần giữ byte dư, 3 timeout `idle`/`header`/`body`, body/trailer cap `413`, chống smuggling CL+TE/TE rỗng/CL lệch/thiếu Host, `HEAD`/`204`/`304` + `serve_once` ép đóng). Đủ → đóng `ST-972` DONE; thiếu → chỉ vá đúng phần delta. |
| **`W7`** (Cache v3 + Ed25519 + VISB) | `v0.8.0` đã ký Ed25519 cho release/`visup` và có cache v3 một phần | **THU HẸP THÀNH DELTA**: hoàn thiện phần còn thiếu của Cache v3 (bỏ sạch MAC class-2 nếu còn, hash input đủ, `0o700`, đọc qua `fsio`); siết mặc định Ed25519 ở `vis-pkg` sparse metadata/sidecar + xoá đường tắt bypass + tài liệu xoay khoá; chốt Plugin ABI/VISB. |
| **`W8`** (`MsgId` 100% + 1 pipeline) | `MsgId` mới tăng **`27 → 34` / `59` `API-CODES`** (còn thiếu **25 mã**) | **GIỮ NGUYÊN — TRỌNG TÂM `0.9-C`**: phủ nốt 25 mã + runtime `VS05xx` 5 ngôn ngữ, dựng 1 pipeline CLI/JSON/LSP/web, xoá fallback chuỗi rời. |
| **`W9`** (DX: CLI/REPL/LSP/Test/Bench) & **`W10`** (Module v2.1 / Stdlib / Docs 1 nguồn) | Đa số chưa xong (trừ `std/*` và `path.is_abs` đã xong) | **GIỮ NGUYÊN** phần còn lại (`0.9-C`/`0.9-D`). |
| **`W11`** (Phát hành) | Đích cũ sai (`v0.8.0`) | **ĐỔI ĐÍCH SANG `v0.9.0`**: `--dry-run`/`verify`, viết `docs/nang-cap-0.8-len-0.9.md` (không `vis migrate`), `Pre-Freeze 3-OS` + soak/fuzz + WASI + VSIX + Web + Ed25519, tag `v0.9.0` rồi đóng băng sang `v1.0.0`. |

---

## 5. Danh sách sửa ngay tối thiểu (2 bước liên tiếp)

1. **Commit `[ST-00]` đính chính sổ ngay lập tức**:
   - Thông điệp: `[ST-00] Đính chính mốc v0.8.0 đã phát hành (ffe0a462) và chuyển lộ trình VD-929 sang v0.9.0 (VD-930)`
   - Sửa tối thiểu 6 tệp đã nêu ở mục 2 (`DECISIONS.md`, `ACTIVE.md`, `ROADMAP.md`, `STATE.md`, `KE-HOACH-PHAT-HANH-VA-TOI-UU.md` §4c, `QUEUE.md`).
   - Kiểm cổng sổ: `./bin/vis-state-check` và `./bin/vis-docs-check` PASS.
2. **Chạy `W0 Delta Audit` (chỉ đọc, chưa sửa mã sản phẩm)**:
   - Xuất bảng đối chiếu thực tế từ `git log v0.7.0..v0.8.0` và mã `HEAD` cho `W1b`/`W2`/`W5`/`W6`/`W7`, đóng các ST đã xong thật trong `v0.8.0`, chốt danh sách ST còn lại của `0.9-A` (`W1a`, `W2`, `W3`, `W4`) rồi mới bắt đầu sửa mã ở `W1a`.
