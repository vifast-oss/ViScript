<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-026 — Hệ sinh thái Dự án, Quản lý Gói, `vis.lock` v4 & `visup` v2 (Thiết kế lại 100% sạch, 0-legacy cho `v0.7.0`)

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt gốc bởi `VD-896`, bổ sung đóng gói phát hành bởi `VD-902`, và **đại tu sạch 0-legacy 100% cho `v0.7.0` bởi `VD-903`** (Agent 0 & Chủ dự án, 2026-12-15); thay thế hoàn toàn `ADR-011` / `ADR-013`; thi công **`ST-880` → `ST-880b` → `ST-880c`** → phát hành **`v0.7.0`** (`ST-881..882`) |
| **Căn cứ** | Rà soát thực tế `crates/vis-pkg/src/pkg/{mod.rs,lenh.rs,vis_toml.rs,khoa.rs,goi.rs,nguon.rs,resolver.rs,registry_http.rs,tar_b64.rs,gc.rs}`, `crates/vis-loader/src/{lock_meta.rs,modules/nap.rs,modules/duong_dan.rs}`, `crates/vis-cli/src/{main.rs,cli/{new.rs,run.rs,check.rs,bundle.rs,doctor.rs}}`, `crates/vis-up/src/{cli.rs,resolve.rs,self_cmd.rs,proxy.rs}`, `bin/vis-release`, `bin/vis-release-assets`, `editors/vscode/{package.json,extension.js,syntaxes/viscript.tmLanguage.json}`, `install.sh`/`install.ps1`, `docs/COMPATIBILITY.md` |
| **Phạm vi** | **0** `unsafe`; **0** phụ thuộc Cargo bên thứ ba mới (tái dùng `flate2` `rust_backend`, `sha2`, `ring`, `rustls`, `webpki-roots` đã có trong `Cargo.lock` & `vis-http`); **0** đổi `VBC1 VERSION = 2`, `Value = 32B`; giữ `R8 ≤ 40`, R1-mềm = 0 |

---

## 1. Mười hai điểm nghẽn gốc bị xoá sạch ở `v0.7.0` (0 tương thích ngược)

Vì ViScript chưa phát hành ổn định `v1.0` và `v0.7.0` là bản đại tu kiến trúc sạch, **xoá bỏ triệt để mọi lớp di sản nửa vời** thay vì gánh mã tương thích cũ:

1. **`vis.toml` không phải nguồn sự thật duy nhất**: `vis new` không tạo `vis.toml`; `vis pkg add`/`remove`/`update` chỉ chạm `vis.lock` không đụng `vis.toml`; `vis_toml.rs` chỉ nhận 3 ngữ và vỡ khi chuỗi có `,`; thiếu `[dev-dependencies]`, `path`, `url`, `[workspace]`.
2. **Tồn tại `manifest.json` thủ công riêng cho từng gói**: tác giả gói phải viết thêm `manifest.json` và tự liệt kê SHA-256 từng tệp → **bỏ hoàn toàn `manifest.json`**; mỗi gói ViScript chỉ cần đúng **`vis.toml`**.
3. **Không chia sẻ được thư viện khi chưa có central registry `pkg.vifast.org`**: nếu chỉ có registry + `path`, hai lập trình viên không thể cài gói của nhau qua GitHub → **thêm nguồn `url` `.tar.gz` trực tiếp & viết tắt `github:owner/repo@tag`** chạy được ngay ngày đầu `v0.7.0` không cần `git` hay server trung tâm.
4. **`vis.lock` phình to & nén 1 dòng JSON + nhồi toàn bộ danh sách `files[]`**: khó đọc diff Git, phình hàng trăm dòng với gói nhiều tệp, cõng mã migrate v1/v2/v3 → **chuyển sang `vis.lock` v4 TOML nhiều dòng cực gọn** (~6 dòng/gói, chỉ lưu `archive_sha256` + `tree_sha256` Merkle root + `deps`, **bỏ `files[]`**, bỏ JSON/v1/v2/v3/`migrate`).
5. **Nhân bản `.vis/store` & `.vis/pkg` vào từng repo + thiếu khoá đồng thời**: 10 dự án ⇒ 20 bản sao → **hợp nhất 1 kho toàn cục bất biến `$VIS_HOME/store/pkg/`** với ghi tạm + `rename` nguyên tử an toàn đa tiến trình.
6. **Phân mảnh thư mục & tệp cấu hình di sản**: vừa có `~/.visup`/`VISUP_HOME`, vừa có `.vis/`, vừa có `vis-toolchain.toml` và `.vis-version` → **xoá hoàn toàn `VISUP_HOME`, `~/.visup`, `vis-toolchain.toml`, `.vis-version`**! Chỉ còn **1 gốc `$VIS_HOME` (`~/.vis`)** và **1 tệp dự án `vis.toml`**.
7. **Không cách ly phụ thuộc & vỡ kim cương đa major**: `vis-loader` đọc phẳng `Vec<GoiKhoa>` cho phép ứng dụng `use pkg/sub_dep` không khai báo (phantom dependency), còn `resolver.rs` chết cứng `VS0704` khi gói A cần `http ^1.0` và gói B cần `http ^2.0` → **Strict Dependency Isolation + Multi-Major Coexistence (kiểu Cargo/pnpm)**.
8. **`vis pkg install` không tải mạng & phải gõ 3 từ dài dòng**: dự án mới `git clone` không tự tải được; thao tác hằng ngày phải gõ `vis pkg add` → **đưa `vis add`/`remove`/`sync`/`update` lên cấp 1 (2 từ)** + **auto-sync minh bạch** khi `vis run`/`test`/`check`/`bench`.
9. **Giao thức Registry HTTP lỗi thời**: tải `index.json` nguyên khối + gói `.tar.b64` phình 4–6× → **Sparse Index (`vispkg-sparse2`, ETag 304) + `.tar.gz` nhị phân** (`flate2` đã có, 0 dep mới).
10. **Vòng lặp cụt đường của `visup` & kênh `visup-channel1` thiếu `visup`**: `visup install <ver>` không tải được mạng, `visup update` báo 404 khi default là version, `visup self update` đòi `--url`/`--sha256` tay → **`visup` v2 + kênh sạch `visup-channel2`** có đủ metadata `vis` & `visup`.
11. **`vis bundle` sẽ gãy với Global Store**: chỉ whitelist `vis.lock`/`.vis`/`.vish` và đọc `.vis/pkg/` → **`vis bundle` v2** đóng `vis.toml` + gom gói vào `vendor/` trong `.visb` tự chứa 100% ngoại tuyến.
12. **Rủi ro đóng gói thủ công**: build tay `visup --features net-sig`, `install.sh` sửa `.profile` bỏ sót `~/.zshrc` trên macOS, VS Code `tmLanguage.json` lỗi thời → **tự động hoá trọn gói bằng `bin/vis-release --with-visup` + `bin/vis-release-assets` + chuẩn hoá installer/VS Code**.

