<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-013 — Hệ sinh thái Gói Thế hệ 2: `vis.toml`, MVS, `LOCK_PHIEN_BAN = 3`, SemVer Chặt & Chuỗi Tin cậy Mạng (`v2.0.0` / VS4 · `#115`, `#118`)

> **Tài liệu dẫn chiếu đã gộp/gỡ**: xem [`agent/DOC-QUY-CHIEU.md`](../../agent/DOC-QUY-CHIEU.md).

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-475`, Agent 0 theo uỷ quyền toàn phần của chủ dự án, 2026-12-06)** |
| **Đích phát hành** | **Track `v2.0.0` (VS4)** — nhánh cách ly **`track/v2.0`** (KHÔNG trộn vào `main` `1.4.x`) |
| **Mục sổ nợ khép** | `#115` (bỏ quy ước "điền 0" cho phiên bản thiếu thành phần), `#118` pha 2 (registry mạng + checksum DB + chữ ký Ed25519 bắt buộc) |
| **Bất biến tuyệt đối** | `#![forbid(unsafe_code)]`, **0 phụ thuộc Cargo bên thứ ba mới** (tự viết parser TOML thu gọn, tái dùng `sha2`/`ring`/`rustls` đã có), `R8 ≤ 40`, đường di trú tự động từ `vis.lock` v2 (`v1.x`) |

---

## 1. Bối cảnh & Hiện trạng Mã Nguồn Thực tế (`v1.4.1`)

1. **Khóa gói (`vis.lock`) hiện tại**:
   - [`crates/vis-loader/src/lock_meta.rs:121`](../../crates/vis-loader/src/lock_meta.rs): `pub const LOCK_PHIEN_BAN: u16 = 2;`
   - [`crates/vis-pkg/src/pkg/khoa.rs`](../../crates/vis-pkg/src/pkg/khoa.rs): lưu JSON phẳng với `packages[]` (đã có `deps` từ `v1.1.0` `#119`) và `roots`. Chưa có tệp manifest dự án chuẩn `vis.toml` — người dùng chỉ quản lý phụ thuộc qua lệnh `vis pkg add` ghi trực tiếp vào `vis.lock`.
2. **Quy ước SemVer lỏng (`#115`)**:
   - [`crates/vis-loader/src/semver.rs:12-14,56-89`](../../crates/vis-loader/src/semver.rs): `tac_so()` chấp nhận `1`, `1.2` trong ràng buộc và điền `0` cho thành phần thiếu.
   - [`crates/vis-pkg/src/pkg/khoa.rs:118-120`](../../crates/vis-pkg/src/pkg/khoa.rs) và [`crates/vis-pkg/src/pkg/manifest.rs:168-177`](../../crates/vis-pkg/src/pkg/manifest.rs): `so_phien_ban()` chấp nhận phiên bản thiếu thành phần (`"1.0" → [1, 0]`) cho lock cũ.
3. **Chuỗi tin cậy gói (`#118`)**:
   - `v1.2.0` (`ADR-006`) đã đóng pha 1 cục bộ (`"yanked": bool`, `vis pkg tree [--json]`, `vis pkg verify`); [`crates/vis-pkg/src/pkg_sig.rs`](../../crates/vis-pkg/src/pkg_sig.rs) đã có xác thực Ed25519 cục bộ nhưng chưa bắt buộc mặc định trên nguồn mạng và chưa có sổ băm độc lập (checksum DB).

---

## 2. Quyết định Kiến trúc

### 2.1 Tệp Khai báo Dự án `vis.toml` (Thuần Rust, 0 Dep Mới)

Định nghĩa lược đồ `vis.toml` tối giản, sạch, dễ kiểm chứng (đặt ở gốc dự án cạnh `vis.lock`):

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

- **Parser TOML thu gọn tự chứa** trong `crates/vis-pkg/src/pkg/toml.rs` (0 crate ngoài mới, 0 `unsafe`): hỗ trợ `[table]`, chuỗi có trích dẫn (gồm khoá có `/` và `.` như `"vifast.org/vis/json"`), inline table `{ k = "v", ... }`, mảng chuỗi `["a", "b"]`, comment `#`, báo lỗi dòng/cột rõ ràng (mã `VS0709` hoặc `VS0701` khi cú pháp sai).
- **Tìm `vis.toml` theo cùng biên an toàn của `#31`**: đi ngược tối đa 8 bậc cha, dừng ở `.git`/`$HOME`/gốc, cấm symlink thoát biên.

### 2.2 SemVer Chặt — Bỏ "Điền 0" (`#115`)

