<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-026: Tái thiết kế hệ sinh thái dự án, quản lý gói, `vis.lock` v4 và `visup` v2 cho ViScript `v0.7.0`

## Tóm tắt

Tài liệu này đề xuất và ghi nhận quyết định tái thiết kế toàn diện hệ sinh thái dự án và quản lý gói của ViScript cho bản phát hành `v0.7.0`. Quyết định cốt lõi là loại bỏ hoàn toàn các cơ chế di sản, thiết lập `vis.toml` làm nguồn sự thật duy nhất cho dự án và gói, thay thế `vis.lock` các thế hệ trước bằng định dạng v4 (TOML, gọn, có đồ thị phụ thuộc tường minh), hợp nhất cấu hình và kho lưu trữ vào một gốc `$VIS_HOME` duy nhất, đồng thời chuẩn hóa công cụ dòng lệnh (`vis`, `vis pkg`, `visup`) và quy trình đóng gói phát hành. ADR này thay thế hoàn toàn `ADR-011` và `ADR-013`.

## Bối cảnh

### 1. Các điểm nghẽn kỹ thuật trước `v0.7.0`

Khảo sát thực trạng triển khai tại `crates/vis-pkg/src/pkg/{mod.rs,lenh.rs,vis_toml.rs,khoa.rs,goi.rs,nguon.rs,resolver.rs,registry_http.rs,tar_b64.rs,gc.rs}`, `crates/vis-loader/src/{lock_meta.rs,modules/nap.rs,modules/duong_dan.rs}`, `crates/vis-cli/src/{main.rs,cli/{new.rs,run.rs,check.rs,bundle.rs,doctor.rs}}`, `crates/vis-up/src/{cli.rs,resolve.rs,self_cmd.rs,proxy.rs}`, `bin/vis-release`, `bin/vis-release-assets`, `editors/vscode/{package.json,extension.js,syntaxes/viscript.tmLanguage.json}`, `install.sh`/`install.ps1`, `docs/COMPATIBILITY.md` cho thấy 12 điểm nghẽn chính:

1. **`vis.toml` chưa là nguồn sự thật duy nhất**: `vis new` không tạo `vis.toml`; `vis pkg add`/`remove`/`update` chỉ tác động `vis.lock` mà không cập nhật `vis.toml`; bộ phân tích `vis_toml.rs` chỉ nhận ba dạng khai báo và dễ lỗi khi chuỗi chứa dấu phẩy; thiếu hỗ trợ `[dev-dependencies]`, `path`, `url`, `[workspace]`.
2. **Tồn tại `manifest.json` thủ công cho từng gói**: người phát triển gói phải duy trì tệp `manifest.json` và tự liệt kê SHA-256 từng tệp, làm tăng chi phí và rủi ro sai lệch.
3. **Thiếu cơ chế chia sẻ gói khi chưa có registry trung tâm `pkg.vifast.org`**: nếu chỉ dựa vào registry và `path`, người dùng không thể cài gói từ GitHub một cách trực tiếp; cần nguồn `url` `.tar.gz` và cú pháp rút gọn `github:owner/repo@tag`.
4. **`vis.lock` cồng kềnh và khó đối soát**: định dạng JSON một dòng, nhúng toàn bộ danh sách `files[]`, gây phình tệp và khó đọc diff Git; đồng thời còn phải gánh mã di trú v1/v2/v3.
5. **Nhân bản kho gói theo từng dự án và thiếu cơ chế khóa đồng thời an toàn**: `.vis/store` và `.vis/pkg` bị nhân bản trong từng kho mã; nhiều dự án tạo nhiều bản sao; thiếu cơ chế ghi nguyên tử an toàn đa tiến trình.
6. **Phân mảnh cấu hình và thư mục công cụ**: cùng tồn tại `~/.visup`/`VISUP_HOME`, `.vis/`, `vis-toolchain.toml`, `.vis-version`, làm tăng độ phức tạp vận hành.
7. **Thiếu cách ly phụ thuộc và không xử lý được xung đột đa major**: `vis-loader` đọc phẳng `Vec<GoiKhoa>` cho phép phụ thuộc “bóng ma” (phantom dependency); `resolver.rs` trả lỗi cứng `VS0704` khi xảy ra xung đột major như `http ^1.0` và `http ^2.0`.
8. **Trải nghiệm lệnh chưa thuận tiện**: `vis pkg install` không tải mạng; thao tác hằng ngày phải gõ lệnh dài (`vis pkg add`); dự án mới `git clone` không tự đồng bộ phụ thuộc.
9. **Giao thức registry lỗi thời**: tải `index.json` nguyên khối và gói `.tar.b64` làm tăng kích thước truyền tải (4–6 lần).
10. **Vòng lặp cụt đường của `visup` và kênh `visup-channel1`**: `visup install <ver>` không tải mạng được; `visup update` báo 404 khi mặc định là phiên bản; `visup self update` đòi `--url`/`--sha256` thủ công.
11. **`vis bundle` không tương thích với mô hình kho toàn cục**: chỉ nhận `vis.lock`/`.vis`/`.vish` và đọc `.vis/pkg/`, nên sẽ gãy khi chuyển sang Global Store.
12. **Rủi ro từ quy trình đóng gói thủ công**: build `visup --features net-sig` thủ công, `install.sh` cập nhật `.profile` nhưng bỏ sót `~/.zshrc` trên macOS, `editors/vscode/` có thành phần lỗi thời; cần tự động hóa dây chuyền phát hành.

