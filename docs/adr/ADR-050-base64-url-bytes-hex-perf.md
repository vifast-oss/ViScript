<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-050 — `base64.encode_url_bytes`/`decode_url_bytes` và tối ưu mã hoá `base64`/`hex` (v0.19.0)

- **Trạng thái:** chấp nhận (`VD-1062`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `ADR-049` (`http.get_resp_bytes*`), `ST-1486` (base64 decode bảng tra), `ST-1489`..`ST-1492`

## 1. Bối cảnh

`std/base64` đã có `encode_bytes(bytes) -> str` / `decode_bytes(str) -> Result[bytes, Error]` cho bảng chuẩn
có padding (`ST-975`), nhưng bảng URL-safe (RFC 4648 §5, `-_`, không padding) chỉ có biến thể
`encode_url(list[int])`/`decode_url(str) -> Result[list[int], Error]`. Chương trình dùng `bytes` (HTTP body,
token nhị phân, JWT-like payload) phải chuyển qua `list[int]`, tốn cấp phát và rườm rà. Đồng thời các hàm
mã hoá `base64.encode*` và `crypto.hex_encode`/`hex_decode` (`bytes.hex`/`bytes.from_hex`) còn dùng
`String::push`/match tuần tự trên đường nóng; `ST-1486` đã tăng tốc giải mã `base64` ~−76% nhưng phần mã
hoá/hex chưa tối ưu.

## 2. Quyết định

Thêm đúng **2 hàm** vào `std/base64` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `base64.encode_url_bytes(bytes) -> str` — bảng URL-safe `A-Za-z0-9-_`, **không padding**, giống hệt kết quả
  `base64.encode_url` trên cùng các byte (không thể lỗi vì `bytes` luôn là `0..=255`).
- `base64.decode_url_bytes(str) -> Result[bytes, Error]` — giải mã bảng URL-safe không padding, cùng quy tắc
  lỗi/bit đệm/thông điệp như `base64.decode_url` (chỉ khác kiểu trả `bytes` thay `list[int]`).

Tối ưu hiệu năng (không đổi API/chữ ký/semantics):

1. `base64.encode*`: dựng trực tiếp `Vec<u8>` với sức chứa chính xác rồi `String::from_utf8(...).expect(...)`
   (mọi byte đầu ra là ASCII in hoa/thường/số/`+`/`/`/`-`/`_`/`=`), xử lý khối 3 byte chính + phần dư 1/2
   byte; giữ nguyên byte đầu ra cho mọi input (kể cả rỗng, padding, URL-safe không padding).
2. `crypto.hex_lower` (`bytes.hex`, `crypto.hex_encode`, digest): ghi vào `Vec<u8>`/mảng rồi `from_utf8`
   thay `String::push` từng ký tự; nhánh 32-byte giữ nguyên.
3. `hex_parse` (`crypto.hex_decode`, `bytes.from_hex`): bảng tra 256 byte dựng const (0..=15 cho `0-9a-fA-F`,
   0xFF còn lại), giữ nguyên vị trí lỗi `(pos, "ký tự hex không hợp lệ")` và kiểm độ dài lẻ trước.
4. A/B benchmark release trước/sau bằng script ngoài repo (`/home/ps/vislogs/st1489/`), ghi số median 5 mẫu
   cho interp/VM; nếu không có lợi rõ ràng thì giữ bản cũ (không đổi để đổi).

## 3. Hệ quả

- `API-STD`: `601 → 603` hàm, vẫn **35 module**; `603 = 267 Result + 64 Option + 272 không kênh`
  (`decode_url_bytes` thêm 1 Result, `encode_url_bytes` thêm 1 hàm không kênh lỗi).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4,
  `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG + upgrade guide
  `docs/vi/nang-cap-0.18-len-0.19.md` cập nhật `603/35`.
- Test: unit `dispatch::base64` (URL-safe bytes roundtrip, khớp list[int], lỗi padding/ký tự), `dispatch::crypto`
  (hex A/B parity, lỗi vị trí giữ nguyên), E2E `stdlib_it` (`bytes` APIs), `stdid_tests`/`stdlib_ty`/`fmt_doc_v13`
  đếm 603; `host_parity` giữ 199 (không thêm hàm host).
