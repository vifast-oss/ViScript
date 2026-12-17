<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-025 — Cảnh báo `VS0417`/`VS0418` và hoàn thiện lớp thông điệp đa ngữ 5 ngôn ngữ (`MsgId` + `long_help`)

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — được chốt bởi `VD-892` (Agent 0, 2026-12-15); phạm vi thi công thuộc `ST-870` |
| **Căn cứ quyết định** | `KE-HOACH-PHAT-HANH-VA-TOI-UU.md` (mốc `ST-846` cũ); `docs/SPEC.md` §12 (`VS0418`); `VD-864` (khoản nợ `long_help` `zh`/`ko` và mức phủ `MsgId` 100%); `API-CODES.txt` |
| **Phạm vi tác động** | `API-CODES` tăng **57 → 59** (bổ sung `VS0417`, `VS0418`; cả hai ở mức **`warning`**); **0** thay đổi đối với `API-STD` (`420/27`), `VBC1 = 2`, `Value = 32B`; **0** `unsafe`; **0** phụ thuộc mới |

---

## 1. Tóm tắt

Văn bản này ghi nhận quyết định bổ sung hai mã cảnh báo tĩnh mới, `VS0417` và `VS0418`, vào sổ mã chẩn đoán của ViScript, đồng thời hoàn thiện lớp thông điệp đa ngữ cho 5 ngôn ngữ (`vi`, `en`, `ja`, `zh`, `ko`) trên cả hai trục: nội dung giải thích dài (`long_help`/`explain`) và định danh thông điệp (`MsgId`) dùng trong các đường phát chẩn đoán. Quyết định được thiết kế theo nguyên tắc bổ sung có kiểm soát: mở rộng năng lực cảnh báo và bản địa hóa mà không làm thay đổi hợp đồng API-STD, không làm thay đổi biểu diễn runtime, và không phá vỡ hành vi quan sát được của thông điệp tiếng Việt hiện hành.

## 2. Bối cảnh

Tại thời điểm ban hành quyết định, hệ thống chẩn đoán của ViScript đã có sổ mã `API-CODES` gồm 57 mục và cơ chế hiển thị thông điệp theo ngôn ngữ. Tuy nhiên, còn hai khoảng trống kỹ thuật cần được xử lý trong cùng một gói thay đổi có kiểm soát:

1. **Thiếu cảnh báo cho hai mẫu mã dễ gây lỗi ngữ nghĩa nhưng không vi phạm cú pháp/kiểu ở mức bắt buộc lỗi.** Cụ thể, (i) việc bỏ qua giá trị trả về của một lời gọi hoặc phương thức thuần (đặc biệt là các thao tác copy-on-write hoặc giá trị kiểu `Result[T, E]`/`T?` bị bỏ rơi ở cấp câu lệnh) có thể che giấu lỗi logic; và (ii) mẫu `if let`/`while let` với mẫu (pattern) luôn khớp (irrefutable) làm tăng độ phức tạp biểu đạt mà không mang lại nhánh phân loại thực sự. `docs/SPEC.md` §12 đã ghi nhận trường hợp `VS0418`.

2. **Nợ bản địa hóa theo `VD-864`.** Nội dung `long_help` cho `zh`/`ko` chưa được bản địa hóa đầy đủ (còn rơi về tiếng Anh ở một số vị trí), và mức phủ `MsgId` chưa đạt 100% trên dải `VS01xx..VS07xx`, khiến đường hiển thị `--lang en|ja|zh|ko` ở một số nhóm chẩn đoán (từ vựng, cú pháp, tên, kiểu, runtime, cmd, module) còn phụ thuộc chuỗi tiếng Việt gốc.

Các căn cứ nêu trên được phản ánh trong `KE-HOACH-PHAT-HANH-VA-TOI-UU.md` (mốc `ST-846` cũ), `VD-864`, `docs/SPEC.md` §12 và `API-CODES.txt`. Quyết định này gom hai nhóm công việc vào cùng một mốc thi công (`ST-870`) để bảo đảm sổ mã, nội dung giải thích và cơ chế định danh thông điệp được đồng bộ tại cùng một điểm phát hành.

## 3. Quyết định

### 3.1. Bổ sung hai mã cảnh báo vào `TYPE_CODES`

Mở rộng `TYPE_CODES` (`crates/vis-diag/src/books.rs`) đúng 2 mã ở cuối sổ `04xx`, không làm thay đổi chỉ số (index) của các mã hiện hữu:

