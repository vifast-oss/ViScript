<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-038 — Luật kiểu, lỗi, `defer`, named args và công thái học API

- **Trạng thái**: `ACCEPTED` (2026-12-19, `v0.13.0`, `VD-1006`/`VD-1007`).

## Quyết định

1. **Luật kiểu lõi**: `never` phân kỳ rõ; `int` tràn theo ngữ nghĩa `checked` mặc định (trap `VS0507`, có hàm wrapping/saturating nếu cần); `float` không `Eq/Ord/Hash`, `NaN == NaN` false; trait coherence/orphan rule kiểm xuyên package; object safety cho `dyn Trait` (phương thức nhận `self`, không generic; async trait có type erasure rõ); closure capture + `Send` nhất quán với `ref/Future/spawn`.
2. **Named/default args**: một cú pháp duy nhất thống nhất hàm người dùng/method/hàm `std/<module>` (dùng `--tên` theo `SPEC §8.3` hiện hành hoặc chốt dứt khoát một dạng, không song song nhiều dạng); tên tham số là **hợp đồng API** (`API-STD`/`vis doc`); hạ thành lời gọi positional đầy đủ ở lower để không tăng VBC/VM/ABI; function type giữ chữ ký positional; method/`dyn` quy ước rõ; LSP signature/rename/inlay.
3. **`defer` & điều khiển**: `defer` lexical LIFO, không cho `return`/`break`/`continue` thoát khỏi thân; labeled `break/continue` + `break value` nếu ADR con thông qua; giữ `Result` là kênh lỗi chính, **không thêm exception**.
4. **`Error`**: một kiểu `Error` chuẩn `{message, source: Error?, span: Span?, kind, code}` (cập nhật `ST-1417`: `kind`/`code` mặc định `"error"`/`""`, giữ tương thích cú pháp 3 trường) + `.context(...)` (giữ `.source` và kế thừa `kind`/`code`) + `IntoError` cho `?`; `kind`/mã máy đọc được; trap chỉ cho bất biến.
5. **Derives & JSON**: `derives Ord/Hash/Default` (và trait chuẩn cần thiết) kiểm `float`/`fn`; `Json` attrs `rename/skip/default`/enum tag/strict/unknown fields/lỗi JSON path.
6. **API sạch & format**: quy ước tên `get`(Option)/`parse`(Result)/`to_`/`as_`; subject-first cho `|>`; xoá API trùng (`fs.read_bytes`/`read_raw`, `proc` map/`ProcOut`, HTTP variants...); format specifiers padding/precision/radix; `Decimal` quyết định vào stdlib hay non-goal rõ.

## Hệ quả & kiểm chứng

- Bảng breaking + migration thủ công (`docs/vi/nang-cap-0.12-len-0.13.md`); không `vis migrate`.
- Test âm/dương type/coherence/object-safety/named-args/Error/format/JSON; parity interp/VM/WASI; LSP/REPL/docs 5 ngữ.