### 2. Ràng buộc và tiền đề

- ViScript chưa phát hành ổn định `v1.0`; do đó `v0.7.0` được phép thực hiện thay đổi phá vỡ tương thích để đạt trạng thái thiết kế sạch.
- Ràng buộc kỹ thuật của quyết định: **0** `unsafe`; **0** phụ thuộc Cargo bên thứ ba mới (tái sử dụng `flate2` `rust_backend`, `sha2`, `ring`, `rustls`, `webpki-roots` đã có trong `Cargo.lock` và `vis-http`); **0** thay đổi `VBC1 VERSION = 2`, `Value = 32B`; giữ `R8 ≤ 40`, R1-mềm = 0.

## Quyết định

### Quyết định 1: Thiết lập mô hình “0-legacy” cho `v0.7.0`

Hệ sinh thái dự án/gói của ViScript `v0.7.0` được thiết kế lại theo hướng sạch hoàn toàn, không duy trì lớp tương thích ngược với các cơ chế nửa vời trước đó. Các cơ chế bị loại bỏ gồm: `manifest.json` gói, `vis.lock` JSON/v1/v2/v3 cùng mã di trú tương ứng, `VISUP_HOME`, `~/.visup`, `vis-toolchain.toml`, `.vis-version`, `.vis/store`/`.vis/pkg` trong kho dự án, kênh/định dạng phân phối cũ không đáp ứng yêu cầu mới.

### Quyết định 2: Hợp nhất cấu hình và lưu trữ vào một gốc `$VIS_HOME`

- Chỉ sử dụng một gốc cấu hình/lưu trữ: `$VIS_HOME` (mặc định `~/.vis`, Windows `%USERPROFILE%\.vis`).
- Cấu trúc chuẩn gồm: `settings.toml`, `bin/` (`visup`, `vis` shim), `toolchains/`, `channels/`, `store/tmp/`, `store/pkg/`, `cache/index/`, `cache/downloads/`, `cache/bytecode/`.
- Kho gói toàn cục `$VIS_HOME/store/pkg/<name>@<ver>-<tree_sha16>/` là kho bất biến (read-only, có `.vis-tree.sha256`).
- Ghi kho phải an toàn đa tiến trình theo cơ chế: giải nén vào `$VIS_HOME/store/tmp/<pid>-<rand>/` → chuẩn hóa và kiểm tra an toàn đường dẫn → tính `tree_sha256 = SHA256("vispkg2\n" + Σ sorted(relpath + "\0" + file_sha256 + "\n"))` → đối chiếu `vis.lock` → ghi `.vis-tree.sha256` và đặt quyền chỉ đọc (`0555`/`0444`) → `rename` nguyên tử sang đích; nếu đích đã tồn tại thì dùng đích và xóa thư mục tạm.
- Mỗi dự án chỉ duy trì `vis.toml` và `vis.lock`, không có thư mục ẩn `.vis/`.
- `vis-loader` nạp `use pkg/<alias>[/<submod>]` theo thứ tự: (1) cây nguồn `path` (live-read, không copy), (2) `./vendor/<name>@<ver>/` khi chạy vendored/offline/frozen hoặc từ `.visb`, (3) `$VIS_HOME/store/pkg/<name>@<ver>-<tree_sha16>/` (kiểm toàn vẹn sâu khi `vis pkg verify` hoặc `--verify-store`).

