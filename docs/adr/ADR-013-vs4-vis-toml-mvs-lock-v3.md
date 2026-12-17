<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-013 — Hệ sinh thái gói thế hệ 2: `vis.toml`, MVS, `LOCK_PHIEN_BAN = 3`, SemVer chặt và chuỗi tin cậy mạng

> **Tài liệu dẫn chiếu đã gộp/gỡ**: xem [`agent/DOC-QUY-CHIEU.md`](../../agent/DOC-QUY-CHIEU.md).

## Tóm tắt

Bản ghi quyết định kiến trúc (ADR) này xác lập định hướng thiết kế cho hệ sinh thái gói thế hệ 2 của ViScript, tương ứng đích phát hành `v2.0.0` (VS4) trên nhánh cách ly `track/v2.0`. Quyết định trọng tâm bao gồm: (i) đưa vào tệp khai báo dự án `vis.toml` với bộ phân tích cú pháp TOML tối giản tự chứa; (ii) áp dụng quy ước SemVer chặt, loại bỏ cơ chế "điền 0" cho thành phần phiên bản thiếu; (iii) chuyển sang bộ giải phụ thuộc MVS (Minimal Version Selection) và nâng định dạng khóa lên `LOCK_PHIEN_BAN = 3`; (iv) thiết lập chuỗi tin cậy mạng theo nguyên tắc từ chối mặc định (fail-closed) đối với nguồn HTTPS, bao gồm kiểm chứng chữ ký Ed25519 và đối chiếu cơ sở dữ liệu checksum. Quyết định này đồng thời khép các mục nợ `#115` và `#118` (pha 2), trong khi bảo toàn khả năng di trú tự động từ `vis.lock` phiên bản 2.

## Bối cảnh

### 1. Hiện trạng mã nguồn tại `v1.4.1`

Khảo sát mã nguồn hiện hành cho thấy bốn nhóm vấn đề liên quan trực tiếp đến mục tiêu hệ sinh thái gói `v2.0.0`:

1. **Định dạng khóa gói (`vis.lock`)**: hằng `LOCK_PHIEN_BAN` hiện có giá trị `2` ([`crates/vis-loader/src/lock_meta.rs:121`](../../crates/vis-loader/src/lock_meta.rs)). Khóa gói được lưu dưới dạng JSON phẳng với `packages[]` (đã có `deps` từ `v1.1.0`, `#119`) và `roots` ([`crates/vis-pkg/src/pkg/khoa.rs`](../../crates/vis-pkg/src/pkg/lenh.rs)). Hệ thống chưa có tệp manifest dự án chuẩn `vis.toml`; việc quản lý phụ thuộc hiện dựa vào lệnh `vis pkg add`, thao tác ghi trực tiếp vào `vis.lock`.

2. **Quy ước SemVer lỏng (`#115`)**: hàm `tac_so()` trong [`crates/vis-loader/src/semver.rs:12-14,56-89`](../../crates/vis-loader/src/semver.rs) chấp nhận chuỗi phiên bản/ràng buộc thiếu thành phần (ví dụ `1`, `1.2`) và tự điền `0` cho thành phần vắng mặt. Các đường đọc/ghi liên quan cũng chấp nhận phiên bản thiếu thành phần (ví dụ `"1.0" → [1, 0]`) tại [`crates/vis-pkg/src/pkg/khoa.rs:118-120`](../../crates/vis-pkg/src/pkg/lenh.rs) và [`crates/vis-pkg/src/pkg/manifest.rs:168-177`](../../crates/vis-pkg/src/pkg/vis_toml.rs). Cơ chế này tạo độ mơ hồ ngữ nghĩa và làm suy yếu tính tái lập.

3. **Chuỗi tin cậy gói (`#118`)**: pha 1 cục bộ đã hoàn tất ở `v1.2.0` (`ADR-006`) với các cơ chế `"yanked": bool`, `vis pkg tree [--json]`, `vis pkg verify`. Mô-đun [`crates/vis-pkg/src/pkg_sig.rs`](../../crates/vis-pkg/src/pkg_sig.rs) đã có khả năng xác thực Ed25519 cục bộ; tuy nhiên, cơ chế này chưa được đặt làm bắt buộc mặc định cho nguồn mạng và chưa có sổ băm độc lập (checksum DB).

4. **Yêu cầu của đích phát hành `v2.0.0`**: bản phát hành VS4 cho phép tái cấu trúc định dạng khóa và quy ước phiên bản, nhưng đòi hỏi các bất biến an toàn được bảo toàn và phải có đường di trú có kiểm soát từ nhánh `1.x`.