---

## 2. Kiến trúc `v0.7.0`: Gọn, Thống nhất, Tối ưu từ đầu (0-legacy)

### 2.1 Một thư mục `$VIS_HOME` duy nhất (mặc định `~/.vis`, Windows `%USERPROFILE%\.vis`)

**Xoá bỏ hoàn toàn `VISUP_HOME`, `~/.visup`, `.vis-version`, `vis-toolchain.toml`, và `.vis/store`/`.vis/pkg` trong repo dự án.**

```text
~/.vis/
├── settings.toml                       # default_toolchain, dist_server, default_registry, auto_install
├── bin/
│   ├── visup(.exe)                     # trình quản lý đa phiên bản
│   └── vis(.exe)                       # multi-call shim (hardlink/copy)
├── toolchains/
│   └── <ver>-<target>/                 # binary vis + SHA256SUMS + manifest + components/
├── channels/                           # ánh xạ kênh: stable -> 0.7.0, beta -> ..., nightly -> ...
├── store/
│   ├── tmp/                            # thư mục giải nén tạm (cùng FS để rename nguyên tử)
│   └── pkg/
│       └── <name>@<ver>-<tree_sha16>/  # kho gói toàn cục BẤT BIẾN (read-only + .vis-tree.sha256)
└── cache/
    ├── index/                          # cache Sparse Index (kèm ETag)
    ├── downloads/                      # cache archive .tar.gz
    └── bytecode/                       # cache VBC1
```

**Ghi kho an toàn đa tiến trình (Concurrency-Safe Atomic Store)**:
- Khi nạp gói vào Global Store, giải nén vào `$VIS_HOME/store/tmp/<pid>-<rand>/` → chuẩn hoá & kiểm an toàn đường dẫn → tính Merkle `tree_sha256 = SHA256("vispkg2\n" + Σ sorted(relpath + "\0" + file_sha256 + "\n"))` → đối chiếu khớp `vis.lock` → ghi `.vis-tree.sha256` & đánh dấu chỉ đọc (`0555`/`0444`) → **`rename` nguyên tử** sang `$VIS_HOME/store/pkg/<name>@<ver>-<tree_sha16>/`.
- Nếu đích đã tồn tại (tiến trình `vis`/LSP khác vừa hoàn tất đồng thời) ⇒ xoá thư mục tạm và dùng ngay đích, 0 race condition, 0 lockfile treo.

**Trong mỗi dự án chỉ còn đúng 2 tệp** (`vis.toml` + `vis.lock`), **0 thư mục ẩn `.vis/`**:
- `vis-loader` nạp `use pkg/<alias>[/<submod>]` trực tiếp từ:
  1. Cây nguồn thật nếu là `path` dependency (`source = "path+../mylib"`, **live-read 0 copy**).
  2. `./vendor/<name>@<ver>/` nếu dự án đang chạy vendored (`--offline`/`--frozen` hoặc chạy từ `.visb` bundle).
  3. Kho toàn cục `$VIS_HOME/store/pkg/<name>@<ver>-<tree_sha16>/` (khởi động < 1 ms, kiểm toàn vẹn sâu khi chạy `vis pkg verify` hoặc `--verify-store`).

### 2.2 `vis.toml` — Nguồn sự thật duy nhất của dự án & gói (bỏ `manifest.json`)

