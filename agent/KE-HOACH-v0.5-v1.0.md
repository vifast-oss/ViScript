<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Kế hoạch tương lai ViScript `v0.5.0 → v1.0.0` (`VD-764`)

> **SUPERSEDED (2026-12-15)**: kế hoạch này lập tại `f4d6169e`; phần lớn Pha A–C đã xong qua
> `v0.5.0`..`v0.7.0`. Hợp đồng hiện hành xem [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md)
> và khung hậu `v0.7.0` (`ST-885`) chờ A0 duyệt. Nội dung dưới giữ nguyên làm lịch sử.

> **Nguồn**: Agent 0 (kiến trúc), 2026-12-13, khảo sát tại `main` `f4d6169e` (sau `ST-712c`).
> **Vai trò tệp**: kế hoạch nhiều pha cho Agent 2 thực thi tự chủ; tiến độ thật vẫn ghi ở
> [`QUEUE.md`](QUEUE.md) / [`ACTIVE.md`](ACTIVE.md) / [`reports/`](reports/). Số `ST-###` cấp khi mở lát.
> **Luật không đổi**: tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), commit tiếng Việt có dấu (`VD-453`),
> cổng `VD-289` (`gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` khi chạm compiler/runtime/VM),
> **tag/release giữ PAUSED** (`VD-600`/`VD-640`) tới khi chủ dự án mở khoá.

## 0. Ảnh chụp sự thật (đo bằng máy tại `f4d6169e`)

| Chỉ số | Giá trị | Cách đo |
|---|---|---|
| QUEUE | `1251` hàng, cuối `ST-712` DONE | `check_report.py --all` PASS |
| API-STD / API-CODES | `401` hàm / 27 module · `57` mã | `agent/API-STD.txt`, `API-CODES.txt` |
| Workspace | 24 crate / 5 tầng, 0 cạnh cấm · 0 `unsafe` · 1 dep ngoài (`regex-lite`) | `bin/vis-dag-check`, `rules` |
| R8 | `37/40` | `vis-dev rules` |
| Tệp `src/` lớn nhất | **`tyck/hop.rs` 1.499 dòng** (trần cứng R1 = 1.500) | `wc -l` |
| Tệp `src/` > 1.000 dòng | **9** (xem §1.1) | `wc -l` |
| SO-NO | `252 = 6 mở / 241 đóng / 0 VS3 / 4 không làm / 1 điều hướng` | `SO-NO.md` §8 |
| Hiệu năng (11 bài, `runs=5`) | VM thắng Python runtime **5/11**, wall **11/11** | `docs/BENCHMARKS.md` |
| Phát hành | `v0.4.0` Latest (API thời điểm đó 318); `main` đã thêm ~83 hàm + `watch`/`bundle`/`repl :doc` | `gh release list` |
| CI GitHub Actions | **đã gỡ theo yêu cầu chủ dự án** (`2258a7ec`) — không dựng lại | `git log -- .github/` |

## 1. Chẩn đoán — các vết nứt thật

### 1.1 R1 sát trần, cổng "≤ 1.000 dòng" chỉ có trên giấy (khẩn cấp)

| Tệp | Dòng |
|---|---:|
| `crates/vis-types/src/tyck/hop.rs` | **1.499** |
| `crates/vis-vm/src/vm/tests.rs` | 1.449 |
| `crates/vis-vm/src/vm/fast_code.rs` | 1.375 |
| `crates/vis-types/src/lower/expr/goi.rs` | 1.329 |
| `crates/vis-types/src/tyck/mod.rs` | 1.180 |
| `crates/vis-vm/src/vm/fast_exec.rs` | 1.130 |
| `crates/vis-types/src/lower/expr.rs` | 1.059 |
| `crates/vis-types/src/tyck/expr/phu.rs` | 1.040 |
| `crates/vis-cli/src/cli/run_cmd.rs` | 1.020 |

- [`ROADMAP.md`](ROADMAP.md) §3 mục 3 ghi "xác nhận 0 tệp `src/` > 1.000 dòng" là cổng bắt buộc, nhưng
  `vis-dev rules` chỉ kiểm `> 1500` ⇒ cổng không được máy cưỡng chế, 9 tệp đã vượt.