### Quyết định 3: `vis.toml` là nguồn sự thật duy nhất cho dự án và gói

- Loại bỏ hoàn toàn `manifest.json`.
- Bộ phân tích TOML thuần Rust trong `crates/vis-pkg/src/pkg/vis_toml.rs` hỗ trợ các cấu trúc cần thiết (mảng nhiều dòng, chuỗi có dấu phẩy/escape, comment cuối dòng, inline table, `[[...]]`) mà không thêm phụ thuộc ngoài.
- Các khối thông tin chính: `[package]` (bao gồm `name`, `version`, `entry`, `license`, `description`, `include`, `exclude`), `[toolchain]` (`vis`), `[dependencies]`, `[dev-dependencies]`, `[caps]`, `[trust]`, `[diagnostics]` (`lang` gồm `vi|en|ja|zh|ko`), `[workspace]`, `[workspace.dependencies]`.
- Quy ước tên gói: `[a-z][a-z0-9_-]*` (1..=64 ký tự, không `/`, không trùng std/pkg); dấu `-` ánh xạ sang `_` khi nhập; khuyến nghị xuất khẩu qua `pub use` / `pub from ... use` tại `src/lib.vis`.
- Ràng buộc an toàn khi tìm `vis.toml`: parent-walk tối đa 8 bậc, dừng tại `.git` / `$HOME` / gốc, chặn symlink thoát biên.
- Nguồn phụ thuộc hỗ trợ khai báo `path`, `url`, `github:owner/repo@tag` (mở rộng thành URL archive GitHub), registry, bí danh `package` để đồng tồn tại đa major.

### Quyết định 4: Chuẩn hóa `vis.lock` v4 (TOML, không `files[]`, đồ thị tường minh)

- Định dạng khóa phụ thuộc là TOML v4 (`lock_version = 4`), tự sinh bởi `vis`, không chỉnh sửa tay.
- Trường dữ liệu chính: `manifest_hash`, `checksum_db`, `[root]` (`deps`, `dev_deps`), các mục `[[package]]` với `name`, `version`, `source`, `entry`, `archive_sha256` (khi có), `tree_sha256` (khi có), `sig` (khi có), `deps` (khi có).
- Loại bỏ hoàn toàn `files[]` trong lock; chỉ lưu `archive_sha256` + `tree_sha256` (Merkle root) và đồ thị phụ thuộc.
- Đồ thị phụ thuộc tường minh bằng `deps = ["alias = name@ver"]`:
  - **Cách ly phụ thuộc nghiêm ngặt**: mã chỉ được `use pkg/<alias>` nếu alias nằm trong `deps` của gói/gốc tương ứng; phụ thuộc bắc cầu không khai báo bị chặn (`VS0706`, gợi ý `vis add <tên>`).
  - **Đồng tồn tại đa major**: bộ giải MVS hợp nhất theo khóa `(name, compat_major)` (major ≥ 1 là `(major, 0)`, `0.x` là `(0, minor)`); trong cùng compat major chọn một bản nhỏ nhất không bị `yanked` (tất định, có quay lui khi ngõ cụt; xung đột báo `VS0704` với chuỗi xung đột). Các major khác nhau cùng tồn tại và được cô lập theo `mod_id` (`pkg/<name>@<ver>/...`).
  - Monorepo workspace dùng một `vis.lock` chung ở gốc, có thể có `[workspace_member.<name>]` cho `deps`/`dev_deps` riêng.
- Loại bỏ mã di sản: JSON một dòng, `TepKhoa`/`files[]` trong lock, `so_phien_ban()`, `nang_cap_lock()`, `doc_lock_cho_migrate()`, `vis pkg migrate`. Lock `< 4` hoặc JSON cũ bị từ chối rõ (`VS0706`, yêu cầu tạo lại bằng `vis sync`).

