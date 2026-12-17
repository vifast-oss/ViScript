<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-016 — Bổ sung `proc.pid()` và `proc.exit(code)` trong `std/proc`

## Tóm tắt

Văn bản này ghi nhận quyết định bổ sung hai hàm thủ tục `proc.pid()` và `proc.exit(code)` vào mô-đun `std/proc` của ViScript. Quyết định được chấp thuận theo phương án PA-A (cơ chế `Host::exit_now` mặc định), nhằm đáp ứng nhu cầu quan sát định danh tiến trình và kết thúc chương trình với mã thoát xác định trong bối cảnh CLI. Phạm vi thay đổi là **bổ sung tương thích ngược (additive)**: `API-STD` tăng từ `401` lên `403` mục (bổ sung `pid` và `exit`), số mô-đun giữ nguyên ở mức **27**; không phát sinh thay đổi đối với `VBC1`, `Value`, `API-CODES`; không bổ sung phụ thuộc; không sử dụng `unsafe`.

## Bối cảnh

Trước quyết định này, các chương trình CLI viết bằng ViScript thiếu hai năng lực cơ bản: (a) ghi nhận PID của tiến trình hiện hành vào nhật ký hoặc cơ chế kiểm tra sức khỏe; (b) chủ động kết thúc tiến trình với một mã thoát cụ thể khi phát hiện điều kiện nghiệp vụ. Cơ chế thoát hiện hữu chỉ cho phép kết thúc với mã 0/1 thông qua việc `main` trả về `Result`, hoặc kết thúc bằng trap 101. Tài liệu `docs/xu-ly-cli-va-moi-truong.md` §6 khi đó ghi nhận rõ trạng thái "Không có `proc.exit`". Nhu cầu bổ sung hai hàm `proc.pid` và `proc.exit` đã được nêu đích danh trong bối cảnh `VD-764` (Pha B).

## Quyết định

Quyết định được thông qua là chấp nhận **PA-A**: triển khai `proc.exit` thông qua phương thức mặc định `Host::exit_now` trên trait `Host`, đồng thời bổ sung `proc.pid`. Hợp đồng chuẩn tắc của hai hàm được xác định như sau:

| `StdId` | Tên và chữ ký | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `ProcPid` | `proc.pid() -> int` | Trả về PID của tiến trình hiện tại (`std::process::id() as i64`). Trên nền tảng không có khái niệm PID (ví dụ WASI), hàm trả về **0**; tài liệu phải ghi rõ quy ước "0 = không xác định". |
| `ProcExit` | `proc.exit(int) -> never` | Hàm **không bao giờ trả về**: xả bộ đệm `stdout` của chương trình cùng `stderr`, sau đó kết thúc tiến trình với mã `code`. Nếu `code` nằm ngoài miền `0..=255`, hệ thống phải phát sinh trap `VS0501` **trước khi** thoát (coi đây là lỗi lập trình, không được thoát im lặng). |

Về cơ chế thực thi của PA-A, một phương thức mặc định được bổ sung vào trait `Host` (`crates/vis-runtime/src/builtin/host.rs`) với ngữ nghĩa tương đương:

```text
fn exit_now(&mut self, code: i32) -> ! {
    let s = std::mem::take(self.out());   // bộ đệm stdout của chương trình
    print!("{s}");
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    std::process::exit(code)
}
```

Đường đi dispatch của `proc.exit` chỉ thực hiện kiểm tra miền `0..=255`, sau đó ủy quyền cho `host.exit_now(code as i32)`. Cách tiếp cận này không làm thay đổi `Abort` (295 điểm khớp/57 tệp), không làm thay đổi interp/VM; host dùng trong kiểm thử có thể override `exit_now` (ghi nhận rồi panic với nhãn riêng) mà không chấm dứt tiến trình harness.

Hành vi theo ngữ cảnh vận hành được xác định như sau: `vis test` chạy mỗi ca trong tiến trình con (`crates/vis-cli/src/vistest/tien_trinh.rs`), do đó `proc.exit` chỉ kết thúc ca kiểm thử tương ứng; `vis test` coi exit khác 0 là **FAIL** (phù hợp kỳ vọng). Trong REPL, lệnh `proc.exit(0)` sẽ thoát REPL — hành vi này được xem là hợp lý và phải được ghi nhận trong tài liệu.

## Lý do và phương án thay thế

### Lý do lựa chọn

PA-A được chọn vì đạt được mục tiêu chức năng của `VD-764` với chi phí thay đổi thấp (ước lượng 1 ngày), rủi ro kỹ thuật hạn chế và không xâm phạm các tầng interp/VM/worker. Việc tách cơ chế thoát vào `Host::exit_now` cho phép các host nhúng kiểm soát hành vi kết thúc mà không phải sửa đổi luồng `Abort` hiện hữu.

Về kiểu trả về, `proc.exit` được thiết kế trả về `()` (thay vì `Result`) vì hàm không bao giờ trả về; kiểu `()` cho phép sử dụng tại mọi vị trí tương tự `panic`. Trường hợp mã thoát nằm ngoài miền hợp lệ được xử lý như trap (cùng bản chất với `assert` sai), tức là lỗi lập trình, không phải giá trị lỗi dữ liệu (`Err`).

### Các phương án thay thế đã xem xét

**PA-B — `Abort::Exit(i32)` kết hợp lan truyền mã thoát qua luồng thực thi.** Phương án này bổ sung biến thể `Abort::Exit(i32)`, lan truyền qua 295 điểm khớp `Abort::` (57 tệp), để `vis run` ánh xạ thành `ExitCode` và `vis test` ánh xạ thành FAIL. Đây là phương án đúng đắn hơn về mặt ngữ nghĩa nhúng, nhưng ước lượng chi phí 2–4 ngày và đòi hỏi chạm vào interp/VM/worker.