- Lát kế tiếp chạm `hop.rs` thêm **2 dòng** là đỏ R1 — mọi tính năng hệ kiểu (bound, dispatch) bị chặn.

### 1.2 Lệch số liệu giữa các tệp điều khiển

- `ACTIVE.md` dòng tiêu đề: `API-STD 401`, `1251 QUEUE`; cùng tệp §1 bảng `main`: `API 386`, `1153 QUEUE`;
  gạch đầu dòng kiến trúc: `API-STD = 399`, `max src/ 1465`.
- `ROADMAP.md` §1: `main: cb1e4b8b`, `1094` hàng; dòng bất biến: `API-STD = 340/26`, "2 tệp > 1000".
- `STATE.md` mục 3: nhãn `R149-viscript.md` trỏ tới tệp `R150`.
- `docs/COMPATIBILITY.md` §1: hàng "bất biến phát hành `v0.4.0`" ghi `API-STD = 401` (bản `v0.4.0` thật là 318).
- `docs/README.md`: "11 micro-benchmark" (thực tế 12 bài từ `ST-709`).
- Gốc rễ: số liệu gõ tay ở 5 nơi, không máy nào đối chiếu.

### 1.3 Lộ trình cũ (Chặng 3–4) còn bỏ ngỏ

- **`std.http.serve`** (dự kiến Sóng 124 cho `v0.4.0`) **chưa có**: `std.http` 15 hàm đều là client
  (`get/post/put/patch/delete/head/request/get_json…`); `std.net` đã có `listen/accept/accept_timeout`.
- **`proc.pid` / `proc.exit`** (dự kiến Sóng 118b) chưa có: `std.proc` chỉ `run`, `run_with`.
- LSP: quick-fix chỉ có `source.fixAll` (format) + thêm `use std.<mod>`; **chưa** có quick-fix `cap[...]`,
  chưa biến các gợi ý chẩn đoán (VD-692..758) thành sửa máy áp dụng được; goto-def xuyên gói `vis.toml` chưa có.
- Completion phương thức: `goi_y_phuong_loi` chỉ bổ sung bảng `builtin_method::METHODS` cho `set`/`stream`
  ⇒ nghi thiếu gợi ý method-only của `list`/`map` (`flat_map`, `filter_map`, `entries`) — xác minh bằng test đỏ-trước.
- `vis new` chỉ có template `bin|lib`.

### 1.4 Hệ kiểu — 6 nợ mở xoay quanh trait/generic

| Nợ | Nội dung | Phụ thuộc |
|---|---|---|
| `#225` | dispatch dyn khoá `(type, method)` thiếu chiều trait (phòng thủ) | khoá bộ ba (Q-A) |
| `#235` | `lower_fn` tra sym bằng `.find()` đầu tiên | khoá bộ ba (Q-A) |
| `#249` | phần sót đường E: B-residual + C (`T` trần → `dyn Trait`) | bound `T: Trait` |
| `#237` | kiểm xét-hết tại instantiation cho thân generic/lambda | bound + instantiation |
| `#234` | variadic trait cần cờ riêng khi gỡ impl-match variadic | lát variadic tương lai |
| `#250` | phần hẹp: `Box[N]→Box[dyn]` (nghịch biến, không sound), map-key/set `dyn` | quyết định thiết kế |

Chưa có **bound `T: Trait`** ([`docs/han-che-ngon-ngu.md`](../docs/vi/han-che-ngon-ngu.md) §2, §9) — đây là nút
thắt chung của 4/6 nợ.

### 1.5 Bảo mật, hiệu năng, phân phối

- **Không có CSPRNG**: `std.rand` là Xoshiro256** (CHANGELOG ghi rõ không phải CSPRNG); `rand.uuid` không dùng
  được cho token/secret ⇒ thiếu mảnh bắt buộc cho dịch vụ web/xác thực.