### 2. Vấn đề cần giải quyết

- Thiếu một manifest dự án khai báo phụ thuộc và siêu dữ liệu một cách tường minh, có thể kiểm chứng.
- Quy ước phiên bản lỏng gây nguy cơ diễn giải khác nhau giữa công cụ và giữa các thời điểm thực thi.
- Bộ giải phụ thuộc chưa được chuẩn hóa theo một thuật toán tất định với tính chất tái lập rõ ràng.
- Chuỗi tin cậy cho nguồn mạng chưa đạt mức fail-closed đầy đủ (chữ ký và checksum chưa là điều kiện bắt buộc thống nhất trên đường mạng).

## Quyết định

### 2.1. Tệp khai báo dự án `vis.toml` (tự chứa, không thêm phụ thuộc)

Hệ thống áp dụng tệp `vis.toml` tại gốc dự án (cạnh `vis.lock`) làm manifest khai báo chuẩn. Lược đồ tối giản được quy định như sau:

```toml
[package]
name = "my-app"
version = "0.1.0"
edition = "2026"
vis = ">=2.0.0"

[dependencies]
"vifast.org/vis/json" = "^1.2.0"
"vifast.org/vis/csv" = { version = "=1.0.3", source = "https://pkg.vifast.org" }

[caps]
# Khai báo quyền dự án mong đợi (tuỳ chọn, hỗ trợ kiểm tĩnh/tài liệu hoá)
dir = ["./data:read"]
net = ["api.example.com:443"]
```

Các quy định kỹ thuật kèm theo:

- **Bộ phân tích TOML tối giản tự chứa** được triển khai trong `crates/vis-pkg/src/pkg/toml.rs`, không thêm crate bên thứ ba mới và không sử dụng `unsafe`. Phạm vi cú pháp hỗ trợ gồm: `[table]`, chuỗi có trích dẫn (bao gồm khóa chứa `/` và `.` như `"vifast.org/vis/json"`), inline table `{ k = "v", ... }`, mảng chuỗi `["a", "b"]`, chú thích `#`. Lỗi cú pháp phải được báo cáo với thông tin dòng/cột rõ ràng (mã `VS0709` hoặc `VS0701` khi cú pháp sai).
- **Quy tắc tìm kiếm `vis.toml`** tuân theo cùng biên an toàn của `#31`: đi ngược tối đa 8 bậc thư mục cha, dừng tại `.git`/`$HOME`/gốc hệ thống tệp, và cấm symlink thoát biên.

### 2.2. SemVer chặt — loại bỏ cơ chế "điền 0" (`#115`)

Trong `crates/vis-loader/src/semver.rs` và các đường đọc/ghi liên quan:

- Kiểu `Version` tiếp tục biểu diễn đúng 3 thành phần `MAJOR.MINOR.PATCH`; đồng thời bổ sung hỗ trợ prerelease có kiểm soát (`-alpha.N`/`-rc.N`) nhằm phục vụ hệ sinh thái `2.0.0-alpha.1`.
- **Loại bỏ quy ước "điền 0" trên đường mặc định `v2.0`**: mọi chuỗi phiên bản và ràng buộc (`^1.2.0`, `~1.2.0`, `=1.2.0`, `>=1.2.0`) trong `vis.toml` và `vis.lock` v3 **bắt buộc ghi đủ 3 thành phần `MAJOR.MINOR.PATCH`**. Các dạng thiếu thành phần như `"1"`, `"1.2"`, `"^1.2"` bị từ chối với lỗi `LoiSemver` rõ ràng, kèm gợi ý viết đủ (ví dụ `"^1.2.0"`).
- Đường đọc `vis.lock` v3 không phụ thuộc vào hàm chuẩn hóa lỏng `so_phien_ban()`. Chỉ giữ bộ chuyển đổi một chiều trong `vis pkg migrate` khi nâng cấp lock v2 cũ (`"1.0" → "1.0.0"`), có ghi log minh bạch.

### 2.3. Bộ giải phụ thuộc MVS và `LOCK_PHIEN_BAN = 3`

