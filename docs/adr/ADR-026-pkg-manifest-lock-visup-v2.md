<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-026 — Hệ sinh thái Dự án, Quản lý Gói, `vis.lock` v4 & `visup` v2 (Thiết kế lại sạch 0-legacy)

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-896` và mở rộng đóng gói phát hành bởi **`VD-902`** (Agent 0 & Chủ dự án, 2026-12-15); thay thế toàn bộ thiết kế cũ `ADR-011` / `ADR-013` ở phần tương thích v1/v2/v3; thi công **`ST-880` → `ST-880b` → `ST-880c`** → phát hành **`v0.7.0`** (`ST-881..882`) |
| **Căn cứ** | Rà soát thực tế `crates/vis-pkg/src/pkg/{lenh.rs,vis_toml.rs,khoa.rs,goi.rs,nguon.rs,registry_http.rs,tar_b64.rs,gc.rs}`, `crates/vis-loader/src/lock_meta.rs`, `crates/vis-cli/src/cli/{new.rs,run.rs,check.rs,bundle.rs,doctor.rs}`, `crates/vis-up/src/{cli.rs,resolve.rs,self_cmd.rs,proxy.rs}`, `bin/vis-release`, `bin/vis-release-assets`, `editors/vscode/{package.json,extension.js,syntaxes/viscript.tmLanguage.json}`, `install.sh`/`install.ps1`, `docs/COMPATIBILITY.md` |
| **Phạm vi** | **0** `unsafe`; **0** phụ thuộc Cargo bên thứ ba mới (tái dùng `flate2` `rust_backend`, `sha2`, `ring`, `rustls`, `webpki-roots` đã có trong `Cargo.lock` & `vis-http`); **0** đổi `VBC1 VERSION = 2`, `Value = 32B`; giữ `R8 ≤ 40`, R1-mềm = 0 |

---

## 1. Mười điểm nghẽn gốc trong hệ sinh thái hiện tại

1. **`vis.toml` không phải nguồn sự thật duy nhất**: `vis new` (`new.rs:119-149`) không tạo `vis.toml`; `vis pkg add`/`remove`/`update` (`lenh.rs:74-387`) chỉ đọc/ghi `vis.lock` mà **không đụng tới `vis.toml`** (làm lệch `manifest_hash` tự gãy `vis pkg install`); `vis_toml.rs:107` chỉ nhận 3 ngữ `vi|en|ja` (thiếu `zh`/`ko`) và parser `split(',')` vỡ khi chuỗi có dấu phẩy; không hỗ trợ `[dev-dependencies]`, `path = "../lib"`, hay `[workspace]`.
2. **`vis pkg install` không tải được từ mạng**: `lenh.rs:132-207` chỉ đọc từ `.vis/store` cục bộ — dự án mới `git clone` chỉ có `vis.toml` + `vis.lock` chạy `vis pkg install` sẽ chết ngay với `"thiếu blob ... — chạy vis pkg add"`.
3. **Nhân bản kho lưu trữ vào từng repo**: `goi.rs:150-172` chép cả `.vis/store/<sha>` lẫn `.vis/pkg/<name>/<ver>` vào từng dự án (10 dự án ⇒ 20 bản sao), làm phình đĩa và bẩn cây thư mục.
4. **`vis.lock` nén thành 1 dòng JSON dài ngoằng (`khoa.rs:92-99`)**: không đọc nổi Git diff, dễ xung đột merge, mang nhiều mã di sản migrate v1/v2 (`so_phien_ban`, `nang_cap_lock`, `doc_lock_cho_migrate`), thiếu trường `source` từng gói.
5. **Không thể phát triển & đóng gói thư viện thực tế**: không có `path` dependency (`{ path = "../mylib" }`), không có `vis pkg pack` / `publish` / `keygen` — tác giả phải tự viết `manifest.json` và tự tính SHA-256 từng file.
6. **Giao thức Registry HTTP lỗi thời & tốn băng thông (`registry_http.rs`, `tar_b64.rs`)**: tải **một tệp `index.json` chứa cả thế giới** mỗi lần giải; bọc tarball không nén bằng **Base64 (`.tar.b64`)** làm phình +33% so với tar thô và gấp 4–6× so với `.tar.gz`; mặc định `VIS_REGISTRY` rơi về chuỗi thô `"registry"` trong CWD (`nguon.rs:137`).
7. **Tên gói bất nhất**: `ADR-013` ví dụ `"vifast.org/vis/json"` có `/` nhưng `gc.rs:12` từ chối `/` và `duong_dan.rs:131` lấy component đầu làm tên gói đơn.
8. **Phân mảnh 3 tệp cấu hình dự án & 2 thư mục home**: cùng một dự án có thể phải có `vis.toml` + `vis-toolchain.toml` + `.vis-version`; máy có `~/.visup`, cache bytecode riêng, và `.vis/` trong từng repo.
9. **Vòng lặp cụt đường của `visup` (`cli.rs:143-205`, `self_cmd.rs:64-75`, `proxy.rs:62-68`)**: `visup toolchain install 0.6.0` **không tải được từ mạng** (đòi `--from-dir`/`--from-archive`), trong khi `visup update 0.6.0` từ chối số phiên bản rồi lại chỉ dẫn chạy `visup toolchain install 0.6.0`; `visup self update` đòi `--url`/`--sha256` thủ công; `visup update` không idempotent và không có `visup check`.
10. **CLI chưa hiểu ngữ cảnh dự án**: không có `vis init`; không chạy được `vis run` / `vis check` / `vis fmt` / `vis doc` không tham số theo `vis.toml`; `[caps]` trong `vis.toml` mới parse chứ chưa nối vào `vis run`.

---

## 2. Kiến trúc mới: Gọn, Thống nhất, Mượt từ đầu (0-legacy)

### 2.1 Một thư mục `$VIS_HOME` duy nhất (mặc định `~/.vis`, Windows `%USERPROFILE%\.vis`)

Hợp nhất `visup`, global package store, index cache và bytecode cache về **một gốc `$VIS_HOME`** *(nếu người dùng đặt `VISUP_HOME` tường minh thì `visup` vẫn tôn trọng)*:

```text
~/.vis/
├── settings.toml                       # cấu hình visup + default_registry + auto_install
├── bin/
│   ├── visup(.exe)                     # trình quản lý đa phiên bản
│   └── vis(.exe)                       # multi-call shim (hardlink/copy)
├── toolchains/
│   └── <ver>-<target>/                 # binary vis + SHA256SUMS + manifest + components/
├── channels/                           # ánh xạ kênh: stable -> 0.7.0, beta -> ..., nightly -> ...
├── store/
│   └── pkg/
│       └── <name>@<ver>-<tree_sha16>/  # kho gói toàn cục BẤT BIẾN, dùng chung mọi dự án
└── cache/
    ├── index/                          # cache Sparse Index (kèm ETag)
    ├── downloads/                      # cache archive .tar.gz / .zip
    └── bytecode/                       # cache VBC1
