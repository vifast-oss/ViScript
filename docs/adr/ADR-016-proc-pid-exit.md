<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-016 — `proc.pid()` và `proc.exit(code)` trong `std.proc`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — Agent 0 duyệt **PA-A** qua **`VD-765`** (2026-12-13); đã triển khai, `API-STD` sinh lại kèm `VD-765` |
| **Căn cứ** | `VD-764` §Pha B (nêu đích danh `proc.pid/exit`); hiện `docs/xu-ly-cli-va-moi-truong.md` §6 ghi "Không có `proc.exit`" |
| **Phạm vi** | **Additive**: `API-STD` `401 → 403` (pid + exit), module giữ **27**; **0** đổi `VBC1`/`Value`/`API-CODES`; **0** dep; **0** `unsafe` |

---

## 1. Vấn đề

Chương trình CLI cần: (a) in PID vào log/healthcheck; (b) thoát với mã cụ thể khi phát hiện điều kiện
nghiệp vụ (hiện chỉ thoát 0/1 bằng `main` trả `Result`, hoặc trap 101). `VD-764` đã nêu tên 2 hàm.

## 2. Hợp đồng đề xuất

| `StdId` | Tên & chữ ký | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `ProcPid` | `proc.pid() -> int` | PID tiến trình hiện tại (`std::process::id() as i64`). Nền không có khái niệm PID (WASI) trả **0**; tài liệu ghi rõ "0 = không xác định". |
| `ProcExit` | `proc.exit(int) -> never` | **Không bao giờ trả về**: xả bộ đệm `stdout` của chương trình + `stderr`, rồi kết thúc tiến trình với mã `code`. `code` ngoài `0..=255` ⇒ trap `VS0501` **trước khi** thoát (lỗi lập trình, không thoát câm). |

**Vì sao `()`, không `Result`**: hàm không trả về; kiểu `()` cho phép dùng ở mọi vị trí như `panic`.
Lỗi miền `code` là trap, cùng loại với `assert` sai — không phải `Err` dữ liệu.

## 3. Cách thoát: 3 phương án

### PA-A (khuyến nghị) — `Host::exit_now` mặc định

Thêm **một** phương thức mặc định vào trait `Host` (`crates/vis-runtime/src/builtin/host.rs`):

```text
fn exit_now(&mut self, code: i32) -> ! {
    let s = std::mem::take(self.out());   // bộ đệm stdout của chương trình
    print!("{s}");
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    std::process::exit(code)
}
```

- Dispatch `proc.exit` chỉ việc: kiểm `0..=255` rồi `host.exit_now(code as i32)`.
- **0 đụng** `Abort` (295 điểm match/57 tệp); **0 đổi** interp/VM; host test có thể override
  `exit_now` (ghi nhận rồi panic nhãn riêng) mà không kill harness.
- `vis test` chạy mỗi ca trong **tiến trình con** (`crates/vis-cli/src/vistest/tien_trinh.rs`),
  nên `proc.exit` chỉ kết thúc ca đó; `vis test` coi exit ≠ 0 là **FAIL** (đúng kỳ vọng).
- REPL: gõ `proc.exit(0)` thoát REPL — hành vi hợp lý, ghi tài liệu.

**Rủi ro PA-A**: chương trình bị nhúng (LSP/thư viện) gọi `proc.exit` sẽ chết cả tiến trình chủ.
Giảm thiểu: tài liệu cảnh báo + host nhúng override `exit_now`; LSP không chạy mã người dùng.

### PA-B — `Abort::Exit(i32)` + luồng mã thoát

Thêm biến thể `Abort::Exit(i32)`, lan qua 295 điểm `Abort::` (57 tệp), `vis run` map ra `ExitCode`,
`vis test` map thành FAIL. **Đúng nhất cho nhúng** nhưng ước lượng **2–4 ngày** và chạm interp/VM/worker.

### PA-C — chỉ `proc.pid`

Hoãn `proc.exit`; `API-STD` `401 → 402`. Rẻ nhất nhưng không đáp ứng đủ `VD-764`.

**Đề xuất**: **PA-A** cho `v0.5.0` (1 ngày, rủi ro thấp, đủ dùng CLI); ghi nợ PA-B nếu sau này có
nhu cầu nhúng/LSP chạy mã.

## 4. Ảnh hưởng API freeze

- `agent/API-STD.txt`: 2 dòng mới (`proc.pid`, `proc.exit`), `401 → 403`; module 27.
- `stdid_tests.rs`/`stdlib_ty.rs` cập nhật số lượng; `API-CODES` **không đổi**.
- Việc sinh lại `API-STD.txt` (VIS_FREEZE_REGEN) vẫn **chỉ Agent 0** theo `VD-129`.

## 5. Kế hoạch test (đỏ-trước)

1. **Parity interp ≡ VM**: `print(proc.pid())` in cùng giá trị ở hai engine; PID > 0 trên Unix.
2. **Exit code**: chương trình `print("truoc"); proc.exit(7); print("sau")` chạy `vis run`:
   exit **7**, stdout đúng `"truoc\n"` (đã xả), **không** in "sau", **không** in trap giả.
3. **Miền mã**: `proc.exit(-1)`/`proc.exit(256)` ⇒ trap `VS0501`, exit **101**, không thoát câm.
4. **`vis test`**: ca `.vis` gọi `proc.exit(0)` ⇒ PASS; `proc.exit(3)` ⇒ FAIL (kỳ vọng rõ).
5. **WASI smoke**: `proc.pid()` trả 0; tài liệu ghi rõ.
6. **Docs**: cập nhật `docs/xu-ly-cli-va-moi-truong.md` §6 (bỏ câu "Không có proc.exit"), bảng
   `docs/thu-vien-chuan.md`, cảnh báo REPL/nhúng.

## 6. Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| `proc.exit` trong worker `--workers > 1` giết cả tiến trình | tài liệu: exit là ý định toàn tiến trình; worker chạy cùng process |
| Bộ đệm stdout của host bị mất | `exit_now` lấy `std::mem::take(host.out())` trước khi exit |
| LSP/nhúng chết theo | host override `exit_now`; cảnh báo tài liệu; nợ PA-B |
| Mã thoát bị OS cắt (Unix 8 bit) | chặn `0..=255` ở tầng ngôn ngữ, trap nếu ngoài miền |

## 7. Việc Agent 2 làm ngay sau khi A0 duyệt

1. `[ST-724a]` `Host::exit_now` + registry + dispatch `proc.rs` + `stdid_tests` + 4 ca (parity, exit 7, miền mã, vis test).
2. `[ST-724b]` docs + ví dụ `web/server/static/content/examples/proc-exit.vis` (nếu chọn) + `doc-examples`.
3. `[ST-00]` API-STD regen (A0), QUEUE/R151, gate + `vis-diff lech=0`.