| Mã | Mức (`Severity`) | Nghĩa ngắn (`API-CODES.txt`, ngữ cảnh `vi`) | Điều kiện phát sinh |
|---|---|---|---|
| `VS0417` | `Warning` | Bỏ qua giá trị trả về của lời gọi/phương thức thuần (`must_use`) | Câu lệnh biểu thức dạng `HStmt::Expr(call)` có kiểu kết quả khác `()` và thuộc tập phương thức/hàm thuần hoàn toàn `must_use` (ví dụ: phương thức copy-on-write trên `str`/`list`/`map`/`set`/`bytes`/`Option`/`Result`), hoặc giá trị kiểu `Result[T, E]`/`T?` bị bỏ rơi ở cấp câu lệnh mà không được gán bằng `let _ = ...`. |
| `VS0418` | `Warning` | Biểu thức mẫu của `if let` luôn khớp (irrefutable) | Cấu trúc `if let PAT = expr` (hoặc `while let PAT = expr`) trong đó mẫu `PAT` luôn khớp mọi giá trị của kiểu biểu thức (ví dụ: `if let v = x`, `if let (a, b) = pair`, `if let {x, y} = rec`), do đó nên dùng phép gán `let PAT = expr` thay thế. |

### 3.2. Ràng buộc an toàn phát cảnh báo và kiểm soát cảnh báo oan

1. Cả `VS0417` và `VS0418` đều mang mức **`Severity::Warning`**. Cảnh báo được in rõ ràng nhưng **không** chặn biên dịch thành lỗi, trừ khi có cờ nâng mức cảnh báo nghiêm ngặt. Mã thoát (exit code) mặc định giữ nguyên hợp đồng hiện hành nhằm không phá vỡ hành vi của các mã/bộ công cụ đã phụ thuộc vào mã thoát cũ.

2. **`VS0417` chỉ áp dụng cho tập whitelist được xác định rõ.** Phạm vi áp dụng giới hạn ở các hàm/phương thức không có tác dụng phụ quan sát được và các trường hợp bỏ rơi `Result`/`Option` ở cấp câu lệnh. Cảnh báo **không** được phát cho lời gọi IO/DB/network/`print`/`log`/`test`/`spawn`/lời gọi closure tùy ý. Cách viết tường minh `let _ = expr` được công nhận là cơ chế tắt cảnh báo cho trường hợp cố ý bỏ qua giá trị.

3. **Hạn chế cảnh báo oan trong ngữ cảnh kiểm thử.** Trong thân `test fn`, việc phát cảnh báo phải được cân nhắc để tránh cảnh báo oan đối với các biểu thức kiểm thử ngắn; các biểu thức `assert` và biểu thức cuối block trả giá trị được miễn áp dụng.

4. **Rà soát hồi quy trên cây mã nguồn dùng làm mẫu.** Cần kiểm tra toàn bộ `web/server/`, `test/doc-examples/`, `web/content/examples/` để xử lý sạch các cảnh báo phát sinh ngoài ý muốn (nếu có).

### 3.3. Hoàn thiện đa ngữ 5 ngôn ngữ (`vi` / `en` / `ja` / `zh` / `ko`)

1. **`explain` và `long_help`.** Bổ sung đầy đủ mô tả, ví dụ và hướng dẫn sửa cho `VS0417` và `VS0418` trên cả 5 ngôn ngữ. Đồng thời hoàn tất bản địa hóa cho **`zh`** và **`ko`** trên toàn bộ bảng `long_help`, bảo đảm không còn tình trạng rơi về bản tiếng Anh đối với `zh`/`ko` theo khoản nợ đã ghi nhận tại `VD-864`.

2. **Phủ `MsgId` 100% cho dải `VS01xx..VS07xx`.** Mở rộng `vis_diag::MsgId` và các đường ánh xạ/phát thông điệp (`Trap::dich` / emitter cho các nhóm từ vựng, cú pháp, tên, kiểu, runtime, cmd, module) để chế độ `--lang en|ja|zh|ko` xuất thông điệp bản địa đầy đủ, thay vì rơi về chuỗi tiếng Việt gốc. Bất biến bắt buộc: **`Lang::Vi` phải giữ nguyên từng byte của thông điệp hiện hành**.

### 3.4. Ủy quyền đóng băng `API-CODES.txt` theo `VD-129` / `R10`

Sau khi `[ST-870]` vượt qua mọi cổng kiểm thử, Agent 0 ủy quyền trước cho Agent 2 tạo một commit `[ST-00]` tách riêng, thực hiện ngay tiếp sau, với các nội dung sau:

