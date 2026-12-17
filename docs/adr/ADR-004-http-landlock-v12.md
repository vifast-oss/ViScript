<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-004 — Bổ sung xử lý `Content-Encoding: gzip`/keep-alive bất đồng bộ cho HTTP và nâng cấp Landlock lên `ABI::V5` (`IOCTL_DEV`) trong nhịp `v1.2.0` (`#83`, `#127`)

## Tóm tắt

Tài liệu này ghi nhận quyết định kiến trúc cho nhịp phát hành `v1.2.0`, nhằm hoàn thiện hai hạng mục còn thiếu đã được xác định trong mã nguồn: (1) hỗ trợ giải nén `Content-Encoding: gzip` có giới hạn an toàn và cơ chế keep-alive cho đường HTTP/1.1 bất đồng bộ (`#83`); (2) nâng mức Landlock từ `ABI::V3` cố định lên cơ chế đàm phán mềm tới `ABI::V5` (`IOCTL_DEV`) trên Linux (`#127`). Quyết định được phê duyệt với điều kiện chỉ triển khai mã sau khi nhãn `v1.1.0` đã được cắt, và toàn bộ thay đổi phải tuân thủ nguyên tắc bổ sung tương thích (`Additive-Only`) trong chuỗi SemVer `1.x`.