Parser TOML thuần Rust sạch trong `crates/vis-pkg/src/pkg/vis_toml.rs` (hỗ trợ đúng mảng nhiều dòng, chuỗi có dấu `,`/escape, comment cuối dòng, inline table, `[[...]]`, 0 dep ngoài):

```toml
[package]
name = "my-app"                         # bắt buộc: [a-z][a-z0-9_-]* (1..=64 ký tự, không `/`, không trùng std/pkg)
version = "0.1.0"                       # SemVer chặt X.Y.Z[-alpha.N|-rc.N]
entry = "src/main.vis"                  # tuỳ chọn; mặc định: src/main.vis -> main.vis -> src/lib.vis -> lib.vis
license = "MIT OR Apache-2.0"           # tuỳ chọn
description = "Ứng dụng ViScript"       # tuỳ chọn
include = ["src/**", "README.md", "LICENSE*"]   # tuỳ chọn khi `vis pkg pack`
exclude = ["test/**", "*.tmp"]                  # tuỳ chọn khi `vis pkg pack`

[toolchain]
vis = "0.7.0"                           # hoặc "stable" — nguồn duy nhất cho visup (BỎ vis-toolchain.toml & .vis-version!)

[dependencies]
web = "^1.2.0"                          # từ default registry
csv = { version = "=1.0.3", registry = "https://pkg.vifast.org" }
mylib = { path = "../mylib" }           # phụ thuộc cục bộ live-read
jsonrpc = { url = "https://github.com/alice/vis-jsonrpc/archive/refs/tags/v0.2.0.tar.gz" }
web2 = { package = "web", version = "^2.0.0" }  # bí danh gói & đa major cùng tồn tại!

[dev-dependencies]
mock_http = "^0.3.0"                    # CHỈ thấy trong `test fn` / `vis test` cục bộ; bị chặn `VS0301` ở mã sản phẩm

[caps]
dir = ["./data:read"]                   # quyền mặc định khi `vis run` (CLI `--grant`/`--strict-caps` ghi đè)
net = ["api.example.com:443"]

[trust]
keys = ["<64-hex-ed25519>"]             # khoá tin cậy Ed25519 của registry

[diagnostics]
lang = "vi"                             # đủ 5 ngữ: vi | en | ja | zh | ko

[workspace]                             # tuỳ chọn cho monorepo (dùng chung 1 vis.lock ở gốc)
members = ["app", "libs/core"]

[workspace.dependencies]                # tuỳ chọn: chia sẻ khai báo version chung cho các member (`web = { workspace = true }`)
web = "^1.2.0"
```

Quy ước tên gói & biên an toàn:
- Tên gói chuẩn `[a-z][a-z0-9_-]*` (khớp 100% [`ADR-024`](ADR-024-grouped-use-and-pub-test.md)). Dấu `-` ánh xạ mượt sang `_` khi nhập (`http-client` ⇒ `use pkg/http_client`, hoặc đặt key bí danh trực tiếp trong `[dependencies]`).
- Khuyến nghị đóng gói thư viện bằng `pub use` / `pub from ... use` tại `src/lib.vis` để người dùng chỉ cần `use pkg/web`.
- **Biên an toàn tìm `vis.toml`**: parent-walk tối đa 8 bậc, dừng tại `.git` / `$HOME` / gốc, chặn symlink thoát biên.

### 2.3 `vis.lock` v4 — Siêu gọn, Không `files[]`, Đồ thị Tường minh (xoá sạch JSON/v1/v2/v3)

```toml
# Tự sinh bởi `vis` — không sửa tay.
lock_version = 4
manifest_hash = "e3b0c442..."
checksum_db = "offline"

[root]
deps = ["csv = csv@1.0.3", "jsonrpc = vis-jsonrpc@0.2.0", "mylib = mylib@0.1.0", "web = web@1.2.3", "web2 = web@2.0.1"]
dev_deps = ["mock_http = mock_http@0.3.1"]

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
name = "vis-jsonrpc"
version = "0.2.0"
source = "url+https://github.com/alice/vis-jsonrpc/archive/refs/tags/v0.2.0.tar.gz"
entry = "src/lib.vis"
archive_sha256 = "<64-hex>"
tree_sha256 = "<64-hex>"

[[package]]
name = "web"
version = "1.2.3"
source = "registry+https://pkg.vifast.org"
entry = "src/lib.vis"
archive_sha256 = "<64-hex>"
tree_sha256 = "<64-hex>"
sig = "<128-hex-ed25519>"
deps = ["http = http@1.0.2"]

[[package]]
name = "web"
version = "2.0.1"
source = "registry+https://pkg.vifast.org"
entry = "src/lib.vis"
archive_sha256 = "<64-hex>"
tree_sha256 = "<64-hex>"
sig = "<128-hex-ed25519>"
deps = ["http = http@2.0.0"]
```

