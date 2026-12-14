<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-025 — Cảnh báo `VS0417`/`VS0418` & Đa ngữ 5 ngôn ngữ đầy đủ (`MsgId` + `long_help`)

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-892` (Agent 0, 2026-12-15); thi công `ST-870` |
| **Căn cứ** | `KE-HOACH-PHAT-HANH-VA-TOI-UU.md` (`ST-846` cũ); `docs/SPEC.md §12` (`VS0418`); `VD-864` (nợ `long_help` `zh`/`ko` & `MsgId` 100%); `API-CODES.txt` |
| **Phạm vi** | `API-CODES` **57 → 59** (+`VS0417`, +`VS0418`, cả hai mức **`warning`**); **0** đổi `API-STD` (`420/27`), `VBC1 = 2`, `Value = 32B`, `0 unsafe`, `0` dep mới |

---

## 1. Mục tiêu & Hợp đồng mã mới

Mở rộng `TYPE_CODES` (`crates/vis-diag/src/books.rs`) đúng 2 mã ở cuối sổ `04xx` (không đổi index các mã cũ):

| Mã | Mức (`Severity`) | Nghĩa ngắn (`API-CODES.txt` · `vi`) | Điều kiện phát |
|---|---|---|---|
| `VS0417` | `Warning` | `bỏ qua giá trị trả về của lời gọi/phương thức thuần (must_use)` | Câu lệnh biểu thức `HStmt::Expr(call)` có kiểu kết quả ≠ `()` thuộc tập **phương thức/hàm thuần hoàn toàn `must_use`** (như method copy-on-write trên `str`/`list`/`map`/`set`/`bytes`/`Option`/`Result`, hoặc giá trị kiểu `Result[T, E]`/`T?` bị bỏ rơi mà không gán `let _ = ...`). |
| `VS0418` | `Warning` | `biểu thức mẫu của \`if let\` luôn khớp (irrefutable)` | `if let PAT = expr` (hoặc `while let PAT = expr`) mà pattern luôn khớp mọi giá trị của kiểu biểu thức (vd `if let v = x`, `if let (a, b) = pair`, `if let {x, y} = rec`), nên dùng `let PAT = expr` thay vì `if let`. |

### Ràng buộc an toàn & không cảnh báo oan

1. Cả `VS0417` và `VS0418` mang mức **`Severity::Warning`** (in cảnh báo rõ, **không** chặn biên dịch thành lỗi trừ cờ cảnh báo nghiêm ngặt, exit code mặc định giữ nguyên hợp đồng hiện hành để không phá mã cũ).
2. **`VS0417` chỉ áp cho tập whitelist rõ ràng** (hàm/method không có side-effect quan sát được và kiểu `Result`/`Option` bị đánh rơi ở cấp câu lệnh); **KHÔNG** cảnh báo hàm IO/DB/network/print/log/test/spawn/gọi closure tuỳ ý, và chấp nhận tường minh `let _ = expr` để tắt cảnh báo.
3. Trong thân `test fn`: cẩn trọng không cảnh báo oan các biểu thức kiểm thử ngắn; miễn `assert` / biểu thức cuối block trả giá trị.
4. Kiểm lại toàn bộ `web/server/`, `test/doc-examples/`, `web/content/examples/` để xử lý sạch nếu có warning phát sinh ngoài ý muốn.

---

## 2. Hoàn thiện Đa ngữ 5 ngôn ngữ (`vi` / `en` / `ja` / `zh` / `ko`)

1. **`explain` & `long_help`**: bổ sung đầy đủ mô tả + ví dụ/cách sửa cho `VS0417` và `VS0418` trên cả 5 ngôn ngữ; hoàn tất dịch bản địa cho **`zh`** và **`ko`** toàn bộ bảng `long_help` (không còn rơi ngược về tiếng Anh cho `zh`/`ko` theo nợ `VD-864`).
2. **Phủ `MsgId` 100% (`VS01xx..VS07xx`)**: mở rộng `vis_diag::MsgId` và `Trap::dich` / emitter từ vựng–cú pháp–tên–kiểu–runtime–cmd–module để `--lang en|ja|zh|ko` xuất thông điệp bản địa đầy đủ thay vì rơi chuỗi tiếng Việt gốc. Giữ bất biến: **`Lang::Vi` phải giữ nguyên từng byte thông điệp hiện hành**.

---

## 3. Ủy quyền Freeze `API-CODES.txt` (`VD-129` / `R10`)

- Sau khi `[ST-870]` vượt qua mọi cổng test, Agent 0 **ủy quyền trước** cho Agent 2 tạo commit `[ST-00]` tách riêng ngay tiếp sau:
  1. Chạy `VIS_FREEZE_REGEN=1` tái sinh `agent/API-CODES.txt` (`57 → 59`: thêm `VS0417`, `VS0418`).
  2. Cập nhật bảng `docs/SPEC.md` §7.2 (và ghi chú `VS0418` ở §12 nếu cần) khớp luật `R10`.
  3. Cập nhật hằng `API-CODES = 59` ở `ACTIVE.md`/`STATE.md`/`ROADMAP.md`/`COMPATIBILITY.md` theo đúng kiểm của `bin/vis-state-check` và `./vis-dev rules`.

---

## 4. Test đỏ-trước bắt buộc

1. Bỏ qua kết quả `xs.map(...)` hoặc `str.trim(s)` hoặc `Result` làm statement đơn độc ⇒ sinh Warning `VS0417`, exit 0 (có thể tắt bằng `let _ = ...`); hàm IO `print(...)`/`fs.write(...)` hoặc `let y = xs.map(...)` ⇒ 0 warning.
2. `if let v = 5:` ⇒ sinh Warning `VS0418`, exit 0; `if let Some(v) = opt:` ⇒ 0 warning.
3. Unit test `vis-diag`: `all_codes().count() == 59`, mọi `Code` có đủ 5 ngôn ngữ không rỗng; `long_help(code, Zh|Ko)` có nội dung bản địa tách biệt (không trùng fallback `En`); mọi `Trap`/`MsgId` cốt lõi render đúng 5 ngôn ngữ và `Lang::Vi` giữ byte cũ.