- Còn thua Python ở runtime: `str_transform` 2,23×, `map_build` 2,22×, `set_ops` 1,80×, `json_roundtrip` 1,54×,
  `stream_pipeline` 1,28×.
- Lợi suất giảm dần: `ST-711..712` đã 5 lát + 20+ E2E cho `bundle` phase 1 trong khi R1 sát trần.
  **Đóng băng `bundle` phase 1** (đủ: chạy, `--verify`, `--list`, fuzz codec); phase 2 chỉ mở khi có số đo nhu cầu.

## 2. Nguyên tắc ưu tiên

1. **R1 trước tính năng**: không mở lát chạm tệp > 1.000 dòng trước khi tách tệp đó.
2. **Một nguồn số liệu**: con số in trong tệp điều khiển phải được máy đối chiếu.
3. **ADR/VD trước tính năng lớn** (HTTP server, CSPRNG, bound), cặp subagent theo `AGENTS.md` §7 khi fleet hồi phục.
4. **Không hứa ngoài bằng chứng**: mỗi lát có test đỏ-trước, A/B (nếu perf), stdout sha256, cổng `VD-289`.
5. **Không đụng tag/release** cho tới khi chủ dự án mở khoá `VD-600`/`VD-640`.

## 3. Pha A — Vệ sinh kiến trúc (ưu tiên tuyệt đối, ~3–4 ngày)

| Lát | Nội dung | Tiêu chí xong |
|---|---|---|
| **A1** | Tách `tyck/hop.rs` (1.499) theo nhóm hàm (vd hợp nhất cơ bản / dyn-upcast / generic-phantom) về **≤ 900** dòng mỗi tệp | 0 đổi hành vi; `lang_it`/`types_it` giữ nguyên số ca; gate + `vis-diff 100000 lech=0` |
| **A2** | **Ratchet R1-mềm** trong `vis-dev rules`: tệp `src/` > 1.000 dòng ⇒ đỏ, trừ allowlist tường minh ghi **trần dòng hiện tại** (chỉ được giảm, không được tăng); kèm ca âm trong `test/fixtures/run_fixtures.sh` | thêm 1 dòng vào tệp allowlist ⇒ đỏ; tăng dòng tệp trong allowlist ⇒ đỏ |
| **A3** | `vis-vm`: `vm/tests.rs` (1.449) → thư mục `vm/tests/` theo họ; `fast_code.rs` (1.375) + `fast_exec.rs` (1.130) tách theo họ FastOp (số học / chuỗi / map / vòng lặp) | A/B `fib_iter`/`fib_rec`/`map_lookup` lệch ≤ 2% (rủi ro layout); stdout sha256 12/12 không đổi |
| **A4** | `vis-types`: `lower/expr/goi.rs`, `lower/expr.rs`, `tyck/mod.rs`, `tyck/expr/phu.rs`; `vis-cli/run_cmd.rs` (đã có thư mục `run_cmd/`) | allowlist ratchet **rỗng**; 0 tệp `src/` > 1.000 |
| **A5** | `bin/vis-state-check` (hoặc mở rộng `check_report.py`): đối chiếu API-STD, API-CODES, số hàng QUEUE, R8, tệp `src/` lớn nhất với con số ở đầu `ACTIVE`/`ROADMAP`/`STATE`/`COMPATIBILITY`; đưa vào `gate --fast`; rồi sửa toàn bộ lệch ở §1.2 | sửa một con số sai ⇒ đỏ; gate xanh sau khi dọn |
| **A6** | Bin-hardening đợt 3 (B): `set -e` từng script, `vis-targets` chốt cuối kèm fail-injection (checklist cũ ở `/tmp` có thể đã mất ⇒ dựng lại từ `VD-586`/`VD-587`) | mỗi script có ca fail-injection đỏ đúng |
| **A7** | Dọn bảng fleet `ACTIVE.md` §0.1 (session cũ) sang `archive/`, giữ `ACTIVE.md` ≤ 100 dòng | `vis-docs-check` xanh |

**Kết thúc Pha A**: mở `R151`; 0 tệp `src/` > 1.000; ratchet + state-check nằm trong `gate --fast`.