**PA-C — chỉ bổ sung `proc.pid()`.** Phương án này hoãn `proc.exit`; `API-STD` chỉ tăng từ `401` lên `402`. Chi phí thấp nhất nhưng không đáp ứng đủ yêu cầu đã nêu trong `VD-764`.

**Kết luận lựa chọn:** chọn **PA-A** cho giai đoạn hiện tại (đủ cho nhu cầu CLI, rủi ro thấp). Ghi nhận nợ kỹ thuật chuyển sang PA-B nếu về sau phát sinh nhu cầu nhúng/LSP thực thi mã người dùng với yêu cầu kiểm soát vòng đời tiến trình chặt chẽ hơn.

## Hệ quả

### Ảnh hưởng đến bề mặt API và quy trình đóng băng

- `agent/API-STD.txt`: bổ sung 2 dòng mới (`proc.pid`, `proc.exit`), nâng tổng số mục từ `401` lên `403`; số mô-đun giữ nguyên ở mức 27.
- `stdid_tests.rs` và `stdlib_ty.rs` cần cập nhật số lượng tương ứng; `API-CODES` không thay đổi.
- Việc sinh lại `API-STD.txt` (cờ `VIS_FREEZE_REGEN`) vẫn thuộc thẩm quyền Agent 0 theo `VD-129`.

### Yêu cầu kiểm chứng (kế hoạch kiểm thử)

1. **Tương đương interp ≡ VM**: `print(proc.pid())` cho cùng giá trị trên hai engine; PID > 0 trên Unix.
2. **Mã thoát**: chương trình `print("truoc"); proc.exit(7); print("sau")` khi chạy bằng `vis run` phải cho exit **7**, stdout đúng `"truoc\n"` (đã được xả), **không** in "sau", **không** in trap giả.
3. **Miền mã hợp lệ**: `proc.exit(-1)` hoặc `proc.exit(256)` phải phát sinh trap `VS0501`, exit **101**, và không được thoát im lặng.
4. **Tích hợp với `vis test`**: ca `.vis` gọi `proc.exit(0)` được phân loại PASS; `proc.exit(3)` được phân loại FAIL (kỳ vọng rõ ràng).
5. **WASI smoke**: `proc.pid()` trả về 0; tài liệu phải ghi rõ quy ước này.
6. **Tài liệu**: cập nhật `docs/xu-ly-cli-va-moi-truong.md` §6 (gỡ câu "Không có proc.exit"), cập nhật bảng trong `docs/thu-vien-chuan.md`, và bổ sung cảnh báo về hành vi trong REPL/ngữ cảnh nhúng.

### Rủi ro và biện pháp giảm thiểu

| Rủi ro | Biện pháp giảm thiểu |
|---|---|
| Gọi `proc.exit` trong worker (`--workers > 1`) có thể chấm dứt toàn bộ tiến trình | Ghi rõ trong tài liệu: exit là ý định tác động lên toàn tiến trình; worker chạy cùng process. |
| Mất dữ liệu trong bộ đệm stdout của host | `exit_now` thực hiện `std::mem::take(host.out())` trước khi exit. |
| Tiến trình chủ bị chấm dứt khi mã nhúng (LSP/thư viện) gọi `proc.exit` | Host nhúng override `exit_now`; bổ sung cảnh báo tài liệu; ghi nhận nợ chuyển PA-B. |
| Mã thoát bị hệ điều hành cắt (Unix 8 bit) | Chặn miền `0..=255` ở tầng ngôn ngữ; phát trap nếu nằm ngoài miền. |

### Công việc triển khai tiếp theo (theo bản ghi gốc)

1. `[ST-724a]` Bổ sung `Host::exit_now` + registry + dispatch `proc.rs` + `stdid_tests` + 4 ca kiểm thử (parity, exit 7, miền mã, vis test).
2. `[ST-724b]` Cập nhật tài liệu + ví dụ `web/server/static/content/examples/proc-exit.vis` (nếu chọn) + `doc-examples`.
3. `[ST-00]` Agent 0 sinh lại API-STD, cập nhật QUEUE/R151, chạy gate + `vis-diff lech=0`.

## Trạng thái

**`ACCEPTED`** — Agent 0 đã duyệt **PA-A** qua **`VD-765`** (2026-12-13); quyết định đã được triển khai; `API-STD` đã được sinh lại kèm `VD-765`.

## Tham chiếu

- `VD-764` (Pha B) — nguồn nêu nhu cầu `proc.pid`/`proc.exit`.
- `VD-765` (2026-12-13) — mốc Agent 0 duyệt PA-A và mốc triển khai.
- `VD-129` — quy định thẩm quyền sinh lại `API-STD.txt` (`VIS_FREEZE_REGEN` chỉ Agent 0).
- `docs/xu-ly-cli-va-moi-truong.md` §6 — tài liệu ghi nhận trạng thái trước quyết định và là vị trí cần cập nhật.
- `docs/thu-vien-chuan.md` — bảng tham chiếu thư viện chuẩn cần cập nhật.
- `agent/API-STD.txt` — bề mặt API chuẩn bị đóng băng chịu ảnh hưởng.
- `crates/vis-runtime/src/builtin/host.rs` — vị trí bổ sung `Host::exit_now`.
- `crates/vis-cli/src/vistest/tien_trinh.rs` — cơ chế chạy ca `vis test` trong tiến trình con (liên quan ngữ nghĩa `proc.exit`).
- `ST-724a`, `ST-724b`, `ST-00` — các hạng mục triển khai được ghi nhận trong bản ghi gốc.