Ba bước nhảy vọt so với thiết kế cũ:
1. **Không còn mảng `files[]` phình to**: chỉ còn 1 `tree_sha256` (Merkle root) + `archive_sha256` ⇒ mỗi gói chỉ ~6–8 dòng trong `vis.lock`, diff Git sạch như `Cargo.lock`/`uv.lock`.
2. **Đồ thị phụ thuộc tường minh (`[root]` + `deps = ["alias = name@ver"]`)**:
   - **Strict Dependency Isolation (cấm phantom dependency)**: mỗi tệp thuộc gói `P` (hoặc gốc) **chỉ được phép** `use pkg/<alias>` nếu `<alias>` nằm trong danh sách `deps` của chính `P` (hoặc `dev_deps` ở gốc khi chạy `vis test`). Cố nhập phụ thuộc bắc cầu không khai ⇒ **`VS0706`** gợi ý chạy `vis add <tên>`.
   - **Multi-Major Coexistence (không vỡ kim cương)**: bộ giải MVS hợp nhất theo khoá **`(name, compat_major)`** — với `major ≥ 1` là `(major, 0)`, với `0.x` là `(0, minor)`. Trong cùng 1 compat major chọn đúng 1 bản nhỏ nhất không bị `yanked` (tất định 100%, quay lui khi ngõ cụt, lỗi `VS0704` nêu rõ chuỗi xung đột); các major khác nhau (`web@1.2.3` và `web@2.0.1`) cùng tồn tại song song và được `vis-loader` + `Lowerer` cô lập hoàn toàn theo `mod_id` (`pkg/web@1.2.3/...` vs `pkg/web@2.0.1/...`).
   - Workspace monorepo: có thêm bảng `[workspace_member.<name>]` ghi `deps`/`dev_deps` riêng cho từng thành viên nhưng dùng chung duy nhất 1 `vis.lock` ở gốc.
3. **Xoá sạch mã thừa**: bỏ JSON 1 dòng, bỏ `TepKhoa`/`files[]` trong `vis.lock`, bỏ `so_phien_ban()`, `nang_cap_lock()`, `doc_lock_cho_migrate()`, `vis pkg migrate`. Lock `< 4` hoặc JSON cũ bị từ chối rõ ngay (`VS0706`: yêu cầu tạo lại bằng `vis sync`).

### 2.4 Bốn nguồn gói đồng nhất: `path`, `url` / `github:`, Sparse Index HTTPS & Cục bộ (0 dep mới!)

1. **Nguồn `path`** (`{ path = "../mylib" }`): đọc trực tiếp cây nguồn, live-reload không copy; `vis pkg publish` chặn nếu phụ thuộc `path` không khai kèm `version` ở registry (`VS0706`).
2. **Nguồn `url` `.tar.gz` trực tiếp & viết tắt `github:owner/repo@tag`** (**dùng được ngay không cần server registry!**):
   - Gõ `vis add github:alice/vis-jsonrpc@v0.2.0` ⇒ mở rộng thành `https://github.com/alice/vis-jsonrpc/archive/refs/tags/v0.2.0.tar.gz` (hoặc `vis add --url https://...`).
   - Tải qua `vis-http` (HTTPS `rustls` + `webpki-roots`, cấm hạ cấp HTTP), tự nhận diện & bóc 1 thư mục gốc chuẩn của archive GitHub (`<repo>-<tag>/vis.toml` → gốc gói), đọc `vis.toml` lấy tên/version/entry/deps, kiểm an toàn tar (chống path-traversal/symlink/hardlink/device/zip-bomb ≤ 16 MiB / 4.096 tệp), tính và ghim cứng `archive_sha256` + `tree_sha256` vào `vis.lock`. Mọi lần chạy/cài sau đều xác thực 100% theo hash đã ghim! Chữ ký Ed25519 của nguồn này chỉ bắt buộc khi `--require-sig` (VD-914): loopback kèm `--allow-unsigned-local` được miễn; khi có `sig` ghim trong lock và khoá tin cậy thì xác minh (sai ⇒ `VS0708`); việc có `[trust].keys` một mình không ép chữ ký lên nguồn URL. Nâng cấp lên ép-theo-khoá như registry chỉ xét khi có kênh ký chuẩn cho archive URL.
3. **Sparse Index (`vispkg-sparse2`) + `.tar.gz` HTTPS**:
   - Đường dẫn mỗi gói `<name>`: độ dài 1 (`index/1/<name>.json`), độ dài 2 (`index/2/<name>.json`), độ dài 3 (`index/3/<c0>/<name>.json`), độ dài ≥ 4 (`index/<c0c1>/<c2c3>/<name>.json`).
   - Nội dung chỉ chứa phiên bản của đúng gói đó (`format: "vispkg-sparse2"`, `name`, `versions: [{ version, entry, deps, yanked, archive, archive_sha256, tree_sha256, signature_ed25519 }]`), hỗ trợ **`ETag` / `If-None-Match` (`304 Not Modified`)** cache tại `$VIS_HOME/cache/index/`.
   - Chữ ký Ed25519 trên thông điệp chuẩn `vispkg-sig2:<name>@<version>:<archive_sha256>:<tree_sha256>` (bắt buộc cho HTTPS trừ `--allow-unsigned-local` với registry cục bộ/loopback), hỗ trợ xoay khoá (`[trust].keys` / `--registry-key` / `VIS_PKG_KEYS`) và SumDB tuỳ chọn (`VIS_SUMDB_URL`).
   - Giải nén bằng **`flate2` (`rust_backend`, ĐÃ CÓ trong `Cargo.lock`)** — bỏ hoàn toàn `index.json` nguyên khối và `.tar.b64`.