1. Chạy `VIS_FREEZE_REGEN=1` để tái sinh `agent/API-CODES.txt` (`57 → 59`: bổ sung `VS0417`, `VS0418`).
2. Cập nhật bảng `docs/SPEC.md` §7.2 (và ghi chú `VS0418` ở §12 nếu cần) để đồng bộ với luật `R10`.
3. Cập nhật hằng số `API-CODES = 59` tại `ACTIVE.md`/`STATE.md`/`ROADMAP.md`/`COMPATIBILITY.md` theo đúng cơ chế kiểm tra của `bin/vis-state-check` và `./vis-dev rules`.

Việc tách commit `[ST-00]` nhằm giữ ranh giới giữa thay đổi mã chức năng (`ST-870`) và thay đổi đóng băng/tài liệu trạng thái, phù hợp quy trình hiện hành.

## 4. Lý do và phương án thay thế

### 4.1. Lý do lựa chọn

1. **Mức `Warning` thay vì `Error` cho cả hai mã.** `VS0417` và `VS0418` nhận diện các mẫu mã có rủi ro logic hoặc dư thừa biểu đạt, nhưng không phải vi phạm an toàn kiểu/cú pháp bắt buộc phải chặn biên dịch trong mọi ngữ cảnh. Mức cảnh báo cho phép công cụ và người dùng quan sát vấn đề sớm, đồng thời giữ tương thích vận hành (exit code mặc định không đổi) cho mã hiện có.

2. **Whitelist cho `VS0417` thay vì cảnh báo trên mọi biểu thức bị bỏ rơi.** Chỉ cảnh báo các trường hợp thuần, không tác dụng phụ quan sát được (hoặc bỏ rơi `Result`/`Option`) giúp giảm dương tính giả. Các lời gọi có tác dụng phụ (IO/DB/network/`print`/`log`/`test`/`spawn`/closure tùy ý) được loại trừ để tránh phá vỡ mẫu lập trình hợp lệ; cơ chế `let _ = expr` cung cấp lối thoát tường minh.

3. **Gom hoàn thiện `MsgId` và `long_help` vào cùng mốc với mã mới.** Việc bổ sung mã mới (`VS0417`, `VS0418`) đòi hỏi nội dung `explain`/`long_help` 5 ngôn ngữ ngay từ đầu; đồng thời khoản nợ `VD-864` (zh/ko và phủ `MsgId`) có cùng bề mặt hệ thống (`vis-diag`). Xử lý chung giúp tránh tạo thêm trạng thái nửa hoàn thiện (mã mới có đủ bản dịch nhưng mã cũ vẫn thiếu).

4. **Giữ nguyên byte thông điệp `Lang::Vi`.** Đây là bất biến tương thích cho người dùng và công cụ đang dựa trên chuỗi tiếng Việt hiện hành. Bản địa hóa mở rộng cho `en`/`ja`/`zh`/`ko` nhưng không làm thay đổi kết quả quan sát được của đường `Lang::Vi`.

5. **Tách commit đóng băng `[ST-00]`.** Tuân thủ `VD-129`/`R10` và quy trình phân tách thay đổi chức năng với thay đổi freeze/tài liệu trạng thái, giúp việc nghiệm thu và truy vết lịch sử rõ ràng.

### 4.2. Phương án thay thế đã cân nhắc

| Phương án | Đánh giá |
|---|---|
| Nâng `VS0417`/`VS0418` lên mức `Error` | Bị loại vì có nguy cơ phá biên dịch mã hợp lệ hiện có và làm thay đổi hành vi mặc định; mức `Warning` phù hợp hơn với bản chất rủi ro logic/biểu đạt dư thừa. |
| Cảnh báo `VS0417` cho mọi lời gọi có giá trị trả về bị bỏ rơi | Bị loại vì sinh dương tính giả cao đối với API có tác dụng phụ hợp lệ; whitelist + `let _ = expr` cân bằng hơn giữa độ an toàn và tính thực dụng. |
| Chỉ bổ sung `explain`/`long_help` cho `VS0417`/`VS0418`, để khoản nợ `zh`/`ko` và `MsgId` sang mốc khác | Bị loại vì tiếp tục duy trì trạng thái bản địa hóa không đồng nhất và bỏ lỡ cơ hội đóng nợ `VD-864` trên cùng bề mặt thay đổi. |
| Cho phép `Lang::Vi` thay đổi theo chuẩn hóa thông điệp mới | Bị loại vì vi phạm bất biến tương thích; quyết định yêu cầu giữ nguyên từng byte cho `Lang::Vi`. |

