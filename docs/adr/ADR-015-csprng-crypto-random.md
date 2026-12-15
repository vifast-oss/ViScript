<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-015 — CSPRNG trong `std.crypto` (`random_bytes`, `random_token`, `uuid_v4`)

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — Agent 0 duyệt **PA-A** qua **`VD-765`** (2026-12-13); đã triển khai, `API-STD` sinh lại kèm `VD-765`. **Cập nhật**: `ST-873`/`VD-897`/`ADR-027` bổ sung Windows bằng `ring::rand::SystemRandom` (feature `windows-csprng`); WASI vẫn `VS0604` |
| **Căn cứ** | `VD-764` §Pha B (nêu đích danh 3 tên hàm), [`docs/chan-doan-da-ngu.md`](../chan-doan-da-ngu.md) không liên quan; API freeze `VD-129`; luật 0 `unsafe`, 1 dep ngoài `regex-lite` (`VD-521`) |
| **Phạm vi SemVer** | **Additive**: `API-STD` `401 → 404`, module giữ **27** (`std.crypto` đã có); **0** đổi `VBC1`, `Value`, `API-CODES`, `PHIEN_BAN`; **0** dep Cargo mới nếu chọn PA-A |

---

## 1. Vấn đề

`std.rand` là **PRNG tất định** (seed được, dùng cho test/giáo trình) — **không** dùng cho bí mật.
Người dùng cần: khoá/token ngẫu nhiên an toàn, UUID v4, muối (salt) cho băm mật khẩu. Hiện phải
gọi tiến trình ngoài (`proc.run("openssl", ...)`) hoặc tự viết — sai và không portable.

## 2. Hợp đồng đề xuất (3 hàm, `std.crypto`)

| `StdId` | Tên & chữ ký (`API-STD.txt`) | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `CryptoRandomBytes` | `crypto.random_bytes(int) -> Result[bytes, Error]` | Đọc đúng `n` byte từ nguồn CSPRNG của HĐH; `0 < n <= 65536`; `n` ngoài miền ⇒ `Err(Error)` **dữ liệu** (không trap); lỗi nguồn ⇒ `Err`. |
| `CryptoRandomToken` | `crypto.random_token(int) -> Result[str, Error]` | Lấy `n` byte CSPRNG rồi mã hoá **base64url không padding** (RFC 4648 §5): `A-Z a-z 0-9 - _`; độ dài chuỗi = `ceil(4n/3)`; cùng miền `n` như trên. |
| `CryptoUuidV4` | `crypto.uuid_v4() -> Result[str, Error]` | 16 byte CSPRNG → UUID v4 chuẩn RFC 4122: đặt `version=4` (nibble 13) và `variant=10xx` (2 bit đầu byte 8); in **chữ thường** dạng `8-4-4-4-12`. Lỗi nguồn ⇒ `Err`. |

**Vì sao `Result` cho cả 3**: nguồn CSPRNG có thể hỏng (fd đóng, WASI/Windows không hỗ trợ); im
lặng trả số 0/chuỗi rỗng là lỗi bảo mật. `Err` là **dữ liệu**, không phải trap — chương trình quyết
định dừng hay fallback.

**Không** thêm hàm "random int in range" ở ADR này: sinh số đều trong miền `[a,b]` cần loại modulo
bias; nếu cần, làm ở ADR sau với thuật toán rejection sampling.

## 3. Nguồn ngẫu nhiên theo nền

| Nền | Nguồn | Hành vi |
|---|---|---|
| Linux | `/dev/urandom` qua `std::fs::File` + `read_exact` | đọc đúng `n` byte; lỗi ⇒ `Err` |
| macOS | `/dev/urandom` | như Linux |
| Windows | **không có** tương đương thuần `std` | **`VS0604`** (trap "không hỗ trợ trên nền này") — PA-A; hoặc `getrandom` — PA-B |
| WASI (`wasm32-wasip1`) | không có `std::fs` `/dev/urandom` | **`VS0604`** (giống Windows) |

Chi tiết PA-A: mở `/dev/urandom` **mỗi lần gọi** (không cache toàn cục để tránh `static mut`/`unsafe`);
`read_exact` xử lý `Interrupted` bằng vòng lặp (thư viện chuẩn đã làm); `n > 65536` chặn trước khi
cấp phát để tránh bom bộ nhớ. **0 `unsafe`**, **0 dep**.

