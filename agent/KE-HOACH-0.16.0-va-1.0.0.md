<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

> **CẬP NHẬT PHẠM VI (`VD-1054`, 2026-12-22)**: chủ dự án chốt **không dùng `1.0.0`**; nếu phạm vi cần thêm chu kỳ nữa thì dùng **`0.17.0`** (và các `0.x` tiếp theo). Mọi nhắc tới `1.0.0` trong tệp này đọc là mốc `0.x` kế tiếp (`0.17.0` khi cần); **không tag/không phát hành `v1.0.0`**. Giữ nguyên tinh thần cổng kiểm (Pre-Freeze 3-OS, clippy, `vis-diff`, soak/fuzz dài).
# KẾ HOẠCH `v0.16.0` → `1.0.0` — API/LANGUAGE FREEZE, BỀN DÀI VÀ CỔNG `1.0.0`

> **Trạng thái**: **BẢN THẢO ĐỀ XUẤT** (2026-12-19, sau `v0.14.0`; tiếp nối [`KE-HOACH-0.15.0.md`](KE-HOACH-0.15.0.md) §5). Chưa có `VD` phê duyệt triển khai; mọi thay đổi ngôn ngữ/API/ABI/SPEC phải được chủ dự án/Agent 0 chốt bằng `VD` + ADR trước khi chạm mã. **Không tag `1.0.0`** cho tới khi đủ điều kiện ở §5 và có quyết định riêng.
> **Bối cảnh**: `v0.14.0` (2026-12-19) đã phát hành bộ kiểu thời gian hạng nhất + IANA/DST + TOML local date-time (`API-STD = 565/34`, tag `v0.14.0`). `v0.15.0` (xem `KE-HOACH-0.15.0.md`) tập trung hardening/production readiness; `v0.16.0` là bản **Freeze bề mặt ngôn ngữ/API** và **tích luỹ bằng chứng bền dài** trước khi xét `1.0.0`.

## 1. Mục tiêu `v0.16.0`

| Nhóm | Mục tiêu |
|---|---|
| Bề mặt ngôn ngữ | Chốt các quyết định còn mở: `Future[T]` lười/`Task[T]` redesign (nếu chọn), trait `Iterator[T]`/`Iterable`/`.lazy()`/`for await`, named/default args cho std theo ADR, coherence/orphan/object-safety, `never` lan truyền, họ `checked/wrapping/saturating` (nếu chọn), `Decimal` (nếu chọn), luật `float` trong `Eq/Ord/Hash` |
| Thư viện/ABI | Đóng băng `API-STD`/`API-CODES`/`VBC1`/plugin ABI/`vis.lock`; plugin ABI v3 bytes streaming (nếu 0.15 chưa làm); keyed BLAKE3 SIMD/XOF; POSIX TZ footer đầy đủ; các bổ sung additive đã kiểm kê (`base64`/`url`/`rand`/`log`/...) |
| Công cụ/DX | REPL/LSP hoàn thiện (inlay hints, rename xuyên file, quickfix, `:type`/`:doc` đầy đủ), `vis bench --compare`, `vis fmt` wrap idempotent, `vis test` fixture/property nếu chốt, DAP debugger/coverage lcov theo phạm vi chốt |
| Tài liệu | SPEC/SPEC-lex/COMPATIBILITY/CHANGELOG/README/guide 5 ngữ đồng bộ bề mặt cuối; ma trận tương thích `0.x → 1.0.0`; upgrade guide `0.15→0.16` và `0.16→1.0.0`; API reference 5 ngữ/`vis doc --std` |
| Bằng chứng bền dài | Soak **24h** tuần tự (0 crash/hang; RSS/fd/task ổn định sau warmup), fuzz dài (parser 8h, lex 2h, VBC1 loader/verifier 2h, decoder JSON/TOML/TZif/compress/HTTP/quote-split 2h mỗi loại theo rủi ro), 3-OS native full + WASI trên đúng commit phát hành, dogfood 4 app |
| Phát hành | `v0.16.0` (chỉ tag `v0.16.0`, không `1.0.0`) sau cổng đầy đủ; `1.0.0` chỉ sau cổng riêng ở §5 và `VD` của chủ dự án |

## 2. Sóng công việc

