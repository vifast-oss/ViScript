<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R164: Sóng B `v0.5.1` (`ST-835`, `ST-839`, `ST-840`)

- **Round:** R164 (nối R163; `v0.5.0` vẫn là Latest 2026-12-13)
- **HEAD nền:** `ca6d3fba [ST-00]` (sổ `VD-865`); báo cáo này là commit `[ST-00]` kế tiếp
- **Ngày:** 2026-12-14
- **Trạng thái:** `ST-835`, `ST-839`, `ST-840` DONE; **chưa tạo tag `v0.5.1`**, chờ chủ dự án quyết định cắt bản bảo trì hay đi thẳng Pha 3

## 1. Các lát đã xong

| Task | Commit | Nội dung | Kiểm chứng |
|---|---|---|---|
| ST-835 | `1e35b5f5` | Quick-fix `VS0402` viết lại trên CST: định vị `MatchExpr`/`MatchStmt` + `MatchArm`, đọc danh sách nhánh từ `ChanDoan.msg_id`/`msg_args`, dùng `KetQua.eol` và thụt lề nguyên văn; guard `visup update` chỉ nhận tên kênh | 7 ca LSP (cơ bản, arm nhiều dòng, comment `:`, 2-space, CRLF, trong ngoặc, record pattern) áp `TextEdit` rồi `vis check` xanh; `visup update 0.5.0` và `default_toolchain` số version exit 2 kèm hướng dẫn |
| ST-839 | `6d9fb600` | `vis_interp::run_voi_env` giữ env cấp tệp của phiên, khoá theo tên; bỏ qua câu lệnh prefix trước mốc, đánh dấu lại `var` mutable; preflight `--preflight` cho `vis-targets`/`vis-wasm-suite` và gate macOS/Windows | `inc()` 2 lần in `2`; `for` cộng dồn sang lượt sau giữ `5`; `let d = c * 10` đọc state mới; fixture 45/46 xác nhận thiếu target/runtime trả exit 3 |
| ST-840 | `72ace9f4` | `kiem_hof_param` chỉ carve khi cả hai phía còn generic; `Ty::HttpHeadResp` + hiển thị `Result[HttpHeadResp, Error]`; `web/server/main.vis` dùng `str.escape_html`; README quyền tối thiểu; nav desktop dồn phải | `types_it` + `lang_it` khoá FN-1 và tên danh nghĩa; `vis check web/server/main.vis` xanh; deploy `jp` và kiểm HTTPS 5 ngữ |

## 2. Quick-fix `VS0402` bản CST

Bản dò chuỗi ở `v0.5.0` đã bị tắt vì có thể sinh mã hỏng. Bản `ST-835` đi qua cây cú pháp:

- `tim_match` chọn `MatchExpr`/`MatchStmt` sâu nhất chứa `diag.span.start`;
- `nhan_thieu` chỉ đọc `MatchMissing`/`MatchUndetermined` từ `ChanDoan`, không bóc câu tiếng Việt;
- `thut_le_arm` lấy nguyên văn khoảng trắng đầu dòng của arm cuối, fallback 4 dấu cách;
- `cuoi_dong_arm` lùi qua `NEWLINE` đã bị suite nuốt để chèn trước EOL;
- `than_arm` lấy dòng đầu của `Suite` qua span CST, không tách theo `:` của comment/guard/record pattern;
- `KetQua.eol` giữ `\r\n` của buffer gốc dù `text` đã chuẩn hoá CRLF→LF.

## 3. REPL state bền và `BLOCKED-ENV`

`run_voi_env` nhận ảnh chụp `tên → Value` của lượt trước, dựng lại `Env` theo `sym` của HIR hiện tại, rồi bỏ qua các câu lệnh cấp tệp kết thúc trước mốc prefix. Nhờ vậy:

- đột biến trong hàm (`inc()`) và vòng lặp (`for …: c = c + 1`) không mất qua lượt;
- initializer `let`/`var` không chạy lại nên tác dụng phụ không lặp;
- `:load` phụ thuộc vẫn giữ giá trị;
- `:reset` xoá cả prefix lẫn env.

Bốn script cổng có nhãn `BLOCKED-ENV: <thiếu gì>` và exit 3. `vis-targets --preflight` kiểm `wasm32-unknown-unknown` + `wasm32-wasip1`; `vis-wasm-suite --preflight` kiểm thêm runtime. Fixture ca 45/46 chứng minh thiếu target/runtime không bị báo FAIL giả.