```

**Trong mỗi dự án chỉ còn đúng 2 tệp cấu hình/khoá** (`vis.toml` + `vis.lock`) — **không tạo `.vis/store` hay `.vis/pkg` trong repo dự án**!
- `vis-loader` nạp gói `use pkg/<tên>[/<submod>]` trực tiếp từ:
  1. Thư mục gốc thật nếu là `path` dependency (`source = "path+../mylib"`, **live-read không cần copy hay cài lại**).
  2. `./vendor/<name>@<ver>/` nếu dự án chạy chế độ vendored (`--offline`/`--frozen` hoặc có `vendor/` khớp `vis.lock`).
  3. Kho toàn cục `$VIS_HOME/store/pkg/<name>@<ver>-<tree_sha16>/` (kiểm khớp `tree_sha256` khi nạp/verify).

### 2.2 `vis.toml` — Nguồn sự thật duy nhất của dự án

Lược đồ `vis.toml` chuẩn (parser thuần Rust mới trong `crates/vis-pkg/src/pkg/vis_toml.rs` — hỗ trợ đúng chuẩn mảng nhiều dòng, chuỗi có dấu `,`/escape, comment cuối dòng, inline table, 0 dep ngoài):

```toml
[package]
name = "my-app"                         # bắt buộc: [a-z][a-z0-9_-]* (1..=64 ký tự, không `/`)
version = "0.1.0"                       # SemVer chặt 3 thành phần X.Y.Z[-alpha.N|-rc.N]
entry = "src/main.vis"                  # tuỳ chọn; mặc định: src/main.vis -> main.vis -> src/lib.vis -> lib.vis
license = "MIT OR Apache-2.0"           # tuỳ chọn
description = "Ứng dụng ViScript"       # tuỳ chọn

[toolchain]
vis = "0.7.0"                           # hoặc "stable" — visup đọc trực tiếp (BỎ vis-toolchain.toml!)