### Quyết định 5: Thống nhất bốn nguồn gói và giao thức phân phối

1. **`path`** (`{ path = "../mylib" }`): đọc trực tiếp cây nguồn, live-read, không copy; `vis pkg publish` chặn phụ thuộc `path` không khai kèm `version` registry (`VS0706`).
2. **`url` `.tar.gz` trực tiếp và `github:owner/repo@tag`**: hỗ trợ dùng ngay không cần registry trung tâm. `vis add github:alice/vis-jsonrpc@v0.2.0` mở rộng thành URL archive GitHub; hệ thống tải qua `vis-http` (HTTPS `rustls` + `webpki-roots`, cấm hạ cấp HTTP), nhận diện và bóc thư mục gốc archive GitHub, đọc `vis.toml` để lấy metadata/deps, kiểm an toàn tar (chống path-traversal/symlink/hardlink/device/zip-bomb ≤ 16 MiB / 4.096 tệp), tính và ghim `archive_sha256` + `tree_sha256` vào `vis.lock`. Mọi lần cài/chạy sau xác thực theo hash đã ghim. Chữ ký Ed25519 cho nguồn URL chỉ bắt buộc khi `--require-sig` (VD-914): loopback kèm `--allow-unsigned-local` được miễn; nếu có `sig` ghim trong lock và có khóa tin cậy thì xác minh (sai ⇒ `VS0708`); chỉ có `[trust].keys` không tự ép chữ ký cho nguồn URL.
3. **Sparse Index (`vispkg-sparse2`) + `.tar.gz` qua HTTPS**: bố cục index theo độ dài tên gói (`index/1/...`, `index/2/...`, `index/3/<c0>/...`, `index/<c0c1>/<c2c3>/...`); mỗi tệp chỉ chứa phiên bản của một gói (`format: "vispkg-sparse2"`, `name`, `versions[...]` với metadata, `archive`, `archive_sha256`, `tree_sha256`, `signature_ed25519`, `yanked`). Hỗ trợ `ETag` / `If-None-Match` (`304 Not Modified`) tại `$VIS_HOME/cache/index/`. Chữ ký Ed25519 trên thông điệp chuẩn `vispkg-sig2:<name>@<version>:<archive_sha256>:<tree_sha256>`; bắt buộc cho HTTPS trừ `--allow-unsigned-local` với registry cục bộ/loopback; hỗ trợ xoay khóa (`[trust].keys` / `--registry-key` / `VIS_PKG_KEYS`) và SumDB tùy chọn (`VIS_SUMDB_URL`). Giải nén dùng `flate2` (`rust_backend`, đã có); bỏ `index.json` nguyên khối và `.tar.b64`.
4. **Sparse Index cục bộ** (`--registry ./my-reg`): dùng cùng cấu trúc Sparse Index + `.tar.gz` cho kiểm thử và triển khai nội bộ.

### Quyết định 6: Chuẩn hóa CLI theo công thái học 2 từ và tự đồng bộ phụ thuộc

**Nhóm lệnh dự án/gói cấp 1:**

| Lệnh | Hành vi được chấp nhận |
|---|---|
| `vis init [--lib\|--bin]` | Khởi tạo `vis.toml` (và `.gitignore` nếu chưa có), không ghi đè mã nguồn. |
| `vis new <dir> [--template bin\|lib\|cli\|http\|etl]` | Tạo dự án chuẩn kèm `vis.toml`, mã nguồn Module v2.1 (`/` + `pub use` ở `lib`) và `test fn`. |
| `vis add <spec> [--dev] [--path <dir>] [--url <https://...>] [--as <alias>] [--registry <url\|dir>]` | Nhận `<tên>[@req]`, `github:<owner>/<repo>@<tag>`, `--path`, `--url`; giải MVS; tải/xác thực vào Global Store; cập nhật nguyên tử `vis.toml` và `vis.lock`. |
| `vis remove <tên>` | Gỡ khỏi `vis.toml` (`[dependencies]`/`[dev-dependencies]`), giải lại để cắt dep mồ côi, cập nhật `vis.lock`. |
| `vis sync` *(alias `vis install`)* `[--locked \| --frozen \| --offline]` | Đồng bộ `vis.toml` + `vis.lock` vào `$VIS_HOME/store/pkg/` (tự tải gói thiếu); `--locked` chặn lệch `vis.toml`; `--frozen` chặn lệch và mạng. |
| `vis update [<tên>]` | Giải lại MVS trong phạm vi `vis.toml` (soft-pin gói khác khi nêu `<tên>`), cập nhật `vis.lock` + Global Store. |
| `vis run` / `check` / `test` / `bench` / `fmt` / `doc` `[-p <member>] [--offline\|--locked\|--frozen]` | Chạy không cần nêu tên tệp trong dự án có `vis.toml`; tự nạp `[caps]` và `[diagnostics].lang`; auto-sync minh bạch gói thiếu vào Global Store trước khi chạy (fail-closed khi `--offline`/`--frozen`). |