## 4. HOF, `HttpHeadResp` và máy chủ web

- **HOF FN-1:** carve generic chỉ còn khi cả `elem` và tham số closure cùng chứa tham số kiểu. `T` với `str`/`int` cụ thể báo `VS0412`, ca `T → T` hợp lệ vẫn qua.
- **ADR-019 H1:** thêm `Ty::HttpHeadResp`; `http.head`/`http.head_timeout` giữ `ResultHead`, `API-STD` vẫn 419 hàm. `TypeTable::show` in `Result[HttpHeadResp, Error]` cho hình dạng `Result[map[str, {error}], Error]`, nên chẩn đoán không còn rò `{error}`. Chỉ đổi hiển thị, runtime/`Value`/`VBC1` không đổi.
- **Máy chủ web:** `esc()` tự viết (thiếu `"`/`'`) được thay bằng `str.escape_html`. README ghi rõ `std.sqlite` file-backed vẫn chặn `cap`/`--grant` theo VD-241 §8, nên sản xuất dùng `--no-strict-caps` với user riêng, `DATA_DIR` 0700, static chỉ đọc và nginx phía trước. Khi ST-849 mở cap, lệnh `--grant data=… --grant static=…` đã được ghi sẵn.
- **Nav desktop:** logo trái, cụm điều hướng + ngôn ngữ + GitHub dồn phải ở `min-width: 1201px`; breakpoint hamburger giữ nguyên.

## 5. Bất biến giữ nguyên

`VBC1 = 2`, `Value` 32 B, `API-STD = 419/27`, `API-CODES = 57`, 0 `unsafe`,
1 dep ngoài `regex-lite`, R8 = 37/40, `doc-examples BLOCK_COUNT = 31`.
R1-mềm trở lại đúng 1 tệp `src/` > 1000 dòng: `crates/vis-vm/src/vm/fast_exec.rs` 1130
(`vis-interp/src/lib.rs` đã tách `phien.rs`, còn 938 dòng).

## 6. Cổng nghiệm thu

- `./vis-dev gate --fast </dev/null`: **PASS** (fmt, clippy `-D warnings`, R1..R11, self-test, build, doc-examples, `vi-du-smoke` 256/256).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (100000 ca, 94611 chạy).
- `./bin/vis-parity-sem --with-conformance`: **1088 ca, lệch 0**.
- `bash test/fixtures/run_fixtures.sh`: **46/46 PASS**, gồm ca âm tính `BLOCKED-ENV` exit 3.
- `./bin/vis-state-check`: OK; `./bin/vis-docs-check`: OK 964 liên kết / 152 tệp; `python3 test/report/check_report.py --all`: PASS.
- `./bin/vis-web-build --apply`: PASS, 5 ngữ × 61 khóa, wasm gzip-9 1.677.014 B ≤ 2.097.152 B.
- Deploy `jp` (`/opt/viscript-web`, wasm `vis-wasm-run-9e15363d`): HTTPS `/`, `/en/`, `/ja/`, `/zh/`, `/ko/`, `/healthz` đều **200**, healthz `ok`. Rollback in trong log deploy.

## 7. Nợ còn

- Tag/Release `v0.5.1` chưa tạo; chờ chủ dự án quyết định cắt bản bảo trì hay đi thẳng Pha 3.
- `std.sqlite` file-backed vẫn chưa dùng được `cap`/`--grant` (VD-241 §8), dời sang ST-849.
- HOF FN-2 (`Unknown` lồng) và FN-3 (`sort_by`/`min_by`/`each` dạng lệnh) vẫn ngoài phạm vi lát này; đã ghi nhận từ `hof-review-muse.md`.
- `long_help` zh/ko vẫn dùng bản EN; `docs/tour.md` tiếng Việt vẫn chờ trần `BLOCK_COUNT`.

## 8. Kết luận

Sóng B đóng xong ba món nợ chính của `v0.5.1`: quick-fix `VS0402` an toàn theo CST, REPL giữ state thật qua lượt, cổng phân biệt `BLOCKED-ENV` với FAIL, và `http.head` hết rò `{error}` trong chẩn đoán. Web 5 ngữ đã deploy lại và kiểm sống. Việc còn lại là quyết định cắt `v0.5.1` hay mở Pha 3 hiệu năng.
