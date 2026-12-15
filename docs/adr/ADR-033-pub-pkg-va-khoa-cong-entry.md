<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-033 — Tầm nhìn `pub(pkg)` (bỏ `pub(test)`) & Khoá cổng `entry` cho gói (`ST-880d`)

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi **`VD-909`** (Agent 0 & Chủ dự án, 2026-12-15); thay thế phần `pub(test)` của [`ADR-024`](ADR-024-grouped-use-and-pub-test.md) §4 và nâng cấp khoá cổng `entry` trên nền [`ADR-026`](ADR-026-pkg-manifest-lock-visup-v2.md) (`ST-880`); thi công **`ST-880d`** ngay trước Pre-Freeze **`v0.7.0`** (`ST-881..882`) |
| **Căn cứ** | Rà soát thực tế tại `3c3191c`: [`Visibility`](../../crates/vis-hir/src/symbols.rs), [`khai_bao.rs`](../../crates/vis-syntax/src/parse/khai_bao.rs), [`use_spec.rs`](../../crates/vis-syntax/src/use_spec.rs), [`nap.rs`](../../crates/vis-loader/src/modules/nap.rs), [`nap/goi.rs`](../../crates/vis-loader/src/modules/nap/goi.rs), [`duong_dan.rs`](../../crates/vis-loader/src/modules/duong_dan.rs), [`namespace.rs`](../../crates/vis-types/src/lower/namespace.rs), [`doc.rs`](../../crates/vis-cli/src/cli/doc.rs), `vis-fmt`, `vis-lsp`, `editors/vscode/syntaxes/viscript.tmLanguage.json` |
| **Phạm vi & Bất biến** | **0** `unsafe`; **0** phụ thuộc Cargo ngoài mới; **0** đổi `VBC1 VERSION = 2`, `size_of::<Value>() == 32`; giữ `API-STD = 457/29`, `API-CODES = 59`, `R8 ≤ 40`, R1-mềm **0 tệp > 1.000 dòng** |

---

## 1. Hệ 3 mức tầm nhìn sạch (`private` / `pub(pkg)` / `pub`), bỏ hoàn toàn `pub(test)`

Khi đã có `vis.toml` + `ChuSoHuu` gói từ `ST-880`, và `test fn` viết trực tiếp trong tệp nguồn gọi thẳng mọi hàm `private` (còn `vis test` tự quét cây dự án với ngữ cảnh gốc), tầng giữa `pub(test)` trở nên dư thừa. Để giữ hệ thống tối giản, sạch và nhất quán như Rust/Swift/Kotlin, từ `v0.7.0` (0-legacy) ViScript chỉ còn **đúng 3 mức tầm nhìn**:

| Cú pháp | Biến thể `Visibility` | Phạm vi nhìn thấy | Ngoài gói (`use pkg/...`) | Trên `vis doc --public-only` |
|---|---|---|---|---|
| *(trống)* | `Visibility::Private` | Chỉ trong chính tệp khai báo (kể cả `test fn` / `bench fn` viết trong tệp đó) | Cấm (`VS0301`) | Ẩn |
| **`pub(pkg)`** | `Visibility::Package` | Mọi tệp (`fn`, `cmd`, `test fn`, `bench fn`, `impl`) thuộc **cùng gói** (`ChuSoHuu`) | **Ẩn tuyệt đối** (`VS0301`) | **Ẩn** |
| **`pub`** | `Visibility::Public` | Mọi nơi (kể cả ngoài gói và facade công khai) | Hợp lệ | Hiển thị |

Quy tắc chi tiết khi gỡ bỏ `pub(test)`:
1. **Parser (`crates/vis-syntax/src/parse/khai_bao.rs`)**:
   - Đổi `pub_test_opt` thành `pub_pkg_opt`: sau `pub`, nếu gặp `(` ⇒ chỉ nhận định danh theo ngữ cảnh `pkg` + `)` (giữ nguyên **40 `KEYWORDS`**, không thêm từ khoá cứng mới).
   - Mọi nội dung khác trong `pub(...)` — bao gồm **`pub(test)`** — bị từ chối ngay lúc parse bằng mã **`VS0201`**: `"chỉ hỗ trợ \`pub\` hoặc \`pub(pkg)\` — \`pub(test)\` đã bỏ ở v0.7.0, dùng \`test fn\` cùng tệp hoặc \`pub(pkg)\`"`.