- **Thuật toán Minimal Version Selection (MVS)** (theo triết lý Go Modules, ưu tiên tính đơn giản và tính tất định): với mỗi gói được yêu cầu bởi tập ràng buộc `{r_1, ..., r_k}`, bộ giải chọn **phiên bản nhỏ nhất không bị `yanked`** thỏa đồng thời tất cả ràng buộc (và lớn hơn hoặc bằng mọi chặn dưới `^`/`~`/`>=`/`=`).
  - Trường hợp xung đột không thỏa mãn (ví dụ `=1.0.0` và `>=2.0.0`) phải báo lỗi `VS0704`, nêu rõ hai nhánh gây xung đột.
  - Tính chất mục tiêu: **tái lập 100% không phụ thuộc thời điểm chạy**, xây dựng đồ thị phụ thuộc tối giản, không tự động nâng lên phiên bản mới nhất khi phiên bản cũ đã thỏa ràng buộc.

- **Định dạng `vis.lock` v3 (`LOCK_PHIEN_BAN = 3`)**:
  - Bổ sung trường cấp đỉnh `"manifest_hash": "<sha256 của vis.toml>"` (phục vụ phát hiện `vis.toml` đã thay đổi nhưng chưa `vis pkg lock`/`install`) và `"checksum_db": "<url|offline>"`.
  - Mỗi mục trong `packages[]` được chuẩn hóa đủ các trường: `name`, `version` (chặt `X.Y.Z`), `version_req` (chặt), `source` (registry URL / `local`), `sha256`, `sig` (chữ ký Ed25519 `visup-sig1` hoặc `null` nếu chế độ `--allow-unsigned-local`), `files[]`, `deps{}`.

- **Tương thích di trú `v2 → v3`**:
  - Khi đọc `vis.lock` v2 bằng `vis run`/`vis pkg install` trên `v2.0`, hệ thống báo lỗi thân thiện và hướng dẫn chạy **`vis pkg migrate`**.
  - `vis pkg migrate` đọc `vis.lock` v2, sinh `vis.toml` (nếu chưa có) và nâng cấp `vis.lock` lên `LOCK_PHIEN_BAN = 3`, bảo toàn nguyên vẹn mọi phiên bản đã ghim và giá trị SHA-256; nếu có dạng phiên bản lỏng, chuẩn hóa `"1.0" → "1.0.0"` với log minh bạch.

### 2.4. Chuỗi tin cậy mạng và checksum DB (`#118` pha 2)

Đối với nguồn mạng (`https://`), hệ thống áp dụng chính sách **fail-closed**:

1. **Vận chuyển**: tải gói qua TLS sử dụng `rustls` + `webpki-roots`; cấm hạ cấp `https → http`.
2. **Xác thực chữ ký**: xác thực chữ ký Ed25519 (`vis-pkg::pkg_sig`) với tập khóa tin cậy trong `vis.toml` / `VIS_PKG_KEYS`.
3. **Đối chiếu checksum**: đối chiếu bản ghi trong sổ băm cục bộ hoặc từ xa (`sum.vifast.org` hoặc mirror chỉ định qua `VIS_SUMDB_URL`; hỗ trợ chế độ ngoại tuyến `--offline` / `VIS_SUMDB=off` cho môi trường air-gapped).

Bất kỳ sai lệch chữ ký hoặc checksum nào đều dẫn đến từ chối ngay (`VS0708`) và không giải nén gói vào `.vis/store`.

## Lý do và phương án thay thế

### 1. Lựa chọn `vis.toml` với parser tự chứa thay vì phụ thuộc parser TOML bên thứ ba

- **Lý do**: manifest dự án cần định dạng dễ đọc, dễ kiểm chứng và phù hợp với các bất biến của dự án (`#![forbid(unsafe_code)]`, 0 phụ thuộc Cargo bên thứ ba mới). Bộ phân tích cú pháp tối giản tự chứa cho phép kiểm soát bề mặt cú pháp, chất lượng thông điệp lỗi (dòng/cột) và giảm rủi ro chuỗi cung ứng.
- **Phương án thay thế được cân nhắc**:
  - *Sử dụng crate TOML bên thứ ba*: thuận lợi về độ bao phủ cú pháp, nhưng mâu thuẫn với ràng buộc "0 phụ thuộc Cargo bên thứ ba mới" và làm tăng bề mặt phụ thuộc.
  - *Tiếp tục mô hình chỉ có `vis.lock` + `vis pkg add`*: đơn giản trong ngắn hạn, nhưng không cung cấp manifest khai báo tường minh cho dự án, gây hạn chế cho việc quản lý ý định phụ thuộc và siêu dữ liệu (như `vis`, `caps`).