4. **Sparse Index cục bộ** (`--registry ./my-reg`): dùng chung y hệt cấu trúc Sparse Index + `.tar.gz` để kiểm thử & triển khai nội bộ 100% đồng nhất.

### 2.5 Bộ lệnh CLI Công thái học 2 từ, Auto-Sync & `vis bundle` v2

**1. Lệnh dự án & gói hằng ngày ở cấp 1 (gọn 2 từ như `cargo` / `uv` / `bun`)**:

| Lệnh | Hành vi |
|---|---|
| `vis init [--lib\|--bin]` | Khởi tạo `vis.toml` (và `.gitignore` nếu chưa có) tại thư mục hiện tại, không ghi đè mã nguồn |
| `vis new <dir> [--template bin\|lib\|cli\|http\|etl]` | Tạo dự án chuẩn kèm `vis.toml`, mã nguồn Module v2.1 (`/` + `pub use` ở `lib`) và `test fn` thật |
| `vis add <spec> [--dev] [--path <dir>] [--url <https://...>] [--as <alias>] [--registry <url\|dir>]` | Nhận `<tên>[@req]`, `github:<owner>/<repo>@<tag>`, `--path`, `--url` → giải MVS → tải/xác thực vào Global Store → cập nhật nguyên tử **cả `vis.toml` lẫn `vis.lock`** |
| `vis remove <tên>` | Gỡ khỏi `vis.toml` (`[dependencies]`/`[dev-dependencies]`) → giải lại cắt bỏ dep mồ côi → cập nhật `vis.lock` |
| `vis sync` *(alias `vis install`)* `[--locked \| --frozen \| --offline]` | Đồng bộ `vis.toml` + `vis.lock` vào `$VIS_HOME/store/pkg/` (tự tải gói thiếu); `--locked` chặn lệch `vis.toml`; `--frozen` chặn cả lệch lẫn mạng |
| `vis update [<tên>]` | Giải lại MVS trong phạm vi `vis.toml` (soft-pin gói khác khi nêu `<tên>`), cập nhật `vis.lock` + Global Store |
| `vis run` / `check` / `test` / `bench` / `fmt` / `doc` `[-p <member>] [--offline\|--locked\|--frozen]` | Chạy **không cần gõ tên tệp** trong dự án có `vis.toml` (tự nạp `[caps]` & `[diagnostics].lang`); **auto-sync minh bạch** các gói còn thiếu vào Global Store trước khi chạy (hoặc fail-closed khi `--offline`/`--frozen`) |

**2. Lệnh xuất bản & quản trị kho (`vis pkg ...`)**:
*(Cũng giữ chuyển tiếp mỏng `vis pkg add|remove|install|sync|update` sang cùng hàm cấp 1 để không gây nhầm lẫn.)*

| Lệnh | Hành vi |
|---|---|
| `vis pkg pack [-o <file.tar.gz>] [--sign-key <file>]` | Đọc trực tiếp `vis.toml` (`include`/`exclude`, **0 `manifest.json`**) → đóng `.tar.gz` chuẩn + tính `archive_sha256`/`tree_sha256` + ký Ed25519 tuỳ chọn |
| `vis pkg publish --registry <dir\|https://...> [--sign-key <file>]` | `pack` + ghi/đẩy gói và cập nhật Sparse Index lên registry cục bộ hoặc HTTPS |
| `vis pkg vendor [--out ./vendor]` | Chép mọi gói trong `vis.lock` vào `./vendor/<name>@<ver>/` kèm `.vis-tree.sha256` cho môi trường air-gapped / Docker |
| `vis pkg list [--json]` · `vis pkg tree [--json]` · `vis pkg outdated` | Liệt kê gói, vẽ cây phụ thuộc (tách rõ `[dev]` và đa major), kiểm tra bản mới hơn trên registry |
| `vis pkg verify` | Kiểm khớp `manifest_hash`, toàn bộ `tree_sha256` từng tệp trong Global Store/`./vendor/` và chữ ký Ed25519 |
| `vis pkg keygen [-o <dir>]` | Sinh cặp khoá Ed25519 (công khai 64 hex + bí mật quyền `0600`) |
| `vis pkg gc [--dry-run] [--root <dir>]...` | Dọn gói không còn dự án nào tham chiếu trong `$VIS_HOME/store/pkg` và cache quá hạn |

**3. `vis bundle` v2 — Container `.visb` tự chứa hoàn toàn (`ST-880`, `VD-902`)**:
- Whitelist thêm `vis.toml` trong `crates/vis-cli/src/cli/bundle.rs`, hỗ trợ gọi `vis bundle [-o <out.visb>]` không tham số trong dự án.
- Thu thập mọi gói trong `vis.lock` từ `$VIS_HOME/store/pkg/` (và cây nguồn `path` dep) đưa vào `vendor/<name>@<ver>/...` bên trong `.visb` (kiểm `tree_sha256`, chặn symlink/path-traversal).
- Khi chạy `vis run app.visb`, `vis-loader` đọc thẳng `vis.toml` + `vis.lock` + `vendor/` trong `.visb` ⇒ **tự chứa 100% ngoại tuyến** trên bất kỳ máy sạch nào.

