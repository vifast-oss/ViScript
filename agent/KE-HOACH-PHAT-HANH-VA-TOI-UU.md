<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Kế hoạch Tối ưu & Thực thi Phát hành ViScript (`v0.5.1 DONE → Async v2 + Pha 7 DONE (`ST-857..861` + `ST-863..867`) → v0.6.0 ĐÃ PHÁT HÀNH → Pha 4/v1.0.0 chờ duyệt`)

> **Vai trò tệp**: Bản điều phối tổng thể cho **Agent 2** sau khi phát hành **`v0.6.0` Latest** (`VD-887`, 2026-12-14) và Pha 7 bổ sung (`ST-863..867`, `R173`/`R174`, `VD-888..891`, 2026-12-15).
> **Ưu tiên hiện hành (`VD-891`, 2026-12-15)**:
> 1. **ĐÃ XONG — Pha 3 Async v2, HTTP Server Sản xuất & `async trait` (`ST-842..845`, `ST-843b`/`844b`/`844c`/`844b2`/`844c2`/`844c3`/`845b`)** — `R167..R170`, `VD-876..882`.
> 2. **ĐÃ XONG — Pha 7 Hiệu năng VM & Runtime (`ST-857..861` + bổ sung `ST-863..867`)** — `R171..R174`, `VD-883..886`, `VD-888..891`; **9/12 bài thắng Python runtime**, allowlist `R1-mềm` về **0 mục**, `fast_exec.rs` 991 dòng (`fast_ops.rs` 994).
> 3. **ĐÃ PHÁT HÀNH — `v0.6.0`** (`ST-862`, `VD-887`): tag annotated `v0.6.0` tại `6bd68c8e`, Release Latest 13 asset, smoke 3 máy PASS, web deploy `build-20261215022302`.
> 4. **CHỜ DUYỆT — Pha 4 Thư viện sản xuất, Warning, Đa ngữ 5 ngữ đầy đủ (`ST-846..856`)** — không tự mở trước khi chủ dự án duyệt.
> **Luật bất biến**: 0 `unsafe` (R2) · 1 dep ngoài duy nhất `regex-lite` (`VD-521`) · `size_of::<Value>() == 32` · `VBC1 VERSION = 2` · `API-STD = 420/27` (sau `http.resp_bytes`) · `API-CODES = 57` · `R8 ≤ 40` (hiện `37/40`, **cấm thêm tệp `.rs` cấp 1** dưới `crates/*/tests/`) · `R1-mềm ≤ 1.000` (allowlist **0 mục**, max 995 dòng `goi.rs`) · commit tiếng Việt có dấu UTF-8 (`VD-453`) · tách `[ST-###]` mã khỏi `[ST-00]` sổ (`VD-279`).

---

## 0. Mốc đã hoàn thành (`R159..R174` + `v0.6.0`, `1401` hàng `QUEUE`, cuối `ST-867` DONE)

