<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Thực thi Chi tiết Sóng 89 — Track `v1.3.0` (`ADR-007` LSP v2 & VS Code Check) trên `track/v1.3` (`ST-399a..c`, `VD-461`, 2026-12-01)

> **Bối cảnh**: Track `v1.2.0` (Sóng 84–87, gồm toàn bộ `ADR-004`, `ADR-005`, `ADR-006`, `pool.rs = 687 ≤ 700`, `SPEC.md` §6/§8/§9/§12, `SO-NO.md` đóng 6 mục VS3 `202/9`, E2E `v12_e2e` + `http_v12` 7/7 + WASI `400×2`) đã **HOÀN TẤT 100%** trên **`origin/track/v1.2`** (giữ đóng băng chờ ghép sau tag `v1.1.0`).
> **`origin/main`** vẫn giữ **ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba`** (`H_code 1.1.0 = f42c6c08`, chờ `mps` rảnh).
> Agent 0 đã mở nhánh cách ly **`origin/track/v1.3`** (rẽ từ `origin/track/v1.2` sau `VD-461`) và ký `ACCEPTED` [`ADR-007`](../../docs/adr/ADR-007-lsp-v2-vsix-v13.md) để chạy ngay **Sóng 89 (`ST-399a`, `ST-399b`, `ST-399c`)** — **0 phụ thuộc Cargo mới**, **0 `unsafe`**, **100% additive `1.x`**.

---

## 0. Luật Cứng Bắt buộc

1. **NHÁNH DUY NHẤT: `track/v1.3`**:
   ```bash
   git fetch origin
   git checkout -B track/v1.3 origin/track/v1.3
   git rev-parse --short HEAD
   ```
   **CẤM TUYỆT ĐỐI** commit/push lên `main` hoặc `track/v1.2`, **CẤM** merge vào `main`/`track/v1.2`. Mọi lần đẩy chỉ dùng `git push -u origin track/v1.3`.
2. **3 task = 3 commit RIÊNG BIỆT** (`[ST-399a]`, `[ST-399b]`, `[ST-399c]`), thông điệp commit **tiếng Việt có dấu đầy đủ** (`AGENTS.md` §3).
3. **Luật R8 = 39/40 — CẤM TẠO TỆP `.rs` CẤP 1 MỚI TRONG `tests/`**:
   - Mọi test mới của `ST-399a..c` đặt trong tệp con `crates/vis-lsp/tests/lsp_it/lsp_v2.rs` và khai `#[path = "lsp_it/lsp_v2.rs"] mod lsp_v2;` trong `crates/vis-lsp/tests/lsp_it.rs`.
4. **0 `unsafe`**, **0 sửa `Cargo.toml`/`Cargo.lock`**, **KHÔNG sửa** `docs/SPEC.md` / `agent/QUEUE.md` / `agent/SO-NO.md` / `CHANGELOG.md`.

---

## 1. Commit 1 — `ST-399a`: `ADR-007` — `textDocument/references` Tôn trọng Phạm vi & Xuyên Workspace

### Tệp sửa
1. `crates/vis-lsp/src/analysis/host.rs`
2. `crates/vis-lsp/src/features/dinh_nghia.rs`
3. `crates/vis-lsp/src/server/run.rs` (dòng 409–424)
4. `crates/vis-lsp/tests/lsp_it.rs` + tệp con mới `crates/vis-lsp/tests/lsp_it/lsp_v2.rs`

### Thiết kế chi tiết
- **`crates/vis-lsp/src/analysis/host.rs`**:
  - Thêm phương thức `pub(crate) fn cac_tai_lieu_mo(&self) -> Vec<(String, String)>`: thu thập mọi cặp `(uri, text)` đang mở trong `self`, sắp tăng dần theo `uri` để tất định.