### 2.6 `visup` v2 sạch 0-legacy & Hạ tầng Đóng gói Phát hành

1. **Một gốc `$VIS_HOME` & Phân giải 4 bậc siêu sạch (bỏ `VISUP_HOME`, `~/.visup`, `vis-toolchain.toml`, `.vis-version`)**:
   - Gốc duy nhất: `${VIS_HOME:-$HOME/.vis}` (Windows `%USERPROFILE%\.vis`).
   - Thứ tự phân giải toolchain:
     1. Tham số `+<spec>` (`vis +0.7.0 run`)
     2. Biến môi trường `VIS_TOOLCHAIN`
     3. `visup override set <spec>` theo thư mục
     4. **`vis.toml` (`[toolchain] vis = "..."`)** (parent-walk biên an toàn)
     5. `default_toolchain` trong `$VIS_HOME/settings.toml`
2. **Sửa triệt để vòng lặp cụt đường `install` / `update` / `self update`**:
   - **`visup install <ver|channel>`** *(alias `visup toolchain install`)*: mặc định **tải trực tuyến** từ GitHub Releases (kênh qua `channel-<kênh>.json` hoặc phiên bản `0.7.0` qua tag `v0.7.0` + `SHA256SUMS` + Ed25519); vẫn hỗ trợ `--from-dir`/`--from-archive` cho air-gapped; tự đặt `default_toolchain` nếu chưa có.
   - **`visup update [<channel>]`**: gọi trần cập nhật mọi kênh đang dùng (`stable` mặc định), **không lỗi 404** khi `default` là số phiên bản; **idempotent** (so version/SHA trước khi tải, đã mới nhất ⇒ in rõ và thoát 0).
   - **`visup check`**: kiểm tra bản mới cho kênh đang cài và `visup` mà chưa tải.
   - **`visup self update`**: mặc định 1 lệnh tự tra bản mới nhất từ `channel-stable.json` (kênh v2) + kiểm `SHA256SUMS`/Ed25519 + thay binary an toàn (kể cả `.old` trên Windows); vẫn giữ `--from-file`/`--url` cho mirror/offline.
   - **Auto-install thông minh trong proxy `vis`**: khi dự án có `vis.toml [toolchain]` chưa cài trên máy — nếu `auto_install = true` (hoặc `VIS_AUTO_INSTALL=1`) ⇒ tự tải, verify và `exec`; mặc định `false` ⇒ báo lỗi gọn gợi ý đúng lệnh `visup install <ver>`.
3. **Chẩn đoán môi trường sống tách biệt hợp đồng `vis doctor`**:
   - Giữ nguyên hợp đồng **tất định chỉ compile-time** của `vis doctor [--json]` (`crates/vis-cli/src/cli/doctor.rs`).
   - Cung cấp **`visup doctor`** (và tuỳ chọn `vis doctor --env`) báo rõ `$VIS_HOME`, `visup` version + `(+net-sig)`, toolchain active + nguồn chọn, trạng thái shim `vis`, `vis.toml` hiện tại và tình trạng kho `$VIS_HOME/store/pkg`.
4. **Khoá kín dây chuyền đóng gói Release (`visup-channel2` + `--with-visup` + installer + VS Code)**:
   - **Định dạng kênh sạch `visup-channel2`** trong `bin/vis-release-assets`: giữ `"version": "<ver>"` cấp 1 (cho `install.sh` đọc nhanh bằng POSIX `sed`), có đủ `targets[triple] = { vis: { url, archive, sha256, size }, visup: { url, file, sha256, size } }` đối chiếu chéo `SHA256SUMS` ⇒ một nguồn sự thật duy nhất cho `visup`, `visup self update`, `visup check` và `install.sh`/`install.ps1`.
   - **`bin/vis-release --with-visup` & kiểm `--features net-sig`**: build tự động `cargo build --release -p vis-up --features net-sig --bin visup` cùng bộ `vis` vào `--pack-dir`; `visup --version` báo rõ `(+net-sig)` và `bin/vis-release-assets` xác minh binary host.
   - **Chuẩn hoá `install.sh` & `install.ps1`**:
     - Thuần `${VIS_HOME:-$HOME/.vis}` (Windows `%USERPROFILE%\.vis`).
     - Gọi trực tiếp `VIS_HOME="$HOME_DIR" "$DEST" install "$VERSION"` (xoá sạch mẹo giả kênh `update stable --dist-server .../v<ver>`).
     - `install.sh` chọn tệp profile theo `$SHELL` hiện hành (vd `~/.zshrc` trên macOS/zsh) và in rõ lệnh nạp `PATH`; `install.ps1` thay `visup.exe` an toàn qua `.old`.
   - **Đồng bộ VS Code extension (`editors/vscode/`)**:
     - `extension.js`: thuần `configuredPath` → `$VIS_HOME/bin/vis` → `~/.vis/bin/vis` → `PATH` (cập nhật smoke trong `bin/vis-vscode-check`).
     - `syntaxes/viscript.tmLanguage.json` (làm ở `ST-879`): thêm `from`, `as`, `pub(test)`, `bench`, `assert_eq`/`assert_ne`/`assert_err`, `ProcOut`/`SqlValue`/`RowSet`, `weak`; sửa regex tên hàm `test fn`/`bench fn`; gỡ `alias`/`newtype`.
   - Viết lại sạch toàn bộ tài liệu `docs/VISUP.md`, `docs/SPEC.md` §8–§9, `README.md`, hướng dẫn 5 ngữ web.

