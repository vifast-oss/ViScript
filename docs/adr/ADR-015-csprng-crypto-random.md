<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-015 — CSPRNG trong `std.crypto` (`random_bytes`, `random_token`, `uuid_v4`)

## Tóm tắt

Văn bản này ghi nhận quyết định bổ sung ba hàm sinh dữ liệu ngẫu nhiên an toàn về mật mã vào mô-đun `std.crypto` của ViScript: `crypto.random_bytes`, `crypto.random_token` và `crypto.uuid_v4`. Các hàm này sử dụng nguồn ngẫu nhiên mật mã của hệ điều hành (CSPRNG) thay vì bộ sinh giả ngẫu nhiên tất định của `std.rand`. Quyết định được Agent 0 phê duyệt theo phương án PA-A thông qua `VD-765` (2026-12-13); về sau, phạm vi nền tảng Windows được bổ sung bởi `ST-873`/`VD-897`/`ADR-027`, trong khi WASI vẫn giữ trạng thái không hỗ trợ.

| Trường | Giá trị |
|---|---|
| **Mã quyết định** | ADR-015 |
| **Trạng thái phê duyệt** | `ACCEPTED` — Agent 0 duyệt PA-A qua `VD-765` (2026-12-13) |
| **Căn cứ** | `VD-764` §Pha B; ràng buộc đóng băng API `VD-129`; luật 0 `unsafe`, 1 phụ thuộc ngoài `regex-lite` (`VD-521`) |
| **Phạm vi SemVer** | Bổ sung tương thích ngược (additive): `API-STD` `401 → 404` dòng; số mô-đun giữ nguyên **27** (`std.crypto` đã tồn tại); không đổi `VBC1`, `Value`, `API-CODES`, `PHIEN_BAN`; không thêm phụ thuộc Cargo mới nếu chọn PA-A |

## Bối cảnh

Mô-đun `std.rand` trong ViScript là bộ sinh giả ngẫu nhiên tất định (PRNG), có khả năng đặt hạt giống (seed) và được thiết kế cho kiểm thử hoặc mục đích giáo trình. Do đó, `std.rand` không phù hợp cho các tình huống đòi hỏi bí mật mật mã.

Trước quyết định này, người dùng cần tạo khóa, mã thông báo (token), UUID v4 hoặc muối (salt) cho băm mật khẩu nhưng không có API chuẩn trong ngôn ngữ. Các cách thay thế khả dĩ là gọi tiến trình ngoài (ví dụ `proc.run("openssl", ...)`) hoặc tự cài đặt. Cả hai cách đều có nguy cơ sai sót về bảo mật và không đảm bảo tính khả chuyển giữa các nền tảng.

Vấn đề đặt ra là cần một giao diện chuẩn, khả chuyển và có ngữ nghĩa lỗi rõ ràng cho thao tác sinh ngẫu nhiên mật mã, đồng thời không phá vỡ các ràng buộc hiện hành của dự án (đóng băng API, không `unsafe`, hạn chế phụ thuộc).

## Quyết định

### 1. Bổ sung ba hàm vào `std.crypto`

Ba hàm sau được đưa vào `std.crypto` với hợp đồng kiểu dữ liệu và miền giá trị xác định:

| `StdId` | Tên và chữ ký (`API-STD.txt`) | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `CryptoRandomBytes` | `crypto.random_bytes(int) -> Result[bytes, Error]` | Đọc đúng `n` byte từ nguồn CSPRNG của hệ điều hành; điều kiện hợp lệ `0 < n <= 65536`; `n` ngoài miền trả về `Err(Error)` (lỗi dữ liệu, không trap); lỗi nguồn ngẫu nhiên trả về `Err`. |
| `CryptoRandomToken` | `crypto.random_token(int) -> Result[str, Error]` | Lấy `n` byte CSPRNG rồi mã hóa bằng **base64url không padding** (RFC 4648 §5): bảng chữ cái `A-Z a-z 0-9 - _`; độ dài chuỗi đầu ra là `ceil(4n/3)`; miền `n` áp dụng như `random_bytes`. |
| `CryptoUuidV4` | `crypto.uuid_v4() -> Result[str, Error]` | Lấy 16 byte CSPRNG, thiết lập `version=4` (nibble 13) và `variant=10xx` (2 bit đầu byte 8) theo RFC 4122, sau đó biểu diễn ở dạng chữ thường `8-4-4-12`; lỗi nguồn ngẫu nhiên trả về `Err`. |

### 2. Ngữ nghĩa lỗi

Cả ba hàm đều trả về `Result`. Lựa chọn này phản ánh thực tế rằng nguồn CSPRNG có thể không khả dụng hoặc gặp lỗi (ví dụ: bộ mô tả tệp bị đóng, nền tảng không hỗ trợ). Việc im lặng trả về giá trị rỗng hoặc giá trị bằng 0 được xem là không chấp nhận được về mặt bảo mật. Giá trị `Err` được coi là dữ liệu lỗi ở mức chương trình, không phải trap; chương trình gọi có quyền quyết định dừng thực thi hoặc áp dụng chiến lược thay thế.