| Trường | Giá trị |
|---|---|
| **Mã quyết định** | ADR-004 |
| **Trạng thái** | **`ACCEPTED` (`VD-452`, Agent 0, 2026-12-01)** |
| **Điều kiện hiệu lực** | Có hiệu lực triển khai cho **Track `v1.2.0` (Sóng 84+)**; **chỉ mở mã sau khi tag `v1.1.0` được cắt**. |
| **Căn cứ quyết định** | `VD-452`, `VD-451`, `VD-449`, [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1/§3, [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §2–§3 |
| **Phạm vi tương thích** | **100% `1.x` Additive-Only** — 0 `unsafe`, 0 thay đổi 167 `API-STD`, 0 thay đổi 56 `API-CODES`, 0 thay đổi VBC1/`LOCK_PHIEN_BAN`, 0 bổ sung cú pháp `cap[Net]` mới. |

## Bối cảnh

### 1. Hiện trạng mã nguồn đã đối chiếu

Quyết định này dựa trên đối chiếu trực tiếp với hiện trạng mã nguồn tại thời điểm lập ADR. Bảng dưới đây tóm lược các năng lực đã có và các thiếu hụt thực tế cần xử lý.

| Hạng mục | Hiện trạng thực tế trong mã | Dẫn chứng `tệp:dòng` |
|---|---|---|
| **TLS client (`rustls`)** | **Đã có**: `rustls` + `webpki-roots` + `ring` provider; kiểm tra `cap[Net]` trước khi nối. | `crates/vis-host-native/src/net/tls.rs:2-164`, `crates/vis-host-native/src/net/quyen.rs:25-45` |
| **HTTP/1.1 keep-alive (đồng bộ)** | **Đã có**: gửi `Connection: keep-alive`, phân tích `Connection` trong phản hồi, trả kết nối về pool qua `NetHost::tra_http`. | `crates/vis-http/src/lib.rs:16-18`, `request.rs:122`, `header.rs:36-83`, `client.rs:232-255,391-418`, `vis-host-native/src/net/quyen.rs:45,182` |
| **Spike HTTP/2 (bất đồng bộ)** | **Đã có (spike)**: `IoH2` nonblocking trên `rustls` + ALPN `h2` + `::h2::client`. | `crates/vis-host-native/src/net/h2_async.rs:6-453,731-749` |
| **Thiếu hụt #1 (`#83`) — `Content-Encoding: gzip`** | `header.rs::doc_header_day_du` chỉ phân tích `Content-Length`, `Transfer-Encoding`, `Location`, `Connection`; **chưa** gửi `Accept-Encoding` và **chưa** giải nén `Content-Encoding: gzip` có giới hạn dung lượng. | `crates/vis-http/src/header.rs:43-83`, `crates/vis-http/src/client.rs:131,290`, `crates/vis-http/src/async_http.rs:527` |
| **Thiếu hụt #2 (`#83`) — Async HTTP/1.1 keep-alive** | Đường async HTTP/1.1 vẫn cố định `Connection: close\r\n`, chưa tận dụng keep-alive theo phiên khi host hỗ trợ. | `crates/vis-http/src/async_http.rs:669` |
| **Landlock hiện tại (`#127`)** | `vis-host-linux/src/sandbox.rs` cố định **`let abi = ABI::V3;`** (Linux ≥ 5.19; đã xử lý `Truncate` + `Refer`, fail-closed khi kernel < V3). `cli/run.rs::probe_landlock` mới đọc `/sys/kernel/security/lsm`, chưa báo mức ABI đàm phán. | `vis-host-linux/src/sandbox.rs:11-23,99-146`, `crates/vis-cli/src/cli/run.rs:110-140`, `agent/SO-NO.md:215` |

### 2. Vấn đề cần giải quyết

Từ hiện trạng trên, có hai khoảng trống kỹ thuật cần được khép lại trong `v1.2.0`:

- **Khoảng trống giao thức HTTP**: máy khách HTTP chưa tương thích đầy đủ với phản hồi nén `gzip` và đường bất đồng bộ chưa tái sử dụng kết nối theo phiên, làm giảm hiệu quả và mức tương thích thực tế.
- **Khoảng trống cô lập hệ điều hành**: chính sách Landlock đang ghim ở `ABI::V3`, nên chưa khai thác quyền `IOCTL_DEV` của `ABI::V5` trên kernel đủ mới, trong khi vẫn phải bảo toàn hành vi an toàn trên kernel cũ.

## Quyết định

### Quyết định A — Hoàn thiện `#83`: giải nén `Content-Encoding: gzip` an toàn và keep-alive cho HTTP/1.1 bất đồng bộ

1. **Bổ sung giải nén `Content-Encoding: gzip` có trần chống zip-bomb (0 `unsafe`)**:
   - Sử dụng crate giải nén thuần Rust (`flate2` backend `miniz_oxide`); việc lựa chọn phải đáp ứng kiểm tra giấy phép MIT/Apache-2.0 theo QD §9.3, không dùng `unsafe` và không kéo phụ thuộc thư viện C `libz`.
   - Mở rộng `DauHttp` trong `crates/vis-http/src/header.rs` bằng trường `content_encoding: Option<String>`; chỉ xử lý `gzip`/`identity`. Với mã nén lạ, hệ thống giữ hành vi cũ hoặc trả lỗi đọc rõ, không cấp mã `VS*` mới.
   - Gửi `Accept-Encoding: gzip` khi người dùng không tự đặt header `Accept-Encoding`. Để tránh phá tương thích với máy chủ cũ hoặc kịch bản so sánh thân phản hồi thô, triển khai phải giữ khả năng xử lý cả phản hồi không nén lẫn phản hồi `Content-Encoding: gzip`; nếu cần cờ tắt ở tầng request option thì mặc định vẫn theo hướng tương thích nêu trên.
   - **Hàng rào chống zip-bomb bắt buộc**: giải nén qua luồng đọc có trần `take(max_bytes + 1)`, khớp đúng giới hạn dung lượng thân HTTP hiện có. Khi vượt trần, hệ thống cắt ngay và trả lỗi đọc sạch, không cấp phát vượt giới hạn.
   - Giữ nguyên 100% chữ ký 167 hàm `API-STD` và cú pháp `cap[Net]` (không thêm cú pháp `cap[Net]` mới).

2. **Bật keep-alive cho HTTP/1.1 bất đồng bộ**:
   - Loại bỏ việc cố định `Connection: close\r\n` tại `crates/vis-http/src/async_http.rs:669` khi host async hỗ trợ pool kết nối theo phiên. Việc đóng toàn bộ kết nối khi phiên `run_cmd` kết thúc vẫn tuân theo `VD-241` §9.
   - Giữ phương án dự phòng `Connection: close` cho host không có pool (WASI / mock).
   - Không mở rộng phạm vi sang HTTP/3 và không thay đổi ngữ nghĩa timeout tổng (`#148` deadline monotonic giữ nguyên).

### Quyết định B — Hoàn thiện `#127`: đàm phán mềm Landlock `ABI::V5` (`IOCTL_DEV`)

1. **Đàm phán mềm `ABI::V5` trong `vis-host-linux/src/sandbox.rs`**:
   - Nâng mục tiêu ruleset tại `vis-host-linux/src/sandbox.rs:146` từ `ABI::V3` cố định lên **đàm phán `ABI::V5`** (bao gồm `AccessFs::IoctlDev` trên Linux kernel ≥ 6.10) thông qua cơ chế best-effort của crate `landlock`.
   - Quy tắc tương thích theo mức nhân:
     - Kernel hỗ trợ `ABI ≥ V5`: áp dụng đầy đủ tập quyền `V5` (cấm `IOCTL_DEV` ngoài `cap[Dir]`/`cap[File]`).
     - Kernel hỗ trợ `ABI V3..V4` (Linux 5.19..6.9): **tự lùi duyên dáng về `V3`/`V4`** (vẫn cưỡng chế đầy đủ `Truncate`/`Refer`/`Execute`, không phá bất kỳ test `#190`/`#194`/`#195`/`#197` nào).
     - Kernel `< V3` hoặc không có Landlock: **giữ nguyên fail-closed** như `sandbox.rs:13` (trả mã thoát `3`, đúng hợp đồng `docs/SPEC.md:781`).

2. **Hiển thị mức ABI trong `vis run --sandbox-check`**:
   - Bổ sung dòng thông tin mức ABI Landlock (`V3`/`V4`/`V5`) tại `crates/vis-cli/src/cli/run.rs:110-140`, đồng thời giữ nguyên mã thoát `0`/`3`/`4` và giữ tương thích tiền tố dòng cũ.

## Lý do và phương án thay thế

### Lý do lựa chọn

- **Bảo toàn tương thích `1.x`**: cả hai quyết định đều được thiết kế theo hướng bổ sung, không phá vỡ chữ ký API, mã lỗi, định dạng VBC1, cơ chế khóa phiên bản, mã thoát CLI hay cú pháp `cap[*]` đã công bố.
- **An toàn bộ nhớ và an toàn tài nguyên**: giải nén `gzip` bị ràng buộc bởi trần dung lượng đọc (`take(max_bytes + 1)`), qua đó giảm rủi ro zip-bomb; lộ trình triển khai giữ ràng buộc 0 `unsafe`.
- **Tính thực dụng theo môi trường triển khai**: keep-alive bất đồng bộ chỉ bật khi host có pool tương ứng và có dự phòng `Connection: close`; Landlock dùng đàm phán mềm để tận dụng kernel mới nhưng vẫn vận hành đúng trên kernel cũ.
- **Khả năng quan sát**: việc hiển thị mức ABI trong `vis run --sandbox-check` giúp người vận hành xác định chính xác mức chính sách thực sự được áp dụng.

### Phương án thay thế đã xem xét và lý do không chọn

| Phương án | Đánh giá | Lý do không chọn |
|---|---|---|
| Giữ nguyên `Connection: close` cho đường HTTP/1.1 bất đồng bộ | Bảo thủ, ít thay đổi | Không khép được thiếu hụt #83 về tái sử dụng kết nối khi host hỗ trợ pool theo phiên. |
| Hỗ trợ `gzip` nhưng không áp trần giải nén | Đơn giản về triển khai | Tạo rủi ro zip-bomb và vi phạm yêu cầu an toàn tài nguyên đã nêu trong quyết định. |
| Dùng thư viện nén phụ thuộc C/`libz` hoặc chấp nhận `unsafe` | Có thể thuận lợi về hệ sinh thái | Không phù hợp với ràng buộc 0 `unsafe` và yêu cầu rà soát giấy phép MIT/Apache-2.0 theo QD §9.3. |
| Ghim cứng `ABI::V5` | Chính sách mạnh trên kernel mới | Phá tương thích vận hành trên Linux 5.19..6.9; không đáp ứng yêu cầu lùi duyên dáng về `V3`/`V4`. |
| Nới lỏng sandbox khi kernel không đạt `ABI::V3` | Giảm ma sát triển khai | Trái với nguyên tắc fail-closed hiện hành và hợp đồng mã thoát `3` đã được đặc tả. |
| Mở rộng sang HTTP/3 hoặc thay đổi ngữ nghĩa timeout tổng | Phạm vi rộng hơn | Vượt phạm vi `v1.2.0` và có nguy cơ chạm vào ngữ nghĩa hiện có (`#148` giữ nguyên). |

## Hệ quả

### Hệ quả kỹ thuật

- Mở rộng khả năng tương tác HTTP của runtime (nhận phản hồi `gzip` an toàn, tái dùng kết nối async khi có điều kiện) mà không đổi bề mặt API công khai.
- Tăng mức bảo vệ sandbox trên Linux kernel ≥ 6.10 nhờ `IOCTL_DEV`, đồng thời duy trì khả năng chạy an toàn trên kernel cũ bằng cơ chế fallback.
- Tăng độ minh bạch vận hành thông qua thông tin ABI trong `vis run --sandbox-check`.

### Ràng buộc và điều kiện nghiệm thu

- **Bất biến SemVer `1.x`**: 0 `unsafe` (R2); 0 thay đổi `API-STD` (167), `API-CODES` (56), VBC1 (53+2), `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`, mã thoát CLI `0/1/2/101/130`, cú pháp `cap[*]`.
- **Kiểm thử bắt buộc (0 tệp `.rs` cấp 1 mới — R8 giữ 39/40)**:
  - Kiểm thử đơn vị và kiểm thử tích hợp loopback cho `gzip` hợp lệ, `gzip` bị hỏng, **zip-bomb vượt trần bị chặn O(cap)**, và phản hồi không nén giữ byte-identical (cả sync + async, 3 OS).
  - Kiểm thử async HTTP/1.1 keep-alive tái dùng kết nối và đóng sạch cuối phiên (0 flake `10053` trên Windows).
  - Kiểm thử Landlock trên `ps` Linux: xác nhận `ABI::V5` (hoặc fallback `V3`/`V4` đúng kernel thật) và toàn bộ suite `vis-host-linux` (`landlock.rs` ≥ 20 ca) PASS.
  - Cổng xác nhận: `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech = 0`) + `cargo clippy --workspace --all-targets -- -D warnings`.

### Tác động vận hành

- Không có thay đổi cú pháp người dùng hoặc hợp đồng API công khai.
- Chỉ được mở triển khai mã sau khi tag `v1.1.0` được cắt; trước thời điểm đó, ADR này đóng vai trò là quyết định thiết kế đã được phê duyệt.

## Trạng thái

- **Trạng thái quyết định**: `ACCEPTED` (`VD-452`, Agent 0, 2026-12-01).
- **Phạm vi hiệu lực**: Track `v1.2.0` (Sóng 84+).
- **Điều kiện kích hoạt triển khai**: chỉ bắt đầu mở mã sau khi tag `v1.1.0` được cắt.
- **Mức tuân thủ tương thích**: Additive-Only trong chuỗi `1.x` (không phá vỡ hợp đồng đã công bố).

## Tham chiếu

- Tài liệu quyết định và tương thích:
  - `VD-452`, `VD-451`, `VD-449`, `VD-241` (ghi trong nội dung quyết định).
  - [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1/§3.
  - [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §2–§3.
  - `docs/SPEC.md:781` (hợp đồng mã thoát Landlock fail-closed).
  - `agent/SO-NO.md:215`.
- Dẫn chứng mã nguồn:
  - `crates/vis-host-native/src/net/tls.rs:2-164`
  - `crates/vis-host-native/src/net/quyen.rs:25-45,45,182`
  - `crates/vis-http/src/lib.rs:16-18`
  - `crates/vis-http/src/request.rs:122`
  - `crates/vis-http/src/header.rs:36-83,43-83`
  - `crates/vis-http/src/client.rs:131,232-255,290,391-418`
  - `crates/vis-http/src/async_http.rs:527,669`
  - `crates/vis-host-native/src/net/h2_async.rs:6-453,731-749`
  - `crates/vis-host-linux/src/sandbox.rs:11-23,13,99-146,146`
  - `crates/vis-cli/src/cli/run.rs:110-140`
- Theo dõi vấn đề:
  - `#83` (HTTP `gzip`/async keep-alive)
  - `#127` (Landlock `ABI::V5` / `IOCTL_DEV`)