**Nhóm lệnh `vis pkg ...` (xuất bản/quản trị):** `vis pkg pack`, `vis pkg publish`, `vis pkg vendor`, `vis pkg list`, `vis pkg tree`, `vis pkg outdated`, `vis pkg verify`, `vis pkg keygen`, `vis pkg gc`; đồng thời giữ chuyển tiếp mỏng `vis pkg add|remove|install|sync|update` sang cùng hàm cấp 1. Gỡ cờ legacy `--vm`.

### Quyết định 7: `vis bundle` v2 tạo gói `.visb` tự chứa

- `vis bundle` v2 chấp nhận `vis.toml` trong whitelist và hỗ trợ gọi không tham số (`vis bundle [-o <out.visb>]`) trong dự án.
- Gói `.visb` gom `vis.toml`, `vis.lock` và toàn bộ phụ thuộc vào `vendor/<name>@<ver>/...` (kể cả `path` dep) sau khi kiểm tra `tree_sha256`, chặn symlink/path-traversal.
- Khi chạy `vis run app.visb`, `vis-loader` đọc trực tiếp `vis.toml` + `vis.lock` + `vendor/` trong `.visb`, đảm bảo chạy ngoại tuyến tự chứa.

### Quyết định 8: `visup` v2 và hạ tầng đóng gói phát hành

- **Một gốc `$VIS_HOME`**: bỏ `VISUP_HOME`, `~/.visup`, `vis-toolchain.toml`, `.vis-version`.
- **Phân giải toolchain 4 bậc**: (1) `+<spec>` (`vis +0.7.0 run`), (2) `VIS_TOOLCHAIN`, (3) `visup override set <spec>`, (4) `vis.toml` (`[toolchain] vis = "..."`, parent-walk an toàn), (5) `default_toolchain` trong `$VIS_HOME/settings.toml`.
- **Hành vi lệnh**: `visup install <ver|channel>` (alias `visup toolchain install`) tải trực tuyến mặc định từ GitHub Releases (kênh qua `channel-<kênh>.json` hoặc phiên bản qua tag `v<ver>` + `SHA256SUMS` + Ed25519), vẫn hỗ trợ `--from-dir`/`--from-archive`; `visup update [<channel>]` idempotent, không lỗi 404 khi default là số phiên bản; `visup check` kiểm tra bản mới; `visup self update` mặc định tự tra bản mới từ `channel-stable.json` (kênh v2), kiểm `SHA256SUMS`/Ed25519, thay binary an toàn (kể cả `.old` trên Windows), vẫn giữ `--from-file`/`--url`.
- **Auto-install**: khi toolchain trong `vis.toml [toolchain]` chưa cài, proxy `vis` chỉ tự tải/verify/exec nếu `auto_install = true` hoặc `VIS_AUTO_INSTALL=1`; mặc định `false` và báo lỗi gợi ý `visup install <ver>`.
- **Chẩn đoán**: giữ `vis doctor [--json]` là kiểm tra compile-time tất định; bổ sung `visup doctor` (và tùy chọn `vis doctor --env`) để báo `$VIS_HOME`, phiên bản `visup` (có `(+net-sig)`), toolchain active và nguồn chọn, trạng thái shim, `vis.toml` hiện tại, tình trạng `$VIS_HOME/store/pkg`.
- **Đóng gói phát hành**: định dạng kênh sạch `visup-channel2` (giữ `"version"` cấp 1, có `targets[triple]` cho cả `vis` và `visup`, đối chiếu chéo `SHA256SUMS`) là nguồn sự thật cho `visup`, `visup self update`, `visup check`, `install.sh`/`install.ps1`. `bin/vis-release --with-visup` build `vis` + `visup --features net-sig`; `bin/vis-release-assets` xác minh binary host. `install.sh`/`install.ps1` chuẩn hóa theo `$VIS_HOME`, chọn profile theo `$SHELL`, gọi trực tiếp `visup install "$VERSION"`, thay thế `.old` an toàn trên Windows. VS Code extension đồng bộ đường dẫn `$VIS_HOME/bin/vis` → `~/.vis/bin/vis` → `PATH`; cú pháp/tmLanguage cập nhật theo kế hoạch ST-879.

