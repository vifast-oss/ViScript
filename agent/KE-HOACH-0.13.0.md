<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# KẾ HOẠCH `v0.13.0` — chuyên đề `ref[T]`/`weak[T]` sau ADR (dòng `0.x`, chưa vội `1.0.0`)

> **Trạng thái**: kế hoạch Agent 0 + Agent 2 chốt ngày 2026-12-19 ngay sau khi `v0.12.0` phát hành (`VD-1000`/`VD-1005`/`VD-1001`). `v0.12.0` đã phát hành 2026-12-19 (tag `v0.12.0`, Release Latest 14 asset, web `build-20261219110823`); `v0.13.0` chưa bump, chưa tạo tag, chưa phát hành.
> **Mục tiêu**: giải quyết khoảng trống ngôn ngữ lớn nhất còn lại của dòng `0.x` — tham chiếu chia sẻ `ref[T]` và tham chiếu yếu `weak[T]` — theo **ADR trước, triển khai sau**; giữ tuyệt đối các bất biến công khai và quy trình phát hành hiện hành.
> **Đích**: `v0.13.0` kế tiếp `v0.12.0`, không nhảy `1.0.0`; chỉ xét `1.0.0` sau ít nhất một chu kỳ dùng thử thực tế và khi các quyết định mở được chốt.

## 1. Bối cảnh & nguyên tắc