- **Pha 1 Core Soundness (`ST-806..ST-813`)**: `SO-NO = 0 mở / 246 đóng`, `self` thật mọi `impl`, đóng `#235`/`#249`, `list[float]` rỗng `.sum()` = `0.0`, K3 `push`, `const` nâng `Option`.
- **Pha 2 Cú pháp & Công thái học — Sóng E (`ST-814..ST-826`)**: 20 method `Option`/`Result` + vá soundness HOF, sugar `bytes`, pipe `|>` đa đối số + `_`, `with` lồng chấm, format spec mở rộng, nối dòng `.method()`, `in`/`not in`, cắt lát `xs[a..b]`, `Config()` mặc định + unit variant theo `expect`, REPL v2, chẩn đoán đa ngữ `MsgId`, LSP inlay + goto xuyên gói + VSIX closure.
- **Phát hành `v0.5.0` (`ST-827..ST-828`, `VD-850..862`, `R161`)**: tắt quick-fix `VS0402` dò chuỗi, vá bug `date=1970-01-01` ở `bin/vis-release`, áp 5 dòng WASI oracle (`vis-targets --wasm` **390/390, rc=0**), gate 3-OS PASS (`ps`/`mps`/`psvn`), phát hành **13 asset** `v0.5.0` Latest (`30cc4b38`), đã dọn nhánh `plan/v050-pre-release`.
- **Sóng W + W2 + `v0.5.1` (`ST-829..834`, `ST-836..841d`, `VD-863..874`, `R162..R166`)**:
  - Hero ưu tiên Tải xuống (4 tab OS) + Chạy thử WASM 4 preset; mobile-first responsive CSS + font riêng `:lang(ja)`; logo ViScript gọn + cache bust `?v=sha8`.
  - **5 ngôn ngữ (`vi`/`en`/`ja`/`zh`/`ko`)** đầy đủ ở chẩn đoán, Web, 5 `README`, 5 bộ `docs/{en,ja,zh,ko}/`.
  - Máy chủ web dogfood bằng chính ViScript + SQLite ([`web/server/main.vis`](../web/server/main.vis)) + đoán ngôn ngữ IP > trình duyệt > `vi`; markdown runtime 15 trang guide; i18n JSON 108 khóa; admin/favicon/CSV; gom `web/server/static`; slug VI tiếng Anh + URL sạch 301.
  - **`v0.5.1` Latest** (`2026-12-14`): tag annotated `v0.5.1` tại `c48c9904`, 13 asset, smoke Linux + macOS arm64/Rosetta + Windows PASS.
- **Async v2 + Pha 7 + phát hành `v0.6.0` (`ST-842..862`, `VD-875..887`, `R167..R172`)**:
  - Async v2: `http.resp_bytes` (API-STD 419→420/27), HTTP server đa kết nối, HTTP async đủ 7 method, timer hợp tác, `scope:` có cấu trúc, `spawn` closure, `async trait`, `spawn d.m()` trên `dyn`.
  - Pha 7: `str.split` presize, JSON encode không `fmt`, `VisMap`/`VisSet` presize/index một probe, stream fast loop + fusion filter/map/take, scope cache; 12 bài benchmark thắng Python **7/12**; R1-mềm allowlist **0 mục**.
  - **`v0.6.0` Latest** (`2026-12-14`): tag annotated `v0.6.0` tại `6bd68c8e`, 13 asset khớp `SHA256SUMS` 12/12, smoke Linux + macOS arm64/Rosetta + Windows PASS; web `build-20261215022302` 5 ngữ `v0.6.0`, reference 420 hàm + `http.resp_bytes`.
  - **Pha 7 bổ sung sau `v0.6.0` (`ST-863..865`, `VD-888`/`VD-889`, `R173`, 2026-12-15)**: `str_transform` **−72,8%** (0,50× Python; 3 FastOp chuỗi), `json_roundtrip` −7,8% (`MakeMap` bốc thẳng stack + `VisMap::from_flat`), `set_ops` −6,9% (lõi union/intersect/diff một lượt + băm `Int` thẳng + 3 fast-arm VM); 8/12 bài thắng Python runtime; stdout sha 12/12 không đổi; không retag `v0.6.0`.
  - **Pha 7 bổ sung sau `v0.6.0` (`ST-866..867`, `VD-890`/`VD-891`, `R174`, 2026-12-15)**: `set_ops` **−18,8%** (0,273 ms, 1,49× Python; gộp vòng while add/has thành `SetAddIncLoop`/`SetHasIncCountLoop`, `FastOp` giữ ≤32 B), `fib_rec` **−11,1%** (18,178 ms, 0,90× Python; `CmpLocalConstRetLocalOrCallSub1`); **9/12 bài thắng Python runtime**; stdout sha 12/12 không đổi; không hồi quy >2%; không retag `v0.6.0`.

---

## 1. Ưu tiên 1 — Pha 3 Async v2, HTTP Server Sản xuất & `async trait` (`ST-842..845`, ~8–12 ngày)

> **Trạng thái 2026-12-15: DONE (`ST-842..845b`, `R167..R170`, `VD-876..882`), đã phát hành trong `v0.6.0`.** ADR đã chốt trước mã:
> [`ADR-020`](../docs/adr/ADR-020-http-server-production.md), [`ADR-021`](../docs/adr/ADR-021-async-http-timer.md),
> [`ADR-022`](../docs/adr/ADR-022-structured-concurrency.md), [`ADR-023`](../docs/adr/ADR-023-async-trait.md).
> Giữ nguyên `VBC1 = 2`, `Value = 32B`, `API-CODES = 57`; chỉ `API-STD` `419 → 420` (`http.resp_bytes`).