### Quyết định 9: Lộ trình thi công và phát hành

Thi công theo ba lát sau `ST-879`:

| Lát | Phạm vi quyết định | Cổng nghiệm thu chính |
|---|---|---|
| **ST-880** | `vis.toml` duy nhất + `$VIS_HOME` Atomic Store + `vis.lock` v4 (không `files[]`) + Strict Loader + `vis bundle` v2; parser `vis.toml` mở rộng; `vis init`/`vis new` sinh `vis.toml`; chạy không tham số `vis run`/`check`/`fmt`/`test`/`bench`/`doc` (kèm `-p <member>`). | `vis init`/`vis new` chạy xanh không tham số; `path` live-reload 0 copy; phantom dep ⇒ `VS0706`; `[dev-dependencies]` xanh trong `test fn` và bị `VS0301` trong `main.vis`; đa major `web@1.x`/`web@2.x` chạy xanh parity interp≡VM; `vis.lock` v4 không có `files[]`, ghi 2 lần byte-identical, từ chối lock v3/JSON; `vis bundle` chạy `vis run app.visb` trong thư mục sạch không có `$VIS_HOME`; workspace `-p <member>`; `[diagnostics] lang = "zh"/"ko"`; `gate --fast` + `vis-diff 100k lech=0`. |
| **ST-880b** | CLI 2 từ + MVS Multi-Major + `url`/`github:` + Sparse Index `.tar.gz` + auto-sync + `pack`/`publish`/`vendor`; lệnh cấp 1 `vis add/remove/sync/update`; chuyển tiếp mỏng `vis pkg ...`; Sparse Index `vispkg-sparse2` + ETag 304; gỡ cờ legacy `--vm`; thêm `vis.toml` + unit test cho `web/server/lib/*.vis`. | Mock HTTPS server kiểm thử `vis add github:user/repo@v0.1.0`, Sparse Index + `.tar.gz` + Ed25519 + ETag 304, đa major giải xanh đồng thời; auto-sync khi `vis run` và `--frozen` chặn khi thiếu; luồng `keygen → pack (0 manifest.json) → publish → vis add → vis sync → vendor → --frozen → vis remove → gc` PASS; từ chối path-traversal/symlink/sai chữ ký (`VS0708`); `web/server` test xanh; `gate --fast` + `vis-diff 100k lech=0`. |
| **ST-880c** | `visup` v2 sạch 0-legacy + `visup-channel2` + release packaging + viết lại tài liệu; `visup install/update/check/self update/doctor`; `auto_install`; chuẩn hóa `install.sh`/`install.ps1`/VS Code; cập nhật `docs/VISUP.md`, `docs/SPEC.md` §8–§9, `README.md`, hướng dẫn 5 ngữ web. | Mock HTTPS server kiểm thử `visup install 0.7.0`/`stable`, `visup update` idempotent, `visup check`, `visup self update`, `visup doctor`, `vis.toml [toolchain]`, `auto_install`; `bin/vis-release-assets` self-test `visup-channel2`; `bin/vis-vscode-check` (`VIS_HOME`); `test/visup/install_test.sh` PASS; `vis-docs-check` + `doc-examples` + `gate --fast` + `clippy --workspace --all-targets -D warnings` (3 OS) + `vis-targets --wasm`. |