- **Helper phân loại phạm vi cục bộ dùng chung (`crates/vis-lsp/src/features/dinh_nghia.rs`, `pub(crate)` để `doi_ten.rs` tái dùng ở `ST-399b`)**:
  - Viết `pub(crate) fn pham_vi_cuc_bo(hir: &vis_hir::hir::Hir, ten: &str, byte: usize) -> Option<Span>`:
    - Duyệt `hir.items`: với mỗi `HItem::Fn(f)` (và `HItem::Test(t)` nếu có — kiểm tra chính xác các biến thể của `HItem` trong `crates/vis-hir/src/hir.rs`!), nếu `f.span.start <= byte && byte <= f.span.end`:
      - Kiểm tra xem `ten` có nằm trong tham số `f.params` hoặc binder `let`/`var`/`for`/`if let`/`while let`/`match` trong thân `f.body` hay không (dùng lại logic thu thập binder đã có trong `dinh_nghia.rs`!).
      - Nếu CÓ ⇒ trả `Some(f.span)` (ký hiệu này là biến/tham số **cục bộ** của đúng hàm này!).
    - Nếu không thuộc hàm nào có khai báo cục bộ `ten` ⇒ trả `None` (ký hiệu cấp tệp / nhập từ module khác).
  - Viết helper thu thập tệp workspace dùng chung (có thể đặt ở `analysis/workspace.rs`, tái dùng cho cả `references` và `rename`):
    - `pub(crate) fn thu_thap_van_ban_workspace(root: Option<&Path>, tai_lieu_mo: &[(String, String)], uri_hien_tai: &str) -> Vec<(String, String)>`:
      - Bắt đầu từ các tài liệu trong `tai_lieu_mo` (trừ `uri_hien_tai`), lưu tập URI đã có.
      - Nếu có `root`, quét các tệp `.vis`/`.vish` dưới `root` (dùng lại logic quét đã có trong `workspace.rs`, bỏ `.git`/`target`/`.vis`, giới hạn tối đa 200 tệp, đổi path thành `file://` URI qua `crate::server::uri::uri_tu_duong_dan` hoặc helper hiện có trong `workspace.rs`). Bỏ qua URI trùng `uri_hien_tai` hoặc đã có trong `tai_lieu_mo` (ưu tiên overlay chưa lưu!).
      - Chuẩn hoá CRLF→LF giống `phan_tich` trước khi lex/parse; sắp xếp tất định theo `uri`.
- **`crates/vis-lsp/src/features/dinh_nghia.rs`**:
  - Mở rộng `tra_loi_references` (hoặc giữ hàm cũ gọi wrapper mới `tra_loi_references_ws(kq, uri, byte, mode, root, tai_lieu_mo, id)`):
    - Nếu `pham_vi_cuc_bo(&kq.hir, ten, byte)` trả `Some(fn_span)`: chỉ lấy các vị trí `span` trong tệp `uri` thoả `fn_span.start <= span.start && span.end <= fn_span.end` (KHÔNG lẫn biến trùng tên ở hàm khác!).
    - Nếu `None` (ký hiệu cấp tệp / xuyên module): giữ mọi vị trí trong tệp `uri` như cũ, **cộng thêm** các vị trí trong các tệp khác của `thu_thap_van_ban_workspace(...)` có token `Kind::Ident == ten` (bỏ qua các token nằm bên trong hàm của tệp đó mà chính hàm đó có khai báo cục bộ `ten` che khuất!). Sắp theo `(uri, span.start)`, giữ cap 200.
- **`crates/vis-lsp/src/server/run.rs:409-424`**: gọi `tra_loi_references_ws(&kq, &uri, byte, mode_cua(&uri), host.root(), &host.cac_tai_lieu_mo(), &id)`.
- **Test mới trong `crates/vis-lsp/tests/lsp_it/lsp_v2.rs` (đăng ký trong `lsp_it.rs`) — ≥ 2 ca**:
  1. `references_xuyen_hai_tep_workspace`: thư mục tạm có `util.vis` (`pub fn cong(a: int) -> int:`) và `main.vis` (`use ./util` gọi `cong(1)`); gửi `initialize(rootUri)` + `didOpen` + `textDocument/references` trên `cong` ⇒ kết quả chứa `Location` của **cả `util.vis` lẫn `main.vis`**.
  2. `references_cuc_bo_khong_lan_ham_khac`: tệp có `fn a(): let x = 1; print(x)` và `fn b(): let x = 2; print(x)`; hỏi `references` tại `x` trong `fn a` ⇒ **chỉ** trả các vị trí thuộc `fn a` (0 vị trí thuộc `fn b`).