---

## 3. Lộ trình Thi công 3 lát (`ST-880` → `ST-880b` → `ST-880c`, sau `ST-879`)

| Lát | Phạm vi bàn giao chính xác | Cổng & Test đỏ-trước bắt buộc |
|---|---|---|
| **`ST-880`**<br>*`vis.toml` duy nhất + `$VIS_HOME` Atomic Store + `vis.lock` v4 (0 `files[]`) + Strict Loader + `vis bundle` v2* | Parser `vis.toml` sạch (`[package]` + `include`/`exclude`, `[toolchain]`, `[dependencies]` + `path`/`registry`/`url`/`package`, `[dev-dependencies]`, `[caps]`, `[trust]`, `[diagnostics]` 5 ngữ, `[workspace]` + `[workspace.dependencies]`); một gốc duy nhất `$VIS_HOME` (`~/.vis`, bỏ `VISUP_HOME`/`~/.visup`) + Global Store bất biến ghi nguyên tử (`tmp/ -> rename` + `.vis-tree.sha256` + read-only); **`vis.lock` v4 TOML gọn không `files[]`** với `[root]` & `deps = ["alias = name@ver"]` (xoá sạch JSON/v1/v2/v3/`migrate`/`manifest.json`); **`vis-loader` v2** cách ly phụ thuộc nghiêm ngặt (cấm phantom dep ⇒ `VS0706`, chặn `[dev-dependencies]` ở sản phẩm ⇒ `VS0301`, **đa major song song** cô lập theo `mod_id` `pkg/<name>@<ver>/...`, đọc live `path`/`./vendor/`/Global Store); **`vis bundle` v2** (đóng `vis.toml` + gom gói vào `vendor/` trong `.visb`, chạy không tham số); `vis init`, `vis new` sinh `vis.toml`, chạy không tham số `vis run`/`check`/`fmt`/`test`/`bench`/`doc` (kèm `-p <member>` cho workspace). | Test đỏ-trước: `vis init` & `vis new` chạy xanh không tham số; `path = "../mylib"` live-reload 0 copy; phantom dep bị `VS0706`; `[dev-dependencies]` xanh trong `test fn` và bị `VS0301` trong `main.vis`; hai major `web@1.x` và `web@2.x` cùng chạy xanh parity interp≡VM; `vis.lock` v4 không có `files[]`, ghi 2 lần byte-identical, từ chối lock v3/JSON; `vis bundle` chạy `vis run app.visb` xanh trong thư mục sạch không có `$VIS_HOME`; `[workspace]` + `-p <member>`; `[diagnostics] lang = "zh"/"ko"`; `gate --fast` + `vis-diff 100k lech=0`. |
| **`ST-880b`**<br>*CLI 2 từ + MVS Multi-Major + `url`/`github:` + Sparse Index `.tar.gz` + Auto-sync + `pack`/`publish`/`vendor`* | Đưa lệnh hằng ngày lên cấp 1: **`vis add`**, **`vis remove`**, **`vis sync`** *(alias `vis install`)*, **`vis update`** (giữ chuyển tiếp mỏng `vis pkg add|remove|install|sync|update`); nâng MVS hỗ trợ **Multi-Major Coexistence** theo `(name, compat_major)` tách `dependencies`/`dev-dependencies`; hỗ trợ 4 nguồn đồng nhất: `path`, **`url` `.tar.gz` trực tiếp + viết tắt `github:owner/repo@tag`** (tự strip thư mục gốc GitHub, ghim `archive_sha256` + `tree_sha256`), **Sparse Index (`vispkg-sparse2`, ETag 304) + `.tar.gz`** (`flate2` đã có, 0 dep mới, bỏ `index.json` & `.tar.b64`), và Sparse Index cục bộ; **auto-sync minh bạch** khi `vis run`/`test`/`check`/`bench` (fail-closed với `--offline`/`--frozen`/`--locked`); `vis pkg pack` đọc thẳng `vis.toml` (`include`/`exclude`, 0 `manifest.json`), `publish`, `vendor`, `outdated`, `verify`, `keygen`, `gc`; gỡ cờ legacy `--vm`; thêm `vis.toml` + bộ unit test `vis test` cho `web/server/lib/*.vis`. | Test đỏ-trước: mock HTTPS server test `vis add github:user/repo@v0.1.0` (strip root dir + ghim hash), Sparse Index + `.tar.gz` + Ed25519 + ETag 304, đa major `A→c@1` + `B→c@2` giải xanh đồng thời; `git-clone-like` chạy thẳng `vis run` auto-sync vào Global Store (và `--frozen` chặn khi thiếu); luồng `keygen → pack (0 manifest.json) → publish → vis add → vis sync → vendor → --frozen → vis remove → gc` PASS 100%; từ chối path-traversal/symlink/sai chữ ký (`VS0708`); `web/server` test xanh; `gate --fast` + `vis-diff 100k lech=0`. |
| **`ST-880c`**<br>*`visup` v2 sạch 0-legacy + `visup-channel2` + Release Packaging + Viết lại sạch toàn bộ tài liệu* | `visup` v2 thuần `$VIS_HOME` (**bỏ `VISUP_HOME`, `~/.visup`, `vis-toolchain.toml`, `.vis-version`**), phân giải 4 bậc từ `vis.toml [toolchain]`; **`visup install <ver|channel>` tải online**; `visup update` idempotent không lỗi 404; `visup check`; `visup self update` 1 lệnh mặc định; `visup doctor` + `visup --version` hiển thị `(+net-sig)`; `auto_install` tuỳ chọn; định dạng kênh **`visup-channel2`** (đủ `vis` + `visup`) trong `bin/vis-release-assets` + `bin/vis-release --with-visup`; chuẩn hoá `install.sh`/`install.ps1` (thuần `$VIS_HOME`, `$SHELL` PATH, thay `.old` Windows, gọi thẳng `visup install`) & VS Code `extension.js` (thuần `$VIS_HOME` → `PATH` + cập nhật `bin/vis-vscode-check`); viết lại sạch `docs/VISUP.md`, `docs/SPEC.md` §8–§9, `README.md`, hướng dẫn 5 ngữ web. | Test đỏ-trước: mock HTTPS server test `visup install 0.7.0` + `visup install stable` + `visup update` idempotent + `visup check` + `visup self update` (từ `visup-channel2`) + `visup doctor` + `vis.toml [toolchain]` + `auto_install`; `bin/vis-release-assets` self-test `visup-channel2`; `bin/vis-vscode-check` (`VIS_HOME`); `test/visup/install_test.sh` PASS; `vis-docs-check` + `doc-examples` + `gate --fast` + `clippy --workspace --all-targets -D warnings` (3 OS) + `vis-targets --wasm`. |