| Task | Mục tiêu & Chỗ sửa chính xác | Tiêu chí xong & Cổng bắt buộc |
|---|---|---|
| **ST-842** | **(HTTP server sản xuất · `ADR-020`)** thêm `http.resp_bytes(status, headers, body: bytes)`; máy chủ phục vụ nhiều kết nối bằng event loop hợp tác một luồng (`NetHost::thu_accept/thu_doc/thu_ghi`), `MAX_CONN = 64`, hạn tuyệt đối 5 s header/5 s thân/30 s ghi, handler tuần tự. Router `:id`, CORS để tầng ViScript; signal graceful ghi nợ (0 unsafe/0 dep). Chuyển `web/server/main.vis` ảnh/font/wasm sang `resp_bytes`, bỏ base64. | Test đỏ-trước: `resp_bytes` ảnh nhị phân parity interp ≡ VM; 2 client đồng thời (A chậm không chặn B); slowloris 408; trần 431/413/501 giữ; E2E `main.vis` png/wasm byte gốc. `gate --fast` + `vis-diff 100k lech=0` + `vis-web-build --apply`. |
| **ST-843** | **(Async I/O đầy đủ · `ADR-021`)** đưa `get_resp`, `request`, `post`, `post_json`, `put`, `patch`, `delete` qua `AsyncHttpEnv` với `HinhDang::DayDu` (method/headers/body, không redirect, trả map mọi mã); thêm `http_request_async`. Timer hợp tác: `Scheduler::frame_reactor_sleep` dùng timer tổng hợp, `time.sleep_ms` trong frame không còn `Err`. | Test loopback interp ≡ VM cho đủ 7 hàm; `sleep_ms(10)` không chặn task khác; huỷ giữa sleep sạch waiter/reg; sync ngoài frame không đổi byte; `gate --fast` + `vis-diff 100k lech=0`. |
| **ST-844** | **(Structured concurrency · `ADR-022`)** phase A: `Task.cancel()`, `Task.await_timeout(ms)`, `task_all`, `task_race`, named args cho `async fn`; phase B/C: `scope:` và `spawn` closure ghi rõ ở `ST-844b`/`ST-844c`. | Test cancel `Moi`/`Pending`/giữa `recv`/HTTP; timeout hit/miss/probe 0; all giữ thứ tự/fail-fast; race first-wins không huỷ loser; named args parity interp ≡ VM; `gate --fast` + `vis-diff 100k lech=0`. |
| **ST-845** | **(`async trait` · `ADR-023`)** parser `trait_item` ăn `async`; `TraitMethodSig.is_async`; bỏ `VS0415` cho `TraitMethod`; lệch async trait↔impl ⇒ `VS0412`; interp `call_dyn_method` tạo `Task`; VM dùng hậu tố `$async` trong `Func.name` + bảng RAM `dyn_async`, giữ `VBC1 = 2`. `spawn d.m()` tách `ST-845b`. | Test async trait + impl async, lệch hai chiều, default async, supertrait, dyn await, cache-hit; `async trait T:` vẫn `VS0415`; `gate --fast` + `vis-diff 100k lech=0`; cập nhật `docs/xu-ly-trait.md` + `docs/xu-ly-bat-dong-bo.md`. |

**Cổng cuối sóng (`VD-289`)**: `./vis-dev gate --fast`; `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`); `cargo clippy --workspace --all-targets -- -D warnings`; `./bin/vis-targets --wasm`; `./bin/vis-web-build --apply`; `worker_leak_it stress_dai_5x10k_cancel_budget_print_cross` + `fuzz_mutate` ở lát chạm scheduler/frame/VM.
**Đã phát hành `v0.6.0` (`VD-887`, 2026-12-14)** — tag annotated `v0.6.0` tại `6bd68c8e`, 13 asset, smoke 3 máy PASS.

---

