<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R175: Pha 4A Ngôn ngữ & DX — Module v2, `pub(test)`, đa ngữ 5 ngôn ngữ, Generic derives & upcast `T → dyn Trait`

- **Round:** R175 (nối R174)
- **HEAD nghiệm thu:** `adaff899` (`[ST-00]` chốt Pha 4A + `VD-895`); code `e7b45994` (`ST-868`), `faeb903b` + `73201ec9` (`ST-868b`), `bb4343dc` (`ST-869`), `c46c5a63` (`ST-870`) + freeze `ca8a70ee`, `0517db55` (`ST-871`), `b2fb125b` (`ST-872`); nhánh `plan/pha4a-ngon-ngu-dx`
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-868..872` **DONE**; Pha 4A **đóng**; `VD-895` đóng; Pha 4B (`ST-873..877`) **READY**; `v0.6.0` Latest giữ nguyên (không retag)

## 1. Tóm tắt Pha 4A

| Task | Trạng thái | Commit | Kết quả chính |
|---|---|---|---|
| `ST-868` | DONE | `e7b45994` | Module v2 lõi: cô lập `mod_id` từ Lowerer đến VM/Interp, namespace mặc định cho mọi `use` (`./`, `../`, `std.`, `pkg.`), `use` nhóm `,`/`:`/`INDENT` 0 `{}`/`*`, `as`, `from ... use`, `../`, `.vish`. |
| `ST-868b` | DONE | `faeb903b`, `73201ec9` | Đồng bộ `vis fmt`/`doc`/`LSP`/`check`/`new` theo CST Module v2; migrate sạch `web/server/**`, `test/**`, `docs/SPEC.md`, `examples/`; vá `da_tep` của `bin/vis-wasm-suite` sang `util.cong`. |
| `ST-869` | DONE | `bb4343dc` | `vis test` chạy `test fn` giữ ngữ cảnh module gốc (tránh ghi `/tmp`, bỏ `fn main` trùng); thêm `pub(test)` (`Visibility::TestOnly`) cho `fn`/`cmd`/`type`/`enum`/`trait`/`const`, ẩn ở sản phẩm/`pkg.*`/`vis doc --public-only`, mở trong `test fn`/`vis test`. |
| `ST-870` | DONE | `c46c5a63`, `ca8a70ee` | Warning `VS0417` (`must_use`) và `VS0418` (`if let` bất khả bác); `MsgId` đủ 17 biến thể 5 ngôn ngữ; `long_help` `zh`/`ko` đủ 59 mã; `API-CODES 57→59`, đồng bộ `SPEC §7.2/§12`. |
| `ST-871` | DONE | `0517db55` | Sinh derives `Eq/Show/Json` theo instantiation concrete cho `type[T]`/`enum[T]`; `Node[T]?`/cây enum đệ quy chuẩn hoá bằng placeholder; `Type.from_json[T]`/expect; `Eq` float theo instantiation ⇒ `VS0403`; Json đệ quy bị chối; audit HOF `#237` giữ giới hạn đã chốt + test. |
| `ST-872` | DONE | `b2fb125b` | Upcast kiểu cụ thể hoặc `T` có bound → `dyn Trait` qua hàm generic & container (`list`/`set`/`map`/`Option`/`Result`/tuple, `dyn Show`) parity interp≡VM; giữ cờ `newtype` trong `ModExports` để `Email(x)`/`u.Email(x)` xuyên module; kiểm `pub`/`pub(test)` cho `const`/alias/newtype/enum và biến thể xuyên namespace/from/doc. |

## 2. Cổng & bằng chứng

- `./vis-dev gate --fast </dev/null`: **PASS** (`GATE:0`; log `/tmp/opencode/gate872.log`), gồm fmt, clippy, luật R1..R11 (R1-mềm **0 mục**), L0, build, doc-examples, web-lessons 145/145.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 giay=82.8 toc_do=1208/s seed=3523158054` (log `/tmp/opencode/diff872.log`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (log `/tmp/opencode/clippy872.log`).
- `./bin/vis-targets --wasm`: **exit 0** — sem `390/390`, suite `30/30` (sau `73201ec9`), conformance `404 ca × 2 engine, 0 hỏng` (log `/tmp/opencode/wasm872c.log`).
- `vis-docs-check` OK (946 liên kết / 158 tệp); `vis-state-check` OK; `gen_decisions_index --check` OK (884 mục tới `VD-895`).
- Test đích: `st871_generic` 7/7; `st872_nhat_quan` 2/2 (upcast + pub/pub(test)); `lang_it` 772/772; `types_it` 230/230; `vis-up` 42/42.

## 3. Lỗi phát hiện & sửa trong sóng

- **`da_tep` WASI còn cú pháp Module v1**: ST-868b bỏ sót fixture nhúng trong `bin/vis-wasm-suite` (`cong(4, 6)` sau `use ./util`), phát hiện khi chạy `vis-targets --wasm` lần đầu (suite 2/30 đỏ ở cả interp và VM). Sửa `73201ec9` sang `util.cong(4, 6)`; chạy lại suite **30/30**.
- **Newtype xuyên module**: `pub type Email(str)` nhập qua `use ./lib/util as u` / `from ./lib/util use Email` báo `VS0412: str không phải hàm` vì `ModExports` mất cờ newtype và pattern chưa nhận đường `ns.Newtype(x)`. Bổ sung `ModExports::newtypes`, nạp vào `Lowerer.newtypes` theo cả namespace/from, và `la_newtype_pattern` tôn trọng `pub(test)` của namespace → ctor/pattern chạy cả interp≡VM (test `st872_nhat_quan`).
- **Tài liệu lỗi thời**: `docs/xu-ly-trait.md` và chú thích Rust/Java còn ghi bound `[T: Trait]` "chỉ parse, chưa enforce"; đã đồng bộ thực tế `ST-810`/`ST-872` cùng `docs/han-che-ngon-ngu.md §9`, `SPEC.md §4.7/§8.1`.
- **Môi trường**: một lượt gate fail `QuotaExceeded` do `/tmp` đầy trong test `vis-up`; đã dọn thư mục `/tmp/vis-*` và chạy lại 42/42 (không phải lỗi mã).

## 4. Số đo & bất biến

- Không mở tối ưu hiệu năng (tạm hoãn `VD-892`); không chạy lại benchmark 12 bài. Ngưỡng không hồi quy >2% giữ nguyên cho các sóng chạm VM/runtime sau.
- Bất biến: **0 `unsafe`**, **0 dependency Cargo mới**, `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, `FastOp ≤ 32 B`, `API-STD = 420/27`, `API-CODES = 59`, **R8 = 37/40**, R1-mềm **0 mục**, max `src/` **995** dòng (`crates/vis-types/src/tyck/expr/goi.rs`).
- Quy mô nhánh: 193 tệp thay đổi (gồm migrate toàn repo sang Module v2), 11 commit trước chốt `R175`.

## 5. Golden / fixture / tài liệu đã thêm

- `crates/vis-cli/tests/lang_it/st871_generic.rs`: 7 ca generic derives `Eq/Show/Json`, enum generic, đệ quy `Node[T]?`, `Eq` float `VS0403`, `from_json[T]`/expect, HOF `#237`; cập nhật `types_it/trait.rs`.
- `crates/vis-cli/tests/cli_it/st872_nhat_quan.rs`: 2 ca upcast concrete/bound `T → dyn Trait` qua container/`dyn Show` parity interp≡VM và `pub`/`pub(test)` `const`/alias/newtype/enum (sản phẩm, `vis test`, `vis doc`).
- Cập nhật tài liệu: `docs/SPEC.md` (§4.2/§4.7/§8.1), `docs/xu-ly-generic.md`, `docs/xu-ly-json.md`, `docs/xu-ly-trait.md`, `docs/han-che-ngon-ngu.md`, `docs/xu-ly-tu-rust.md`, `docs/xu-ly-tu-java.md`; `agent/DECISIONS.md` (`VD-895`), `agent/DECISIONS-INDEX.md`.

## 6. Chặn & bước kế

- Không có blocker kỹ thuật trong Pha 4A. `ST-881`/`ST-882` giữ **BLOCKED** theo `VD-892` (chờ chủ dự án xác nhận vào Pha Phát hành và duyệt cuối trước tag/Release công khai).
- Bước kế: ghép `--ff-only` `plan/pha4a-ngon-ngu-dx` vào `main`, xoá nhánh theo `VD-288`; mở nhánh `plan/pha4b-stdlib-san-xuat` thi công Pha 4B `ST-873..877` theo `VD-892`/`VD-895`.