- Trong `crates/vis-loader/src/semver.rs`:
  - Giữ `Version` luôn là đúng 3 thành phần `MAJOR.MINOR.PATCH` (cập nhật hỗ trợ prerelease có kiểm soát `-alpha.N`/`-rc.N` trong `v2.0.0` để hỗ trợ chính hệ sinh thái `2.0.0-alpha.1`!).
  - **Loại bỏ quy ước "điền 0" ở đường mặc định `v2.0`**: mọi chuỗi phiên bản và ràng buộc (`^1.2.0`, `~1.2.0`, `=1.2.0`, `>=1.2.0`) trong `vis.toml` và `vis.lock` v3 **bắt buộc ghi đủ 3 thành phần `MAJOR.MINOR.PATCH`** (`"1"`, `"1.2"`, `"^1.2"` ⇒ lỗi `LoiSemver` rõ ràng, kèm gợi ý viết đủ `"^1.2.0"`).
  - Loại bỏ phụ thuộc vào `so_phien_ban()` lỏng ở đường đọc `vis.lock` v3; chỉ giữ bộ chuyển đổi 1 chiều bên trong `vis pkg migrate` khi nâng cấp lock v2 cũ (`"1.0" → "1.0.0"` có ghi log minh bạch).

### 2.3 Bộ giải Phụ thuộc MVS & `LOCK_PHIEN_BAN = 3`

- **Minimal Version Selection (MVS)** (theo triết lý Go Modules — đơn giản, tất định 100%, không cần SAT solver phức tạp):
  - Với mỗi gói được yêu cầu bởi tập ràng buộc `{r_1, ..., r_k}`, MVS chọn **phiên bản nhỏ nhất không bị `yanked`** thoả đồng thời tất cả ràng buộc (và lớn hơn hoặc bằng mọi chặn dưới `^`/`~`/`>=`/`=`).
  - Xung đột không thoả mãn (ví dụ `=1.0.0` và `>=2.0.0`) ⇒ báo lỗi `VS0704` chỉ rõ 2 nhánh gây xung đột.
  - Tính chất vàng: **tái lập 100% không phụ thuộc thời điểm chạy**, xây đồ thị phụ thuộc tối giản, không bất ngờ tự nhảy lên bản mới nhất khi bản cũ đã thoả.
- **Định dạng `vis.lock` v3 (`LOCK_PHIEN_BAN = 3`)**:
  - Thêm trường cấp đỉnh `"manifest_hash": "<sha256 của vis.toml>"` (phát hiện ngay khi `vis.toml` đã sửa nhưng chưa `vis pkg lock`/`install`) và `"checksum_db": "<url|offline>"`.
  - Mỗi mục trong `packages[]` chuẩn hoá đủ: `name`, `version` (chặt `X.Y.Z`), `version_req` (chặt), `source` (registry URL / `local`), `sha256`, `sig` (chữ ký Ed25519 `visup-sig1` hoặc `null` nếu chế độ `--allow-unsigned-local`), `files[]`, `deps{}`.
  - **Tương thích di trú `v2 → v3`**:
    - Đọc `vis.lock` v2 bằng `vis run`/`vis pkg install` trên `v2.0` ⇒ báo lỗi thân thiện hướng dẫn chạy **`vis pkg migrate`**.
    - `vis pkg migrate` đọc `vis.lock` v2, sinh `vis.toml` (nếu chưa có) + nâng cấp `vis.lock` lên `LOCK_PHIEN_BAN = 3` bảo toàn nguyên vẹn mọi phiên bản đã ghim và SHA-256 (chuẩn hoá `"1.0" → "1.0.0"` nếu có).

### 2.4 Chuỗi Tin cậy Mạng & Checksum DB (`#118` Pha 2)

- **Fail-closed cho nguồn mạng (`https://`)**:
  - Tải gói từ registry HTTPS bắt buộc: (1) TLS qua `rustls` + `webpki-roots` (cấm hạ cấp `https → http`), (2) xác thực chữ ký Ed25519 (`vis-pkg::pkg_sig`) với tập khoá tin cậy trong `vis.toml` / `VIS_PKG_KEYS`, (3) đối chiếu bản ghi trong sổ băm cục bộ / từ xa (`sum.vifast.org` hoặc mirror đặt qua `VIS_SUMDB_URL`, chế độ ngoại tuyến `--offline` / `VIS_SUMDB=off` cho môi trường air-gapped).
  - Bất kỳ sai lệch chữ ký hoặc checksum nào ⇒ từ chối ngay (`VS0708`), không giải nén vào `.vis/store`.

---

## 3. Lộ trình Thực thi trên `track/v2.0`

- **Pha 1 (`ST-409c`, Sóng 100)**: SemVer chặt bỏ "điền 0" (`#115`) + parser `vis.toml` thuần Rust + nâng `LOCK_PHIEN_BAN = 2 → 3` + `vis pkg migrate` (`v2 → v3`) + test hồi quy trong aggregator `net_pkg_it` (R8 ≤ 40).
- **Pha 2 (Sóng 101)**: chuyển bộ giải trong `crates/vis-pkg/src/pkg/resolver.rs` sang MVS đầy đủ + `vis pkg lock` + kiểm tra `manifest_hash`.
- **Pha 3 (Sóng 102)**: chuỗi tin cậy mạng bắt buộc Ed25519 + giao thức checksum DB (`VIS_SUMDB_URL`, kiểm thử bằng mock HTTPS cục bộ, 0 gọi mạng thật) → đóng trọn `#118`.