[dependencies]
web = "^1.2.0"
csv = { version = "=1.0.3", registry = "https://pkg.vifast.org" }
mylib = { path = "../mylib" }
web2 = { package = "web", version = "^2.0.0" }   # bí danh gói: `use pkg/web2` trỏ tới gói `web@2.x`

[dev-dependencies]
mock_http = "^0.3.0"                    # CHỈ thấy trong `test fn` / `vis test` cục bộ; bị chặn `VS0301` ở mã sản phẩm!

[caps]
dir = ["./data:read"]                   # quyền mặc định khi chạy `vis run` trong dự án (CLI `--grant`/`--strict-caps` ghi đè)
net = ["api.example.com:443"]

[trust]
keys = ["<64-hex-ed25519>"]             # khoá tin cậy Ed25519 của registry

[diagnostics]
lang = "vi"                             # đủ 5 ngữ: vi | en | ja | zh | ko

[workspace]                             # tuỳ chọn cho monorepo (dùng chung 1 vis.lock ở gốc)
members = ["app", "libs/core"]
```

Quy ước tên gói & đường dẫn `use pkg/...` (khớp 100% với [`ADR-024`](ADR-024-grouped-use-and-pub-test.md)):
- Tên gói chuẩn là định danh ngắn `[a-z][a-z0-9_-]*` (không chứa `/`, không trùng `std`/`pkg`). Nếu tên gói có `-` (vd `http-client`), trong code có thể viết `use pkg/http_client` (chuẩn hoá `-` ↔ `_` khi đối chiếu hoặc dùng bí danh key trong `[dependencies]` như `http_client = { package = "http-client", version = "^1.0.0" }`).
- Khuyến nghị đóng gói thư viện bằng `pub use` / `pub from ... use` tại `src/lib.vis` để người dùng chỉ cần `use pkg/web`.
- **Biên an toàn tìm `vis.toml`**: parent-walk tối đa 8 bậc, dừng tại `.git` / `$HOME` / gốc, chặn symlink thoát biên.

### 2.3 `vis.lock` v4 — Định dạng TOML nhiều dòng, tất định 100% (xoá sạch di sản v1/v2/JSON)

```toml
# Tự sinh bởi `vis pkg` — không sửa tay.
lock_version = 4
manifest_hash = "e3b0c442..."
checksum_db = "offline"

[[package]]
name = "http"
version = "1.0.2"
source = "registry+https://pkg.vifast.org"
entry = "src/lib.vis"
archive_sha256 = "<64-hex>"
tree_sha256 = "<64-hex>"
sig = "<128-hex-ed25519>"

[[package]]
name = "mylib"
version = "0.1.0"
source = "path+../mylib"
entry = "src/lib.vis"