2. **Xoá sạch nhánh ngữ cảnh động của `pub(test)`**:
   - Đổi enum [`Visibility`](../../crates/vis-hir/src/symbols.rs) thành `Private | Package | Public` (xoá `TestOnly`).
   - Xoá `cho_pub_test` khỏi `LowerOptions`, xoá `test_only_duoc_thay`, `trait_bi_an`, `test_only` trên `TraitSig` và `DinhNghiaNgoai`, xoá lọc `trong_test_fn` / `items_test` / `ns_goi_y_test` khỏi `vis-lsp`.
3. **Cạm bẫy bắt buộc tránh (`[dev-dependencies]`)**:
   - Trong [`nap.rs`](../../crates/vis-loader/src/modules/nap.rs), cờ `cho_pub_test` trước đây vừa điều khiển `pub(test)`, vừa cấp phép thấy `[dev-dependencies]` trong `vis test` (`--test-entry`) / tệp chứa `test fn` (`let cho_dev = self.cho_pub_test || file_co_test;`).
   - Bắt buộc đổi tên cờ này ở `vis-loader` và CLI từ `cho_pub_test` → **`cho_dev_deps`** để **giữ nguyên 100%** hành vi của `[dev-dependencies]` (mở trong `vis test` và tệp có `test fn`, chặn `VS0301` ở mã sản phẩm).

---

## 2. Quy tắc `pub(pkg)`, biên workspace & facade `pub(pkg) use` / `pub(pkg) from`

1. **Áp dụng đồng nhất cho mọi khai báo cấp tệp**: `fn`, `async fn`, `cmd`, `const`, `type` (record/alias/newtype), `enum`, `trait`, và khai báo nhập `use` / `from ... use`.
2. **Điều kiện nhìn thấy `Visibility::Package`**:
   - Với `from_pkg`: một mục `Visibility::Package` ở module đích hợp lệ khi và chỉ khi:
     `same_pkg = !from_pkg && (importer_owner == target_owner)`
     trong đó `owner` được xác định bởi [`ChuSoHuu`](../../crates/vis-loader/src/modules/nap/goi.rs) (`Goc`, `ThanhVien(String)`, `Goi(String, String)`).
   - **Dự án không có `vis.toml` (script rời)**: các tệp cùng gốc dự án có cùng `ChuSoHuu::Goc` nên dùng `pub(pkg)` với nhau bình thường và vẫn được ẩn khỏi `vis doc --public-only`.
   - **Xuyên biên gói (`use pkg/...`, hoặc thành viên workspace khác)**: kể cả khi bên ngoài chạy `vis test` hoặc `vis bench`, truy cập vào mục `pub(pkg)` của gói khác ⇒ **`VS0301`**: `"mục \`<tên>\` là \`pub(pkg)\` — chỉ dùng nội bộ trong cùng gói, không thấy từ ngoài gói"`.
3. **Siết biên `use ../` cho workspace member (`crates/vis-loader/src/modules/nap/goi.rs`)**:
   - Với `ChuSoHuu::ThanhVien(ten)`, thư mục gốc biên hợp lệ cho `use ../` là **chính thư mục gốc của thành viên đó** (`self.goc_khoa.join(&tv.path)`), không phải `goc_du_an` chung của monorepo.
   - Thử dùng `use ../other_member/...` để đi tắt qua hệ thống tệp sang thành viên workspace khác (và tránh kiểm soát `vis.toml`) ⇒ **`VS0701`**. Thành viên muốn dùng thành viên khác bắt buộc khai phụ thuộc trong `vis.toml` và nhập qua `use pkg/...`.
4. **Facade `pub` vs `pub(pkg)`**:
   - Thay `UseBinding.is_pub: bool` trong [`use_spec.rs`](../../crates/vis-syntax/src/use_spec.rs) bằng **`vis: Visibility`** (`Private | Package | Public`), lưu rõ cho từng binding thuộc `use` / `from ... use`.
   - **`pub from <mod> use <item>`**: **chỉ** cho phép re-export mục `Visibility::Public`. Cố re-export mục `Private` hoặc `Package` ⇒ **`VS0301`** (tuyệt đối không để `pub from` vô tình nâng item nội bộ thành API công khai).
   - **`pub(pkg) from <mod> use <item>`**: cho phép re-export mục `Public` hoặc `Package` từ module **cùng gói** (`importer_owner == target_owner`; chặn `Private` và chặn mục của gói khác không `Public` ⇒ `VS0301`). Bản re-export mang tầm nhìn `Visibility::Package` (chỉ thấy trong cùng gói).
   - **`pub use <mod> [as alias]`**: tạo sub-namespace công khai (`Public`). Khi đi qua sub-namespace này từ ngoài gói (`from_pkg`), chỉ lộ các mục `Visibility::Public`.
   - **`pub(pkg) use <mod> [as alias]`**: tạo sub-namespace nội bộ gói (`Package`), dùng để gom module tiện ích nội bộ; từ ngoài gói mọi truy cập vào sub-namespace này ⇒ **`VS0301`**.