- `v0.12.0` đã phát hành theo `VD-1000`/`VD-1005` với `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `vis.lock` v4, `Value` 32B, 0 `unsafe`, 0 dependency Cargo ngoài mới, không `vis migrate`.
- Hiện trạng `ref`/`weak` (từ `VD-950`): parser nhận cú pháp; `ref(expr)` được chấp nhận và **hạ như chính expr** (identity); `ref[T]`/`weak[T]` báo `VS0303` "chưa hỗ trợ"; chưa có tham chiếu/ô nhớ thật.
- **Không** đưa `datetime`/`instant` vào `0.x` (giữ `std/time` epoch `int` ms UTC); **không** thêm `Future`/`Iterator` tổng quát hay cú pháp `select {}` nếu chưa có nhu cầu/VD riêng; **không** làm `ST-1288` (tách lịch sử/tooling) trong `0.13.0` nếu chưa có quyết định riêng.
- Mọi lát phải giữ: 0 `unsafe`, 0 dependency Cargo mới, `size_of::<Value>() == 32` (hoặc ADR chốt thay đổi có bằng chứng đo), `R1 ≤ 1500` dòng/tệp và 0 tệp `src/` > 1.000 dòng, `R8 ≤ 40`, `vis-diff 100k lech=0`, parity interp/VM/WASM, LSP/REPL/fmt/docs đồng bộ 5 ngữ.
- Quy trình: Agent 0 + Agent 2; mỗi lát tách commit `[ST-###]`/`[ST-00]`, tiếng Việt có dấu; nhánh `plan/<việc>`, merge `--ff-only`, xoá nhánh; không retag `v0.1.0..v0.12.0`.

## 2. Phân tích kỹ thuật & các lựa chọn cần ADR

### 2.1. Ràng buộc mô hình bộ nhớ hiện tại

- Giá trị dùng RC + copy-on-write; không GC truy vết; chu trình chỉ có thể qua `ref`/`weak` (thiết kế §7.2–7.3); `Value` đóng gói 32 byte (`Rc` cho heap object, không `unsafe`).
- `Value` phải giữ `Send`/worker an toàn, chạy được trên interp/VM/WASM (`vis-host-wasm`), và không phá VBC1 `VERSION = 2` (nếu cần opcode mới phải ADR + tăng VERSION có kiểm soát, hoặc dùng builtin/StdId).
- Có sẵn `Rc`/`Weak` của Rust nhưng **không được để lộ** ra API công khai; mọi thao tác phải qua runtime ViScript, có kiểm tra kiểu tĩnh và chẩn đoán 5 ngữ.

### 2.2. Hướng thiết kế đề xuất cho ADR (chưa chốt — Agent 0 quyết)

| Phương án | Ý tưởng | Ưu | Nhược / rủi ro |
|---|---|---|---|
| **A. `RefCell`-style runtime cell trong heap object** (khuyến nghị nghiên cứu) | Một ô nhớ heap (`RefCell` có kiểm tra borrow động) chứa `Value`; `ref[T]` là handle tới ô, `weak[T]` là handle yếu; `Value` thêm variant giữ cùng kích thước 32B (hoặc bảng phụ nếu không nhét vừa). | Mô hình quen thuộc, dễ giải thích; `Rc::downgrade` sẵn có; hỗ trợ chu trình có chủ đích + `weak` phá vòng. | Cần kiểm soát borrow động (trap/Result rõ ràng); ảnh hưởng `Value` layout/ABI nội bộ, `show`/`eq`/`clone`/`Send`, VBC1 opcode/serialize, WASM. |
| **B. Tham chiếu có kiểm soát tĩnh (borrow-like)** | Tyck theo dõi vòng đời/alias tĩnh, không cần ô động. | Không phát sinh borrow đụng runtime; an toàn hơn về mặt lý thuyết. | Rất tốn công trong hệ kiểu hiện có, khó tương thích closure/async/worker, rủi ro trì hoãn vô hạn. |
| **C. Giữ identity như 0.12 và chỉ thêm cú pháp** | Tiếp tục `ref(x)` identity, `ref[T]` vẫn lỗi rõ. | 0 rủi ro. | Không giải quyết nhu cầu thật; không đáng mở `0.13.0` nếu chủ dự án không cần. |

**Khuyến nghị**: `0.13-0` viết ADR so sánh A/B/C, chốt phương án A kèm đặc tả ngữ nghĩa (tạo `ref(x)`, đọc/ghi qua `ref.get()`/`set()` hoặc tự động deref — phải chọn tối thiểu và rõ ràng; `weak` nâng cấp `Option[ref[T]]`; quy tắc chu trình; lỗi borrow; hành vi khi `weak` hết sống; tương tác `Send`/worker/WASM; `show`/pattern/`match`). Không viết mã sản phẩm trước khi ADR được chốt.

## 3. Các sóng `0.13.0`

### Sóng `0.13-0` — ADR & đặc tả (P0, chặn mọi mã `ref`/`weak`)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-0a` | Viết `docs/adr/ADR-034-ref-weak-va-o-nho.md`: so sánh A/B/C, chốt mô hình ô nhớ, kích thước `Value`, VBC1/ABI, vòng đời/chu trình, `Send`/worker/WASM, lỗi/Result vs trap, cú pháp/desugaring, tương thích ngược `ref(x)` identity. | ADR được Agent 0 `ACCEPTED`; có bảng rủi ro + kế hoạch rollback; không đổi code sản phẩm. |
| `0.13-0b` | Cập nhật `SPEC` (§ kiểu/chính sách bộ nhớ/§12 bỏ `ref/weak` khỏi chưa hỗ trợ), `COMPATIBILITY`, `docs/vi/han-che-ngon-ngu.md`, tài liệu 5 ngữ; thêm VD quyết định. | Tài liệu 5 ngữ khớp ADR; `vis-docs-check`/`state-check`/`web-sync-check` PASS; chưa bump `0.13.0`. |

### Sóng `0.13-1` — Lõi runtime & kiểu cho `ref[T]`/`weak[T]`

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-1a` | `Value`/heap object ô nhớ + `Ty::Ref`/`Ty::Weak` + lower/tyck (`ref(x)`, `ref[T]`, `weak(x)`/`weak[T]`, lỗi `VS0303` thay bằng chẩn đoán thật); giữ `size_of::<Value>() == 32` hoặc ADR chốt kèm đo. | Test unit + red-before; `vis check` chấp nhận/đối chiếu đúng ADR; `API-STD` không đổi; clippy workspace sạch. |
| `0.13-1b` | Thao tác đọc/ghi/nâng cấp yếu (`get`/`set`/`upgrade`/method sugar nếu ADR chốt), `Show`/`eq`/`clone`/pattern/match an toàn; semantics borrow động (lỗi rõ ràng); parity interp/VM. | `lang_it`/`sem` mới PASS interp+VM; `vis-diff 100k lech=0`; không trap ngầm. |
| `0.13-1c` | `Send`/worker/`spawn`/`scope`/`chan` + WASM host: chốt hành vi được phép (ADR) và test; cập nhật `vis-host-wasm` nếu cần. | Test worker/WASM PASS; WASI sem/suite/conformance không hồi quy; ghi rõ giới hạn. |

### Sóng `0.13-2` — Công cụ, LSP, REPL, chẩn đoán & hiệu năng

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-2a` | LSP: hover/completion/signatureHelp/inlayHint/typeDefinition cho `ref[T]`/`weak[T]`; chẩn đoán borrow/ownership 5 ngữ qua `MsgId`; semantic token. | Test LSP mới PASS; `docs/vi/lsp-jsonrpc.md` cập nhật; không phá các nhóm LSP cũ. |
| `0.13-2b` | REPL `:doc`/`:type`, `vis fmt`, `vis doc --std`, `vis explain --search` cho cú pháp mới; `vis doc` không đổi `API-STD` nếu không thêm hàm std. | Test CLI/REPL/fmt PASS; docs 5 ngữ đồng bộ. |
| `0.13-2c` | Đo hiệu năng `ref`/`weak` trên benchmark vi mô + kiểm rò rỉ/chu trình (weak phá vòng), cập nhật `docs/BENCHMARKS.md` trung thực; tối ưu nếu có lát an toàn. | Bằng chứng đo trước/sau; 0 rò rỉ trong test dài; không hồi quy >2% ngoài nhiễu. |

### Sóng `0.13-3` — Phát hành `v0.13.0` (mở khi `0.13-2` xong)

- Pre-Freeze đầy đủ như `0.12.0`: `./vis-dev gate --fast`, `vis-diff 100k lech=0`, clippy workspace `-D warnings`, `vis-targets`/`--wasm`, 3-OS native full (`ps`/`mps`/`psvn`), web-build/docs/state/report/web-sync, soak 10 vòng, fuzz parser/lex ngắn, browser QA web; bump `0.12.0 → 0.13.0` (workspace/wasm/VS Code/web), nhãn `PHIEN_BAN` mới + ghim khoá cache, `docs/vi/nang-cap-0.12-len-0.13.md`, CHANGELOG/COMPATIBILITY/SPEC/README/web 5 ngữ, VSIX, 14 asset ký Ed25519, GitHub Release `Latest`, deploy web.
- Không retag `v0.1.0..v0.12.0`; nếu ADR không đạt hoặc rủi ro vượt khung, dừng ở `0.12.x` và ghi rõ lý do thay vì phát hành nửa vời.

## 4. Không làm trong `0.13.0`

- Không `datetime`/`instant` (giữ `std/time` epoch `int` ms UTC), không `Future`/`Iterator` tổng quát/`select {}` khi chưa có nhu cầu/VD riêng.
- Không `ST-1288` (tách lịch sử/tooling) nếu chưa có quyết định riêng; không `1.0.0`; không phá API `std.*` đã đóng băng nếu chưa có VD/ADR; không thêm dependency Cargo ngoài mới, 0 `unsafe`.
- Không tuyên bố đã chạy soak 24h/fuzz 8h nếu chưa thực sự chạy.

## 5. Rủi ro & điểm cần Agent 0 quyết trước khi code

1. **Q1 — Mô hình**: chọn A (ô nhớ + borrow động), B (kiểm soát tĩnh) hay C (giữ identity 0.12)? Ảnh hưởng toàn bộ chi phí `0.13.0`.
2. **Q2 — Cú pháp/API**: `ref(x)`/`ref[T]`/`weak[T]` + method `get`/`set`/`upgrade` hay toán tử tự động; lỗi borrow trả `Result` hay trap? Có thêm `std.*` không (mặc định **không** để giữ `461/29`).
3. **Q3 — Bố cục `Value`**: giữ 32B bằng cách nhét handle vào variant hiện có hay mở rộng `Value` (nếu mở rộng phải ADR + đo + cập nhật mọi test kích thước/VBC1/WASM).
4. **Q4 — Chu trình & `weak`**: cho phép chu trình qua `ref` + phá bằng `weak` (đúng thiết kế) hay cấm chu trình; hành vi `weak` khi đối tượng chết; tương tác `Send`/worker/WASM.
5. **Q5 — Phạm vi phát hành**: nếu Q1–Q4 chốt A, có mở `0.13-3` phát hành `v0.13.0` hay chỉ land thử nghiệm sau cờ? Khuyến nghị: chỉ mở `0.13-3` khi toàn bộ test/rủi ro bộ nhớ đã xanh và ADR được `ACCEPTED`.

## 6. Điểm dừng / điều kiện mở `1.0.0`

- Hoàn tất `0.13.0` (hoặc quyết định dừng có ghi VD) + ít nhất một chu kỳ dùng thử thực tế; các quyết định còn mở (`datetime`/`instant`, `Future`/`Iterator`, `ST-1288`) phải được chốt bằng VD riêng.
- Chỉ khi đó mới bàn `1.0.0`; soak 24h/fuzz 8h dài và Pre-Freeze đầy đủ vẫn là điều kiện của mốc `1.0.0`, không tuyên bố sớm.