[[package]]
name = "web"
version = "1.2.3"
source = "registry+https://pkg.vifast.org"
entry = "src/lib.vis"
archive_sha256 = "<64-hex>"
tree_sha256 = "<64-hex>"
sig = "<128-hex-ed25519>"
deps = ["http ^1.0.0"]
```

- **Tất định tuyệt đối**: sắp theo `(name, version)` byte-order; ghi 2 lần cho ra **cùng từng byte**; diff Git từng dòng cực sạch.
- **Xoá sạch mã thừa**: bỏ JSON 1 dòng, bỏ `so_phien_ban()` lỏng, bỏ `nang_cap_lock()`, bỏ `doc_lock_cho_migrate()`, bỏ lệnh `vis pkg migrate`.
- **Gói `path+...`**: không cần `archive_sha256`/`tree_sha256` cố định (đọc trực tiếp từ cây nguồn); `vis pkg publish` chặn xuất bản gói còn chứa `path` dependency chưa có `version` ở registry (`VS0706`).
- **Bộ giải MVS (Minimal Version Selection)**: giữ nguyên ưu điểm tất định 100% (chọn bản nhỏ nhất không bị `yanked` thoả mọi ràng buộc, quay lui khi ngõ cụt, lỗi `VS0704` nêu rõ chuỗi xung đột), tách biệt cạnh `dependencies` và `dev-dependencies` (chỉ nạp `dev-dependencies` của dự án gốc, không kéo `dev-dependencies` bắc cầu của gói con!).

### 2.4 Giao thức Registry HTTP v2: Sparse Index + `.tar.gz` chuẩn (0 dep mới!)

Thay thế hoàn toàn `index.json` nguyên khối và `.tar.b64`:

1. **Sparse Index (`vispkg-sparse2`)**:
   - Đường dẫn cho mỗi gói `<name>`:
     - Độ dài 1: `<base>/index/1/<name>.json`
     - Độ dài 2: `<base>/index/2/<name>.json`
     - Độ dài 3: `<base>/index/3/<c0>/<name>.json`
     - Độ dài ≥ 4: `<base>/index/<c0c1>/<c2c3>/<name>.json`
   - Nội dung `<name>.json` chỉ chứa các phiên bản của **đúng gói đó** (`format: "vispkg-sparse2"`, `name`, `versions: [{ version, entry, deps, yanked, archive, archive_sha256, tree_sha256, signature_ed25519 }]`).
   - Hỗ trợ **`ETag` / `If-None-Match`** (`304 Not Modified`) lưu tại `$VIS_HOME/cache/index/` ⇒ chạy `vis pkg add`/`update` gần như tức thì.
   - Registry thư mục cục bộ (`--registry ./my-reg`) dùng **cùng cấu trúc Sparse Index + `.tar.gz`** để kiểm thử & triển khai nội bộ đồng nhất 100% với HTTPS registry.
2. **Tarball `.tar.gz` nhị phân thật**:
   - Tải trực tiếp nhị phân qua `vis-http::http_request` (`PhanHoiHttp` bytes — không qua Base64).
   - Nén & giải nén bằng **`flate2` (`rust_backend` thuần Rust, ĐÃ CÓ trong `Cargo.lock`)** + kiểm an toàn chống path-traversal/symlink/hardlink/device/zip-bomb (tái dùng kỹ thuật `vis-up/src/archive.rs`, giới hạn 16 MiB / 4.096 tệp).
3. **Chuỗi tin cậy fail-closed giữ nguyên độ chặt**:
   - HTTPS bắt buộc `rustls` + `webpki-roots` (cấm hạ cấp `https → http`), chữ ký Ed25519 trên thông điệp chuẩn `vispkg-sig2:<name>@<version>:<archive_sha256>:<tree_sha256>` (bắt buộc cho HTTPS trừ khi dùng `--allow-unsigned-local` với registry cục bộ/loopback), hỗ trợ xoay khoá (`[trust].keys` / `--registry-key` / `VIS_PKG_KEYS`) và SumDB tuỳ chọn (`VIS_SUMDB_URL`).

### 2.5 Bộ lệnh CLI Dự án & `vis pkg` v2

**Lệnh dự án mượt như Cargo**:
- **`vis init [--lib|--bin]`**: tạo `vis.toml` (và `.gitignore` nếu chưa có) trong thư mục hiện tại mà không ghi đè mã nguồn sẵn có.
- **`vis new <dir> [--template bin|lib|cli|http|etl]`**: luôn sinh kèm `vis.toml` hoàn chỉnh (`[package]`, `[toolchain]`, `[diagnostics]`), mẫu code theo Module v2 (`/`, `pub use` ở template `lib`), và unit test `test fn` thật.
- **Chạy không cần gõ tên tệp khi đứng trong dự án có `vis.toml`**:
  - `vis run [-- args...]` → tự mở `package.entry`, tự kiểm `vis.lock`/global store (nếu có deps), nạp `[caps]` & `[diagnostics].lang` từ `vis.toml`.
  - `vis check` → kiểm toàn bộ entry & module dự án (hoặc mọi thành viên `[workspace]`).
  - `vis fmt [--check|--write]` → định dạng toàn bộ `.vis`/`.vish` của dự án (bỏ qua `vendor/`, `.git/`, `target/`).
  - `vis test` → chạy toàn bộ test dự án (mở `[dev-dependencies]` và `pub(test)`).
  - `vis doc` → sinh tài liệu từ entry gói.

**Lệnh `vis pkg` v2 (đồng bộ 2 chiều `vis.toml` ↔ `vis.lock`)**:

| Lệnh | Hành vi |
|---|---|
| `vis pkg add <tên>[@req] [--dev] [--path <dir>] [--registry <url\|dir>]` | Giải MVS → tải/xác thực vào `$VIS_HOME/store/pkg` → cập nhật **cả `vis.toml` lẫn `vis.lock` nguyên tử** |
| `vis pkg remove <tên>` | Gỡ khỏi `vis.toml` (`[dependencies]`/`[dev-dependencies]`) → giải lại cắt bỏ dep mồ côi → cập nhật `vis.lock` |
| `vis pkg install` *(alias `sync`)* `[--locked \| --frozen \| --offline]` | Đọc `vis.toml` + `vis.lock`, **tự tải các gói còn thiếu vào global store** (hoặc đọc từ `./vendor/`); `--locked` chặn lệch `vis.toml`; `--frozen` chặn cả lệch lẫn mạng |
| `vis pkg update [<tên>]` | Giải lại MVS trong phạm vi `vis.toml` (soft-pin gói khác khi nêu `<tên>`), cập nhật `vis.lock` + global store |
| `vis pkg pack [-o <file.tar.gz>] [--sign-key <file>]` | Đóng gói dự án từ `vis.toml` thành `.tar.gz` chuẩn + tính `archive_sha256` & `tree_sha256` + ký Ed25519 tuỳ chọn |
| `vis pkg publish --registry <dir\|https://...> [--sign-key <file>]` | `pack` + ghi/đẩy gói và cập nhật Sparse Index lên registry cục bộ hoặc HTTPS |
| `vis pkg vendor [--out ./vendor]` | Chép mọi gói trong `vis.lock` vào `./vendor/` cho môi trường air-gapped / Docker |
| `vis pkg list [--json]` · `vis pkg tree [--json]` · `vis pkg outdated` | Xem danh sách, cây phụ thuộc (tách rõ `[dev]`), và kiểm tra bản mới hơn trên registry |
| `vis pkg verify` | Kiểm khớp `manifest_hash`, `archive_sha256`/`tree_sha256` và chữ ký Ed25519 của mọi gói trong `vis.lock` |
| `vis pkg keygen [-o <dir>]` | Sinh cặp khoá Ed25519 (công khai 64 hex + bí mật quyền `0600`) cho tác giả gói/registry nội bộ |
| `vis pkg gc [--dry-run] [--root <dir>]...` | Dọn gói không còn dùng trong `$VIS_HOME/store/pkg` và cache tải về quá hạn |