### 0.16-0 — Kiểm kê & quyết định phạm vi (Freeze cuối)
- Kiểm kê toàn bộ API công khai (`API-STD`, `API-CODES`, builtin methods, `VBC1`, plugin ABI, `vis.lock`, CLI flags) và danh sách non-goal còn lại từ `0.13`/`0.14`/`0.15`.
- Lập phiếu quyết định cho các mục P2: `Future[T]` lười/`Task[T]`, `Iterator[T]`/`for await`, named/default args std, `Decimal`, coherence/orphan/object-safety, `float` trong `Eq/Ord/Hash`, ViShell job control, DAP/coverage, `@cfg`/attribute còn lại.
- Chốt ADR + `VD`; ghi rõ mục nào hoãn vĩnh viễn/non-goal `1.0.0`.

### 0.16-1 — Hoàn thiện ngôn ngữ/hệ kiểu theo phạm vi chốt
- Triển khai các mục ngôn ngữ đã chốt (theo thứ tự ưu tiên: cái nào chạm typechecker/VM/GC nhiều làm trước, mỗi lát có test + `vis-diff`).
- Chốt luật tương thích generic/HOF/closure/coherence; error message 5 ngữ cho chẩn đoán mới; giữ `Value` 32B và 0 `unsafe`.
- Cập nhật `API-STD`/reference 5 ngữ nếu có thêm/xoá hàm; mọi thay đổi phá vỡ ghi upgrade guide.

### 0.16-2 — Thư viện/ABI hoàn thiện
- Plugin ABI v3 bytes streaming (nếu chưa xong ở 0.15); rà soát fail-closed `fuel`/`memory_max`/`timeout_ms` trên cả 3 engine; test plugin ác ý.
- POSIX TZ footer đầy đủ (nếu chốt); BLAKE3 SIMD/XOF; additive stdlib đã kiểm kê; kiểm toán tương thích WASI.
- Giữ `API-CODES = 59` hoặc thêm mã mới qua quy trình 5 ngữ/catalog `MsgId`; không dep Cargo ngoài mới chưa ADR.

### 0.16-3 — DX, tài liệu và Freeze bề mặt
- REPL/LSP/`vis bench --compare`/`vis fmt`/`vis test` fixture theo phạm vi; docs 5 ngữ đầy đủ.
- **API/Language Freeze**: đánh dấu `API-STD`/`API-CODES`/`VBC1`/plugin ABI/`vis.lock` đóng băng cho `1.0.0`; thêm kiểm tra máy chống trôi (state-check/docs-check) cho các hằng bất biến.
- Viết ma trận tương thích và hướng dẫn nâng cấp `0.15→0.16` + dự thảo `0.16→1.0.0`.

### 0.16-4 — Bằng chứng bền dài & đa nền tảng
- Soak 24h tuần tự (không chạy song song build/test khác) ghi mẫu RSS/fd/task/lỗi; watchdog deadlock; nếu chưa đủ thời gian thì ghi rõ và **không** coi là đã chạy.
- Fuzz dài theo lịch: parser 8h, lex 2h, VBC1 loader/verifier 2h, JSON/TOML/TZif/compress/HTTP/quote-split 2h mỗi loại (hoặc ghi rõ phần chưa chạy).
- 3-OS native full (`ps`/`mps`/`psvn`), `vis-targets --wasm` Linux + Windows, clippy workspace `-D warnings`, `vis-diff 100k lech=0`; dogfood 4 app: SSR web 5 ngữ dưới tải, REST JSON + SQLite + graceful shutdown, CLI gzip/TOML/JSON + lint/test, plugin WASI bị cưỡng chế fuel/memory/timeout.
- Teardown test kiểm `live_tasks == 0`, `live_refs == 0` (sau GC nếu có), `open_handles == 0`.

### 0.16-5 — Phát hành `v0.16.0` (và cổng riêng `1.0.0`)
- `v0.16.0`: bump version, tài liệu 5 ngữ, Pre-Freeze, build 4 host + VSIX, ký Ed25519 14 asset, tag annotated `v0.16.0` + push thường, GitHub Release `Latest`, E2E live, deploy web + live check.
- `1.0.0`: chỉ sau khi §5 đạt và có `VD` riêng của chủ dự án; nếu chưa đạt thì giữ `0.x` và ghi rõ lý do; **không retag** bất kỳ tag đã phát hành nào.

## 3. Quyết định còn mở (đề xuất, chưa chốt)