## 4. Pha B — Mảnh ghép thực dụng còn thiếu → ứng viên `v0.5.0` (~5–7 ngày)

| Lát | Nội dung | Ghi chú thiết kế |
|---|---|---|
| **B1** | **`std.http.serve`** + `http.serve_once` (cho test), `HttpReq{method, path, query, headers, body}`, dùng lại `HttpResp` | ADR trước. Chạy trên `std.net.listen/accept` + `StealPool`; `cap[Net]`; trần header 64 KiB (bài học `#25`), trần body, timeout đọc chống Slowloris, trần kết nối đồng thời; WASI ⇒ `VS0604`; E2E loopback, parity interp≡VM; `vi-du/http-server.vis` + `docs/xu-ly-http.md` §server |
| **B2** | **CSPRNG**: `crypto.random_bytes(n) -> bytes`, `crypto.random_token(n) -> str` (base64url), `crypto.uuid_v4() -> str` | Unix: đọc `/dev/urandom` qua `std::fs` (0 dep, 0 `unsafe`). Windows: ADR chọn (a) ngoại lệ dep `getrandom` chỉ ở `vis-host-native` hoặc (b) `VS0604` rõ ràng. WASI ⇒ `VS0604`. Docs cảnh báo `rand.*` không dùng cho bí mật |
| **B3** | `proc.pid() -> int`, `proc.exit(code)` | `exit` flush stdout/stderr, trả đúng mã, không in trap giả; cấm trong `.vish` nếu phá phiên REPL |
| **B4** | Thời gian dân dụng không tzdb: `time.parse_with(s, fmt)`, `time.add_days`, `time.weekday`, `time.parts(ms)`, offset cố định `±HH:MM` | Không thêm kiểu `datetime` (cần VD riêng) |
| **B5** | LSP: completion method-only `list`/`map` từ `builtin_method::METHODS`; quick-fix `cap[...]`; biến gợi ý chẩn đoán dạng "thay X bằng Y" thành `WorkspaceEdit` (trường gợi ý có cấu trúc trong `Diagnostic`, không đổi chuỗi `API-CODES`) | test đỏ-trước cho từng gợi ý |
| **B6** | `vis new --template` thêm `cli` / `http` / `etl` (sau B1) | mỗi template qua `vis check`/`vis test`/`vis run` trong test |

**Cổng phát hành `v0.5.0`** (chỉ khi chủ dự án mở khoá): Pha A xong + B1–B3 + CHANGELOG + COMPATIBILITY sửa
lệch + Pre-Freeze 3-OS (`VD-288`: clippy `-D warnings` 3 OS + smoke soak 1 chu kỳ + tách `[ST-00]` khỏi `H_code`).

## 5. Pha C — Hệ kiểu trưởng thành → `v0.6.0`

| Lát | Nội dung | Đóng nợ |
|---|---|---|
| **C1** | Khoá dispatch `(trait, type, method)` ở HIR/lower/runtime; giữ `VS0302` là luật (Q-F), mở lại Q-A bằng VD riêng | `#225`, `#235` |
| **C2** | ADR + cài **bound `T: Trait`**: `fn f[T: Show + Eq](x: T)`, `type Hop[T: Ord]`; kiểm tại instantiation; gọi method của bound trên `T`; ép `T → dyn Trait` khi bound thoả. Mã chẩn đoán mới (nếu có) đồng bộ vi/en/ja + `vis explain` + `API-CODES` | `#249` (C) |
| **C3** | Kiểm xét-hết tại instantiation cho thân generic/lambda | `#237` |
| **C4** | VD chốt ranh giới: `Box[N]→Box[dyn]` (nghịch biến) và map-key/set `dyn` ⇒ "không làm có lý do"; `#234` gắn lát variadic | `#250`, `#234` |
| **C5** | Chẩn đoán đa ngữ pha 2: cấu trúc hoá `Diagnostic` thành mã + tham số (theo [`docs/chan-doan-da-ngu.md`](../docs/vi/chan-doan-da-ngu.md)) | — |