**`vis bundle` v2 — Container `.visb` tự chứa hoàn toàn (`ST-880`, bổ sung `VD-902`)**:
- Hiện trạng `crates/vis-cli/src/cli/bundle.rs` chỉ cho phép `vis.lock`, `.vis`, `.vish` và giả định gói nằm trong `.vis/pkg/<name>/<ver>/...` → sẽ hỏng ngay khi chuyển sang kho toàn cục `$VIS_HOME/store/pkg/`.
- Cải tiến bắt buộc trong `ST-880`:
  1. Cho phép đóng `vis.toml` vào container `VISB` và cho phép gọi `vis bundle [-o <out.visb>]` không cần truyền đường dẫn tệp nguồn khi đứng trong dự án có `vis.toml` (tự đọc `package.entry`).
  2. Thu thập mọi gói đang dùng trong `vis.lock` từ `$VIS_HOME/store/pkg/` (và cây nguồn `path` dep) đưa vào đường dẫn `vendor/<name>@<ver>/...` bên trong `.visb` (kèm kiểm khớp `tree_sha256` trước khi đóng, chặn symlink/path-traversal).
  3. Khi chạy `vis run app.visb`, `vis-loader` đọc trực tiếp từ `vendor/` trong `.visb` → gói `.visb` **tự chứa 100% ngoại tuyến** trên bất kỳ máy mới nào không có global store hay mạng.

### 2.6 `visup` v2 & Hạ tầng Đóng gói Phát hành không điểm chết

1. **Hợp nhất thư mục & cấu hình dự án**:
   - Dùng chung `$VIS_HOME` (`~/.vis`, giữ ưu tiên `VISUP_HOME` nếu đặt).
   - **Thứ tự phân giải 5 bậc mới (bỏ tệp `vis-toolchain.toml` rời)**:
     1. Tham số `+<spec>` (`vis +0.7.0 run`)
     2. Biến môi trường `VIS_TOOLCHAIN`
     3. `visup override set <spec>` theo thư mục
     4. **`vis.toml` (`[toolchain] vis = "..."`)** ưu tiên trên **`.vis-version`** (parent-walk có biên an toàn)
     5. `default_toolchain` trong `$VIS_HOME/settings.toml`