---

## 3. Phương án A: Khoá cổng `entry` cho `use pkg/<alias>/<submod...>`

Để tránh lỗ hổng "file nội bộ chứa item `pub` (để `pub from` tại `lib.vis` re-export) vẫn bị người ngoài chui thẳng vào bằng `use pkg/web/impl/router`", thực hiện **khoá cổng `entry`** ở [`nap/goi.rs`](../../crates/vis-loader/src/modules/nap/goi.rs):

1. **`use pkg/<alias>` (0 đoạn con)**: giải trực tiếp tới `goi.entry` (mặc định `src/lib.vis`).
2. **`use pkg/<alias>/<s1>[/<s2>...]` (≥ 1 đoạn con)**:
   - **Không** còn dùng `chon_tep_pkg` quét thẳng bất kỳ đường dẫn tệp nào trên đĩa trong gói.
   - Bắt đầu từ tệp `cur = root.join(&goi.entry)` (chủ sở hữu `cur_owner = Goi(name, ver)`), với mỗi đoạn `s_k` theo thứ tự:
     - Parse (hoặc đọc cache CST) `use_spec` của `cur`, tìm binding `UseMode::Namespace` có **`vis == Visibility::Public`** và `local_name() == s_k` *(bỏ qua `use` thường và `pub(pkg) use`, hỗ trợ bí danh như `pub use ./impl/router as router`)*.
     - Nếu không tìm thấy binding công khai khớp `s_k` ⇒ trả **`VS0301`** (`NAME_CODES[0]`): `"module \`<s1/...>\` là nội bộ của gói \`<alias>\` — chỉ nhập qua cổng công khai \`entry\` hoặc khai \`pub use\` ở entry"`.
     - Giải đích của binding theo `cur_owner` và `tu_dir = cur.parent()`:
       - Nếu đích là `DichUse::Mod(next_path, next_rel)`: kiểm an toàn `next_path` không thoát biên `root`; nếu còn đoạn `s_{k+1}` thì đặt `cur = next_path` và lặp tiếp (chặn chu trình tối đa 16 bước ⇒ `VS0702`); nếu là đoạn cuối thì trả `(next_path, next_rel)`.
       - Nếu đích là `DichUse::Std(m)`: nếu là đoạn cuối thì trả `DichUse::Std(m)`; nếu còn đoạn sau nữa ⇒ `VS0301`.
3. **Bảo đảm tính chất đóng gói**: mọi truy cập vào `entry` hoặc submodule đã qua cổng `pub use` công khai vẫn mang `from_pkg == true` nên mọi mục `Private` và `Package` bên trong đều bị chặn tuyệt đối (`VS0301`). Các tệp nội bộ không được `pub use` từ `entry` không thể bị nhập trực tiếp từ ngoài gói dưới bất kỳ đường dẫn nào.

---

## 4. Đồng bộ Công cụ & Tài liệu

1. **`vis-fmt` (`crates/vis-fmt/`)**:
   - Chuẩn hoá mặc định `pub ( pkg )` → `pub(pkg)`; bỏ chuẩn hoá đặc biệt cho `pub(test)`.
   - `--normalize-use` hỗ trợ gom/sắp/khử trùng cho cả `pub(pkg) use` và `pub(pkg) from` tương tự `pub use`/`pub from` (giữ ranh giới từng nhóm visibility, không gộp lẫn `use` thường với `pub use` hay `pub(pkg) use`).
   - `--normalize-space` thu gọn `pub(pkg)`.
2. **`vis-lsp` (`crates/vis-lsp/`)**:
   - Bỏ phân nhánh theo thân `test fn`/`bench fn` (`trong_test_fn`, `items_test`, `ns_goi_y_test`); dùng chung ranh giới **cùng gói vs ngoài gói** (`ChuSoHuu`): thấy `pub(pkg)` khi cùng gói qua `./`/`../` và ẩn hoàn toàn xuyên `pkg/` hay qua chuỗi `pub use` từ ngoài gói.
   - Semantic tokens: tô `pkg` trong `pub(pkg)` là keyword, giữ tên hàm/kiểu sau `pub(pkg)` đúng token type (`function`/`struct`...).