## 4. Vì sao không dùng `std.rand`

`rand.seeded` tất định; `rand.int/choice/shuffle` dùng PRNG phi mã hoá. Dùng cho token/khoá là lỗi
bảo mật. Tài liệu phải ghi rõ: **`rand.*` không dùng cho bí mật**. `crypto.random_*` là đường duy nhất.

## 5. Ảnh hưởng API freeze

- `agent/API-STD.txt`: **401 → 404** dòng; `MODULES` giữ **27** (`std.crypto` đã tồn tại).
- `API-CODES`: **không đổi** (không thêm mã; lỗi là `Error` dữ liệu, thiếu nền là `VS0604` sẵn có).
- `api_dong_bang` (`crates/vis-conformance/tests/misc_api_it/api_dong_bang.rs`) là cổng khoá:
  chỉ **Agent 0** chạy `VIS_FREEZE_REGEN=1 … api_dong_bang` sau khi duyệt ADR này.
- `stdid_tests.rs` + `stdlib_ty.rs` khoá số lượng/chữ ký: cập nhật cùng commit code.

## 6. Kế hoạch test (đỏ-trước)

1. **Parity interp ≡ VM**: chương trình gọi 3 hàm, in độ dài/định dạng; cả hai engine cùng stdout.
2. **Miền `n`**: `0`, `-1`, `65537` ⇒ `Err` (không trap, không panic, không cấp phát lớn).
3. **Tính ngẫu nhiên**: hai lần `random_bytes(16)` khác nhau (xác suất trùng 2^-128 — chấp nhận);
   `random_token(32)` đúng charset/length; `uuid_v4` khớp regex `^[0-9a-f]{8}-…-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-…$`.
4. **Nền thiếu hỗ trợ**: unit test gọi thẳng dispatch trên nền giả lập? Không có; thay bằng test
   `cfg(windows)`/`cfg(target_arch="wasm32")` chạy trong CI tương ứng (ghi rõ "chưa đo" nếu không có máy).
5. **Docs**: `docs/xu-ly-rand-va-bam.md` thêm mục CSPRNG + cảnh báo `rand.*`; `docs/thu-vien-chuan.md`
   bảng crypto; ví dụ `web/server/static/content/examples/` nếu có.

## 7. Phương án và khuyến nghị

- **PA-A (khuyến nghị)**: `/dev/urandom` cho Unix; Windows/WASI ⇒ `VS0604`. **0 dep**, **0 unsafe**,
  làm được trong 1 ngày; đánh đổi: người dùng Windows chưa có CSPRNG (báo lỗi rõ, không giả).
- **PA-B**: thêm dep `getrandom` (chỉ ở `vis-host-native`/`vis-runtime`) để có Windows; phá luật
  "1 dep ngoài" ⇒ cần ADR riêng + `Cargo.lock`/WASI lock + audit license. Ước lượng +1–2 ngày.
- **PA-C**: hoãn B2, giữ `rand.*` + cảnh báo. Không đáp ứng `VD-764`.

**Đề xuất**: duyệt **PA-A** cho `v0.5.0`; PA-B để sóng sau nếu có nhu cầu Windows thật.

## 8. Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Người dùng tưởng `rand.*` an toàn | tài liệu + `vis explain` không cần; ghi cảnh báo ngay mục crypto |
| `random_token` lệch chuẩn base64url | test vector RFC 4648 + kiểm charset |
| Đọc `/dev/urandom` chậm | mỗi lần gọi 1 `open`+`read`; token 32B ~ vài µs; không cache để tránh `unsafe` |
| WASI/Windows trả trap thay vì `Err` | ghi rõ trong tài liệu: `VS0604` là **không hỗ trợ nền**, không phải lỗi dữ liệu |

## 9. Việc Agent 2 làm ngay sau khi A0 duyệt

1. `[ST-723a]` registry + `Ty` (đã có `ResultBytesErr`) + dispatch `crypto.rs` + `stdid_tests` + 3 ca parity.
2. `[ST-723b]` tài liệu (xu-ly-rand-va-bam, thu-vien-chuan) + ví dụ; `doc-examples`.
3. `[ST-00]` API-STD regen (A0 chạy hoặc uỷ quyền), QUEUE/R, gate + `vis-diff lech=0`.