Mục tiêu cuối Pha C: SO-NO **0 mở** (hoặc chỉ còn mục có VD hoãn tường minh); cập nhật `han-che-ngon-ngu.md` §2/§9.

## 6. Pha D — Phân phối & hiệu năng → `v0.7`–`v0.9`

- **D1 Hiệu năng**: 5 bài còn thua Python (§1.5); ưu tiên `str_transform` và `json_roundtrip` (gặp nhiều trong mã
  thật); luật cũ giữ nguyên: A/B ≥ 5%, hồi quy ≤ 2%, 0 đổi VBC1 nếu không có VD.
- **D2 Gói**: registry index tĩnh mẫu, `vis doc --format html`, goto-def xuyên gói `vis.toml`.
- **D3 Playground**: trang tra cứu hàm sinh tự động từ `agent/API-STD.txt` (bỏ cập nhật tay số hàm).
- **D4 `.visb` phase 2** (`kind = 2`, bytecode): chỉ mở khi có số đo khởi động hoặc nhu cầu giấu nguồn (`VD-762`).
- **D5** Gỡ legacy P1 `--vm` (đã là mặc định) theo chính sách deprecate một bản.

## 7. Tiêu chí `v1.0.0`

1. 0 nợ SO-NO P0/P1 mở; bound + dispatch bộ ba đã xong.
2. `docs/COMPATIBILITY.md` bản 1.0: API-STD/API-CODES/VBC1/`vis.lock`/ABI plugin chỉ được **thêm** trong `1.x`;
   chính sách deprecate (cảnh báo ≥ 1 bản nhỏ trước khi gỡ).
3. HTTP server + CSPRNG + thời gian dân dụng có trong stdlib; chẩn đoán đa ngữ cho `check`/`run`.
4. Pha Phát hành đầy đủ: Pre-Freeze 3-OS, soak 24h, fuzz 8h (chỉ mở lại lúc này theo `VD-289`).
5. Ký số/notarize macOS + Windows — **cần chủ dự án quyết** (chi phí chứng chỉ).

## 8. Quy tắc thực thi cho Agent 2

- Thứ tự cứng: **A1 → A2 → A3/A4 → A5 → A6/A7 → B1 → B2 → B3 → B5 → B4/B6 → C…**.
- Một lát = một `[ST-###]` mã + một `[ST-00]` sổ (QUEUE/VD/R-report); merge `--ff-only`, xoá nhánh theo `VD-288`.
- Lát tách tệp (A1/A3/A4) là **cơ học có rủi ro**: chỉ di chuyển mã, không đổi logic; kiểm bằng số ca test giữ
  nguyên + `vis-diff 100000 lech=0`; được miễn cặp subagent nếu chỉ di chuyển (ghi "miễn subagent (`VD-511`)").
- Tính năng B/C: cặp subagent khi fleet `opencode-go/*` khả dụng; nếu provider vẫn rate-limit, phiên chính tự làm
  nhưng **bắt buộc** test đỏ-trước + đối chiếu hai engine.
- Dừng cứng khi: cổng đỏ không rõ nguyên nhân sau 2 lần thử, cần quyết định của chủ dự án (dep mới, tag/release,
  ký số), hoặc đĩa `ps` < 10 GB.

## 9. Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Tách `fast_code`/`fast_exec` làm đổi layout ⇒ hồi quy perf 1–3% | A/B wall 30–60 mẫu; chấp nhận ≤ 2%; nếu vượt, gộp lại theo nhóm nóng |
| HTTP server mở mặt tấn công mới | ADR + trần cứng + E2E Slowloris/header bom + `cap[Net]` bắt buộc |
| Ngoại lệ dep `getrandom` phá luật "1 dep ngoài" | ADR riêng; phương án dự phòng `VS0604` trên Windows |
| Bound `T: Trait` đụng sâu tyck/lower (vùng nợ dày) | Làm sau Pha A (tệp đã nhỏ) + sau C1 (dispatch bộ ba) |
| Lệch số liệu tái phát | `vis-state-check` trong `gate --fast` (A5) |