2. **Sửa triệt để vòng lặp cụt đường `install` / `update`**:
   - **`visup install <ver|channel>`** *(alias `visup toolchain install`)*:
     - Mặc định **tải trực tuyến** từ GitHub Releases (kênh `stable`/`beta`/`nightly` qua `channel-<kênh>.json`, hoặc số phiên bản cụ thể `0.7.0` qua URL release tag `v0.7.0` kèm kiểm `SHA256SUMS` + Ed25519!).
     - Vẫn hỗ trợ `--from-dir <dir>` và `--from-archive <file>` cho CI/air-gapped.
     - Nếu chưa có `default_toolchain`, tự đặt bản vừa cài làm mặc định.
   - **`visup update [<channel>]`**:
     - Gọi trần `visup update`: cập nhật **mọi kênh đang dùng** (`stable` mặc định) — **không còn lỗi 404** khi `default` là số phiên bản cố định (`0.6.0`/`0.7.0`)!
     - **Idempotent**: so phiên bản/SHA trước khi tải và giải nén; nếu đã ở bản mới nhất thì in `"đã mới nhất (<ver>)"` và thoát 0.
   - **`visup check`**: kiểm tra xem kênh đang cài và `visup` có bản mới hơn không mà chưa tải.
   - **`visup self update`**: không cần `--url`/`--sha256` thủ công — mặc định tự tra bản mới nhất từ `dist_server` (đọc trường `visup` trong `channel-stable.json` hoặc fallback `SHA256SUMS`) + kiểm `SHA256SUMS`/Ed25519 + thay binary an toàn (kể cả `.old` trên Windows); vẫn giữ `--from-file`/`--url` cho offline/mirror.
   - **Auto-install thông minh trong proxy `vis`**: khi vào dự án có `vis.toml` ghim `vis = "0.7.0"` mà máy chưa cài:
     - Nếu `settings.toml` đặt `auto_install = true` (hoặc `VISUP_AUTO_INSTALL=1`) ⇒ tự tải, verify và `exec` mượt luôn.
     - Nếu `auto_install = false` (mặc định an toàn cho CI air-gapped) ⇒ in lỗi rõ gợi ý **đúng lệnh `visup install 0.7.0`** (không còn xúi `--from-dir <dir>`!).
3. **Chẩn đoán môi trường sống tách biệt hợp đồng `vis doctor` (`VD-902`)**:
   - Giữ nguyên hợp đồng **tất định chỉ compile-time** của `vis doctor [--json]` (`crates/vis-cli/src/cli/doctor.rs`, không chạm đĩa/env/mạng để không vỡ test hợp đồng).
   - Cung cấp **`visup doctor`** (và tuỳ chọn `vis doctor --env`) báo rõ `$VIS_HOME`, `visup` version + trạng thái `net-sig`, toolchain active + nguồn chọn 5 bậc, trạng thái shim `vis`, `vis.toml` hiện tại và tình trạng kho `$VIS_HOME/store/pkg`.
4. **Khoá kín dây chuyền đóng gói Release (`VD-902`)**:
   - **Mở rộng cộng thêm `channel-<name>.json` (`visup-channel1`)**: `bin/vis-release-assets` bổ sung trường tuỳ chọn `visup: { url, file, sha256, size }` theo từng target triple (đối chiếu chéo `SHA256SUMS` và tệp `visup` staged) bên cạnh `targets[triple]` của `vis` ⇒ một nguồn sự thật duy nhất cho `visup self update`, `visup check` và `install.sh`/`install.ps1`.
   - **`bin/vis-release --with-visup` & kiểm `--features net-sig`**: thêm cờ `--with-visup` build tự động `cargo build --release -p vis-up --features net-sig --bin visup` và gom vào `--pack-dir` (chấm dứt bước build tay dễ quên làm hỏng HTTPS fail-closed); `visup --version` hiển thị rõ tính năng `(+net-sig)` và `bin/vis-release-assets` xác minh binary host có bật `net-sig`.
   - **Chuẩn hoá `install.sh` & `install.ps1`**:
     - Đổi gốc mặc định sang `${VIS_HOME:-${VISUP_HOME:-$HOME/.vis}}` (Windows `%USERPROFILE%\.vis`).
     - Gọi trực tiếp `visup install "$VERSION"` thay cho mẹo giả kênh `update stable --dist-server .../v<ver>`.
     - `install.sh` chọn tệp profile theo `$SHELL` hiện hành (vd `~/.zshrc` trên macOS/zsh thay vì ghi nhầm `.profile` rồi dừng) và in rõ lệnh nạp `PATH`; `install.ps1` thay thế `visup.exe` an toàn qua `.old` khi nâng cấp tại chỗ.
   - **Đồng bộ VS Code extension (`editors/vscode/`)**:
     - `extension.js`: tìm nhị phân theo thứ tự `configuredPath` → `$VIS_HOME/bin/vis` → `$VISUP_HOME/bin/vis` → `~/.vis/bin/vis` → `~/.visup/bin/vis` → `PATH` (bổ sung ca smoke `VIS_HOME` trong `bin/vis-vscode-check`).
     - `syntaxes/viscript.tmLanguage.json` (triển khai ngay ở `ST-879`): thêm `from`, `as`, `pub(test)`, `bench`, `assert_eq`/`assert_ne`/`assert_err`, `ProcOut`/`SqlValue`/`RowSet`, `weak`; sửa regex tên hàm để bắt đúng `test fn ten` / `bench fn ten` (không bắt nhầm `"fn"`); gỡ từ khoá cũ `alias`/`newtype`.
   - Viết lại sạch toàn bộ tài liệu `docs/VISUP.md`, `docs/SPEC.md` §8–§9, `README.md`, hướng dẫn 5 ngữ web.