**Commit 1**: `[ST-399a] nâng textDocument/references tôn trọng phạm vi hàm và tìm xuyên workspace (ADR-007)`

---

## 2. Commit 2 — `ST-399b`: `ADR-007` — `textDocument/rename` Tôn trọng Phạm vi & Đa tệp

### Tệp sửa
1. `crates/vis-lsp/src/features/doi_ten.rs`
2. `crates/vis-lsp/src/server/run.rs` (dòng 328–355)
3. `crates/vis-lsp/tests/lsp_it/lsp_v2.rs` (bổ sung ≥ 2 ca rename)

### Thiết kế chi tiết
- **`crates/vis-lsp/src/features/doi_ten.rs`**:
  - Mở rộng `tra_loi_rename` (hoặc thêm `tra_loi_rename_ws(kq, uri, byte, ten_moi, mode, root, tai_lieu_mo, id)`):
    - Kiểm `ten_hop_le(ten_moi)` và `ten_cu != ten_moi` như cũ.
    - Kiểm `super::dinh_nghia::pham_vi_cuc_bo(&kq.hir, ten_cu, byte)`:
      - **Nhánh cục bộ (`Some(fn_span)`)**: chỉ tạo `TextEdit` cho các token `Kind::Ident == ten_cu` trong `kq.text` có `fn_span.start <= t.span.start && t.span.end <= fn_span.end` ⇒ đổi tên `x` trong `fn a()` **TUYỆT ĐỐI KHÔNG** chạm `x` trong `fn b()`!
      - **Nhánh cấp tệp / xuyên module (`None`)**:
        - Trong tệp hiện hành `uri`: tạo `TextEdit` cho mọi token `Kind::Ident == ten_cu` không bị che khuất bởi biến cục bộ cùng tên trong hàm con.
        - Với từng `(other_uri, other_text)` từ `thu_thap_van_ban_workspace(...)`: lex `other_text`, lọc mọi token `Kind::Ident == ten_cu` không bị biến cục bộ che khuất; nếu có ≥ 1 edit thì đưa vào bản đồ `changes` (`BTreeMap<String, Vec<Value>>`, cap 200 edit/tệp).
    - Trả `WorkspaceEdit` `{ "changes": { uri1: [...], uri2: [...] } }` (sắp theo URI tăng dần tất định; rỗng ⇒ `result:null`).
- **`crates/vis-lsp/src/server/run.rs:328-355`**: gọi `doi_ten::tra_loi_rename_ws(&kq, &uri, byte, ten_moi, mode_cua(&uri), host.root(), &host.cac_tai_lieu_mo(), &id)`.
- **Kiểm không hồi quy test cũ**: toàn bộ test `rename` có sẵn trong `crates/vis-lsp/tests/lsp_it/` phải giữ PASS 100%.
- **Test mới trong `crates/vis-lsp/tests/lsp_it/lsp_v2.rs` — ≥ 2 ca**:
  1. `rename_cuc_bo_chi_doi_trong_ham_hien_tai`: `fn a(): let x = 1; print(x)` + `fn b(): let x = 2; print(x)`; đổi tên `x` trong `fn a` thành `y` ⇒ edits chỉ nằm ở dòng của `fn a`, không đổi `x` ở `fn b`.
  2. `rename_ky_hieu_cap_tep_da_tep_workspace`: `util.vis` (`pub fn tinh(n: int) -> int:`) + `main.vis` (`use ./util` gọi `tinh(3)`); gọi `textDocument/rename` đổi `tinh` → `tinh_moi` ⇒ `changes` chứa cả URI `util.vis` lẫn `main.vis` với `newText == "tinh_moi"`.