## 2. Ưu tiên 2 — Pha 4: Thư viện sản xuất, Warning, Đa ngữ 5 ngữ đầy đủ & `v1.0.0` (`ST-846..856`)

*Mỗi lát thay đổi `API-STD` hoặc `API-CODES` đều cần ADR ngắn và A0 ký trước khi regen freeze (`api_dong_bang`):*

- **ST-846 — Warning K3/`if let` + Đa ngữ 5 ngôn ngữ đầy đủ**: ADR cấp mã Warning **`VS0417`** (`must_use` bỏ qua giá trị trả về của phương thức thuần) & **`VS0418`** (`if let` irrefutable), đồng bộ `API-CODES.txt` (57→59) ↔ `SPEC.md §7.2` (R10) ↔ `explain` 5 ngôn ngữ; mở rộng `MsgId` phủ 100% `VS01xx..VS07xx` (kể cả trap `VS05xx`) và dịch riêng `long_help` cho `zh`/`ko`.
- **ST-847 — CSPRNG Windows + Chuẩn hoá API di sản**: ADR riêng bổ sung host CSPRNG cho Windows (gỡ known-limitation `VS0604` của `v0.5.0`); `fs.read_raw`/`fs.write_raw` dùng `bytes` thật; `ProcOut{code, stdout, stderr}` cho `std.proc`.
- **ST-848 — Streaming I/O O(1) RAM**: `fs.read_lines_stream(p) -> stream[str]`, `csv.stream`, `json.decode_lines_stream`.
- **ST-849 — `std.bit` & nhị phân**: 7 phép bit từ `SPEC.md §12` + đọc/ghi `u16/u32/u64` LE/BE trên `std.bytes`.
- **ST-850 — `sqlite.transaction` & tiện ích DB**: `sqlite.transaction(h, fn(): ...)` tự `COMMIT`/`ROLLBACK` + helper `as_bool`/decode record gọn.
- **ST-851 — CLI / DevOps**: `fs.temp_file`/`fs.temp_dir` (`0700`), `proc.spawn` streaming, `std.term` (bảng/màu tôn trọng `NO_COLOR`, tái dùng `vish-term`).
- **ST-852 — Kiểm thử & Benchmark người dùng**: `assert_eq(a, b)`/`assert_ne`/`assert_err` in diff rõ, `vis test --filter`, `bench fn`.
- **ST-853 — Hệ sinh thái**: registry mẫu `vis pkg`, gỡ legacy `--vm` theo chính sách deprecate.
- **ST-854 — `COMPATIBILITY.md` 1.0 + Pre-Freeze 3-OS + soak 24h + fuzz 8h**.
- **ST-855/856 — Dự phòng đóng gói `v1.0.0`**: VSIX/installer, ghi chú phát hành, smoke 3 máy.

---

## 3. ĐÃ XONG — Pha 7: Hiệu năng VM & Runtime (`ST-857..861` + `ST-863..867`, `R171..R174`, trong `v0.6.0` + bổ sung sau phát hành)

*Mục tiêu: thắng Python ≥ 9/11 bài benchmark runtime. Luật cứng (`VD-511`): mỗi tối ưu phải qua đối chiếu cặp Muse + SubQ/Iceman, đo A/B release thực tế trên `ps` (`taskset -c 2`, median ≥ 9 lượt) cải thiện ≥ 5%, hồi quy bài khác ≤ 2%, stdout sha256 12/12 không đổi, `vis-diff 100k lech=0`.*