## 5. Hệ quả

### 5.1. Hệ quả về hợp đồng và bề mặt chẩn đoán

- `API-CODES` tăng từ **57** lên **59** với hai mã mới `VS0417`, `VS0418` (đều là `warning`).
- Không có thay đổi đối với `API-STD` (`420/27`), `VBC1` (`VERSION = 2`), `Value` (32B), và không phát sinh `unsafe` hay phụ thuộc mới.
- Chất lượng chẩn đoán tĩnh được tăng cường ở hai lớp: (i) phát hiện bỏ rơi giá trị thuần có rủi ro và (ii) phát hiện mẫu `if let`/`while let` irrefutable.

### 5.2. Hệ quả về bản địa hóa

- `explain`/`long_help` cho `VS0417` và `VS0418` có đủ 5 ngôn ngữ.
- Bảng `long_help` đạt trạng thái bản địa hóa đầy đủ cho `zh`/`ko`, chấm dứt tình trạng rơi về tiếng Anh theo nợ `VD-864`.
- `MsgId` được mở rộng để phủ 100% dải `VS01xx..VS07xx`, giúp đường hiển thị `--lang en|ja|zh|ko` nhất quán hơn trên các nhóm chẩn đoán từ vựng/cú pháp/tên/kiểu/runtime/cmd/module.
- `Lang::Vi` giữ nguyên từng byte thông điệp hiện hành, do đó không tạo thay đổi quan sát được đối với người dùng đang dùng tiếng Việt.

### 5.3. Hệ quả về quy trình phát hành và kiểm thử

- Khi `ST-870` đạt mọi cổng kiểm thử, cần thực hiện commit `[ST-00]` tách riêng để đóng băng `API-CODES.txt` và đồng bộ tài liệu/trạng thái theo `VD-129`/`R10`.
- Bộ kiểm thử đỏ-trước bắt buộc làm tiêu chí nghiệm thu tối thiểu:

| Nhóm | Điều kiện kiểm thử | Kỳ vọng |
|---|---|---|
| `VS0417` (phát cảnh báo) | Bỏ qua kết quả `xs.map(...)` hoặc `str.trim(s)` hoặc `Result` làm câu lệnh đơn độc | Phát `VS0417`, exit 0 |
| `VS0417` (tắt/cases an toàn) | Dùng `let _ = expr`; gọi `print(...)`/`fs.write(...)`; hoặc `let y = xs.map(...)` | 0 warning |
| `VS0418` (phát cảnh báo) | `if let v = 5:` | Phát `VS0418`, exit 0 |
| `VS0418` (không cảnh báo) | `if let Some(v) = opt:` | 0 warning |
| `vis-diag` (đồng bộ sổ mã/đa ngữ) | `all_codes().count() == 59`; mọi `Code` có đủ 5 ngôn ngữ không rỗng; `long_help(code, Zh|Ko)` có nội dung bản địa tách biệt (không trùng fallback `En`); mọi `Trap`/`MsgId` cốt lõi render đúng 5 ngôn ngữ; `Lang::Vi` giữ byte cũ | Đạt toàn bộ bất biến nêu trên |

- Cần rà soát `web/server/`, `test/doc-examples/`, `web/content/examples/` để bảo đảm không phát sinh cảnh báo ngoài ý muốn sau khi bật quy tắc.

## 6. Trạng thái

Quyết định này ở trạng thái **`ACCEPTED`**. Nội dung quyết định đã được chốt bởi `VD-892` (Agent 0, 2026-12-15). Phạm vi thi công được gán cho `ST-870`; việc đóng băng `API-CODES.txt` và đồng bộ tài liệu trạng thái liên quan chỉ được thực hiện sau khi `ST-870` vượt qua mọi cổng kiểm thử, thông qua commit `[ST-00]` tách riêng theo ủy quyền đã nêu.

## 7. Tham chiếu

- `KE-HOACH-PHAT-HANH-VA-TOI-UU.md` (mốc `ST-846` cũ)
- `docs/SPEC.md` §7.2, §12
- `VD-864` (nợ `long_help` `zh`/`ko` và phủ `MsgId` 100%)
- `VD-892` (chốt quyết định)
- `VD-129` / `R10` (quy trình đóng băng `API-CODES.txt`)
- `API-CODES.txt`
- `crates/vis-diag/src/books.rs` (`TYPE_CODES`)
- Cây mã/nguồn mẫu cần rà soát hồi quy: `web/server/`, `test/doc-examples/`, `web/content/examples/`
