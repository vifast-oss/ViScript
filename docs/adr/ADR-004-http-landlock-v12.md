<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-004 — Mạng HTTP `gzip`/async keep-alive & Landlock `ABI::V5` (`IOCTL_DEV`) cho `v1.2.0` (`#83`, `#127`)

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-452`, Agent 0, 2026-12-01)** — hiệu lực triển khai cho **Track `v1.2.0` (Sóng 84+)**, **CHỈ mở mã sau khi tag `v1.1.0` được cắt**. |
| **Căn cứ** | `VD-452`, `VD-451`, `VD-449`, [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1/§3, [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §2–§3 |
| **Phạm vi SemVer** | **100% `1.x` Additive-Only** — 0 `unsafe`, 0 đổi 167 `API-STD`, 0 đổi 56 `API-CODES`, 0 đổi VBC1/`LOCK_PHIEN_BAN`, 0 bịa cú pháp `cap[Net]` mới. |

---

## 1. Đối chiếu Hiện trạng Mã nguồn Thật

| Hạng mục | Hiện trạng thực tế trong mã | Dẫn chứng `tệp:dòng` |
|---|---|---|
| **TLS client (`rustls`)** | **ĐÃ CÓ**: `rustls` + `webpki-roots` + `ring` provider, kiểm `cap[Net]` trước khi nối. | `crates/vis-host-native/src/net/tls.rs:2-164`, `crates/vis-host-native/src/net/quyen.rs:25-45` |
| **HTTP/1.1 keep-alive (sync)** | **ĐÃ CÓ**: gửi `Connection: keep-alive`, parse `Connection` response, trả kết nối về pool qua `NetHost::tra_http`. | `crates/vis-http/src/lib.rs:16-18`, `request.rs:122`, `header.rs:36-83`, `client.rs:232-255,391-418`, `vis-host-native/src/net/quyen.rs:45,182` |
| **Spike HTTP/2 (async)** | **ĐÃ CÓ (spike)**: `IoH2` nonblocking trên `rustls` + ALPN `h2` + `::h2::client`. | `crates/vis-host-native/src/net/h2_async.rs:6-453,731-749` |
| **Thiếu thật #1 (`#83`) — `Content-Encoding: gzip`** | `header.rs::doc_header_day_du` chỉ parse `Content-Length`, `Transfer-Encoding`, `Location`, `Connection`; **chưa** gửi `Accept-Encoding` hay giải nén `Content-Encoding: gzip` có giới hạn dung lượng. | `crates/vis-http/src/header.rs:43-83`, `crates/vis-http/src/client.rs:131,290`, `crates/vis-http/src/async_http.rs:527` |
| **Thiếu thật #2 (`#83`) — Async HTTP/1.1 keep-alive** | Đường async HTTP/1.1 vẫn cố định `Connection: close\r\n` thay vì tận dụng keep-alive theo phiên khi host hỗ trợ. | `crates/vis-http/src/async_http.rs:669` |
| **Landlock hiện tại (`#127`)** | `vis-host-linux/src/sandbox.rs` cố định **`let abi = ABI::V3;`** (Linux ≥ 5.19; đã xử lý `Truncate` + `Refer`, fail-closed khi kernel < V3). `cli/run.rs::probe_landlock` mới đọc `/sys/kernel/security/lsm`, chưa báo mức ABI đàm phán. | `vis-host-linux/src/sandbox.rs:11-23,99-146`, `crates/vis-cli/src/cli/run.rs:110-140`, `agent/SO-NO.md:215` |

---

## 2. Thiết kế Phê duyệt cho `v1.2.0` (100% Additive `1.x`)

### 2.1 Quyết định A — Hoàn thiện `#83` (`Content-Encoding: gzip` an toàn & Async HTTP/1.1 keep-alive)