| Chủ đề | Lựa chọn đề xuất | Điều kiện/ghi chú |
|---|---|---|
| `Future[T]`/`Task[T]` | Giữ `Task[T]` eager hiện tại + `scope:` + `select`; thêm `Future[T]` lười chỉ khi có ADR chứng minh không phá `Task`/worker/WASI | Cần ADR + đo chi phí; nếu hoãn thì ghi non-goal `1.0.0` rõ |
| `Iterator[T]`/`for await` | Thêm trait `Iterator`/`Iterable` + `.lazy()`/`for await` dựa trên `stream[T]` nếu không phá API cũ; nếu làm thì giữ `stream[T]` là một implementor | Cần ADR về coherence/object-safety + hợp đồng lỗi stream |
| Named/default args std | Additive theo ADR cho hàm mới trước, mở rộng dần; không đổi vị trí đối số hiện có | Không ép toàn bộ 565+ hàm trong một đợt nếu rủi ro cao |
| `Decimal` | Chỉ thêm nếu có nhu cầu thực tế và thiết kế không phình `Value` 32B/không dep mới trái ADR | Có thể để non-goal `1.0.0` với ghi chú |
| Coherence/orphan/object-safety | Chốt luật tĩnh + chẩn đoán 5 ngữ; công khai trong SPEC | Cần ADR ngôn ngữ trước khi freeze |
| `float` trong `Eq/Ord/Hash` | Giữ chối như hiện tại (đã có `VS0403`), ghi rõ trong SPEC/COMPATIBILITY | Nhất quán với `derives` hiện có |
| ViShell job control / DAP / coverage | Đưa khỏi phạm vi `1.0.0` nếu không đủ thời gian; ghi non-goal | Không tuyên bố có tính năng |

## 4. Rủi ro & biện pháp

- **Phình phạm vi trước freeze**: mỗi hạng mục P2 phải có ADR ước lượng chi phí/lợi ích; mục nào trượt thì cắt sang sau `1.0.0`, không lén đưa vào.
- **Wasm vượt trần 2 MiB**: theo dõi gzip-9 mỗi merge; cổng cảnh báo 1,80 MiB/fail 1,90 MiB; ưu tiên tách catalog/feature-gate.
- **Hồi quy hiệu năng**: benchmark baseline 0.14/0.15; fail nếu lõi tụt >10%, cảnh báo >5%.
- **Bằng chứng dài chưa đủ**: ghi trung thực thời lượng đã chạy; không tuyên bố soak 24h/fuzz 8h nếu chưa chạy; không tag `1.0.0` khi thiếu cổng.
- **Breaking ngoài ý muốn**: mọi thay đổi signature/ngữ nghĩa phải qua ADR + upgrade guide + ghi `CHANGELOG`/`COMPATIBILITY`; giữ khả năng phát hiện qua `vis-state-check`/`API-STD`/reference 5 ngữ.

## 5. Cổng xét `1.0.0` (đề xuất)

1. `API-STD`/`API-CODES`/`VBC1`/plugin ABI/`vis.lock` đã đóng băng và đồng bộ docs 5 ngữ/reference 5 ngữ.
2. Tất cả mục P0/P1 đã chốt của `0.15`/`0.16` hoàn tất hoặc có non-goal ghi rõ bằng `VD`; không còn breaking đã biết chưa ADR.
3. Soak 24h + fuzz dài (parser 8h, lex 2h, các decoder theo rủi ro) + 3-OS/WASI trên đúng commit phát hành, log ngoài repo và có hash ghim.
4. Không còn lỗi nghiêm trọng đã biết (crash, rò bộ nhớ/fd, race, fail-closed cap/plugin, sai lệch parity interp↔VM↔WASI).
5. Chủ dự án/Agent 0 chốt `VD` phát hành `1.0.0`; tag annotated `v1.0.0`, GitHub Release `Latest` 14 asset ký Ed25519, E2E live, deploy web + live check; không retag `v0.1.0..v0.16.0`.

## 6. Ngoài phạm vi/ghi chú

- `v0.16.0`/`1.0.0` là **đề xuất lộ trình**; chưa có `VD` chấp thuận triển khai. Trước mắt `v0.15.0` mới là bản thảo kế hoạch đang chờ chốt (`KE-HOACH-0.15.0.md`).
- Mọi phát hành vẫn theo quy trình hiện hành: tách `[ST-###]`/`[ST-00]`, log ngoài repo, báo cáo `R###`, journal, kiểm tra `docs`/`state`/`report`/`decisions-index`/`web-sync`, cập nhật 5 ngữ.