---

## 3. Lộ trình Thi công 3 lát (`ST-880` → `ST-880b` → `ST-880c`, sau `ST-879`)

| Lát | Phạm vi bàn giao chính xác | Cổng & Test đỏ-trước bắt buộc |
|---|---|---|
| **`ST-880`**<br>*`vis.toml` + Project CLI + `vis.lock` v4 + Global Store + `vis bundle` v2* | Nâng cấp `vis_toml.rs` (`[package]`, `[toolchain]`, `[dependencies]` + `path`/`registry`/`package`, `[dev-dependencies]`, `[caps]`, `[trust]`, `[diagnostics]` 5 ngữ, `[workspace]`); thống nhất `$VIS_HOME` (`~/.vis`) + global store `$VIS_HOME/store/pkg/`; chuyển `vis.lock` sang **TOML v4 nhiều dòng** (xoá sạch v1/v2/JSON/migrate); cập nhật `vis-loader` đọc thẳng global store / `path` dep / `./vendor/` và chặn `[dev-dependencies]` trong mã sản phẩm; nâng cấp **`vis bundle` v2** (đóng `vis.toml` + gom gói từ global store/`path` vào `vendor/` trong `.visb` + cho phép chạy không tham số); thêm `vis init`, nâng `vis new` sinh `vis.toml`, bật chạy không tham số `vis run`/`check`/`fmt`/`test`/`doc` theo `vis.toml`. | Test đỏ-trước: `vis init` & `vis new` sinh `vis.toml` chạy xanh `vis run`/`check`/`test`/`fmt`; `path = "../mylib"` live-reload 0 copy; `[dev-dependencies]` xanh trong `test fn` và bị `VS0301` trong `main.vis`; `vis.lock` TOML v4 ghi 2 lần byte-identical; `vis bundle` đóng dự án có `vis.toml` + dep chạy `vis run app.visb` xanh trong thư mục sạch không có `$VIS_HOME`; `[diagnostics] lang = "zh"/"ko"`; `[workspace]` chạy `vis check`/`vis test`; `gate --fast` + `vis-diff 100k lech=0`. |
| **`ST-880b`**<br>*`vis pkg` v2 + Sparse Index + `.tar.gz` + `pack`/`publish`/`vendor`* | Đồng bộ 2 chiều `vis.toml` ↔ `vis.lock` ở `add`/`remove`/`update`; `install`/`sync` tải trực tuyến tự động vào global store (`--locked`/`--frozen`/`--offline`); chuyển registry sang **Sparse Index + `.tar.gz`** (`flate2` đã có, 0 dep mới, bỏ `index.json` & `.tar.b64`); thêm `pack`, `publish`, `vendor`, `outdated`, `keygen`, nâng `gc` cho global store; gỡ cờ legacy `--vm`; thêm `vis.toml` + bộ unit test `vis test` cho `web/server/lib/*.vis`. | Test đỏ-trước: mock HTTPS server Sparse Index + `.tar.gz` + Ed25519 + ETag 304; luồng end-to-end `keygen → pack → publish → add → git-clone-like install → vendor → --frozen → remove → gc` PASS 100%; từ chối path-traversal/symlink/sai chữ ký (`VS0708`); `web/server` test xanh; `gate --fast` + `vis-diff 100k lech=0`. |
| **`ST-880c`**<br>*`visup` v2 + Release Packaging + Viết lại sạch toàn bộ tài liệu* | `visup` hợp nhất `$VIS_HOME` (tôn trọng `VISUP_HOME`), đọc `[toolchain]` từ `vis.toml` (bỏ `vis-toolchain.toml`, giữ `.vis-version`); **`visup install <ver|channel>` tải online**; `visup update` idempotent không lỗi 404 khi default là version; `visup check`; `visup self update` 1 lệnh mặc định; `visup doctor` + hiển thị `(+net-sig)`; `auto_install` tuỳ chọn; bổ sung trường `visup` vào `channel-<name>.json` (`bin/vis-release-assets`) + `bin/vis-release --with-visup`; chuẩn hoá `install.sh`/`install.ps1` (`$VIS_HOME`, `$SHELL` PATH, gọi `visup install`) & VS Code `extension.js` (`$VIS_HOME` trước `$VISUP_HOME`); viết lại sạch `docs/VISUP.md`, `docs/SPEC.md` §8–§9, `README.md`, hướng dẫn 5 ngữ web. | Test đỏ-trước: mock HTTPS server test `visup install 0.7.0` + `visup install stable` + `visup update` idempotent + `visup check` + `visup self update` (từ `channel-stable.json` có trường `visup`) + `visup doctor` + `vis.toml [toolchain]` 5 bậc + `auto_install`; `bin/vis-release-assets` self-test trường `visup`; `bin/vis-vscode-check` (có ca `VIS_HOME`); `test/visup/install_test.sh` PASS; `vis-docs-check` + `doc-examples` + `gate --fast` + `clippy --workspace --all-targets -D warnings` (3 OS) + `vis-targets --wasm`. |

