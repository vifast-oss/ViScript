<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R186: Sóng 0.9-A — Sạch nợ kiến trúc (fsio, vis-core::parse, chia tệp >850)

- **Round:** R186 (nối R185)
- **HEAD nghiệm thu:** `a49163aa` (cập nhật theo commit sổ `[ST-00]`; code cuối `c262ab0b`)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1233..ST-1241` DONE (0.9-0 + 0.9-A đóng), `ST-1242..ST-1245` READY (0.9-B), `blocked: []`.

## 1. Bối cảnh & phạm vi

Sau `0.9-0` khôi phục cổng/sổ (`ST-1232`) và phát hành `v0.8.0` (`ffe0a462`), Sóng 0.9-A gồm 3 nhóm:
**A1** `ST-1233`/`ST-1234`: mở rộng `vis-core::host::fsio` (`ghi_tep_atomic`, `mo_doc_an_toan`, `mo_ghi_append_an_toan`, `KhoaTep`/`khoa_tep`, `ghi_tep_moi_voi_quyen`, `tao_tep_tam_moi`, `ghi_tep_atomic_voi_quyen`) + `limits` HTTP/cache/history/LSP/bundle, di trú Cụm 1 CLI/vish-edit/LSP/store_lock rồi Cụm 2 loader/pkg/up/host-native/plugin-host; **A2** `ST-1235..ST-1237`: thêm `vis-core::parse` (`so`, `http_header`, `percent`, `url`, `ngay_http`) và gom TOML loader/pkg dùng chung `vis_core::toml` (thêm trần node `TOML_MAX_NODES`), di trú `vis-http`, `vis-up`, `vis-lsp`; **A3** `ST-1238..ST-1241`: tách cơ cấu toàn bộ tệp `src/` >850 dòng (vis-diag, vis-http, CLI/up/pkg/host-native, runtime/types/syntax/hir/bytecode, lõi nóng VM/interp, các tệp >850 còn lại) giữ 0 đổi ngữ nghĩa, giữ vòng dispatch nóng/`#[inline(always)]`, A/B ≤2%.

## 2. Kết quả theo nhóm

- **A1 (`ST-1233`, `ST-1234`)**: `vis-core::host::fsio` là nguồn duy nhất cho đọc/ghi an toàn (O_NONBLOCK + kiểm handle/tệp thường/trần/symlink), ghi atomic 1 nguồn (retry 8 tên, giữ quyền đích mask 0o777, fsync cha, fallback copy Windows), `KhoaTep` dùng chung giữ `$VIS_HOME/store/.lock` + hạn 30s + VS0706; di trú `vis-up` (thêm cạnh dep nội bộ `vis-core`), `vis-loader`, `vis-pkg`, `vis-host-native`, `vis-plugin-host`; vá rà soát SubQ (`c395a05c`: fallback copy Windows khi rename lần hai lỗi, `pkg keygen` dùng fsio, test retry 8 tên, `vis-up/archive` bỏ so khớp chuỗi thông điệp fsio).
- **A2 (`ST-1235..ST-1237`)**: `vis-core::parse::{so,http_header,percent,url,ngay_http}` dùng chung; giữ nguyên thông điệp lỗi/mã HTTP/test R185. `vis-core::parse::url` gom tách scheme/userinfo/host/port/path/query (IPv6 `[...]`, chặn nhiều `:` trần, bỏ fragment, query-only `/`, port thập phân); `parse::ngay_http::doc_http_date` dùng cho cookie. `vis-loader/src/toml.rs` thành wrapper mỏng trên `vis_core::toml::decode` (giữ `Val`/`Table`, từ chối float/date, xoá ~660 dòng parser trùng; `vis-pkg` hưởng lợi) + `TOML_MAX_NODES=1_000_000`.
- **A3 (`ST-1238..ST-1241`)**: tách `vis-diag` `msg`/`explain` theo nhóm `vs01..vs08`; `vis-http` `async_http/{mod,client,server}` + `tests/{mod,url,header,h1,h2}` (trong `src/`, 0 tốn R8); CLI/up/pkg/host-native; runtime/types/syntax/hir/bytecode (3 commit theo crate); `vis-vm` (`vm/than`, `fast_ops/phu`, `fast_exec/than`, `exec/than`) và `vis-interp` (`frame/expr/than`, `worker/than`, `proc_expr_than`, `src/than`) chỉ đưa arm lạnh/helper ra ngoài (`#[inline(never)]`), giữ vòng dispatch nóng/`#[inline(always)]`; chốt thêm vis-core (gc/fsio tests), vis-loader (nap), vis-lsp (code_action) và sửa literal `usize` tar header sang `u64` để `vis-pkg` check được wasm32. Toàn bộ tệp `src/**/*.rs` ≤ **849 dòng** (`crates/vis-vm/src/vm/exec.rs`).