### 2. Loại bỏ "điền 0" và yêu cầu SemVer đủ 3 thành phần

- **Lý do**: cơ chế điền 0 tự động làm mơ hồ ý định phiên bản (`1.2` có thể được hiểu khác nhau theo ngữ cảnh), từ đó làm giảm tính rõ ràng của khóa phụ thuộc và khả năng tái lập. Việc chuẩn hóa chặt `MAJOR.MINOR.PATCH` (có prerelease có kiểm soát) tạo ngữ nghĩa nhất quán cho cả manifest và lock v3.
- **Phương án thay thế được cân nhắc**:
  - *Duy trì tương thích lỏng vô thời hạn*: giảm ma sát di trú ban đầu, nhưng tiếp tục tích lũy nợ ngữ nghĩa (`#115`) và làm phức tạp các đường phân tích về sau.
  - *Chỉ cảnh báo nhưng vẫn chấp nhận đầu vào thiếu thành phần*: mềm dẻo hơn, song không bảo đảm tính tất định và không loại trừ dữ liệu đầu vào mơ hồ.

### 3. Lựa chọn MVS thay vì bộ giải kiểu SAT hoặc "newest compatible"

- **Lý do**: MVS có tính tất định cao, thuật toán đơn giản, dễ lý giải và dễ kiểm chứng; kết quả không phụ thuộc thời điểm chạy khi tập phiên bản đầu vào không đổi. Đặc tính này phù hợp với mục tiêu "tái lập 100%" và đồ thị phụ thuộc tối giản.
- **Phương án thay thế được cân nhắc**:
  - *SAT solver hoặc bộ giải tối ưu phức tạp*: biểu đạt được không gian ràng buộc rộng hơn, nhưng làm tăng độ phức tạp triển khai/kiểm thử và khó giải thích kết quả.
  - *Chọn phiên bản mới nhất tương thích*: có thể tự động nhận bản vá mới hơn, nhưng làm giảm khả năng tái lập và có thể gây thay đổi hành vi ngoài dự kiến khi phát sinh bản phát hành mới.

### 4. Áp dụng chính sách fail-closed cho nguồn mạng

- **Lý do**: nguồn mạng là bề mặt rủi ro chuỗi cung ứng; TLS đúng cấu hình, chữ ký và checksum là các điều kiện tối thiểu để xác lập niềm tin vào nội dung gói. Cơ chế fail-closed giảm xác suất chấp nhận gói bị sửa đổi hoặc bị giả mạo.
- **Phương án thay thế được cân nhắc**:
  - *Chỉ xác thực SHA-256 như cơ chế trước đó*: phát hiện biến đổi nội dung trong phạm vi bản ghi đã biết, nhưng không cung cấp bảo đảm về nguồn gốc/tác giả tương đương chữ ký.
  - *Đặt chữ ký ở chế độ tùy chọn theo mặc định*: giảm ma sát vận hành, nhưng làm suy yếu tư thế an ninh mặc định và tạo trạng thái cấu hình không đồng nhất.

## Hệ quả

### Tác động tích cực

- Thiết lập manifest dự án (`vis.toml`) có cấu trúc rõ ràng, hỗ trợ khai báo phụ thuộc, ràng buộc công cụ (`vis`) và quyền dự kiến (`caps`).
- Nâng cao tính tất định và khả năng tái lập của hệ phụ thuộc nhờ SemVer chặt và MVS.
- Củng cố tư thế an ninh chuỗi cung ứng với kiểm soát TLS, chữ ký Ed25519 và đối chiếu checksum DB theo cơ chế fail-closed.
- Cung cấp đường di trú có kiểm soát từ `vis.lock` v2 sang v3, qua đó hạn chế gián đoạn cho người dùng `1.x`.

### Tác động và chi phí

- Người dùng phải cập nhật cách khai báo phiên bản sang dạng đủ 3 thành phần (`X.Y.Z`) trong `vis.toml` và các quy trình liên quan.
- Dự án cần triển khai và bảo trì parser TOML tối giản nội bộ; phạm vi cú pháp phải được kiểm soát chặt để tránh mở rộng không chủ đích.
- Đường đọc lock v2 trên `v2.0` sẽ yêu cầu thao tác di trú (`vis pkg migrate`), tạo thêm một bước chuyển đổi có chủ đích.
- Việc bắt buộc chữ ký/checksum cho nguồn mạng đòi hỏi quy trình quản lý khóa tin cậy và nguồn checksum DB (bao gồm kịch bản offline/air-gapped).

