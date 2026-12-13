<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-862` · **Pha A xong · Pha 1 Core Soundness ST-806..810 ĐÃ ĐÓNG · Sóng E ST-811..826 ĐÃ XONG · A0 chốt `VD-850..862` (Conditional GO `v0.5.0`, chưa tag) · API-STD 419/27 module · `1361` QUEUE (cuối `ST-826` DONE) · cổng `VD-289` phát triển kiến trúc**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 0. Nhắc việc BẮT BUỘC mỗi vòng: subagent (`VD-511`, `AGENTS.md` §7)

> **Tạm dừng fleet 2026-12-13 (ST-700..703)**: `opencode-go/iceman-contributor-free` trả `provider.rate-limit` (429, `retryAfterMs` ~9,5 giờ) và harness **tự retry** nên session con trông như treo; phiên chính đã hủy 18 session cũ và **khi đó không spawn thêm** cho tới khi provider hồi phục. Guard 0-token (`automation` 2 phút/lần) quét message `retry.error` của session con, `interrupt` + `DELETE` session lỗi; chạy 35 lần, 0 session kẹt. Trong thời gian này phiên chính tự làm, vẫn giữ luật tách commit/gate. Khi mở lại fleet, bật cặp Muse + đối chiếu theo §7.
>
> **Mở lại fleet 2026-12-14**: các model free `opencode-go` chạy bình thường; fleet đọc-only giữ ≥4 session (mỗi task có Muse Ember 1.1 + model free khác), dừng theo mốc 09:50 JST.

### 0.1 Trạng thái fleet (cập nhật mỗi sóng, không xoá dòng)

> **Bảng fleet cũ** (2026-12-10..13) đã chuyển vào [`archive/state/ACTIVE-fleet-2026-12-13.md`](archive/state/ACTIVE-fleet-2026-12-13.md). Fleet **đang chạy lại từ 2026-12-14** (các model free `opencode-go`), giữ ≥4 session đọc-only tới 09:50 JST; nhật ký chi tiết ở `/tmp/opencode/audit-fleet/FLEET.md`.

### 0.2 Checklist mỗi vòng

- [ ] **Chỉ dùng model free `opencode-go`**: `opencode-go/muse-ember-1.1-free` (bắt buộc 1 bản/task) + `opencode-go/subq-savant-1.4-free`/`opencode-go/iceman-contributor-free`; **không** dùng `opencode/*`, Beam hay model trả phí.
- [ ] **Trước khi viết mã**: mở **cặp đối chiếu** (**Muse + SubQ/Iceman**) chạy **song song**, chỉ đọc; prompt phải có repo/nhánh/HEAD, baseline đo được, danh sách tệp, bất biến repo, định dạng đầu ra.
- [ ] **Fleet nền**: luôn giữ **≥4 session free** (2 task × 2 model); session xong ⇒ mở task khác cùng model ngay; báo cáo đầy đủ ở `/tmp/opencode/audit-fleet/`, chỉ trả summary **≤20 dòng**.
- [ ] **Trước khi chọn sóng**: chạy **recon API gap** (1 subagent) để không lặp hàm đã có; ghi ứng viên + `file:line` + ước tính %/rủi ro.
- [ ] **Trước khi merge**: đối chiếu Beam ↔ Iceman; mâu thuẫn ⇒ phiên chính tự A/B bằng `target/debug/vis` + test đích; **không tin báo cáo suông**.
- [ ] **Khi tạo `R<n>`/`VD`**: ghi session ID + kết luận subagent vào báo cáo để vòng sau không quên.
- **Miễn trừ**: chỉ task cơ học nhỏ (sửa import, `fmt`, gom bảng) — ghi rõ "miễn subagent (`VD-511`)" trong commit/báo cáo.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | tip **R160 + A0 `VD-850..862`** (`ST-811..826` DONE) | **ỔN ĐỊNH · CONDITIONAL GO `v0.5.0`** | Sóng E hoàn tất (`SO-NO = 0/246`, `1361` QUEUE, `API-STD = 419/27`, `vis-parity-sem --with-conformance` 1088/0, `vis-diff 100k` lech=0); A0 đã chốt đủ 10/10 mục `R160 §6` (`VD-850..862`, `SPEC.md` 419/27 & `SPEC-lex.md` đồng bộ). Agent 2 thực thi chặng đóng băng `ST-827..828` (tắt quick-fix `VS0402`, vá `vis-release` date, áp 5 dòng WASI oracle, tái kiểm 3-OS trên `H_code`, đóng gói 13 asset) theo [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md). Release công khai vẫn `v0.4.0`; tag `v0.5.0` chờ xác nhận cuối sau khi 13 asset kiểm sống xong. |
| **`plan/st514-dyn-trait-dispatch`** | đã ghép & **xoá** (local + `origin`) sau hợp nhất về `main` | **DONE** | Tip nhánh `42791b8b [ST-514n]` (+ `[ST-514o]` test hiện trạng + docs D1/D2); `VD-599`/`VD-600` chốt trên `main`. |
| **`plan/web-redesign`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Bản redesign đã deploy lại lên `jp` và nghiệm thu trực tiếp đạt. |
| **`plan/st309-qa`** | `623f3ba5` | **ĐÃ XOÁ** (local + `origin`) theo chỉ đạo chủ dự án 2026-12-11 | Journal bằng chứng #195 giữ nguyên trên `main` (`agent/JOURNAL/st309-qa.md`, tracked từ `979d28e1`); 4 probe QA một lần không giữ. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG** ⚠, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 1130 dòng (`crates/vis-vm/src/vm/fast_exec.rs`)** (R1 cứng 1500), `BLOCK_COUNT = 31`, `API-STD = 419/27`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/246/0/5/1 = 252`.
- **Khoá cache**: `0.5.0+v050-2026-12-14-optresult-pipe-in-slice-ctor-enum-repl2-msgid-lspmatch` (ghim `c67a1bcc…`); cache cũ tự vô hiệu.

## 2. ST-514 đã đóng (`VD-599` — dyn ↔ trait dispatch; `VD-600` Q-F/Q-A/Q-E)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-590..640`) · [`reports/R131-viscript.md`](reports/R131-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---|---|
| **`ST-514a..k`** | **DONE** | dyn ↔ trait dispatch: khoá theo trait, trait mặc định, `Show` B′ (`VD-241`), int→float runtime; đóng nợ #217/#222/#223 (theo sổ SO-NO). |
| **`ST-514l..n`** | **DONE** | Vá tiền-hợp-nhất: phantom đệ quy qua container/branch/trường (`hop_phantom.rs`), khử trùng `VS0302`, `ao_ctor` chỉ hoà-hợp ô ảo (lát n @ `42791b8b`). |
| **`VD-599`/`VD-600`** | **DONE** | Đóng ST-514 + đảo Q2 (`VD-599`); Q-F/Q-A/Q-E + tag/release PAUSED (`VD-600`). |

- **API-STD**: **419 hàm**, 27 module (`fs.remove_dir/remove_all/modified`, `list.find/position/any/all/count/take_while/drop_while/min_by/max_by/remove_at/stdev/insert/sum_by`, `map.keys_sorted`, `map.from_entries`, `str.reverse/remove_prefix/remove_suffix/parse_int_or/parse_float_or`, `json.get_path_str/int/bool/float`, `json.pointer_str/int/bool/float`, `str.parse_bool_or`, `fs.write_lines`, `csv.column_index`, `regex.group`, `sqlite.as_int`, `list.take_last`, `math.min_int/max_int/clamp_int/signum_int`, `time.format`, `list.drop_last/split_at/repeat`, `sqlite.as_str/as_float`, `json.get_path_list/map`, `csv.column`, `fs.copy_all`, `sqlite.row_maps`, `json.set_path`/`remove_path`, `http.get_json`, `json.set_pointer`/`remove_pointer`, `csv.records`/`encode_records`, `http.get_json_timeout`); `API-CODES` giữ 57.
- **Cổng hiện hành (`VD-289`)**: `./vis-dev gate --fast` mỗi lát + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM; không soak dài/fuzz dài. (Số test cũ `4369/4369`, `577/577` là của đợt web `VD-589` — đã bỏ khỏi khối hiện hành, còn trong `R125`.)

## 3. Luật Cứng & Sóng kế tiếp

- **Sóng kế tiếp (`VD-764`)**: theo [`KE-HOACH-v0.5-v1.0.md`](KE-HOACH-v0.5-v1.0.md) — **Pha A trước mọi tính năng**: A1 tách `tyck/hop.rs` (1.499/1.500 dòng) → A2 ratchet R1-mềm > 1.000 trong `rules` → A3/A4 tách 8 tệp còn lại → A5 `vis-state-check` + dọn lệch số liệu → A6 bin-hardening B. `vis bundle` phase 1 **đóng băng**.
- **Pha A (`VD-764`, 2026-12-13)**: A1/A2/A3 (`vm/tests`, `fast_code`)/A4/A5/A7 **DONE**; A6 **P0+P1 DONE** (fixtures 35–43: vis-dev/host-suite/gate-windows/jobs/targets/gc/soak); `fast_exec` hoãn tách vì A/B `fib_iter` +2,4…3,3% (>2%) — allowlist R1-mềm còn **1 mục** 1.130 dòng; **Pha A DONE** (A1–A7); **B5a xong** (completion LSP gộp `builtin_method::METHODS`), **B5b xong** (quick-fix `cap[...]` cho `main`), **B5c xong** (gợi ý sửa có cấu trúc → WorkspaceEdit, mở rộng map/str); **B2/B3/B4 xong** (CSPRNG, pid/exit, thời gian dân dụng — `VD-765`); **B1 xong** (server HTTP `serve/serve_once/resp` — `VD-766`); **B6 xong** (template cli/http/etl — `VD-767`); **doc HTML** (`vis doc --format html` — `VD-769`); **doc HTML `--out`** (bộ trang tĩnh — `VD-770`); **`vis doc --std`** (tra cứu 413 hàm — `VD-771`); **tài liệu triển khai webhook** (`VD-772`); **hướng dẫn đầu-cuối webhook** (`VD-773`); **`--std --module` + help mới** (`VD-774`); **`check --json` suggestion** (`VD-775`); **mã thoát `proc.exit` trong template** (`VD-776`); **hướng dẫn ETL** (`VD-777`); **đồng bộ số API docs** (`VD-778`); **`http.json`** (`VD-779`); **README API 414** (`VD-780`); **FAQ http.json + A/B no-go** (`VD-781`); **state-check kiểm docs API** (`VD-782`); **hướng dẫn API SQLite** (`VD-783`); **mục lục ví dụ + lối học** (`VD-784`); **`check --fix`** (`VD-785`); **bài học A/B + FAQ fix** (`VD-786`); **bảo mật server + CSPRNG** (`VD-787`); **`--fix` sửa module** (`VD-788`); **hướng dẫn CLI todo** (`VD-789`); **`--fix` chèn `use std`** (`VD-790`); **thứ tự use + test CRLF** (`VD-791`); **log/đo handler** (`VD-792`); **`str.escape_html`** (`VD-793`); **retry/backoff GET** (`VD-794`); **webhook idempotent** (`VD-795`); **`fs.replace`** (`VD-796`); **CSV → SQLite** (`VD-797`); **API phân trang** (`VD-798`); **webhook HMAC** (`VD-799`); **playbook gỡ lỗi** (`VD-800`); **migration SQLite** (`VD-801`); **lỗi ứng dụng đa ngữ** (`VD-802`); **validate JSON API** (`VD-803`); **`explain --long`** (`VD-804`, mở rộng `VD-805`); **chạy định kỳ** (`VD-806`); **`explain --search`** (`VD-807`); **`list.dedup`** (`VD-808`); **`explain --long` 20 mã** (`VD-809`); **HTTP router** (`VD-810`); **`check --json --with-help`** (`VD-811`); **cache ETag** (`VD-812`); **`explain --long` 30 mã** (`VD-813`); **`check --lang`** (`VD-814`); **`explain --long` 40 mã** (`VD-815`); **log có cấu trúc** (`VD-816`); Pha B chờ A0 duyệt API freeze (đã soạn [`ADR-015`](../docs/adr/ADR-015-csprng-crypto-random.md) CSPRNG, [`ADR-016`](../docs/adr/ADR-016-proc-pid-exit.md) `proc.pid/exit`, [`ADR-017`](../docs/adr/ADR-017-time-civil-no-tzdb.md) `time.weekday/add_days/parts`, [`ADR-018`](../docs/adr/ADR-018-http-serve.md) `http.serve/serve_once`; ví dụ [`loi-da-ngu.vis`](../vi-du/loi-da-ngu.vis), [`http-server-thu-cong.vis`](../vi-du/http-server-thu-cong.vis)); **tài liệu API 419/419** (mọi tên hàm `API-STD` có mặt trong `docs/`) + ví dụ [`sqlite-metadata.vis`](../vi-du/sqlite-metadata.vis).
- **Bất biến phát hành**: KHÔNG rewrite/xoá tag/Release `v0.1.0`/`v0.1.1`/`v0.2.0`; Release `v0.4.0` Latest trên GitHub (kiểm bằng `gh` 2026-12-11); **tag/release PAUSED theo `VD-600` — không tag mới đợt này**; journal ST-309 giữ trên `main`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, tệp `src/` ≤ 1.500 dòng (R1 cứng), `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): từ `VD-600` fleet **chỉ** model `opencode-go/*` — blueprint `opencode-go/muse-ember-1.1-free#max` (thay Beam Contributor cũ), đối chiếu `opencode-go/iceman-contributor-free`, kiểm chứng ba `opencode-go/subq-savant-1.4-free#max`; chỉ đọc; phiên chính implement/merge. **Luật cặp đôi (chủ dự án 2026-12-10)**: mỗi việc giao model khác Muse Ember 1.1 phải có thêm một subagent Muse Ember 1.1 làm y hệt để đối chiếu.
- **Cao điểm 08:00–11:00 ICT (đã xong)**: 5×`vis-diff` 100k `EXIT=0`, WASI `EXIT=0` (373 ca), fuzz verify 5M `EXIT=0`, fuzz mutate 120m `EXIT=0` — 39.137.052 ca, vi phạm 0; log + `sha256` (`19b458e0…`) tại `/home/ps/vislogs/highpeak-20261210/`.
- **Chế độ phát triển hiện hành (`VD-289` + `VD-600`)**: cổng mỗi lát là `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` khi chạm compiler/runtime/VM;
- **Vệ sinh cổng (`ST-707` đã cố định harness)**: snapshot binary dùng `hard_link` (không đè file đang exec — hết `ETXTBSY`); soak chỉ assert fd/thread khi `VS3_W2_SOAK_SECS >= 60`/`VS3_W2_SOAK_STRICT` nên L0 song song không đỏ oan. Nếu vẫn gặp `Disk quota exceeded`: dọn `/tmp/vs3-w2-*`, chạy lại gate; xác nhận riêng `cargo test -p vis-host-native --features http2,async-h2 --test http2_it h2_async_spike` (15 pass/1 ignore). **không** soak dài/fuzz dài/3× full gate (chỉ mở lại ở Pha Phát hành theo `VD-289`). MASTER-PLAN cũ tại `/tmp/opencode/audit-fleet/redesign-20261210/MASTER-PLAN.md` giữ tham chiếu lịch sử. (Bin-hardening đợt 3 B theo ROADMAP vẫn ở trạng thái chuẩn bị.)