### 3. Nguồn ngẫu nhiên theo nền tảng (phương án được chọn: PA-A)

| Nền tảng | Nguồn | Hành vi |
|---|---|---|
| Linux | `/dev/urandom` thông qua `std::fs::File` + `read_exact` | Đọc đúng `n` byte; lỗi nguồn trả về `Err` |
| macOS | `/dev/urandom` | Hành vi như Linux |
| Windows | Theo quyết định ban đầu (PA-A): không có tương đương thuần `std` | Ban đầu trả `VS0604` (trap "không hỗ trợ trên nền này"); **cập nhật sau phê duyệt**: `ST-873`/`VD-897`/`ADR-027` bổ sung hỗ trợ bằng `ring::rand::SystemRandom` (feature `windows-csprng`) |
| WASI (`wasm32-wasip1`) | Không có `/dev/urandom` qua `std::fs` | Trả `VS0604` (không hỗ trợ trên nền tảng) |

Chi tiết triển khai của PA-A trên nền Unix: mở `/dev/urandom` ở mỗi lần gọi (không lưu bộ nhớ đệm toàn cục nhằm tránh `static mut`/`unsafe`); `read_exact` xử lý tín hiệu ngắt (`Interrupted`) theo cơ chế lặp của thư viện chuẩn; tham số `n > 65536` bị chặn trước khi cấp phát để giảm nguy cơ cạn kiệt bộ nhớ. Cách tiếp cận này không dùng `unsafe` và không thêm phụ thuộc mới.

### 4. Phạm vi không bao gồm

Quyết định này không bổ sung hàm sinh số nguyên ngẫu nhiên đều trong khoảng `[a,b]`. Bài toán này đòi hỏi xử lý thiên lệch modulo (modulo bias), thường bằng kỹ thuật rejection sampling; nếu cần, sẽ được xem xét trong một ADR riêng.

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Phân tách trách nhiệm bảo mật**: `std.rand` phục vụ tính tất định và khả tái lập; `std.crypto.random_*` phục vụ nhu cầu bí mật mật mã. Việc tách hai đường API làm giảm nguy cơ dùng sai công cụ.
2. **An toàn theo mặc định về ngữ nghĩa lỗi**: trả về `Result` buộc bên gọi xử lý tình huống nguồn CSPRNG hỏng hoặc nền tảng không hỗ trợ, thay vì nhận dữ liệu kém entropy một cách âm thầm.
3. **Tính tối giản và tuân thủ ràng buộc dự án**: PA-A đáp ứng yêu cầu Unix (Linux/macOS) mà không thêm phụ thuộc Cargo và không dùng `unsafe`, phù hợp với luật hiện hành của dự án tại thời điểm phê duyệt.
4. **Tính khả kiểm chứng**: miền đầu vào, định dạng đầu ra (base64url, UUID v4 RFC 4122) và hành vi lỗi đều có thể kiểm thử bằng đặc tả rõ ràng.

### Phương án đã xem xét

- **PA-A (được khuyến nghị và được duyệt)**: dùng `/dev/urandom` cho Unix; Windows/WASI trả `VS0604` tại thời điểm quyết định. Ưu điểm: 0 phụ thuộc mới, 0 `unsafe`, triển khai gọn. Đánh đổi: tại thời điểm ban đầu, Windows chưa có CSPRNG (nhưng lỗi được báo rõ, không giả lập dữ liệu ngẫu nhiên).
- **PA-B**: thêm phụ thuộc `getrandom` (chỉ ở `vis-host-native`/`vis-runtime`) để hỗ trợ Windows. Đánh đổi: phá luật "1 phụ thuộc ngoài" tại thời điểm đó, cần ADR riêng, cập nhật `Cargo.lock`/WASI lock và rà soát giấy phép; chi phí ước lượng +1–2 ngày.
- **PA-C**: hoãn B2, chỉ giữ `std.rand` kèm cảnh báo tài liệu. Đánh đổi: không đáp ứng yêu cầu của `VD-764`.

### Ghi chú về diễn tiến sau quyết định

Mặc dù PA-A là phương án được duyệt ban đầu, hệ quả thực tế về nền tảng đã được cập nhật: Windows được bổ sung hỗ trợ CSPRNG thông qua `ring::rand::SystemRandom` (feature `windows-csprng`) theo `ST-873`/`VD-897`/`ADR-027`. WASI vẫn không được hỗ trợ và tiếp tục trả `VS0604`. Thông tin này là cập nhật trạng thái triển khai, không làm thay đổi bản chất quyết định ban đầu là tách CSPRNG khỏi `std.rand` và dùng hợp đồng `Result` cho các hàm mật mã.

## Hệ quả

### Tác động đến API và tính tương thích