### Rủi ro và biện pháp giảm thiểu

- **Rủi ro di trú dữ liệu khóa**: giảm thiểu bằng lệnh `vis pkg migrate` bảo toàn phiên bản đã ghim và SHA-256, đồng thời chuẩn hóa phiên bản lỏng theo cơ chế một chiều có log minh bạch.
- **Rủi ro sai khác khi giải phụ thuộc**: giảm thiểu bằng tính chất tất định của MVS và thông báo xung đột `VS0704` nêu rõ hai nhánh gây xung đột.
- **Rủi ro gián đoạn môi trường air-gapped**: giảm thiểu bằng cấu hình `--offline` / `VIS_SUMDB=off` và khả năng chỉ định `VIS_SUMDB_URL`/mirror.
- **Rủi ro mở rộng bề mặt mã của parser**: giảm thiểu bằng phạm vi cú pháp tối giản, kiểm thử hồi quy, và tuân thủ các bất biến `#![forbid(unsafe_code)]`, không thêm phụ thuộc bên thứ ba, `R8 ≤ 40`.

## Trạng thái

| Trường | Giá trị |
|---|---|
| **Mã quyết định** | ADR-013 |
| **Trạng thái** | **`ACCEPTED`** (`VD-475`, Agent 0 theo uỷ quyền toàn phần của chủ dự án, 2026-12-06) |
| **Đích phát hành** | **Track `v2.0.0` (VS4)** — nhánh cách ly **`track/v2.0`** (KHÔNG trộn vào `main` `1.4.x`) |
| **Mục nợ được khép** | `#115` (bỏ quy ước "điền 0" cho phiên bản thiếu thành phần), `#118` pha 2 (registry mạng + checksum DB + chữ ký Ed25519 bắt buộc) |
| **Bất biến áp dụng** | `#![forbid(unsafe_code)]`, **0 phụ thuộc Cargo bên thứ ba mới** (tự viết parser TOML thu gọn, tái dùng `sha2`/`ring`/`rustls` đã có), `R8 ≤ 40`, đường di trú tự động từ `vis.lock` v2 (`v1.x`) |

### Lộ trình thực thi đã ghi nhận trên `track/v2.0`

- **Pha 1 (`ST-409c`, Sóng 100)**: SemVer chặt bỏ "điền 0" (`#115`) + parser `vis.toml` thuần Rust + nâng `LOCK_PHIEN_BAN = 2 → 3` + `vis pkg migrate` (`v2 → v3`) + test hồi quy trong aggregator `net_pkg_it` (R8 ≤ 40).
- **Pha 2 (Sóng 101)**: chuyển bộ giải trong `crates/vis-pkg/src/pkg/resolver.rs` sang MVS đầy đủ + `vis pkg lock` + kiểm tra `manifest_hash`.
- **Pha 3 (Sóng 102)**: chuỗi tin cậy mạng bắt buộc Ed25519 + giao thức checksum DB (`VIS_SUMDB_URL`, kiểm thử bằng mock HTTPS cục bộ, 0 gọi mạng thật) → đóng trọn `#118`.

## Tham chiếu

- Tài liệu chỉ mục/quy chiếu: [`agent/DOC-QUY-CHIEU.md`](../../agent/DOC-QUY-CHIEU.md)
- Mã nguồn và điểm neo hiện trạng:
  - [`crates/vis-loader/src/lock_meta.rs`](../../crates/vis-loader/src/lock_meta.rs) (`LOCK_PHIEN_BAN = 2`)
  - [`crates/vis-loader/src/semver.rs`](../../crates/vis-loader/src/semver.rs) (hành vi SemVer lỏng/điền 0)
  - [`crates/vis-pkg/src/pkg/khoa.rs`](../../crates/vis-pkg/src/pkg/lenh.rs) (khóa gói, chuẩn hóa phiên bản)
  - [`crates/vis-pkg/src/pkg/manifest.rs`](../../crates/vis-pkg/src/pkg/vis_toml.rs) (đọc phiên bản/manifest liên quan)
  - [`crates/vis-pkg/src/pkg_sig.rs`](../../crates/vis-pkg/src/pkg_sig.rs) (xác thực Ed25519 cục bộ)
- Quyết định/liên kết lịch sử được nhắc trong văn bản gốc: `ADR-006`, `#31`, `#115`, `#118`, `#119`, `VD-475`, `ST-409c`.