| Task | Mục tiêu & Trọng tâm kỹ thuật | Tiêu chí đạt |
|---|---|---|
| **ST-857** | `str_transform` (2,23× Python): ASCII fast-path cho `split`/`trim`/`replace`/`upper`/`lower`; `StrAppendLocal` tránh cấp phát lặp; scratch buffer. | Giảm ≥ 20% wall-time; không hồi quy `str_concat`/Unicode. |
| **ST-858** | Direct `derives Json` + single-pass JSON; tối ưu vòng nóng `vis-core/src/json`. | `json_roundtrip` < 1,1× Python; parity 100% RFC 8259. |
| **ST-859** | `VisMap`/`VisSet`: `from_entries_sized`, đường nóng khoá `str`/`int` tránh `Value::clone` thừa. | `map_build`/`set_ops` giảm ≥ 15%; `Value` 32B. |
| **ST-860** | Fused `stream.map + filter`; key-extractor nhanh cho `sort_by`/`group_by`/`min_by`/`max_by`. | `stream_pipeline`/`sort_records` thắng Python; thứ tự ổn định & trap callback 100%. |
| **ST-861** | Tách `crates/vis-vm/src/vm/fast_exec.rs` (1.127 → ≤ 950 dòng) + Monomorphic IC trong RAM cho `GetField`/`CallMethod`; chỉ đề xuất `VBC1 v3` nếu A/B chứng minh ≥ 10% không đạt thuần RAM. | Allowlist `R1-mềm` rỗng; A/B ≤ 2%; báo cáo 12 bài benchmark; chuẩn bị `v0.6.0`. |
| **ST-863** | `str_transform`: 3 FastOp RAM chuỗi (`StrUnaryLocalAssign`, `StrReplaceLocalConstAssign`, `StrSplitJoinLocalConstAssign` gộp `join(split(s,s1),s2)` khi `s1` khác rỗng, quét ô `parts` chết + chặn `MakeClosure`). | ≥5% (đạt −72,8%, 0,50× Python); stdout sha không đổi; parity interp≡VM. |
| **ST-864** | `json_roundtrip`: `MakeMap` bốc cặp thẳng stack + `VisMap::from_flat`/`Value::map_flat` (bỏ `Vec<(K,V)>`), kiểm stack trước khi `span_at`. | ≥5% (đạt −7,8%); test `from_flat` khớp `from_pairs` + bulk. |
| **ST-865** | `set_ops`: lõi `union_voi`/`loc_giu` một lượt + `dung_tu_bam` + băm `Int` thẳng `[-2^53, 2^53]` khớp `eq_value` + 3 fast-arm VM `union/intersect/diff`. | ≥5% (đạt −6,9%); test đối chiếu + parity interp≡VM set lớn. |
| **ST-866** | `set_ops`: FastOp gộp vòng while `SetAddIncLoop` (13 lệnh, limit local/const) + `SetHasIncCountLoop` (18 lệnh, hit/miss, sentinel limit giữ `FastOp` ≤32 B). | ≥5% (đạt −18,8% driver; 1,49× Python); test matcher/exec + parity set lớn. |
| **ST-867** | `fib_rec`: FastOp `CmpLocalConstRetLocalOrCallSub1` gộp guard+return-lá hoặc self-call sub 1 (shape 11 lệnh, `in_edges` thủ công, `w_true`/`w_false`). | ≥5% (đạt −11,1% driver; 0,90× Python); test matcher/exec + parity `fib(10)`. |

---

## 4. Nhắc việc vận hành cho Agent 2

- **Luôn truyền `</dev/null`** cho `./vis-dev check`, `./vis-dev gate --fast`, `test/vi-du-smoke.sh`.
- **Kiểm đồng bộ sổ bằng máy trước khi push `[ST-00]`**: `./bin/vis-state-check`, `./bin/vis-docs-check`, `python3 test/report/check_report.py --all`.
- **2 commit `[ST-00]` tách bạch**: commit 1 ghi `QUEUE.md`/`DECISIONS.md`/`DECISIONS-INDEX.md`/`SO-NO.md` → lấy `H_SO`; commit 2 ghi `R<n>-viscript.{md,json,json.license}` với `"head": H_SO` + đồng bộ `ACTIVE.md`/`STATE.md`/`ROADMAP.md`.
- **Freeze API**: chỉ regen `API-STD.txt` sau khi ADR + dòng `VD` nêu đích danh mục thêm; regen trong commit `[ST-00]` riêng, không trộn `[ST-###]`.
- **Subagent (`VD-511`)**: mỗi task cặp Muse + SubQ/Iceman, chỉ đọc; báo cáo ở `/tmp/opencode/audit-fleet/`, summary ≤ 20 dòng; phiên chính implement/merge.
- **Không tự tạo tag/Release mới** khi chưa có xác nhận của chủ dự án; giữ mỗi lát gọn, tránh micro-commit lắt nhắt.