- `agent/API-STD.txt`: tăng số dòng từ **401 → 404**; số mô-đun giữ nguyên **27** (`std.crypto` đã tồn tại).
- `API-CODES`: không thay đổi (không thêm mã lỗi mới; lỗi miền dữ liệu là `Error` dữ liệu, thiếu hỗ trợ nền tảng dùng `VS0604` sẵn có).
- Cổng đóng băng `api_dong_bang` (`crates/vis-conformance/tests/misc_api_it/api_dong_bang.rs`): chỉ Agent 0 chạy `VIS_FREEZE_REGEN=1 … api_dong_bang` sau khi duyệt ADR này.
- `stdid_tests.rs` và `stdlib_ty.rs` (khóa số lượng/chữ ký) cần được cập nhật trong cùng commit mã.

### Kế hoạch kiểm thử (theo tài liệu gốc)

1. **Tương đương interp ≡ VM**: chương trình gọi ba hàm, in độ dài/định dạng; cả hai engine cho cùng stdout.
2. **Miền giá trị `n`**: `0`, `-1`, `65537` trả về `Err` (không trap, không panic, không cấp phát lớn).
3. **Thuộc tính ngẫu nhiên và định dạng**: hai lần `random_bytes(16)` cho kết quả khác nhau (xác suất trùng 2^-128, được chấp nhận); `random_token(32)` đúng bộ ký tự và độ dài; `uuid_v4` khớp biểu thức chính quy `^[0-9a-f]{8}-…-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-…$`.
4. **Nền tảng thiếu hỗ trợ**: không có kiểm thử dispatch bằng nền giả lập; thay bằng kiểm thử theo `cfg(windows)`/`cfg(target_arch="wasm32")` trong CI tương ứng (ghi rõ "chưa đo" nếu không có máy).
5. **Tài liệu**: cập nhật `docs/xu-ly-rand-va-bam.md` (bổ sung mục CSPRNG và cảnh báo `rand.*`), cập nhật bảng `std.crypto` trong `docs/thu-vien-chuan.md`, và bổ sung ví dụ tại `web/server/static/content/examples/` nếu có.

### Rủi ro và biện pháp giảm thiểu

| Rủi ro | Biện pháp giảm thiểu |
|---|---|
| Người dùng nhầm `rand.*` là an toàn cho bí mật | Tài liệu nêu rõ cảnh báo; đặt `crypto.random_*` là đường duy nhất cho nhu cầu mật mã |
| `random_token` lệch chuẩn base64url | Kiểm thử vector RFC 4648 và kiểm tra bộ ký tự |
| Đọc `/dev/urandom` gây chi phí hiệu năng | Mỗi lần gọi thực hiện một `open`+`read`; token 32B có chi phí cỡ vài µs; không dùng cache để tránh `unsafe` |
| WASI/Windows (trạng thái ban đầu) trả trap thay vì `Err` | Tài liệu nêu rõ `VS0604` là trạng thái "không hỗ trợ nền tảng", không phải lỗi dữ liệu đầu vào |

### Công việc triển khai sau phê duyệt (theo kế hoạch gốc)

1. `[ST-723a]` registry + `Ty` (đã có `ResultBytesErr`) + dispatch `crypto.rs` + `stdid_tests` + 3 ca parity.
2. `[ST-723b]` tài liệu (`xu-ly-rand-va-bam`, `thu-vien-chuan`) + ví dụ; `doc-examples`.
3. `[ST-00]` API-STD regen (A0 chạy hoặc ủy quyền), cập nhật QUEUE/R, chạy gate + `vis-diff lech=0`.

## Trạng thái

**`ACCEPTED`**. Agent 0 đã duyệt phương án **PA-A** thông qua **`VD-765`** (2026-12-13). Quyết định đã được triển khai và `API-STD` đã được sinh lại kèm `VD-765`.

**Cập nhật trạng thái triển khai**: `ST-873`/`VD-897`/`ADR-027` bổ sung hỗ trợ Windows bằng `ring::rand::SystemRandom` (feature `windows-csprng`). WASI vẫn không được hỗ trợ và giữ hành vi `VS0604`.

## Tham chiếu

- ADR-015 (tài liệu này), `docs/adr/ADR-015-csprng-crypto-random.md`.
- `VD-764` §Pha B (nguồn yêu cầu chức năng).
- `VD-765` (phê duyệt PA-A, 2026-12-13).
- `VD-129` (đóng băng API).
- `VD-521` (ràng buộc phụ thuộc: chỉ `regex-lite` ngoài std/runtime hiện có tại thời điểm quyết định).
- `ST-723a`, `ST-723b` (hạng mục triển khai và tài liệu theo kế hoạch gốc).
- `ST-873`, `VD-897`, `ADR-027` (cập nhật hỗ trợ Windows CSPRNG).
- `docs/chan-doan-da-ngu.md` (được nêu trong căn cứ gốc; không liên quan trực tiếp đến nội dung kỹ thuật của ADR này).
- `agent/API-STD.txt`, `crates/vis-conformance/tests/misc_api_it/api_dong_bang.rs`, `stdid_tests.rs`, `stdlib_ty.rs`.
- RFC 4648 §5 (base64url), RFC 4122 (UUID version 4).
- `docs/xu-ly-rand-va-bam.md`, `docs/thu-vien-chuan.md`, `web/server/static/content/examples/` (tài liệu/ví dụ liên quan theo kế hoạch).