3. **`vis doc --public-only` (`crates/vis-cli/src/cli/doc.rs`)**:
   - Sửa kiểm tra công khai để **chỉ** chấp nhận `pub ` / `cmd ` / `extern ` công khai (hoặc token modifier mức `Public`), **ẩn hoàn toàn** `pub(pkg)` kể cả khi người dùng viết có khoảng trắng `pub (pkg)` trước khi format, cũng như ẩn toàn bộ `pub(pkg) use` / `pub(pkg) from`.
4. **VS Code & Kiểm tra tự động**:
   - [`editors/vscode/syntaxes/viscript.tmLanguage.json`](../../editors/vscode/syntaxes/viscript.tmLanguage.json): cập nhật pattern từ `pub(test)` sang `pub(pkg)`.
   - [`bin/vis-vscode-check`](../../bin/vis-vscode-check): kiểm phải có pattern `pub(pkg)` và **không** còn `pub(test)` sót lại trong grammar.
5. **Tài liệu hiện hành**:
   - Cập nhật đồng bộ [`docs/SPEC.md`](../SPEC.md), [`docs/cli.md`](../cli.md) (+ bản dịch `en`/`ja`/`zh`/`ko` nếu có nhắc `pub(test)`), [`ADR-032`](ADR-032-assert-bench-time-ns.md) (ghi chú `bench fn` thấy `pub(pkg)` cục bộ thay cho `pub(test)`), [`README.md`](../../README.md) và hướng dẫn web 5 ngữ nếu có đề cập; ghi chú rõ breaking change *"bỏ `pub(test)`, thay bằng `pub(pkg)` + khoá cổng `entry`"* vào `CHANGELOG.md` `v0.7.0` khi mở `ST-881`.

---

## 5. Tiêu chí Kiểm thử Đỏ-Trước Bắt buộc cho `ST-880d`

1. **`pub(pkg)` cho mọi loại item**: `fn`, `async fn`, `cmd`, `const`, `type` (record/alias/newtype), `enum`, `trait` dùng xanh giữa các tệp sản phẩm, `test fn`, `bench fn` trong cùng gói (cả dự án có `vis.toml` lẫn thư mục script rời không có `vis.toml`), parity interp≡VM.
2. **Cấm rò rỉ xuyên biên gói**: `pub(pkg)` qua `use pkg/<alias>`, `from pkg/<alias> use`, hoặc giữa 2 thành viên workspace khác nhau (kể cả trong `vis test` và `vis bench`) ⇒ **`VS0301`**; workspace member dùng `use ../other_member/...` leo khỏi thư mục thành viên ⇒ **`VS0701`**.
3. **Từ chối `pub(test)`**: parser báo **`VS0201`** rõ ràng rằng `pub(test)` đã bỏ và hướng dẫn dùng `test fn` cùng tệp hoặc `pub(pkg)`.
4. **Facade `pub` & `pub(pkg)`**: `pub from ./m use x` khi `x` là `pub(pkg)` hoặc `Private` ⇒ **`VS0301`**; `pub(pkg) from ./m use x` và `pub(pkg) use ./m` hoạt động trong cùng gói và bị **`VS0301`** ngoài gói.
5. **Phương án A (khoá cổng `entry`)**: gói `web` có `entry = "src/lib.vis"` chứa `pub use ./impl/router as router` (trong `router.vis` có `pub use ./sub/trie as trie` và `pub(pkg) fn noi_bo()`) cùng tệp nội bộ `src/util.vis` có `pub fn bi_an()` và dòng `pub(pkg) use ./util` ở `entry`:
   - `use pkg/web`, `use pkg/web/router`, `use pkg/web/router/trie` ⇒ xanh, parity interp≡VM.
   - `use pkg/web/impl/router`, `use pkg/web/util`, `from pkg/web/util use bi_an`, `web.util.bi_an()` ⇒ **`VS0301`** (chặn cả deep-import lẫn `pub(pkg) use`).
   - `router.noi_bo()` từ ngoài gói ⇒ **`VS0301`**.
6. **Không phá `[dev-dependencies]`**: test `vis test` và `test fn` vẫn dùng được `[dev-dependencies]` bình thường; mã sản phẩm vẫn bị `VS0301`.
7. **Tooling & toàn bộ test hiện hữu**: `vis doc --public-only` ẩn `pub(pkg)` và `pub(pkg) use/from` (cả dạng viết `pub (pkg)`); `vis fmt` + `--normalize-use` idempotent; `vis lsp` (completion/goto/references/semantic tokens) xanh; `bin/vis-vscode-check` PASS; chuyển sạch `st869_pub_test`, `st872_nhat_quan`, `st872b_module_v21`, `fmt_it`, `lsp_it` sang `pub(pkg)`.