---

## 4. Kế hoạch Đóng gói Phát hành tiếp theo: **`v0.7.0`** (`ST-881` → `ST-882`, `VD-902`)

### 4.1 Chốt phiên bản **`v0.7.0`** (chưa nhảy `v1.0.0`)
- Đợt sau `v0.6.0` bao gồm **3 cải tổ lớn không tương thích ngược** (0-legacy): Module v2.1 (`/` + `pub use` + `pub(test)`), mở rộng thư viện chuẩn Sản xuất (+36 hàm `420 → 456/29` + `API-CODES 59`), và Hệ sinh thái v2 (`vis.toml` duy nhất + `vis.lock` v4 + `$VIS_HOME` Global Store + Sparse Index `.tar.gz` + `visup` v2).
- Phát hành **`v0.7.0`** trước để người dùng và dự án dogfood (`web/server`, bộ `examples/`) trải nghiệm thực tế toàn bộ công thái học mới trước khi đóng băng cam kết ổn định dài hạn ở **`v1.0.0`**.

### 4.2 Checklist đóng gói phát hành **`v0.7.0`** (chỉ chạy sau khi chủ dự án duyệt mở `ST-881..882`)
1. **Đồng bộ phiên bản & cache key (`ST-881`)**:
   - Bump `0.6.0 → 0.7.0` đồng nhất ở `Cargo.toml` workspace và `editors/vscode/package.json` (`bin/vis-release-assets` kiểm khớp chặt).
   - Cập nhật hằng khoá cache bytecode `PHIEN_BAN` (vô hiệu toàn bộ cache cũ của `v0.6.0`).
   - Cập nhật đầy đủ `docs/COMPATIBILITY.md` (chuyển sang `v0.7.0`, `LOCK_PHIEN_BAN = 4`, đường dẫn `/`, `$VIS_HOME`, `API-STD 456/29`, `API-CODES 59`) và mục `v0.7.0` trong `CHANGELOG.md`.
2. **Pre-Freeze 3-OS (`ST-881`, `VD-288`)**:
   - `clippy --workspace --all-targets -- -D warnings` trên cả 3 OS (`ps`, `mps`, `psvn`), `vis-targets --wasm` (`390+30+404×2`), soak 24h + fuzz 8h + `vis-diff 100k lech=0`.
   - Đóng băng mốc mã nguồn `H_code` (tách riêng commit `[ST-00]` tài liệu).
3. **Đóng gói & Smoke 3 máy (`ST-882`)**:
   - Build & stage `vis` + `visup --features net-sig` trên cả 3 OS bằng `bin/vis-release --with-visup`; đóng gói VSIX bằng `bin/vis-vscode-pack`.
   - Sinh `SHA256SUMS` + `channel-stable.json` (gồm cả `targets` cho `vis` lẫn `visup`) + ký Ed25519 bằng `bin/vis-release-assets`.
   - Smoke end-to-end 3 máy thật trên artifact release: `install.sh`/`install.ps1` → `visup doctor` → `vis new` → `vis test` → `vis bench` → `vis bundle` & `vis run app.visb` ngoại tuyến → `vis pkg` Sparse Index; dựng lại site 5 ngữ bằng `bin/vis-web-build`.
   - **Dừng chờ xác nhận cuối của chủ dự án** trước khi tạo annotated tag `v0.7.0`, đăng GitHub Release và triển khai website.