---

## 4. Kế hoạch Đóng gói Phát hành tiếp theo: **`v0.7.0`** (`ST-881` → `ST-882`, `VD-902`/`VD-903`)

### 4.1 Chốt phiên bản **`v0.7.0`** (chưa nhảy `v1.0.0`)
- Đợt sau `v0.6.0` bao gồm **3 cải tổ lớn bẻ gãy hoàn toàn 0-legacy**: Module v2.1 (`/` + `pub use` + `pub(test)`), mở rộng thư viện chuẩn Sản xuất (+36 hàm `420 → 456/29` + `API-CODES 59`), và Hệ sinh thái Quản lý Gói/`visup` v2 sạch từ đầu (`ADR-026` / `VD-903`).
- Phát hành **`v0.7.0`** trước để người dùng và dự án dogfood (`web/server`, bộ `examples/`) trải nghiệm thực tế toàn bộ công thái học mới trước khi đóng băng cam kết ổn định dài hạn ở **`v1.0.0`**.

### 4.2 Checklist đóng gói phát hành **`v0.7.0`** (chỉ chạy sau khi chủ dự án duyệt mở `ST-881..882`)
1. **Đồng bộ phiên bản & cache key (`ST-881`)**:
   - Bump `0.6.0 → 0.7.0` đồng nhất ở `Cargo.toml` workspace và `editors/vscode/package.json` (`bin/vis-release-assets` kiểm khớp chặt).
   - Cập nhật hằng khoá cache bytecode `PHIEN_BAN` (vô hiệu toàn bộ cache cũ của `v0.6.0`).
   - Cập nhật đầy đủ `docs/COMPATIBILITY.md` (chuyển sang `v0.7.0`, `LOCK_PHIEN_BAN = 4`, đường dẫn `/`, `$VIS_HOME`, `visup-channel2`, `API-STD 456/29`, `API-CODES 59`) và mục `v0.7.0` trong `CHANGELOG.md`.
2. **Pre-Freeze 3-OS (`ST-881`, `VD-288`)**:
   - `clippy --workspace --all-targets -- -D warnings` trên cả 3 OS (`ps`, `mps`, `psvn`), `vis-targets --wasm` (`390+30+404×2`), soak 24h + fuzz 8h + `vis-diff 100k lech=0`.
   - Đóng băng mốc mã nguồn `H_code` (tách riêng commit `[ST-00]` tài liệu).
3. **Đóng gói & Smoke 3 máy (`ST-882`)**:
   - Build & stage `vis` + `visup --features net-sig` trên cả 3 OS bằng `bin/vis-release --with-visup`; đóng gói VSIX bằng `bin/vis-vscode-pack`.
   - Sinh `SHA256SUMS` + `channel-stable.json` (`visup-channel2` gồm cả `vis` lẫn `visup`) + ký Ed25519 bằng `bin/vis-release-assets`.
   - Smoke end-to-end 3 máy thật trên artifact release: `install.sh`/`install.ps1` → `visup doctor` → `vis new` → `vis add` (cả `path`/`url`/Sparse Index) → `vis run` auto-sync → `vis test` → `vis bench` → `vis bundle` & `vis run app.visb` ngoại tuyến; dựng lại site 5 ngữ bằng `bin/vis-web-build`.
   - **Dừng chờ xác nhận cuối của chủ dự án** trước khi tạo annotated tag `v0.7.0`, đăng GitHub Release và triển khai website.