## 3. Bằng chứng cổng & rà soát

- `./vis-dev gate --fast`: **PASS** (log `/home/ps/vislogs/gate-st1241-final.log`), gồm fmt/clippy workspace `-D warnings`, rustdoc, luật R1..R11, DAG 5 tầng, self-test, L0 test, doc-examples, web-lessons 145/145.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (`tong=100000 chay=94611 lech=0`; log `/home/ps/vislogs/visdiff-st1241.log`).
- A/B ST-1241 (base `fe7acceb` vs new `25e74a95`+`3c3a4ece`): `vis-bench --runs 21`, stdout sha256 khớp 5/5 bài ở cả interp+VM; wall median không hồi quy >2% ở bài nặng; `opt-bench-x7` 700k vòng median 53,91→51,63 ms (−4,23%), `mapbench` 12,03→11,98 ms (−0,39%), `opt-bench` 12,13→11,98 ms (−1,19%); chi tiết `/home/ps/vislogs/ab-st1241-summary.txt`, `ab-st1241-*.json`.
- `clippy --workspace --all-targets -- -D warnings`: Linux PASS (trong gate). `bin/vis-targets`: **PASS** (47+47 ô đạt kỳ vọng riêng, Windows/wasm32 cross-check; log `/home/ps/vislogs/targets-st1241.log`). WASI: `vis-wasm-suite --build --runtime node` **30/30** (`/home/ps/vislogs/wasi-suite-st1241.log`); `vis-wasm-sem --runtime node` **390/390** coverage **100%** (`/home/ps/vislogs/wasi-sem-st1241.log`).
- Rà soát độc lập SubQ cho ST-1234 (`/tmp/opencode/st1234-review-subq.md`): không BLOCKER; các điểm CAO/THẤP đã vá ở `c395a05c`.

## 4. Thay đổi hành vi thấy được

Không đổi ngữ nghĩa/API công khai/SPEC; chỉ gom code trùng và sửa lỗi biên dịch wasm32 ẩn trong `vis-pkg/archive.rs` (literal `0o77_777_777_777` so dạng `u64`). `vis-core::parse` là API nội bộ crate; `vis_core::toml` giữ `decode/encode`; `vis-loader::toml::{Val,Table,parse}` giữ nguyên kiểu, từ chối float/date như trước; `builtin_method::METHODS` chuyển từ `&[BuiltinMethod]` const sang `LazyLock<Vec<BuiltinMethod>>` nội bộ `vis-hir` với cùng thứ tự/nội dung 84 hàng (test `builtin_method_tests` xanh).

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo ngoài mới (chỉ thêm cạnh nội bộ `vis-up → vis-core`, `vish-edit → vis-core`), `VBC1 VERSION = 2`, `Value 32B`, R8 `37/40` (`vis-cli/tests` 8/15), max `src/` **849** (`crates/vis-vm/src/vm/exec.rs`), `API-STD = 461/29`, `API-CODES = 59`, `1644` hàng QUEUE (cuối `ST-1245`; `ST-1232..ST-1241` DONE). Sổ đã cập nhật: `QUEUE.md`, `ACTIVE.md`, `STATE.md`, `ROADMAP.md`, `DECISIONS-INDEX.md` + báo cáo `R186-viscript.{md,json}`.

## 6. Bước kế

Sóng **0.9-B** (`ST-1242..ST-1245`): `ST-1242` phủ `MsgId` 5 ngữ cho 237 điểm phát runtime/Tier-1 (4 lát syntax/types/loader → vm/interp trap VS05xx → runtime stdlib → cli/lsp, exhaustive match 5 ngữ, audit raw-string = 0, cập nhật `docs/chan-doan-da-ngu.md`); `ST-1243` delta bảo mật/runtime (`proc.spawn_with` tag lỗi + `/bin/kill` không shell; `vis-pkg` HTTPS sparse mặc định Ed25519 + test xoay khoá); `ST-1244` delta DX (REPL/completion/add-remove-dry-run/LSP parity); `ST-1245` kiểm toán error model + docs 5 ngữ. Cổng chốt 0.9-B: gate --fast + vis-diff 100k + clippy 3 OS + vis-targets + WASI smoke + `R187`. Không `vis migrate`, không compat 0.7, không retag `v0.1.0..v0.8.0`.