Kế hoạch phát hành tiếp theo là **`v0.7.0`** (sau `v0.6.0`), không nhảy thẳng lên `v1.0.0`, nhằm cho phép kiểm chứng thực tế các thay đổi lớn (Module v2.1, mở rộng thư viện chuẩn, hệ sinh thái gói/`visup` v2) trước khi đóng băng cam kết ổn định dài hạn ở `v1.0.0`. Quy trình phát hành (`ST-881` → `ST-882`, theo `VD-902`/`VD-903`) gồm: đồng bộ phiên bản/cache key/tài liệu; Pre-Freeze 3-OS (`VD-288`); đóng gói và smoke 3 máy với artifact release; chỉ tạo tag `v0.7.0`, đăng GitHub Release và triển khai website sau khi chủ dự án xác nhận.

## Lý do và phương án thay thế

### 1. Lý do lựa chọn phương án

- **Tính nhất quán của mô hình cấu hình**: một nguồn sự thật (`vis.toml`) và một gốc lưu trữ (`$VIS_HOME`) giảm phân mảnh trạng thái, giảm lỗi đồng bộ và đơn giản hóa suy luận vận hành.
- **Tính tái lập và khả năng kiểm toán**: `vis.lock` v4 lưu đồ thị phụ thuộc tường minh và dấu vân tay nội dung (`archive_sha256`, `tree_sha256`) thay vì danh sách tệp dài, giúp diff Git gọn, xác minh toàn vẹn rõ ràng, và hỗ trợ phân giải tất định.
- **An toàn cung ứng phụ thuộc**: cơ chế ghim hash, kiểm tra an toàn archive, chữ ký Ed25519 (theo ngữ cảnh nguồn), Global Store bất biến và ghi nguyên tử giảm rủi ro race condition và tấn công chuỗi cung ứng.
- **Cách ly phụ thuộc đúng ngữ nghĩa**: cấm phụ thuộc bắc cầu không khai báo và hỗ trợ đồng tồn tại đa major loại bỏ lớp lỗi “phantom dependency” và bế tắc kim cương phụ thuộc.
- **Khả năng sử dụng thực tế**: lệnh 2 từ, auto-sync, hỗ trợ `path`/`url`/`github:`/registry giúp dự án dùng được ngay cả khi chưa có registry trung tâm, đồng thời giữ đường nâng cấp lên registry chuẩn.
- **Tính phát hành và vận hành đa nền tảng**: chuẩn hóa `visup` v2, kênh `visup-channel2`, installer và kiểm tra artifact giúp giảm lỗi thủ công và tăng độ tin cậy phát hành.

### 2. Phương án thay thế đã loại bỏ

| Phương án thay thế | Lý do loại bỏ |
|---|---|
| Tiếp tục duy trì tương thích với `manifest.json`, `vis.lock` v1/v2/v3/JSON và mã di trú | Làm tăng độ phức tạp mã nguồn, giữ lại nợ kỹ thuật và hành vi không nhất quán; không phù hợp mục tiêu thiết kế sạch cho `v0.7.0`. |
| Giữ kho `.vis/store`/`.vis/pkg` trong từng dự án | Gây nhân bản dung lượng, khó chia sẻ cache, khó kiểm soát toàn vẹn và dọn rác; kém hiệu quả hơn Global Store bất biến. |
| Tiếp tục dùng lock có `files[]` đầy đủ | Phình kích thước lock, diff Git kém đọc, chi phí cập nhật cao; không cần thiết khi đã có `tree_sha256` Merkle root. |
| Chỉ hỗ trợ registry trung tâm hoặc chỉ hỗ trợ `path` | Không đáp ứng nhu cầu chia sẻ sớm qua GitHub/URL và gây phụ thuộc vào hạ tầng chưa sẵn sàng. |
| Giữ mô hình lệnh dài `vis pkg ...` cho thao tác hằng ngày | Trải nghiệm kém trực quan, tăng ma sát sử dụng; không tương thích mục tiêu công thái học 2 từ. |
| Tiếp tục `visup` phụ thuộc `VISUP_HOME`/tệp cấu hình rải rác và kênh cũ | Duy trì vòng lặp cài/cập nhật cụt đường và phân mảnh nguồn sự thật cho toolchain. |

## Hệ quả

### 1. Hệ quả tích cực