**Commit 2**: `[ST-399b] nâng textDocument/rename tôn trọng phạm vi cục bộ và đổi tên đa tệp workspace (ADR-007)`

---

## 3. Commit 3 — `ST-399c`: `ADR-007` — Quick-Fix `codeAction` (`use std.<mod>`) & `bin/vis-vscode-check`

### Tệp sửa
1. `crates/vis-lsp/src/features/code_action.rs`
2. `crates/vis-lsp/src/server/run.rs` (dòng 558–578)
3. Cập nhật chuỗi `["source.fixAll"]` → `["source.fixAll","quickfix"]` trong đúng 8 tệp snapshot `lsp_it`:
   - `crates/vis-lsp/tests/lsp_it/lsp_code_action.rs` (dòng 251)
   - `crates/vis-lsp/tests/lsp_it/lsp/lsp_part1.rs` (dòng 53)
   - `crates/vis-lsp/tests/lsp_it/lsp_implementation.rs` (dòng 19)
   - `crates/vis-lsp/tests/lsp_it/lsp_type_definition.rs` (dòng 22)
   - `crates/vis-lsp/tests/lsp_it/lsp_hover_builtin.rs` (dòng 20)
   - `crates/vis-lsp/tests/lsp_it/lsp_hover_method.rs` (dòng 19)
   - `crates/vis-lsp/tests/lsp_it/lsp_semantic_tokens.rs` (dòng 23)
   - `crates/vis-lsp/tests/lsp_it/lsp_inlay_hint.rs` (dòng 18)
4. `crates/vis-lsp/tests/lsp_it/lsp_v2.rs` (bổ sung ≥ 2 ca `quickfix` + `context.only`)
5. Tệp mới `bin/vis-vscode-check` (`chmod +x`, SPDX header)

### Thiết kế chi tiết
- **`crates/vis-lsp/src/features/code_action.rs`**:
  - `const LOAI_QUICKFIX: &str = "quickfix";`
  - `provider()` trả `codeActionKinds: ["source.fixAll", "quickfix"]`.
  - Danh sách module stdlib được hỗ trợ quick-fix: `["fs", "http", "json", "list", "map", "net", "path", "sqlite", "str", "time"]`.
  - Thêm tham số `only: Option<&[String]>` (đọc từ `params.context.only` trong `run.rs:560`; `None` nếu client không gửi hoặc rỗng):
    - `cho_fix_all`: `only` là `None` hoặc có phần tử bắt đầu bằng `"source"` / bằng `"source.fixAll"`.
    - `cho_quickfix`: `only` là `None` hoặc có phần tử bằng `"quickfix"` hoặc bắt đầu bằng `"quickfix."`.
  - Khi `cho_quickfix`:
    - Quét `kq.chan_doan` (mỗi chẩn đoán `d`): kiểm tra xem thông điệp chẩn đoán có nhắc tên chưa định nghĩa khớp một `<mod>` trong danh sách 10 module stdlib (vd `` `fs` `` / `` `str` `` / `` `json` ``...) VÀ văn bản `kq.text` chưa có dòng `use std.<mod>` (kiểm theo dòng sau `trim()`).
    - Tính dòng chèn `dong_chen`: bỏ qua các dòng comment đầu tệp bắt đầu bằng `#` (như `# SPDX-License-Identifier: ...`) để chèn ngay dưới header bản quyền (hoặc dòng 0 nếu không có comment đầu tệp); `range` = `{ start: {line: dong_chen, character: 0}, end: {line: dong_chen, character: 0} }`, `newText` = `"use std.<mod>\n"`.
    - Khử trùng `<mod>` bằng `BTreeSet` (tất định theo thứ tự bảng chữ cái), tạo `CodeAction`:
      - `title`: `format!("Thêm `use std.{m}`")`
      - `kind`: `"quickfix"`
      - `edit`: `{ "changes": { uri: [ { range, newText } ] } }`
  - Khi `cho_fix_all`: giữ nguyên action `"Định dạng tài liệu"` (`kind: "source.fixAll"`) như cũ!