1. **Giải nén `Content-Encoding: gzip` có trần chống zip-bomb (0 `unsafe`)**:
   - Sử dụng crate giải nén thuần Rust (`flate2` backend `miniz_oxide` — kiểm tra giấy phép MIT/Apache-2.0 theo QD §9.3, **0 `unsafe`**, không kéo thư viện C `libz`).
   - Mở rộng `DauHttp` trong `crates/vis-http/src/header.rs` thêm trường `content_encoding: Option<String>` (chỉ xử lý `gzip` / `identity`; mã nén lạ giữ nguyên hành vi cũ hoặc báo lỗi đọc rõ không cấp mã `VS*` mới).
   - Yêu cầu gửi `Accept-Encoding: gzip` khi người dùng không tự đặt header `Accept-Encoding` (tránh phá server cũ/test so sánh raw body: giữ cờ tắt ở tầng request option nếu cần, mặc định nhận cả response không nén lẫn `Content-Encoding: gzip`).
   - **Hàng rào chống zip-bomb bắt buộc**: giải nén qua luồng đọc có trần `take(max_bytes + 1)` khớp đúng giới hạn dung lượng thân HTTP hiện có; vượt trần ⇒ cắt ngay và trả lỗi đọc sạch (không cấp phát quá giới hạn).
   - Giữ **nguyên 100%** chữ ký 167 hàm `API-STD` và cú pháp `cap[Net]` (không thêm cú pháp `cap[Net]` mới).
2. **Async HTTP/1.1 keep-alive**:
   - Bỏ cứng `Connection: close\r\n` ở `crates/vis-http/src/async_http.rs:669` khi host async hỗ trợ pool kết nối theo phiên (tự đóng toàn bộ kết nối khi phiên `run_cmd` kết thúc theo `VD-241` §9); giữ fallback `Connection: close` cho host không có pool (WASI / mock).
   - Không mở rộng phạm vi sang HTTP/3 hay đổi ngữ nghĩa timeout tổng (`#148` deadline monotonic giữ nguyên).

### 2.2 Quyết định B — Hoàn thiện `#127` (Landlock `ABI::V5` `IOCTL_DEV` đàm phán mềm)

1. **Đàm phán mềm `ABI::V5` trên `vis-host-linux/src/sandbox.rs`**:
   - Nâng mục tiêu ruleset trong `vis-host-linux/src/sandbox.rs:146` từ `ABI::V3` cố định lên **đàm phán `ABI::V5`** (bao gồm `AccessFs::IoctlDev` trên Linux kernel ≥ 6.10) qua cơ chế best-effort của crate `landlock`:
     - Kernel hỗ trợ `ABI ≥ V5`: áp đủ tập quyền `V5` (cấm `IOCTL_DEV` ngoài `cap[Dir]`/`cap[File]`).
     - Kernel hỗ trợ `ABI V3..V4` (Linux 5.19..6.9): **tự lùi duyên dáng về `V3`/`V4`** (vẫn cưỡng chế đầy đủ `Truncate`/`Refer`/`Execute`, không phá bất kỳ test `#190`/`#194`/`#195`/`#197` nào).
     - Kernel `< V3` hoặc không có Landlock: **giữ nguyên fail-closed** như `sandbox.rs:13` (trả mã thoát `3` đúng hợp đồng `docs/SPEC.md:781`).
2. **Hiển thị rõ mức ABI trong `vis run --sandbox-check`**:
   - Bổ sung dòng thông tin mức ABI Landlock (`V3`/`V4`/`V5`) ở `crates/vis-cli/src/cli/run.rs:110-140` giữ nguyên mã thoát `0`/`3`/`4` và giữ tương thích tiền tố dòng cũ.

---

## 3. Chứng minh Tương thích & Tiêu chí Nghiệm thu (Sóng 84+)

- **Bất biến SemVer `1.x`**: 0 `unsafe` (R2); 0 đổi `API-STD` (167), `API-CODES` (56), VBC1 (53+2), `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`, mã thoát CLI `0/1/2/101/130`, cú pháp `cap[*]`.
- **Kiểm thử bắt buộc (0 `.rs` cấp 1 mới — R8 giữ 39/40)**:
  - Unit + loopback integration test `gzip` hợp lệ, `gzip` bị hỏng, **zip-bomb vượt trần bị chặn O(cap)**, response không nén giữ byte-identical (cả sync + async, 3 OS).
  - Test async HTTP/1.1 keep-alive tái dùng kết nối & đóng sạch cuối phiên (0 flake `10053` trên Windows).
  - Test Landlock trên `ps` Linux: kiểm `ABI::V5` (hoặc fallback `V3`/`V4` đúng kernel thật) + toàn bộ suite `vis-host-linux` (`landlock.rs` ≥ 20 ca) PASS.
  - `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech = 0`) + `cargo clippy --workspace --all-targets -- -D warnings`.