- Giảm đáng kể độ phức tạp vận hành nhờ mô hình một gốc (`$VIS_HOME`) và một tệp khai báo dự án (`vis.toml`).
- Tăng tính tất định của phân giải phụ thuộc và khả năng kiểm chứng nhờ `vis.lock` v4, hash nội dung, và đồ thị phụ thuộc tường minh.
- Cải thiện an toàn (kiểm tra archive/hash/chữ ký theo ngữ cảnh, cách ly phụ thuộc, cấm phantom dependency) và độ tin cậy đa tiến trình (ghi kho nguyên tử).
- Cải thiện trải nghiệm người dùng với lệnh 2 từ, auto-sync, `vis bundle` tự chứa, và quy trình `visup`/installer nhất quán.
- Tạo nền tảng phát hành minh bạch hơn thông qua `visup-channel2`, kiểm tra chữ ký/checksum và tự động hóa artifact.

### 2. Hệ quả và chi phí

- Đây là thay đổi phá vỡ tương thích có chủ đích cho `v0.7.0`; các dự án/công cụ dựa trên định dạng và luồng cũ phải chuyển sang mô hình mới.
- Cần hoàn thành đồng bộ nhiều thành phần (parser/loader/CLI/visup/installer/VS Code/tài liệu) trước khi phát hành.
- Yêu cầu kiểm thử nghiêm ngặt trên 3 OS và các kịch bản mạng/ngoại tuyến/đa major để bảo đảm tính đúng của cơ chế mới.

### 3. Tác động vận hành và phát hành

- Bộ kiểm nghiệm và cổng chất lượng phải bao phủ các ca đỏ-trước đã nêu ở ST-880/ST-880b/ST-880c (bao gồm parity interp≡VM, auto-sync, khóa v4, bundle offline, registry mock HTTPS, chữ ký/hash).
- Phát hành `v0.7.0` yêu cầu đồng bộ phiên bản/cache key/tài liệu (`ST-881`), Pre-Freeze 3-OS (`VD-288`), đóng gói và smoke 3 máy (`ST-882`), và chỉ thực hiện tag/release/deploy sau xác nhận của chủ dự án.

## Trạng thái

**ACCEPTED** (đã chấp nhận).

- Chốt gốc bởi `VD-896`.
- Bổ sung đóng gói phát hành bởi `VD-902`.
- Đại tu sạch 0-legacy 100% cho `v0.7.0` bởi `VD-903` (Agent 0 & Chủ dự án, 2026-12-15).
- ADR này thay thế hoàn toàn `ADR-011` / `ADR-013`.
- Phạm vi thi công gắn với `ST-880` → `ST-880b` → `ST-880c` và phát hành `v0.7.0` (`ST-881..882`).

## Tham chiếu

- Tài liệu quyết định và thiết kế liên quan: `ADR-011` (bị thay thế), `ADR-013` (bị thay thế), [`ADR-024`](ADR-024-grouped-use-and-pub-test.md).
- Căn cứ khảo sát mã nguồn và công cụ: `crates/vis-pkg/src/pkg/{mod.rs,lenh.rs,vis_toml.rs,khoa.rs,goi.rs,nguon.rs,resolver.rs,registry_http.rs,tar_b64.rs,gc.rs}`, `crates/vis-loader/src/{lock_meta.rs,modules/nap.rs,modules/duong_dan.rs}`, `crates/vis-cli/src/{main.rs,cli/{new.rs,run.rs,check.rs,bundle.rs,doctor.rs}}`, `crates/vis-up/src/{cli.rs,resolve.rs,self_cmd.rs,proxy.rs}`, `bin/vis-release`, `bin/vis-release-assets`, `editors/vscode/{package.json,extension.js,syntaxes/viscript.tmLanguage.json}`, `install.sh`, `install.ps1`, `docs/COMPATIBILITY.md`.
- Quyết định/ghi nhận liên quan trong ngữ cảnh gốc: `VD-896`, `VD-902`, `VD-903`, `VD-914`, `VD-288`, `ST-879`, `ST-880`, `ST-880b`, `ST-880c`, `ST-881`, `ST-882`.
- Tài liệu hệ sinh thái liên quan cần đồng bộ khi triển khai: `docs/VISUP.md`, `docs/SPEC.md` (§8–§9), `README.md`, hướng dẫn 5 ngữ web, `CHANGELOG.md`.