- **`bin/vis-vscode-check`** (`#!/usr/bin/env bash`, `# SPDX-License-Identifier: MIT OR Apache-2.0`):
  - Dùng `PYTHON` (giống `bin/vis-dag-check`) kiểm tra:
    1. Parse JSON cho `editors/vscode/package.json`, `editors/vscode/language-configuration.json`, `editors/vscode/syntaxes/viscript.tmLanguage.json`.
    2. Kiểm các khoá bắt buộc (`name`, `version`, `publisher`, `engines.vscode`, `main`, `contributes.languages`, `contributes.grammars`).
    3. Mọi tệp tham chiếu tồn tại (`extension.js`, `language-configuration.json`, `syntaxes/viscript.tmLanguage.json`) + các tệp `.license` tương ứng tồn tại.
    4. `editors/vscode/extension.js` chứa `lsp` và `--stdio`; nếu `command -v node` có sẵn thì chạy `node --check editors/vscode/extension.js`.
    5. `package.json.version` khớp `version = "..."` trong `[workspace.package]` của `Cargo.toml`.
  - In `vis-vscode-check: OK (viscript v<ver>)` và thoát `0`; mọi lỗi in ra stderr và thoát `2`.
- **Test mới trong `crates/vis-lsp/tests/lsp_it/lsp_v2.rs` — ≥ 2 ca**:
  1. `code_action_quickfix_them_use_std_fs`: tài liệu `fn main():\n    let _ = fs.read("a.txt")\n` (không có `use std.fs`) ⇒ `textDocument/codeAction` trả action `kind == "quickfix"`, `title` chứa `use std.fs`, `newText == "use std.fs\n"`.
  2. `code_action_ton_trong_context_only`: cùng tài liệu có tab thụt lề + thiếu `use std.fs`: gửi `context.only = ["quickfix"]` ⇒ chỉ trả `quickfix` (không trả `source.fixAll`); gửi `context.only = ["source.fixAll"]` ⇒ chỉ trả `source.fixAll`.

**Commit 3**: `[ST-399c] thêm quickfix codeAction cho use std.* và script kiểm định bin/vis-vscode-check (ADR-007)`

---

## 4. Cổng Kiểm chứng Bắt buộc (`ps` Linux + `psvn` Windows)

Chạy tuần tự sau khi hoàn tất cả 3 commit trên **`track/v1.3`**:
1. `cargo build -p vis-cli --bins`
2. `cargo test -p vis-lsp -- --nocapture` (TẤT CẢ test `lsp_it`, gồm 8 snapshot + `lsp_v2` ≥ 6 ca PASS!)
3. `./bin/vis-vscode-check` (PASS, exit `0`)
4. `./vis-dev gate --fast`
5. `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`)
6. `cargo clippy --workspace --all-targets -- -D warnings`
7. `./bin/vis-dag-check && ./vis-dev rules` (R8 = 39/40, 0 `unsafe`)
8. Đẩy **CHỈ lên `origin/track/v1.3`**:
   ```bash
   git push -u origin track/v1.3
   git rev-parse --short origin/main
   git rev-parse --short origin/track/v1.2
   git rev-parse --short origin/track/v1.3
   ```
   (Xác nhận `origin/main` VẪN LÀ `176926ba` và `origin/track/v1.2` KHÔNG ĐỔI!)
9. **Kiểm chứng chéo Windows trên `psvn`**:
   - Sync `psvn` sang HEAD mới của `origin/track/v1.3`, chạy `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st399-psvn-gate.log -- ./vis-dev gate --fast`.
   - Đọc riêng `.exit` trên `psvn` (`0`), xác nhận toàn bộ `vis-lsp` (gồm `lsp_v2` ≥ 6 ca — lưu ý chuyển đổi `file:///C:/...` URI trên Windows!) PASS trên Windows.
   - **Restore `psvn` về đúng HEAD ban đầu (`0dc9207a`, `DIRTY=0`)**.
