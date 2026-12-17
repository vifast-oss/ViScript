<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R187: Sóng 0.9-B — Hoàn thiện tiền-1.0 (MsgId catalog, runtime/bảo mật, DX, error model & docs 5 ngữ)

- **Round:** R187 (nối R186)
- **HEAD nghiệm thu:** `f7af3710` (code cuối `fc2b5aa5` + vá review `f7af3710`; docs/sổ `c707312d`, `a1f45d61`)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1242..ST-1245` DONE (chốt Sóng 0.9-B), `blocked: []`.

## 1. Bối cảnh & phạm vi

Sau Sóng 0.9-A (`R186`), Sóng 0.9-B gồm 4 lát: **B1** `ST-1242` phủ `MsgId::Catalog(u16)`
625 mẫu 5 ngữ cho Tier-1 (types/syntax/loader/runtime); **B2** `ST-1243` tag lỗi
`proc.spawn_with`, thay `/bin/sh -c` trung gian trong `giet_ca_nhom` bằng `/bin/kill` trực tiếp,
xác minh HTTPS sparse mặc định Ed25519 + xoay khoá active→next; **B3** `ST-1244` DX delta thực sự
còn thiếu (`vis completion powershell`, rà REPL/dry-run/LSP parity); **B4** `ST-1245` kiểm toán
error model toàn bộ 461 hàm `API-STD` + đồng bộ generator docs 5 ngữ một nguồn.

## 2. Kết quả theo lát

- **B1 `ST-1242` (`6c4a3aeb`, `b883eed2`, `579e3274`)**: `MsgId::Catalog(u16)` trỏ bảng
  `crates/vis-diag/src/msg/catalog/rows.rs` **625 mẫu** đủ 5 ngôn ngữ (`vi/en/ja/zh/ko`), phát qua
  `diag_mau`/`diag_goi_y_mau`/`err_code_mau`/`err_here_mau`/`LoiMau::moi`/`Trap::mau`/`trap_mau`;
  audit raw-string Tier-1 = **0**; test `st1242_catalog_du_nam_ngu_va_key_sap_xep`,
  `st1242_raw_string_tier1_bang_0`; giữ output Vi mặc định byte-identical.
- **B2 `ST-1243` (`a2339bae`, `031b3765`)**: thêm tag ổn định `[proc.spawn.timeout]`,
  `[proc.spawn.idle-timeout]`, `[proc.spawn.output-limit]` cạnh `[proc.spawn.bad-arg]`; `giet_ca_nhom`
  gọi trực tiếp `/bin/kill -s TERM/KILL/0 -- -pid` (Windows giữ `taskkill /T /F`); xác minh
  `vis-pkg` HTTPS sparse đã bắt buộc Ed25519 mặc định fail-closed, `--allow-unsigned-local` chỉ
  local/loopback; thêm test xoay khoá `active`→`next` cho `vis-pkg` và `vis-up`; cập nhật ADR-031
  và `docs/thu-vien-chuan.md`.
- **B3 `ST-1244` (`5a55fd77`, `c942b040`)**: thêm `vis completion powershell`
  (`Register-ArgumentCompleter -Native -CommandName vis`, sinh từ cùng bảng
  `LENH_CAP1`/`LENH_PKG`/`CO_THEO_LENH`, cập nhật usage/help/main + test 4 shell + lỗi dùng; docs
  CLI 5 ngữ). Rà soát xác nhận các delta DX khác **đã có test xanh**: REPL đa dòng/`:type`/`:doc`/
  `Ctrl-R`, `add/remove/update --dry-run`, LSP quickfix/rename/inlay.
- **B4 `ST-1245` (`fc2b5aa5`, `f7af3710`, `c707312d`, `a1f45d61`)**:
  - **Kiểm toán error model 461 hàm**: **181** `Result[_, Error]`, **64** `Option`/`T?`, **216**
    hàm không kênh lỗi. Sửa **13** hàm `Result` từng trap `VS0501` khi phần tử/khoá/giá trị sai
    kiểu sang `Err(Error)` dữ liệu: `args.parse`, `csv.column`, `csv.encode_with`,
    `http.request`, `http.request_timeout`, `log.with_fields`, `proc.run`, `proc.run_out`,
    `proc.run_with`, `proc.run_with_out`, `proc.spawn`, `proc.spawn_with`, `str.from_chars`;
    `kiem_sig` hoãn kiểm phần tử container cho mọi hàm `Result` (mở đường `Err` cho
    `base64.encode`/`encode_url`, `sqlite.execute`/`query`/`query_one`/`explain`), và
    `sqlite.transaction` trả `Err` sau `ROLLBACK` khi callback trả không phải `Result` (tổng **20**
    hàm `Result` được khai thông/siết đường Err dữ liệu). Vá thêm `list.repeat([], n)` rỗng trả ngay
    thay vì treo với `n` khổng lồ. Thêm 8 unit test `st1245_*` trong `vis-runtime` (gồm test qua
    đúng `stdlib::call`/`call_std_slice`, không chỉ `goi`).
  - **Biên còn lại đã kiểm**: không có `panic!` do dữ liệu người dùng; 56 hàm không `Result` +
    6 hàm `Option` còn trap `VS0501`/`VS0507` ở tiền điều kiện/trần/tràn/NaN/callback đã ghi trong
    VD cũ (chữ ký đóng băng VD-129), và lỗi giữa luồng khi kéo `stream` (hợp đồng stream chưa có
    kênh lỗi). Không đổi API-STD để giữ cam kết tương thích.
  - **Generator docs 5 ngữ một nguồn**: `vis doc --std --lang vi|en|ja|zh|ko` tách generator
    `doc_std.rs`, tiêu đề/nhãn `md`/`html` theo ngôn ngữ + `<html lang>`, JSON trung lập ngôn ngữ
    và giống nhau cả 5 ngữ; Vi mặc định byte-identical. Test
    `st1245_doc_std_generator_5_ngu_mot_nguon` kiểm đủ 461 chữ ký, 5 ngôn ngữ, `VIS_LANG`/`--lang`
    precedence, lỗi `--lang` lạ.
  - **Khoá nguồn docs**: `test/web-sync-check.py` kiểm 5 trang `reference.html` khớp đúng
    461 tên + chữ ký `agent/API-STD.txt` (bắt cả key trùng); sửa drift `agent/README.md`
    424/27→461/29, `docs/SPEC.md` thêm `list.get_or`, `CHEAT-SHEET` (`bit.*` trả `Result`, thêm
    `http.resp_bytes`), `docs/cli.md` + 4 bản ngôn ngữ cập nhật `--std --lang`.

## 3. Bằng chứng cổng & rà soát

- `./vis-dev gate --fast`: **PASS** (log `/home/ps/vislogs/gate-st1245-final.log`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (`tong=100000 loi_tinh=5389 chay=94611 lech=0`,
  seed `3523158054`; log `/home/ps/vislogs/visdiff-st1245-final.log`).
- `cargo clippy --workspace --all-targets -- -D warnings`: Linux **PASS**
  (`/home/ps/vislogs/clippy-st1245-final.log`); cross-target clippy `vis-runtime`
  (`--no-default-features --lib`): macOS arm64 **PASS** (`clippy-st1245-mac-final.log`), Windows
  msvc **PASS** (`clippy-st1245-win-final.log`, allow một lint nền
  `permissions_set_readonly_false` của `vis-core`; full cross-clippy bị chặn bởi thiếu C
  toolchain `lib.exe`/`cc -arch`, không phải lỗi mã ViScript).
- `bin/vis-targets`: **PASS** cả hai cấu hình core/sqlite (47+47 ô, log
  `/home/ps/vislogs/targets-st1245-final.log`).
- WASI: `bin/vis-wasm-suite --build --runtime node` **30/30**
  (`/home/ps/vislogs/wasi-suite-st1245-final.log`); `bin/vis-wasm-sem --runtime node`
  **390/390, coverage 100%** (`/home/ps/vislogs/wasi-sem-st1245-final.log`).
- `./bin/vis-state-check` + `./bin/vis-docs-check --root .`: **OK**; `test/web-sync-check.py`
  **OK** (heading/meta/danh sách 5 ngữ + reference 5 ngữ khớp API-STD 461/461).
- Rà soát read-only (3 session): docs audit `ses_d7af2a454ffeCtBGfzqeFO22EX` (xác nhận gap
  `--std --lang`, drift SPEC/README/CHEAT); error-model audit `ses_d7af2a455ffeIqlP4NygnnDjba`
  (461 hàm, tìm `sqlite.transaction` callback + `list.repeat([], n)` treo, ghi nhận biên
  plain/Option đóng băng); review `ses_d7adef886ffe2wQSt8kYlQFPg1` (bắt BLOCKER `kiem_sig` chặn
  Err phần tử ở 6 hàm Result, csv mất `MsgId`, trùng tiền tố header HTTP; đã vá ở `f7af3710`).

## 4. Thay đổi hành vi thấy được

Không đổi API-STD/format/ABI; các hàm `Result` trên chỉ đổi **kênh lỗi** khi container chứa phần
tử/khoá/giá trị sai kiểu từ trap `VS0501` sang `Err(Error)` dữ liệu (đường dữ liệu hợp lệ đã qua
kiểm kiểu không đổi; 6 hàm `base64`/`sqlite` đi đúng đường Err sẵn có của dispatch/host).
`sqlite.transaction` rollback rồi trả `Err` khi callback sai `Result`; `list.repeat([], n)` rỗng
trả ngay không treo; `csv.encode`/`records`/`column_index` giữ nguyên chẩn đoán `MsgId` 5 ngữ.
`vis doc --std` mặc định Vi giữ nguyên; `--lang`/`VIS_LANG` đổi nhãn md/html 5 ngữ, JSON vẫn
trung lập.

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo ngoài mới, `VBC1 VERSION = 2`, `Value 32B`, R8 `37/40` (`vis-cli/tests`
8/15), max `src/` **848** (`crates/vis-host-native/src/async_net/mod.rs`), `API-STD = 461/29`,
`API-CODES = 59`, `1644` hàng QUEUE (cuối `ST-1245`; `ST-1232..ST-1245` DONE). Sổ đã cập nhật:
`QUEUE.md`, `ACTIVE.md`, `STATE.md`, `ROADMAP.md`, `agent/README.md`, docs CLI 5 ngữ,
`docs/SPEC.md`, `CHEAT-SHEET-ViScript.md`, `docs/thu-vien-chuan.md`, báo cáo `R187-viscript.{md,json}`.

## 6. Bước kế

Pha **0.9-C**: viết `docs/nang-cap-0.8-len-0.9.md` (sửa tay, không `vis migrate`), chạy Pre-Freeze
3-OS (`VD-288`; tách `H_code` khỏi `[ST-00]`, clippy 3 OS, `vis-diff 100k`, soak/fuzz, WASI
390/390+, VSIX, Web 5 ngữ, ký Ed25519 + smoke `vis-up`), gắn tag annotated `v0.9.0` (giữ bất biến
`v0.1.0..v0.8.0`) và đóng băng bề mặt công khai tiến tới `v1.0.0`.
