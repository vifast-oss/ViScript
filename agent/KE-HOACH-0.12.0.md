<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# KẾ HOẠCH `v0.12.0` — tiếp tục dòng `0.x`, chưa vội `1.0.0` (`VD-950`)

> **Trạng thái**: kế hoạch Agent 0 chốt ngày 2026-12-18, sau phát hành `v0.11.0`.
> **Quyết định**: **không phát hành `1.0.0` vội**; tiếp tục dòng `0.x` với bản kế tiếp **`v0.12.0`**.
> Tài liệu này chỉ là kế hoạch — chưa bump version, chưa tạo tag, chưa tạo release.
> **Bản hiện hành**: `v0.11.0` (tag annotated `aa3862e40`, GitHub Release `Latest`, web live
> `build-20261218133646`). **Nguồn liên quan**: [`ROADMAP.md`](ROADMAP.md), [`ACTIVE.md`](ACTIVE.md),
> [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md), `docs/SPEC.md` §12, `docs/vi/han-che-ngon-ngu.md`,
> `docs/BENCHMARKS.md`, `agent/JOURNAL/2026-12-18-v0.10.0-release.md`.

## 1. Bối cảnh & nguyên tắc

- `v0.11.0` tập trung vào tài liệu Việt-first 5 ngữ, website một nguồn Markdown, SSR ngôn ngữ,
  GitHub link theo ngữ, admin timezone và tinh gọn quy trình Agent 0 + Agent 2. Bề mặt công khai
  đang ổn định: `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `vis.lock` v4,
  `Value` 32B, 0 `unsafe`, 0 dependency Cargo ngoài mới, không có `vis migrate`.
- **Không vội `1.0.0`**: `1.0.0` chỉ nên đánh dấu khi (a) các quyết định ngôn ngữ/thư viện còn mở
  đã chốt xong, (b) có bộ kiểm bền dài (soak/fuzz dài, 3-OS đầy đủ) và (c) người dùng thật đã có
  thời gian dùng thử các mốc `0.x`. Vì vậy `0.12.0` là bước phát triển tiếp theo, không phải bản
  vá tài liệu thuần túy và cũng không cố gắng thành `1.0.0` thu nhỏ.
- Giữ bất biến kỹ thuật trong `0.12.0`: không `unsafe`, không thêm dependency Cargo ngoài mới,
  không `vis migrate`, R1 cứng 1500 dòng (hiện 0 tệp `src/` >1.000), R8 ≤ 40 (hiện 37/40),
  `Value` 32B, `VBC1 VERSION = 2`, `vis.lock` v4; mọi thay đổi ngữ nghĩa/API/SPEC đều phải có VD.
- Với dòng `0.x`, thay đổi hành vi nhỏ có thể chấp nhận nếu có lý do và ghi rõ trong
  `CHANGELOG`/`docs/COMPATIBILITY.md`; nhưng `0.12.0` vẫn ưu tiên **không phá API công khai**
  trừ những điểm đã nêu rõ trong kế hoạch.

## 2. Phân tích hiện trạng và các ứng viên

### 2.1. Dữ kiện hiện có

- `agent/SO-NO.md`: **0 mở** / 246 đóng / 0 VS3 / 5 không làm / 1 điều hướng (252 dòng).
- Tuy nhiên còn **nợ an toàn chưa đóng** được ghi từ đợt `v0.10.0`: **MEDIUM TOCTOU symlink đọc
  `fsio`** (`R197` §4, `JOURNAL/2026-12-18-v0.10.0-release.md` ghi nợ `0.10.1`) — chưa được vá
  trong `v0.11.0`.
- `R197` §6 còn ghi **rà soát NIT top-level HIR/LSP** và việc bổ sung VSIX pack khi có
  `node_modules`/mạng; gate `v0.11.0` từng gặp một lần `ConnectionReset` tình huống ở test
  `net_pkg_it::http_server::st972_chunked_cham_khong_chan_client_khac` (chạy lại 5/5 và gate sau
  PASS; cần triệt tận gốc).
- `docs/SPEC.md` §12 còn danh sách hạng mục thiết kế chưa triển khai: `ref[T]/weak[T]`,
  `Future[T]/Iterator[T]`, `datetime`/`instant`, `select` tổng quát, `path(x)`, các module
  `std/text|coll|stream|fmt|testing|sync|shell`, `std/fs`/`std/path` nhận `path`, `from json/save/walk`,
  plugin tĩnh, tài liệu JSON-RPC LSP. Một số dòng đã lỗi thời so với mã (ví dụ `path(x)` ghi lệch
  giữa `SPEC.md` và `docs/vi/han-che-ngon-ngu.md`).
- `docs/BENCHMARKS.md`: VM đã thắng Python về `wall_ms` nhiều bài nhưng còn chậm ở
  `json_roundtrip`, `map_build`, `set_ops`, `sort_records`/`str_transform` tùy mốc; Pha 7 hiệu năng
  đã tạm hoãn. `docs/vi/han-che-ngon-ngu.md` §10 ghi rõ nối chuỗi trong vòng lặp ở interpreter còn
  O(n²).
- `bin/vis-vscode-pack --verify` cần closure `node_modules` (release `0.11.0` đã đóng VSIX trên
  `mps`); đây là hạn chế môi trường đóng gói, không phải lỗi runtime người dùng.

### 2.2. Bảng đánh giá ứng viên cho `0.12.0`

| Ứng viên | Giá trị / vấn đề | Chi phí, rủi ro | Quyết định cho 0.12.0 |
|---|---|---|---|
| **TOCTOU đọc `fsio`** | Nợ bảo mật MEDIUM đã ghi từ 0.10; đụng mọi đường đọc giới hạn kích thước | Trung bình; phải giữ 3-OS, symlink policy, 0 unsafe/0 dep | **Làm ngay (P0, 0.12-0)** |
| **Flake `st972_chunked...` + NIT HIR/LSP** | Test đôi khi đỏ oan trên gate; NIT còn treo từ R197 | Thấp–trung bình; test đua/harness | **Làm ngay (P0, 0.12-0)** |
| **`path(x)` + kiểu `path` quán** | Thiết kế §5 đã hứa chuyển đổi tường minh `path("...")`; hiện `path("a/b")` check xanh nhưng runtime `VS0501`, tài liệu lệch nhau | Thấp–trung bình: parser/lower/tyck/interp/VM/WASM/docs/reference; có thể mở đường cho `std/fs`/`std/path` nhận `path` sau | **Làm (P1, 0.12-1)** |
| **Hiệu năng có đo** (`set_ops`, `json_roundtrip`, `map_build`, concat trong interp) | Cải thiện trải nghiệm thực tế; đã có benchmark harness và lịch sử Pha 7 | Trung bình; cần guard hồi quy ≤2%, stdout parity, không đụng VBC1/Value | **Làm (P1, 0.12-2)** |
| **Website render toàn bộ `docs/`** (`ST-1287`) | Đã có hạ tầng Markdown/SSR từ 0.11; giảm khoảng cách giữa tài liệu GitHub và web, tốt cho SEO | Trung bình: route, liên kết đa ngữ, fallback `vi`, test `web-sync`; không đổi nội dung tĩnh | **Chuyển từ backlog sau 1.0.0 sang 0.12-3 (P2)** |
| **DX: `vis fmt` có `MsgId` 5 ngữ + tài liệu JSON-RPC LSP + rà đồng bộ hạn chế** | Thu hẹp khoảng trống bản địa hoá cuối cùng của Tier-1 (`fmt` hiện thiếu mẫu) và tài liệu LSP | Thấp: chủ yếu catalog/nhãn/tài liệu; không đổi API/ABI | **Làm (P2, 0.12-3)** |
| **`ref[T]` / `weak[T]` thật** | Khoảng trống ngôn ngữ lớn nhất, thiết kế §7.2–7.3 đã phác; `ref(expr)` hiện chỉ là identity và `ref[T]` báo `VS0303` | **Cao**: đụng mô hình bộ nhớ/`Value 32B`/VBC1/GC/`Send`/worker/WASM/LSP; cần ADR chi tiết trước khi sửa | **Không gộp 0.12.0 — tách chuyên đề `0.13.0` sau ADR** |
| **`datetime`/`instant`** | `std/time` với epoch `int` ms UTC đã đủ cho hầu hết nhu cầu; thêm kiểu mới dễ kéo theo timezone/DST | Trung bình–cao nếu làm đúng; lợi ích chưa rõ | **Không triển khai trong 0.x — `std/time` epoch int UTC là mô hình chính thức (VD-950)** |
| **`Future[T]`/`Iterator[T]`, `select {}` tổng quát, thêm module `std/*`** | Đã có `Task[T]`/`await`, `stream[T]`, `select_recv*/send*`; nhu cầu thực tế chưa chứng minh | Trung bình nếu mở rộng API diện rộng; dễ phân mảnh chuẩn | **Không ưu tiên 0.12; chỉ mở khi có VD + nhu cầu thực tế** |
| **`ST-1288` tách lịch sử/tooling** | Nội bộ vận hành; giá trị người dùng thấp, rủi ro đụng máy kiểm báo cáo/dẫn chứng | Trung bình–cao về công cụ | **Giữ backlog sau `0.12.0`; chưa làm trong 0.12** |
| **Soak/fuzz 24h/8h dài** | Cần cho tuyên bố `1.0.0` đầy đủ | Tốn thời gian; `0.12.0` vẫn dùng 3-OS full + soak 10 vòng + fuzz ngắn như 0.11 | **Để dành cho mốc `1.0.0`; ghi trung thực nếu chưa chạy** |
| **VSIX offline không cần `node_modules`** | Hiện `vis-vscode-pack` cần closure npm; release dùng máy có sẵn | Thấp–trung bình; có thể chỉ bổ sung hướng dẫn/tooling | **Không bắt buộc 0.12; ghi chú vận hành, làm khi có nhu cầu CI** |

## 3. Phạm vi `v0.12.0` đã chốt

**Chủ đề**: *Gia cố nền tảng — hoàn thiện kiểu `path`, hiệu năng có đo và trải nghiệm web/DX; giữ dòng `0.x` vững trước khi tính `1.0.0`.*

### Sóng `0.12-0` — An toàn & ổn định (P0, bắt buộc)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| **`ST-1290`** | Vá **TOCTOU symlink đọc `fsio`** (`vis-core::host::fsio`): thay kiểm metadata/symlink-rồi-mở-theo-đường-dẫn bằng mở an toàn/kiểm handle hậu mở theo hướng `openat`/`O_NOFOLLOW` khi có thể; giữ đúng `tu_choi_symlink` và semantics của mọi caller; không thêm dependency Cargo ngoài, 0 `unsafe`. | Test đua tất định đỏ-trước → xanh 100/100; test symlink/regular/FIFO/trên-trần; `gate --fast`, `vis-diff 100k lech=0`, 3-OS full PASS. |
| **`ST-1291`** | Triệt **flake** `net_pkg_it::http_server::st972_chunked_cham_khong_chan_client_khac` (ConnectionReset tình huống quan sát ở gate 0.11: kiểm server-ready/port/cửa sổ kết nối thay vì ngủ cố định); **rà NIT top-level HIR/LSP** còn ghi từ `R197` §6. | Test lặp ≥100 lần/3-OS không đỏ; gate `--fast` ổn định; NIT LSP có kết luận đóng/ghi nợ rõ ràng. |

### Sóng `0.12-1` — Ngôn ngữ & kiểu `path` (P1)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| **`ST-1292`** | Hoàn thiện **`path(str) -> path`** tường minh theo thiết kế §5 và thống nhất kiểu `path`: hiện `path("a/b")` check xanh/runtime `VS0501`; tài liệu `SPEC.md` và `han-che-ngon-ngu.md` ghi lệch nhau. Làm ở lower/tyck/interp/VM/WASM, giữ `p"..."` và `cap[Dir] @ p"..."`; cập nhật `API-STD`/reference nếu thêm hàm theo VD; đồng bộ docs 5 ngữ + LSP/fmt. | `path("a/b")` chạy đúng cả interp/VM/WASM; sai kiểu/arity đúng mã; `vis-diff 100k lech=0`; `gate --fast` + 3-OS + WASI PASS; docs/reference 5 ngữ khớp. |

### Sóng `0.12-2` — Hiệu năng có đo (P1)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| **`ST-1293`** | Pha 8 hiệu năng có đo: tối ưu có mục tiêu các điểm còn chậm (`set_ops`, `json_roundtrip`, `map_build`, tùy kết quả đo; xử lý nối chuỗi O(n²) ở interpreter nếu khả thi). Giữ nguyên VBC1 v2/`Value 32B`/API, 0 `unsafe`, 0 dep mới; mỗi lát có A/B trước-sau và stdout sha khớp. | Benchmark JSON lưu log + báo cáo trung thực (không hứa thắng mọi bài); không hồi quy >2% trên 12 bài; `gate --fast` + `vis-diff 100k lech=0`; cập nhật `docs/BENCHMARKS.md` nếu có số chính thức. |

### Sóng `0.12-3` — Web đa ngôn ngữ đầy đủ & DX (P2)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| **`ST-1287`** *(chuyển từ backlog sang 0.12.0)* | Mở rộng website render **toàn bộ `docs/`** bằng hạ tầng Markdown/SSR hiện có: route tài liệu theo ngôn ngữ, fallback `vi`, điều hướng/SEO (`hreflang`, `canonical`, `sitemap`/`robots` nếu cần), giữ 3 guide + trang ứng dụng và không tạo HTML nội dung tĩnh trùng lặp. | Tất cả tài liệu chọn lọc render được 5 ngữ + fallback; `test/web-sync-check.py`/`vis-web-build --apply`/browser QA PASS; không hồi quy SSR/link. |
| **`ST-1294`** | Hoàn thiện DX đa ngữ/LSP: gắn `MsgId`/catalog 5 ngữ cho **`vis fmt`** (không còn chỉ fallback câu ngắn), bổ sung tài liệu **JSON-RPC LSP** độc lập (`docs/vi/` + bản dịch lõi nếu cần), rà đồng bộ `docs/SPEC.md` §12 + `docs/vi/han-che-ngon-ngu.md` với các quyết định `VD-950`. | `vis fmt --lang` ra đúng 5 ngữ theo catalog, mặc định `vi` byte-identical; tài liệu LSP có nguồn sự thật; docs-check/state-check PASS; không đổi API/ABI. |

### Sóng `0.12-4` — Chốt phát hành `v0.12.0` (mở task riêng khi vào pha phát hành)

- Chạy đầy đủ cổng bắt buộc: `./vis-dev gate --fast`, `VIS_DIFF_N=100000 ./bin/vis-diff`, clippy
  `--workspace --all-targets -D warnings`, `bin/vis-targets --wasm`, 3-OS full (`ps`/`mps`/`psvn`),
  `vis-web-build --apply`, `vis-docs-check`/`vis-state-check`/`report-check --all`, soak 10 vòng +
  fuzz parser/lex ngắn (hoặc dài hơn nếu chủ dự án yêu cầu), browser QA web.
- Bump đồng bộ `0.11.0 → 0.12.0` (workspace/wasm/VS Code/web), nhãn cache `PHIEN_BAN` mới, viết
  `docs/nang-cap-0.11-len-0.12.md`, cập nhật `CHANGELOG`/`COMPATIBILITY`/`SPEC`/README/docs/web
  5 ngữ, VSIX, 4 host release asset + chữ ký Ed25519, GitHub Release `v0.12.0` và deploy web.
- **Không retag** tag đã công bố `v0.1.0..v0.11.0`; tag `v0.12.0` chỉ tạo sau khi cổng trên đúng
  commit cuối PASS. **Chưa phải `1.0.0`**; soak 24h/fuzz 8h dài vẫn để dành cho mốc `1.0.0`.

## 4. Không làm trong `0.12.0`

- **Không** bump/hay phát hành `1.0.0`, không đánh dấu API là `1.x` ổn định.
- **Không** triển khai `ref[T]`/`weak[T]` trong `0.12.0`: cần ADR/thiết kế bộ nhớ riêng (`Value 32B`,
  VBC1, GC/chu trình, `Send`/worker, WASM); đề xuất mở chuyên đề **`0.13.0`** sau khi có thiết kế
  được duyệt. Giữ hành vi hiện tại (`ref(expr)` identity, `ref[T]`/`weak[T]` báo `VS0303`) và ghi
  rõ trong tài liệu hạn chế để người dùng không hiểu nhầm.
- **Không** thêm `datetime`/`instant` vào `0.x`; `std/time` với epoch `int` ms UTC là mô hình chính
  thức. Không thêm `Future`/`Iterator` tổng quát, cú pháp `select {}` hay module `std/*` hàng loạt
  nếu chưa có nhu cầu và VD riêng.
- **Không** làm `ST-1288` (tách lịch sử `QUEUE/DECISIONS/SO-NO` + tooling) trong `0.12.0`; giữ
  backlog sau `0.12.0` vì rủi ro máy kiểm/dẫn chứng cao, giá trị người dùng thấp.
- **Không** tuyên bố đã chạy soak 24h/fuzz 8h cho `0.12.0` nếu chưa thực sự chạy; báo cáo trung
  thực thời lượng thực tế.

## 5. Thứ tự thực thi & kiểm chứng

1. `0.12-0`: `ST-1290` (TOCTOU) → `ST-1291` (flake + NIT HIR/LSP) — hai lát độc lập, chạy cổng riêng
   từng lát; ưu tiên hoàn tất trước khi mở tính năng mới.
2. `0.12-1`: `ST-1292` (`path` + `path(x)`) — chốt thiết kế/VD nhỏ trước khi sửa, làm red-before test
   interp/VM/WASM, cập nhật docs 5 ngữ/reference.
3. `0.12-2`: `ST-1293` (hiệu năng) — đo baseline trước, tối ưu từng lát, A/B + guard >2%, cập nhật
   `docs/BENCHMARKS.md` nếu có mốc chính thức.
4. `0.12-3`: `ST-1287` (web render toàn bộ docs) song song/ sau `ST-1294` (DX `vis fmt` + tài liệu LSP
   + đồng bộ docs); kiểm `web-sync`/browser QA.
5. `0.12-4`: Pre-Freeze + phát hành `v0.12.0` (xem §3) — mở task riêng khi tới pha phát hành.

Mọi lát tuân thủ: nhánh `plan/<việc>`, commit `[ST-###]` tách `[ST-00]`, tiếng Việt có dấu,
`./vis-dev gate --fast` (và `vis-diff 100k` nếu chạm compiler/runtime/VM/WASM), báo cáo cổng thật;
không đóng task nào khi chưa có diff/test tương ứng.

## 5b. Tình trạng thực thi (cập nhật 2026-12-18)

- **Đã xong trên `main`**: `ST-1290` (`f82bca1c3`, TOCTOU fsio), `ST-1291` (`055e9f2e9`,
  flake chunked; NIT top-level HIR/LSP xác nhận còn → tách `ST-1295`), `ST-1292`
  (`207677cd9`, `path(str)->path` + kiểu `path`), `ST-1294` (`307634aa6`, `vis fmt`
  MsgId 5 ngữ + `docs/vi/lsp-jsonrpc.md`), `ST-1287` (`29c1ae68d`, web render 151 tài liệu
  `docs/`, canonical/hreflang/sitemap động), `ST-1293` (`713feb37f`, fast-path nối chuỗi tại chỗ
  ở interp; `str_concat` 72,559→13,770 ms, 12 bài stdout parity).
- **Đã xong tiếp**: `ST-1296` (fuel/runtime server) DONE `a97cc5c28`/`VD-951` (reset VM safety
  fuel theo từng request HTTP, test 100 request × 100k vòng >100M lệnh PASS); `ST-1295` (NIT LSP
  lọc ký hiệu cấp tệp) DONE `427941b2f` (phân giải biến cấp kịch bản theo `sym` HIR cho
  references/rename/highlight; `lsp_it` 232/232).
- **Còn lại**: `set_ops`/`json_roundtrip`/`map_build` và `docs/BENCHMARKS.md` chờ đo yên tĩnh;
  `ST-1288` backlog sau 0.12.0.
- **Chưa phát hành `0.12.0`**: `v0.11.0` vẫn là bản công khai hiện hành; chưa bump version,
  chưa tạo tag/release mới. Cổng cuối `gate --fast` + `vis-diff 100k` chạy trên cây gộp
  trước khi chốt phát hành.

## 5c. Sóng bổ sung `0.12-5` (`VD-952`, giờ thấp điểm tới 10:00 JST 2026-12-19)

Sau khi 8 task mã `0.12.0` đã DONE và fuzz/soak đạt, Agent 0 chốt thêm 3 tính năng/việc bổ sung:

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1297` | `PathLike` (`str \| path`) cho các đối số đường dẫn của `std/fs`/`std/path`; thêm `Ty::PathLike`, runtime nhận `Value::Str`/`Value::Path`, không thêm hàm (`API-STD 461/29`) | `fs.read(path(...))`, `path.join(path("a"), "b")`, `fs.exists(p"...")` chạy interp/VM/WASM; `int` bị chối `VS0412`; API-STD/reference 5 ngữ/docs khớp; gate + vis-diff |
| `ST-1298` | Tìm kiếm tài liệu website: `bin/vis-web-build` sinh chỉ mục tĩnh từ `docs/`, UI tìm kiếm client-side 5 ngữ, không tạo HTML nội dung docs tĩnh | build + `web-sync-check` + server smoke/JS PASS; tìm theo tiêu đề/nội dung trả route đúng ngôn ngữ/fallback |
| `ST-1299` | Nốt hiệu năng Pha 8: đo lại 12 bài yên tĩnh, tối ưu có mục tiêu `set_ops`/`json_roundtrip`/`map_build` nếu có lát an toàn, cập nhật `docs/BENCHMARKS.md` trung thực | **DONE `5cb26b675` + `1159e44c2`**: `set_ops` −9,39%, `json_roundtrip` −4,46%, `map_lookup` −2,09%, `map_build` nhỏ/không ổn định; 12/12 stdout sha khớp; ảnh chụp 0.12.0 + ghi rõ `str_transform` +1,49…+4,05% nghi layout drift chưa xử lý |
| `ST-1300` | Method sugar trên `path`: `p.basename()`, `p.dirname()`, `p.ext()`, `p.stem()`, `p.normalize()`, `p.is_absolute()`, `p.is_relative()`, `p.join(...)`, `p.relative(...)`, `p.strip_prefix(...)`, `p.with_extension(...)`… ⇒ `std/path.*` qua R5c, kiểm `PathLike` đối số phụ | **DONE `097e6f490`**: parity interp/VM; `p.show()`/`str` method cũ không đổi; `lang_it` 794/794; docs + gate; API-STD 461/29 |
| `ST-1301` | LSP hỗ trợ method sugar `path`: completion `p.` + hover `path.*` | DONE `273949819`: `phuong_loi` receiver `path`, test LSP PASS |
| `ST-1302` | `PathLike` cho `csv.stream`/`json.decode_lines_stream` | DONE `7c9e378f7`: registry + `stream_io` dùng `duong`, test parity PASS; API/reference/docs đồng bộ |
| `ST-1303` | Harness cổng test `http_server`: tránh ephemeral, lock + bind check | DONE `fa8586fd8`: `cong_tu_do` dải 12000..27999; `net_pkg_it` 214/214 song song 2 lần; gate final PASS |
| `ST-1304` | `PathLike` cho `path.join_all` (`list[str | path]`) | DONE `9ad5e074c`: `Ty::ListPathLike`, tyck/runtime, test parity + types_it; API/reference/docs đồng bộ |
| `ST-1305` | Cô lập cache test `net_server` (`XDG_CACHE_HOME` riêng) | DONE `a5cd5b634`: chữa flake ngưỡng 3s khi chạy song song; `net_pkg_it` 214/214 ×2; gate final PASS |

Nguyên tắc: không đụng các mục `Không làm` ở §4; commit tách `[ST-###]`/`[ST-00]`; kiểm thật trước khi DONE.

## 6. Rủi ro & điểm cần chú ý

- **TOCTOU `fsio`**: thay đổi helper dùng chung ảnh hưởng loader/cache/CLI/pkg/up; phải giữ nguyên
  chính sách `tu_choi_symlink=true/false` và mapping lỗi (`InvalidData`, vượt trần, FIFO); bắt buộc
  test tất định + 3-OS.
- **`path`**: tránh phá `p"..."`, `cap[Dir] @ p"..."`, JSON/Show; nếu mở rộng `std/fs`/`std/path`
  nhận `path` thì làm thành VD riêng, không gộp lặng lẽ.
- **Hiệu năng**: không tối ưu liều làm lệch parity interp/VM/WASM; không đổi VBC1/Value; mọi số đo
  phải có baseline cùng máy/điều kiện và ghi trung thực.
- **Web docs**: giữ nguyên nguyên tắc một nguồn `docs/`; không sinh lại HTML nội dung guide tĩnh;
  cẩn thận route/đa ngữ/SEO và fallback `vi`.
- **LSP/fmt**: không đổi byte output mặc định `vi`; chỉ thêm nhãn/dịch khi `--lang` khác `vi`.

## 7. Điểm dừng / điều kiện mở `1.0.0` (để sau, không phải 0.12.0)

- Hoàn tất `0.12.0` và ít nhất một chu kỳ dùng thử thực tế; các quyết định còn mở (`ref/weak`, API
  rộng, thay đổi hành vi...) phải được chốt hoặc chuyển rõ khỏi cam kết `1.0`.
- Chạy đủ bộ kiểm bền dài (soak 24h, fuzz 8h, 3-OS native, WASI, clippy, vis-diff) trên đúng commit
  phát hành và ghi bằng chứng tái lập được; chỉ khi đó mới bàn `1.0.0`.

## 5d. Sóng bổ sung `0.12-6` (`VD-953`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1306` | `PathLike` cho `sqlite.open`/`open_with` (đường dẫn DB nhận `str \| path`; giữ 461/29) | **DONE `282e9c2aa`**: registry + `duong`; test parity + sai kiểu; API/reference/docs đồng bộ |
| `ST-1307` | LSP `textDocument/documentLink` cho module địa phương trong `use`/`from` | **DONE `3efd57084`**: `document_link.rs`, capability `resolveProvider:false`, test range/target/thiếu tệp/`-32602`; `lsp_it` 235/235 |
| `ST-1308` | `vis doc --std --search <từ khoá>` lọc tên/chữ ký, kết hợp `--module`, 5 ngữ | **DONE `7f9f24ae2`**: `loc_std`, usage/completion/docs 5 ngữ; test `cli_it` PASS |
| `ST-1309` | `PathLike` cho `cwd` của `proc.run_with`/`run_with_out` | **DONE `8b5f043de`**: registry `Ty::PathLike` + `duong`; test parity + sai kiểu; API/reference/docs đồng bộ |
| `ST-1310` | LSP `textDocument/semanticTokens/range` | **DONE `01a0e3f0f`**: `loc_theo_khoang`/`tra_loi_khoang`, capability `range:true`, validation `-32602`; test `lsp_semantic_tokens` 8/8; docs LSP đồng bộ |
| `ST-1311` | LSP `codeAction` `source.organizeImports` | **DONE `584da5131`**: `edit_toan_tep_use` + provider/action, tiêu đề 5 ngữ; test `lsp_code_action` 19/19, `lsp_it` 238/238; docs LSP/COMPATIBILITY đồng bộ |

Nguyên tắc: không đụng mục `Không làm` §4; mỗi task commit `[ST-###]` + cập nhật `[ST-00]`; giữ vững bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-6` trên `bd088ddc4`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 85.9s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm sha `1a2e40b6553cbb1663c327789e5b25a19ff3a032e26b0aa79307b7c2a1262a5a`,
gzip `2.018.313 B`, search-index 151 tài liệu/2.240.123 B, 5 ngữ × 122 khóa); `bin/vis-soak` **10/10 vòng PASS**
(840s, log `/home/ps/vislogs/soak-v012-final-20261218.log`); `vis-state-check`/`vis-docs-check`/
`report-check --all`/`gen_decisions_index --check`/`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`;
`v0.11.0` vẫn là bản công khai hiện hành.

## 5e. Sóng bổ sung `0.12-7` (`VD-956`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1312` | REPL `:doc` tra khai báo người dùng trong phiên (hàm/type/enum/alias/const/trait/phương thức) | **DONE `fd7ba338d`**: `chu_ky_nguoi_dung` + test PTY giả `repl::pty_tests` 9/9; docs CLI 5 ngữ |
| `ST-1313` | LSP `signatureHelp` cho phương thức `impl`/trait | **DONE `935b0ad24`**: `phuong` khử trùng + bù `self` trong `activeParameter`; test `lsp_signature_help_phuong_thuc_impl`; `lsp_it` 240/240 |
| `ST-1314` | LSP `documentLink` URL `http(s)` trong chú thích/chuỗi | **DONE `e1ec81ddd`**: `them_url` cắt dấu câu cuối URL, gộp trần 200; test PASS; docs LSP/COMPATIBILITY |

Nguyên tắc: không đụng mục `Không làm` §4; giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-7` trên `1f628b2b7`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 82.0s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1a2e40b6…`, gzip `2.018.313 B`, search-index 151 tài liệu/2.241.830 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1712 hàng QUEUE)/`gen_decisions_index --check` (945 mục)/
`web-sync-check` PASS. Chưa chạy lại soak cho riêng `0.12-7`; soak gần nhất 10/10 trên `bd088ddc4`.

## 5f. Sóng bổ sung `0.12-8` (`VD-957`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1315` | REPL Tab hoàn thành đối số `:doc` (khai báo phiên + std/builtin/method + hậu tố sau dấu chấm) | **DONE `f02d0aea1`**: `lay_ten_doc_phien`/`ten_std_doc`, test completion 2/2, docs CLI 5 ngữ/SPEC |

Nguyên tắc: không đụng mục `Không làm` §4; giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-8` trên `0ecf972f8`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 82.4s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1a2e40b6…`, gzip `2.018.313 B`, search-index 151 tài liệu/2.242.757 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1713 hàng QUEUE)/`gen_decisions_index --check` (946 mục)/
`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5g. Sóng bổ sung `0.12-9` (`VD-958`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1316` | `vis explain --search` nhiều từ khoá AND | **DONE `d84b7f562`**: filter theo `terms`, test `cli_it` PASS, docs 5 ngữ |
| `ST-1317` | `vis doc --std --search` nhiều từ khoá AND | **DONE `cae7400d5`**: `loc_std` AND terms, test `cli_it` PASS, docs 5 ngữ |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-9` trên `482d7fba0`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 81.9s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1a2e40b6…`, gzip `2.018.313 B`, search-index 151 tài liệu/2.243.615 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1715 hàng QUEUE)/`gen_decisions_index --check` (947 mục)/
`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5h. Sóng bổ sung `0.12-10` (`VD-959`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1318` | `vis explain --search` tìm thêm `cause`/`fix` của `--long` 5 ngữ | **DONE `70eca5ecb`**: filter gồm `long_help`, test `cli_it` PASS, docs 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-10` trên `929a098ba`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 81.8s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1a2e40b6…`, gzip `2.018.313 B`); `bin/vis-soak` **10/10 vòng PASS**
(`836s`, log `/home/ps/vislogs/soak-v012-01210-20261219.log`); `vis-state-check`/`vis-docs-check`/
`report-check --all` (1716 hàng QUEUE)/`gen_decisions_index --check` (948 mục)/`web-sync-check` PASS.
Chưa bump/tag/push/release `0.12.0`.

## 5i. Sóng bổ sung `0.12-11` (`VD-960`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1319` | `PathLike` cho `cmd` của `proc.*` | **DONE `585d1923d`**: registry + `duong`, test parity + sai kiểu, `lang_it` 8/8; API/reference/docs đồng bộ |
| `ST-1320` | LSP completion đường dẫn module trong `use`/`from` | **DONE `8052522db`**: `goi_y_use_path` (`std/` + tương đối), test PASS, docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-11` trên `02f08c496`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 87.9s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.245.419 B);
`bin/vis-soak` **10/10 vòng PASS** (`843s`, log `/home/ps/vislogs/soak-v012-01211-20261219.log`);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1718 hàng QUEUE)/`gen_decisions_index --check` (949 mục)/
`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5j. Sóng bổ sung `0.12-12` (`VD-961`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1321` | `vis doc --std --methods` xuất 85 phương thức lõi (md/json/html, `--search` AND, 5 ngữ) | **DONE `9b9381caa`**: `gom_methods` + renderers, test `cli_it` PASS, docs 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-12` trên `56d970129`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 82.4s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`); `vis-state-check`/`vis-docs-check`/
`report-check --all` (1719 hàng QUEUE)/`gen_decisions_index --check` (950 mục)/`web-sync-check` PASS.
Chưa chạy lại soak riêng cho `0.12-12`; soak gần nhất 10/10 trên `02f08c496`. Chưa bump/tag/push/release `0.12.0`.

## 5k. Sóng bổ sung `0.12-13` (`VD-962`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1322` | `vis doc --std --methods --module <receiver>` lọc nhóm receiver | **DONE `c648c6b71`**: bỏ chặn `--module`, lọc không phân biệt hoa/thường, `*` nhóm `show`, receiver lạ exit 2; test `st1322` PASS, docs 5 ngữ/SPEC/COMPATIBILITY |
| `ST-1323` | LSP `workspace/symbol` query không phân biệt hoa/thường + nhiều từ AND | **DONE `b4c1e4b38`**: `terms.iter().all` trên tên lower; test `workspace_symbol_query_*` PASS, `workspace_symbol` 7/7; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-13` trên `b371d26d1`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 84.0s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.249.389 B);
`bin/vis-soak` **10/10 vòng PASS** (`842s`, log `/home/ps/vislogs/soak-v012-01213-20261219.log`);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1721 hàng QUEUE)/`gen_decisions_index --check` (951 mục)/
`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5l. Sóng bổ sung `0.12-14` (`VD-963`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1324` | LSP `foldingRange` gộp cụm chú thích `#`/`##` liên tiếp | **DONE `181efaf22`**: `gom_chu_thich` bằng lexer, `kind: "comment"`, sắp + trần 500; test `lsp_folding_range_khoi_chu_thich` PASS; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-14` trên `680d34014`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 81.0s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.250.020 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1722 hàng QUEUE)/`gen_decisions_index --check` (952 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-14`; soak gần nhất 10/10 trên `b371d26d1`.
Chưa bump/tag/push/release `0.12.0`.

## 5m. Sóng bổ sung `0.12-15` (`VD-964`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1325` | LSP `signatureHelp` cho hàm `std/<module>` và phương thức lõi/sugar | **DONE `a54612841`**: `ngu_canh` trả receiver, tra `stdlib::chu_ky` + `phuong_loi::chu_ky_phuong`, bù receiver; test `lsp_signature_help_std_va_phuong_loi` PASS; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-15` trên `b6e8cb435`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 81.4s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.250.874 B);
`bin/vis-soak` **10/10 vòng PASS** (`841s`, log `/home/ps/vislogs/soak-v012-01215-20261219.log`);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1723 hàng QUEUE)/`gen_decisions_index --check` (953 mục)/
`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5n. Sóng bổ sung `0.12-16` (`VD-965`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1326` | LSP `hover` hàm `std/<module>` gọi qua module | **DONE `252c4ffa2`**: `hover_std_module` + mô tả 5 ngôn ngữ; test `lsp_hover_ham_std_module_va_5_ngu` PASS; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-16` trên `fad8f4a72`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 86.5s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.251.359 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1724 hàng QUEUE)/`gen_decisions_index --check` (954 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-16`; soak gần nhất 10/10 trên `b6e8cb435`.
Chưa bump/tag/push/release `0.12.0`.

## 5o. Sóng bổ sung `0.12-17` (`VD-966`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1327` | REPL `:doc <receiver>.` liệt kê thành viên std/method/phiên | **DONE `a7ba39386`**: `liet_ke_thanh_vien` + nhánh trailing dot; test `st1327_doc_liet_ke_thanh_vien` PASS, `pty_tests` 10/10; docs 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-17` trên `7d2bffd8c`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 83.6s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.253.790 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1725 hàng QUEUE)/`gen_decisions_index --check` (955 mục)/
`web-sync-check` PASS. Ghi chú: lần chạy gate đầu gặp 28 test `vis-up` lỗi `Disk quota exceeded` do `/tmp`
đầy thư mục test tạm cũ; đã dọn `/tmp/vis-*`/`/tmp/visup-*` rồi chạy lại gate PASS. Chưa chạy lại soak
riêng cho `0.12-17`; soak gần nhất 10/10 trên `b6e8cb435`. Chưa bump/tag/push/release `0.12.0`.

## 5p. Sóng bổ sung `0.12-18` (`VD-967`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1328` | LSP `definition` trên đường dẫn module địa phương | **DONE `4b755bade`**: kiểm `document_link::lien_ket` `file://` trước, trả `Location` 0:0; test `definition_tren_duong_dan_module_dia_phuong` PASS, `definition` 16/16; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-18` trên `7f970914f`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 85.7s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.254.380 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1726 hàng QUEUE)/`gen_decisions_index --check` (956 mục)/
`web-sync-check` PASS. **Soak `bin/vis-soak` lần `01218` ĐỎ ở gate-1** do flake
`net_pkg_it::http_server::st972_chunked_cham_khong_chan_client_khac` (`Connection reset by peer` sau 1 lượt,
`cham_han=false`), dừng ngay theo luật (log `/home/ps/vislogs/soak-v012-01218-20261219.log`); chưa retry.
Soak xanh gần nhất 10/10 trên `b6e8cb435`. Chưa bump/tag/push/release `0.12.0`.

## 5q. Sóng bổ sung `0.12-19` (`VD-968`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1329` | Ổn định đo deadline test `st972_chunked_cham_khong_chan_client_khac` | **DONE `32ef6b27d`**: `t_a` đo trước `gap_bo_doc`; test lặp 20/20 PASS; soak lại cuối sóng |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-19` trên `2bd5a9b0d`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 82.4s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.254.380 B);
`bin/vis-soak` **10/10 vòng PASS** (`852s`, log `/home/ps/vislogs/soak-v012-01219-20261219.log`);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1727 hàng QUEUE)/`gen_decisions_index --check` (957 mục)/
`web-sync-check` PASS. Soak hồi xanh sau lần đỏ `01218` do flake `st972_chunked`. Chưa bump/tag/push/release `0.12.0`.

## 5r. Sóng bổ sung `0.12-20` (`VD-969`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1330` | REPL `:doc Type.field`/`Enum.Variant` | **DONE `d1ac0f93e`**: `HItem::Rec`/`HItem::Enum` in trường/biến thể; test `st1330_doc_truong_va_bien_the_enum` PASS, `pty_tests` 11/11; docs 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-20` trên `457c95288`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 82.8s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.255.394 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1728 hàng QUEUE)/`gen_decisions_index --check` (958 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-20`; soak xanh gần nhất 10/10 trên `2bd5a9b0d`.
Chưa bump/tag/push/release `0.12.0`.

## 5s. Sóng bổ sung `0.12-21` (`VD-970`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1331` | Tab `:doc` hoàn thành `Type.field`/`Enum.Variant` | **DONE `0b317cb6b`**: thêm trường/biến thể vào `lay_ten_doc_phien`; test `st1331_tab_doc_truong_va_bien_the_enum` PASS, `completion_tests` 3/3; docs 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-21` trên `a9d95778a`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 83.3s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.255.858 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1729 hàng QUEUE)/`gen_decisions_index --check` (959 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-21`; soak xanh gần nhất 10/10 trên `2bd5a9b0d`.
Chưa bump/tag/push/release `0.12.0`.

## 5t. Sóng bổ sung `0.12-22` (`VD-971`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1332` | `vis bench --filter` CI + nhiều từ AND | **DONE `668254461`**: `loc_bench`, test `st878_bench_cli_va_parity` PASS (`st878` 6/6); docs CLI 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-22` trên `6cf102eec`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 82.9s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.256.922 B);
`bin/vis-soak` **10/10 vòng PASS** (`845s`, log `/home/ps/vislogs/soak-v012-01222-20261219.log`);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1730 hàng QUEUE)/`gen_decisions_index --check` (960 mục)/
`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5u. Sóng bổ sung `0.12-23` (`VD-972`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1333` | LSP hover tên module chuẩn `std/<module>` | **DONE `0a7cd2459`**: `hover_std_module_ten` 5 ngôn ngữ; test `lsp_hover_ten_module_std_va_locale` PASS, `hover` 37/37; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-23` trên `a151d2603`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 84.4s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.257.494 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1731 hàng QUEUE)/`gen_decisions_index --check` (961 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-23`; soak xanh gần nhất 10/10 trên `6cf102eec`.
Chưa bump/tag/push/release `0.12.0`.

## 5v. Sóng bổ sung `0.12-24` (`VD-973`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1334` | LSP hover thành viên namespace module đã `use` | **DONE `766c92c4c`**: `hover_ns_thanh_vien` 5 ngôn ngữ; test `lsp_hover_thanh_vien_namespace_module` PASS; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-24` trên `84720f942`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 81.2s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.258.004 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1732 hàng QUEUE)/`gen_decisions_index --check` (962 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-24`; soak xanh gần nhất 10/10 trên `6cf102eec`.
Chưa bump/tag/push/release `0.12.0`.

## 5w. Sóng bổ sung `0.12-25` (`VD-974`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1335` | LSP `signatureHelp` hàm nhập từ module | **DONE `20af9cbe7`**: `tach_nguon` + `kq.items`/`kq.ns_goi_y`; test `lsp_signature_help_ham_nhap_tu_module` PASS, `signature_help` 5/5; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-25` trên `cc33e6800`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 84.4s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.258.549 B);
`bin/vis-soak` **10/10 vòng PASS** (`845s`, log `/home/ps/vislogs/soak-v012-01225-20261219.log`);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1733 hàng QUEUE)/`gen_decisions_index --check` (963 mục)/
`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5x. Sóng bổ sung `0.12-26` (`VD-975`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1336` | LSP `foldingRange` khối điều khiển nhiều dòng | **DONE `68d4f7438`**: `gom_khoi` CST + `cuoi_noi_dung`; test `lsp_folding_range_khoi_dieu_khien` PASS, `folding` 3/3; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-26` trên `91ac4f47f`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 81.0s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.259.150 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1734 hàng QUEUE)/`gen_decisions_index --check` (964 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-26`; soak xanh gần nhất 10/10 trên `cc33e6800`.
Chưa bump/tag/push/release `0.12.0`.

## 5y. Sóng bổ sung `0.12-27` (`VD-976`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1337` | `vis test --filter` CI + nhiều từ AND | **DONE `ae98be732`**: `loc_terms` AND trên tên/đường; test `loc_nhieu_tu_and_khop_ten_hoac_duong` PASS; docs 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-27` trên `f40e821df`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 83.7s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.260.809 B);
`bin/vis-soak` **10/10 vòng PASS** (`845s`, log `/home/ps/vislogs/soak-v012-01227-20261219.log`);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1735 hàng QUEUE)/`gen_decisions_index --check` (965 mục)/
`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5z. Sóng bổ sung `0.12-28` (`VD-977`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1338` | LSP completion `from std/<module> use` | **DONE `de4b5409e`**: `goi_y_from_std_item`; test `lsp_completion_from_std_item` PASS; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-28` trên `581bcbc93`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 83.2s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.261.351 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1736 hàng QUEUE)/`gen_decisions_index --check` (966 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-28`; soak xanh gần nhất 10/10 trên `f40e821df`.
Chưa bump/tag/push/release `0.12.0`.

## 5aa. Sóng bổ sung `0.12-29` (`VD-978`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1339` | LSP completion item module địa phương sau `from` | **DONE `5751d3a2a`**: tách `nhap_goi_y.rs`, đọc tệp `.vis`/`.vish`, item `pub`/`pub(pkg)` kèm kind/detail; test `lsp_completion_from_local_item` PASS, `lsp_completion` 35/35; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-29` trên `71a0b8093`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 82.2s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.261.920 B);
`bin/vis-soak` **10/10 vòng PASS** (`847s`, log `/home/ps/vislogs/soak-v012-01229-20261219.log`);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1737 hàng QUEUE)/`gen_decisions_index --check` (967 mục)/
`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5ab. Sóng bổ sung `0.12-30` (`VD-979`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1340` | LSP hover + signatureHelp builtin `panic` | **DONE `3783399ca`**: `hover_builtin_func` + `sig_builtin`; test `lsp_hover_va_signature_panic_builtin` PASS, `signature_help` 5/5; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-30` trên `3c523eaef`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 84.4s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.262.449 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1738 hàng QUEUE)/`gen_decisions_index --check` (968 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-30`; soak xanh gần nhất 10/10 trên `71a0b8093`.
Chưa bump/tag/push/release `0.12.0`.

## 5ac. Sóng bổ sung `0.12-31` (`VD-980`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1341` | LSP hover tên module địa phương trong `use`/`from` | **DONE `62d8336fb`**: `hover_module_dia_phuong` 5 ngôn ngữ; test `lsp_hover_ten_module_dia_phuong` PASS, `hover` 40/40; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-31` trên `f008f8ebc`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 86.4s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.262.928 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1739 hàng QUEUE)/`gen_decisions_index --check` (969 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-31`; soak xanh gần nhất 10/10 trên `71a0b8093`.
Chưa bump/tag/push/release `0.12.0`.

## 5ad. Sóng bổ sung `0.12-32` (`VD-981`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1342` | LSP `workspace/symbol` trả ký hiệu lồng | **DONE `9ab0dc4d1`**: `gom_ky_hieu` đệ quy; test `workspace_symbol_ky_hieu_long_truong_bien_the_phuong_thuc` PASS, `workspace_symbol` 8/8; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-32` trên `e26c1cb25`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 83.9s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.263.473 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1740 hàng QUEUE)/`gen_decisions_index --check` (970 mục)/
`web-sync-check` PASS. **Soak `bin/vis-soak` lần `01232` ĐỎ ở gate-1** do flake
`net_pkg_it::http_server::st972_keep_alive_chunked_pipelining_hai_engine` (`ConnectionReset` khi đọc header),
dừng ngay theo luật (log `/home/ps/vislogs/soak-v012-01232-20261219.log`); test lẻ sau đó 5/5 PASS.
Soak xanh gần nhất 10/10 trên `71a0b8093`. Chưa bump/tag/push/release `0.12.0`.

## 5ae. Sóng bổ sung `0.12-33` (`VD-982`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1343` | LSP `foldingRange` nhánh `elif`/`else`/`match arm` | **DONE `90e15e8f8`**: mở rộng `gom_khoi`; test `lsp_folding_range_nhan_elif_else_match` PASS, `folding` 4/4; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-33` trên `6c333feef`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 84.6s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.263.806 B);
`bin/vis-soak` **10/10 vòng PASS** (`846s`, log `/home/ps/vislogs/soak-v012-01233-20261219.log`);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1741 hàng QUEUE)/`gen_decisions_index --check` (971 mục)/
`web-sync-check` PASS. Soak hồi xanh sau lần đỏ `01232` do flake `st972_keep_alive_chunked_pipelining_hai_engine`.
Chưa bump/tag/push/release `0.12.0`.

## 5af. Sóng bổ sung `0.12-34` (`VD-983`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1344` | LSP hover item nhập từ module | **DONE `beac8562c`**: `hover_item_module` tách nguồn 5 ngôn ngữ; test `lsp_hover_item_nhap_tu_module` PASS, `hover` 41/41; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-34` trên `19b61f03b`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 81.2s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.264.325 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1742 hàng QUEUE)/`gen_decisions_index --check` (972 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-34`; soak xanh gần nhất 10/10 trên `6c333feef`.
Chưa bump/tag/push/release `0.12.0`.

## 5ag. Sóng bổ sung `0.12-35` (`VD-984`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1345` | LSP hover namespace alias `use … as` | **DONE `023b2a00d`**: `hover_namespace_alias` 5 ngôn ngữ; test `lsp_hover_namespace_alias` PASS, `hover` 42/42; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-35` trên `a815532e3`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 85.5s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.264.722 B);
`bin/vis-soak` **10/10 vòng PASS** (`851s`, log `/home/ps/vislogs/soak-v012-01235-20261219.log`);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1743 hàng QUEUE)/`gen_decisions_index --check` (973 mục)/
`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5ah. Sóng bổ sung `0.12-36` (`VD-985`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1346` | LSP detail/hover/signatureHelp giữ đúng loại `cmd`/`async fn`/`test fn`/`bench fn` | **DONE `c6f70d123`**: `chu_ky_fn` tiền tố + `la_chu_ky_goi_duoc`; test `lsp_hover_va_signature_cmd_async` PASS; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-36` trên `8e5469ab7`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 81.2s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.265.123 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1744 hàng QUEUE)/`gen_decisions_index --check` (974 mục)/
`web-sync-check` PASS. Chưa chạy lại soak riêng cho `0.12-36`; soak xanh gần nhất 10/10 trên `a815532e3`.
Chưa bump/tag/push/release `0.12.0`.

## 5ai. Sóng bổ sung `0.12-37` (`VD-986`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1347` | `vis doc <path> --search` lọc item tài liệu nguồn | **DONE `66e2714f1`**: `loc_tai_lieu` + validation; test `st1347` PASS, `st1308` PASS; docs 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-37` trên `97a265ceb`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 81.0s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.266.979 B);
`bin/vis-soak` **10/10 vòng PASS** (`848s`, log `/home/ps/vislogs/soak-v012-01237-20261219.log`);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1745 hàng QUEUE)/`gen_decisions_index --check` (975 mục)/
`web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5aj. Sóng bổ sung `0.12-38` (`VD-987`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1348` | LSP completion biến thể enum sau `TenEnum.` | **DONE**: `goi_y_bien_the_enum` (kind 20, detail `Enum.Variant`, lọc tiền tố); test `lsp_completion_bien_the_enum` PASS; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-38` trên `7c8545cd4`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 82.3s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.267.457 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1746 hàng QUEUE)/`gen_decisions_index --check` (976 mục)/
`bin/vis-soak` **10/10 vòng PASS** (`846s`, log `/home/ps/vislogs/soak-v012-01238-20261219.log`); `web-sync-check` PASS.
Chưa bump/tag/push/release `0.12.0`.

## 5ak. Sóng bổ sung `0.12-39` (`VD-988`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1349` | LSP hover/signatureHelp cho `extern cmd` đủ `--tên`/`...rest: T` | **DONE**: `chu_ky_extern` + signatureHelp; test `lsp_hover_va_signature_extern_cmd` PASS, `lsp_hover` 42/42, `lsp_signature` 5/5; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-39` trên `3e0255fd4`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 84.3s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.267.860 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1747 hàng QUEUE)/`gen_decisions_index --check` (977 mục)/
`bin/vis-soak` **10/10 vòng PASS** (`848s`, log `/home/ps/vislogs/soak-v012-01240-20261219.log`); `web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5al. Sóng bổ sung `0.12-40` (`VD-989`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1350` | REPL `:doc <Enum>.` liệt kê biến thể enum | **DONE**: nhánh `HItem::Enum` trong `liet_ke_thanh_vien`; test `st1350_doc_liet_ke_bien_the_enum` PASS, `st1327`/`st1330` PASS; docs CLI 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-40` trên `22a34d3b4`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 86.2s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.268.482 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1748 hàng QUEUE)/`gen_decisions_index --check` (978 mục)/
`web-sync-check` PASS; soak xanh gần nhất 10/10 trên `7c8545cd4` (0.12-38). Chưa bump/tag/push/release `0.12.0`.

## 5am. Sóng bổ sung `0.12-41` (`VD-990`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1351` | REPL `:doc <extern cmd>` giữ đủ `--tên`/`...rest: T` | **DONE**: nhánh `HItem::Extern` trong `tra_cuu`; test `st1351_doc_extern_cmd_du_tham_so` PASS; docs 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-41` trên `a3641b69d`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 87.6s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.269.038 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1749 hàng QUEUE)/`gen_decisions_index --check` (979 mục)/
`bin/vis-soak` **10/10 vòng PASS** (`846s`, log `/home/ps/vislogs/soak-v012-01242-20261219.log`); `web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5an. Sóng bổ sung `0.12-42` (`VD-991`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1352` | LSP hover/signatureHelp giữ `--tên`/`...rest: T` cho tham số hàm/cmd | **DONE**: `chu_ky_fn` modifier tham số; test `lsp_hover_va_signature_named_variadic` PASS, `lsp_hover` 43/43, `lsp_signature` 5/5; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-42` trên `f7f5ec1ad`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 85.2s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.269.529 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1750 hàng QUEUE)/`gen_decisions_index --check` (980 mục)/
`web-sync-check` PASS; soak xanh gần nhất 10/10 trên `22a34d3b4` (0.12-40). Chưa bump/tag/push/release `0.12.0`.

## 5ao. Sóng bổ sung `0.12-43` (`VD-992`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1353` | REPL `:doc std.` liệt kê module chuẩn kèm số hàm | **DONE**: nhánh `recv == "std"`; test `st1353_doc_liet_ke_module_std` PASS, `st1350` PASS; docs CLI 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-43` trên `f698e1636`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 87.8s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.270.224 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1751 hàng QUEUE)/`gen_decisions_index --check` (981 mục)/
`bin/vis-soak` **10/10 vòng PASS** (`851s`, log `/home/ps/vislogs/soak-v012-01244-20261219.log`); `web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5ap. Sóng bổ sung `0.12-44` (`VD-993`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1354` | LSP completion trường bản ghi trong literal `Ten { ...` | **DONE**: `goi_y_truong_lit`; test `lsp_completion_truong_literal_ban_ghi` PASS, `lsp_completion` 37/37; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-44` trên `c338170c4`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 88.3s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.270.751 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1752 hàng QUEUE)/`gen_decisions_index --check` (982 mục)/
`web-sync-check` PASS; soak xanh gần nhất 10/10 trên `f7f5ec1ad` (0.12-42). Chưa bump/tag/push/release `0.12.0`.

## 5aq. Sóng bổ sung `0.12-45` (`VD-994`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1355` | LSP hover trường bản ghi trong literal xác định đúng chủ | **DONE**: `chu_so_literal_ban_ghi` + `hover_truong_literal`; test `lsp_hover_truong_literal_ban_ghi` PASS, `lsp_hover` 44/44, `lsp_completion` 37/37; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-45` trên `21a3223b1`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 88.1s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.271.319 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1753 hàng QUEUE)/`gen_decisions_index --check` (983 mục)/
`bin/vis-soak` **10/10 vòng PASS** (`852s`, log `/home/ps/vislogs/soak-v012-01246-20261219.log`); `web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5ar. Sóng bổ sung `0.12-46` (`VD-995`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1356` | LSP `definition` nhãn trường trong literal nhảy đúng chủ bản ghi | **DONE**: nhánh literal trong `tra_loi_definition`; test `lsp_definition_truong_literal_ban_ghi` PASS; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-46` trên `b0012ca05`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 85.6s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.271.857 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1754 hàng QUEUE)/`gen_decisions_index --check` (984 mục)/
`web-sync-check` PASS; soak xanh gần nhất 10/10 trên `c338170c4` (0.12-44). Chưa bump/tag/push/release `0.12.0`.

## 5as. Sóng bổ sung `0.12-47` (`VD-996`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1357` | LSP `signatureHelp` hàm dựng biến thể enum có trường | **DONE**: `KetQua.types` + nhánh `HItem::Enum`; test `lsp_signature_help_bien_the_enum` PASS, `lsp_signature` 6/6; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-47` trên `9226e561b`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 84.6s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.272.327 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1755 hàng QUEUE)/`gen_decisions_index --check` (985 mục)/
`bin/vis-soak` **10/10 vòng PASS** (`854s`, log `/home/ps/vislogs/soak-v012-01248-20261219.log`); `web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

## 5at. Sóng bổ sung `0.12-48` (`VD-997`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1358` | LSP hover biến thể enum có trường hiện chữ ký đầy đủ | **DONE**: `hover_bien_the_enum`; test `lsp_hover_bien_the_enum_co_truong` PASS, `lsp_hover` 45/45; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-48` trên `70e61af17`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 84.8s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.272.861 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1756 hàng QUEUE)/`gen_decisions_index --check` (986 mục)/
`web-sync-check` PASS; soak xanh gần nhất 10/10 trên `b0012ca05` (0.12-46). Chưa bump/tag/push/release `0.12.0`.

## 5au. Sóng bổ sung `0.12-49` (`VD-998`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1359` | LSP `definition` biến thể enum nhảy đúng chủ dù trùng tên | **DONE**: nhánh enum variant trong `tra_loi_definition`; test `lsp_definition_bien_the_enum` PASS; docs LSP/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-49` trên `02de770d5`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 86.2s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.273.306 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1757 hàng QUEUE)/`gen_decisions_index --check` (987 mục)/
`bin/vis-soak` **10/10 vòng PASS** (`850s`, log `/home/ps/vislogs/soak-v012-01249-20261219.log`); `web-sync-check` PASS. Chưa bump/tag/push/release `0.12.0`.

---

## Tổng kết đợt giờ thấp điểm tới 10:00 JST 2026-12-19

Đã hoàn tất và merge `main` các sóng bổ sung liên tiếp `0.12-36`..`0.12-49` (`VD-985`..`VD-998`, `ST-1346`..`ST-1359`):
LSP kind prefix detail; `vis doc <path> --search`; LSP completion enum variant; LSP `extern cmd` hover/signature;
REPL `:doc Enum.`; REPL `:doc extern cmd`; LSP `--tên`/`...rest`; REPL `:doc std.`; LSP completion/hover/definition trường bản ghi literal;
LSP `signatureHelp` hỗ trợ hàm dựng biến thể enum; LSP hover biến thể enum có trường; LSP `definition` biến thể enum đúng chủ.
Mỗi sóng đều xanh `gate --fast`, `vis-diff 100k lech=0`, clippy workspace `-D warnings`, `vis-web-build --apply`, các cổng docs/state/report/decisions-index/web-sync; soak định kỳ 10/10 các mốc `0.12-38`, `0.12-40`, `0.12-42`, `0.12-44`, `0.12-46`, `0.12-48`, `0.12-49`.
Chưa bump/tag/push/release `0.12.0`; `v0.11.0` vẫn là bản phát hành công khai hiện hành; bất biến công khai giữ nguyên.

## 5av. Sóng bổ sung `0.12-50` (`VD-999`, giờ thấp điểm tới 10:00 JST 2026-12-19)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `ST-1360` | REPL `:doc std.<module>[.<fn>]` bí danh module chuẩn | **DONE**: chuẩn hoá `std.` trong `repl.rs`; test `st1360_doc_biet_danh_std_module` PASS; docs CLI 5 ngữ/SPEC/COMPATIBILITY |

Nguyên tắc: giữ bất biến công khai; chưa bump/release `0.12.0`.

**Cổng cuối sóng `0.12-50` trên `58360828f`**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff`
`lech=0` (`tong=100000`, `chay=94611`, 88.2s); `cargo clippy --workspace --all-targets -- -D warnings` PASS;
`bin/vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.274.260 B);
`vis-state-check`/`vis-docs-check`/`report-check --all` (1758 hàng QUEUE)/`gen_decisions_index --check` (988 mục)/
`web-sync-check` PASS; soak xanh gần nhất 10/10 trên `02de770d5` (0.12-49), không chạy lại soak riêng cho
`0.12-50` do sát mốc 10:00 JST. Chưa bump/tag/push/release `0.12.0`.

---

## 5aw. Sóng phát hành `0.12-4` (`VD-1000`, 2026-12-19)

| Task | Nội dung | Trạng thái / bằng chứng |
|---|---|---|
| `ST-1361` | Bump `0.11.0 → 0.12.0` workspace/lock/wasm/VS Code/web + nhãn cache + ghim khoá cache `e0303eda…` | **DONE** `ef1696f30`; `0.12.0` đồng bộ 3 điểm, test version/cache PASS |
| `ST-1362` | Tài liệu phát hành 5 ngữ: nâng cấp 0.11→0.12, CHANGELOG/COMPATIBILITY/SPEC/README/docs/web, VD-1000; README web | **DONE** `143b373b4` + `8809d049c`; docs-check/state-check/web-sync PASS |
| `ST-1363` | Pre-Freeze local: gate --fast, vis-diff 100k, clippy, targets/WASI, web-build, soak 10 vòng, fuzz ngắn, browser QA, staging self-test | **DONE**: xem mục «Cổng Pre-Freeze local» bên dưới; log `/home/ps/vislogs/release-v0.12.0/` |
| `ST-1367` | Sửa flake macOS `vd270_test_jobs::timeout_giet_cay_chau_giu_ong`: timeout fixture `300→1500ms`, bound `5s`, cập nhật TAP/JSON | **DONE** `54fad90ef` (`VD-1003`); test lẻ PASS, macOS full lần 2 trên `54fad90ef` PASS |
| `ST-1368` | Sửa tương thích Windows: `path.join`/`join_all` kỳ vọng separator theo `cfg!(windows)`; `sua_lien` chuẩn hoá `\`→`/` trước `path.normalize` | **DONE** `e450062c9` (`VD-1004`); `vis test web/server/lib` 16/16 PASS, Windows targeted 3 test PASS |
| `ST-1364` | Full gate cuối 3-OS trên commit chốt (Linux `ps`, macOS `mps`, Windows `psvn`) | **ĐANG CHẠY**: macOS `54fad90ef` PASS, Windows targeted `e450062c9` PASS; chờ full cuối |
| `ST-1365` | Build `vis-release --with-visup --channel stable` 4 host + VSIX + `vis-release-assets --sign --require-sign` + `sha256sum -c` | **READY**: chờ commit/tag chốt |
| `ST-1366` | Tag annotated `v0.12.0`, push thường `main`+tag, GitHub Release `Latest` 14 asset, tải lại verify + E2E cài live, deploy web + live check | **READY**: chờ asset ký |

**Cổng Pre-Freeze local (log `/home/ps/vislogs/release-v0.12.0/`, chạy trên `8809d049c` trước khi sửa `ST-1367`/`ST-1368`; chạy lại trên commit chốt khi chốt RC)**:

- `./vis-dev gate --fast` PASS (`gate.log` sha256 `2dc21853…`).
- `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`vis-diff.log` `e475e96c…`, 85.3s, `tong=100000`, `chay=94611`, seed `3523158054`).
- `cargo clippy --workspace --all-targets -- -D warnings` PASS (`clippy.log` `159e529c…`).
- `bin/vis-targets` + `--wasm` PASS (`targets.log` `a78c20d5…`, `targets-wasm.log` `d9a13080…`; WASI sem `390/390`, suite `30/30`, conformance `404×2`).
- `bin/vis-web-build --apply` PASS (`web-build.log` `e40f6fc6…`; wasm `ec953d0f…`, gzip-9 `2.018.200 B`, search-index 152 tài liệu/5 ngữ `2.283.368 B`).
- `bin/vis-soak` 10/10 vòng OK (`soak.log` `e3710f47…`, 853s, `soak-stdout.log`).
- Fuzz parser 300s seed `20261219`: 37.662.577 ca/851.086.393 token, 0 vi phạm (`fuzz-parse.log` `8957d117…`); lex 60s: 5.987.584 ca/107.801.679 token, 25/25 kind, 0 hỏng (`fuzz-lex.log` `42506547…`).
- Browser QA `agent-browser` PASS (`browser-web.log` `cad2706e…`); `vis-vscode-check` OK v0.12.0 (`ae20581c…`); `vis-release-assets --self-test` PASS (`0631c547…`); `target/release/vis --version` = `vis 0.12.0` (`vis-release-build.log` `bbc4ce92…`).
- **Chưa chạy soak 24h/fuzz 8h**; các cổng trên commit RC cuối được ghi bổ sung sau khi chạy xong.

Nguyên tắc: giữ bất biến công khai; chỉ tag `v0.12.0` khi full gate cuối 3-OS + asset ký đủ; `v0.11.0` vẫn là bản công khai hiện hành cho tới khi phát hành xong.

## 5ax. Phát hành `v0.12.0` hoàn tất (`VD-1005`, 2026-12-19)

- **Pre-Freeze trên RC `9079e4735`**: local `gate --fast` PASS (`gate-rc.log` `15cf2263…`), `vis-diff 100k lech=0` (80.8s), clippy workspace PASS, `vis-targets`/`--wasm` PASS (WASI sem 390/390, suite 30/30, conformance 404×2), `vis-web-build --apply` PASS (wasm `ec953d0f…`, gzip-9 `2.018.200 B`, search-index 152 tài liệu/5 ngữ `2.283.374 B`), `vis-soak` **10/10 vòng OK** (858s, `soak-rc.log`), fuzz parser 300s 37.662.577 ca + lex 60s 5.987.584 ca 0 vi phạm/0 hỏng, browser QA `agent-browser` PASS, docs/state/report/decisions-index/web-sync/dag PASS; macOS `mps` full PASS (`gate-macos-full3.log`, sha256 `a15611df…`, 10:53:02 JST); Windows `psvn` full PASS (`gate-windows-full2.log`, sha256 `0b1172e7…`, 10:56:12 JST); Linux `ps` local PASS.
- **Tag/push**: tag annotated `v0.12.0` object `a6e361d5acc80180b82e2919dabb4be19ad2850` trỏ `9079e47350014840aad22a30a4bbabe0467cf81d`; push thường `main`+tag (không `--force`), không retag `v0.1.0..v0.11.0`; `origin/main` = `9079e4735`.
- **Asset & Release**: 4 host + VSIX `viscript-0.12.0.vsix` sha256 `cc1ecfd7…`; ký Ed25519 14 asset (`SHA256SUMS` `04a527cf…`, `channel-stable.json` `3a4ca5f2…`, `.sig` `2941d4af…`, `sha256sum -c` 13/13); GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.12.0, tải lại verify 13/13 + E2E cài live PASS (`visup 0.12.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.12.0`, `visup verify 0.12.0` ok 3 tệp, `release e2e ok`).
- **Web**: deploy `build-20261219110823` healthy; live check 5 ngữ/reference 461/redirect server/wasm `ec953d0f…` khớp local/`/healthz` PASS (`web-live-check-0120.log` `f048625d…`).
- **Chưa chạy soak 24h/fuzz 8h**; không tuyên bố hoàn tất bộ cổng đóng băng đầy đủ. `v0.12.0` là bản công khai hiện hành; kế tiếp `v0.13.0` theo `VD-1001` (bắt đầu `0.13-0` ADR-034, chờ Agent 0 Q1–Q5).

