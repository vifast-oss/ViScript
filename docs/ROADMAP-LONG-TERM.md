<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Lộ trình Phát triển Dài hạn ViScript (`v1.1.0` → `v1.2.0` → `v1.3.0` → `v2.0.0` / VS4)

> **Trạng thái**: Văn bản chiến lược dài hạn do **Agent 0 (Kiến trúc sư)** ban hành tại **`VD-449`** (2026-12-01), ngay sau cột mốc **`v1.0.0` GA** (`VD-446`) và hoàn tất Sóng 80 (`VD-448`).
> **Căn cứ bắt buộc**: [`COMPATIBILITY-v1.md`](COMPATIBILITY-v1.md) (Hợp đồng ổn định SemVer `1.x`), [`SPEC.md`](SPEC.md) §12 (Giới hạn đã biết), [`agent/SO-NO.md`](../agent/SO-NO.md) (16 mục VS3), [`agent/DECISIONS.md`](../agent/DECISIONS.md) (`VD-279`, `VD-287`, `VD-288`, `VD-289`, `VD-290`, `VD-419`, `VD-439`, `VD-444`, `VD-446`–`VD-449`).
> **Nguyên tắc nguồn sự thật**: văn bản này quy hoạch **phương hướng, thứ tự ưu tiên, cổng ADR và tiêu chí nghiệm thu** cho nhiều chu kỳ phát hành. Khi xung đột với đặc tả hoặc mã nguồn, thứ tự ưu tiên trong [`AGENTS.md`](../AGENTS.md) §1 luôn thắng.

---

## 1. Nền tảng Xuất phát (`v1.0.0` GA) & Tầm nhìn 4 Chân trời

Tại mốc **`v1.0.0` GA** (`VD-446`), ViScript đã chốt nền móng sản phẩm đầy đủ:

- **Kiến trúc sạch**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` 0 cạnh cấm) + runtime `vis-host-wasm`; **0 `unsafe`** (luật R2); R1..R10 PASS (0 tệp > 1.000 dòng); **R8 = 39/40** binary test cấp 1; **23/23 crate rustdoc sạch** khoá cứng trong `bin/vis-dev`.
- **Đa nền tảng Tier 1 + WASI**: Linux `x86_64`, macOS `arm64`, Windows `x86_64` (lượt 1 xanh, 0 flake) và `wasm32-wasip1` (`400×2`, `vis-wasm-sem` `390/390`), parity interp ↔ VM `VIS_DIFF_N=100000` đạt **`lech = 0`**.
- **Hợp đồng SemVer `1.x` đóng băng** ([`COMPATIBILITY-v1.md`](COMPATIBILITY-v1.md) §1): **167 hàm** `API-STD`, **56 mã** `API-CODES`, **53+2 thẻ** VBC1 + `Span.file_id`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`, mã thoát CLI `0/1/2/101/130`, mô hình quyền `cap[Dir/Net/Env/Proc/File/Term]`.
- **Sổ nợ sạch**: `0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng`.

**Tầm nhìn dài hạn**: phát triển ViScript theo **4 chân trời có kỷ luật**, giữ toàn bộ dòng **`1.x`** (`v1.1.0` → `v1.2.0` → `v1.3.0`) là **thuần cộng (additive-only)** không làm gãy bất kỳ chương trình hay script `v1.0.0` nào, đồng thời gom có chủ đích mọi thay đổi phá vỡ kiến trúc vào chân trời **`v2.0.0` (VS4)** có công cụ di trú tường minh.

```mermaid
flowchart LR
    V10["v1.0.0 GA<br/>(Nền đóng băng 1.x)"] --> V11["v1.1.0 (Sóng 80-83)<br/>Ergonomics, Lock Graph<br/>& Worker P2b-4b"]
    V11 --> V12["v1.2.0 (Sóng 84-88)<br/>HTTP/TLS, Landlock V5<br/>& Package Trust"]
    V12 --> V13["v1.3.0 (Sóng 89-93)<br/>LSP v2, Stdlib Additive<br/>& vis fmt/doc"]
    V13 --> V20["v2.0.0 / VS4 (Dài hạn)<br/>True Concurrency, GC,<br/>vis.toml/MVS & Breaking ABI"]
```

---

## 2. Chi tiết 4 Chân trời Phát triển

### Chân trời 1 — `v1.1.0`: Công thái học Lệnh, Đồ thị Khoá & Tốc độ Worker *(Sóng 80–83 · SemVer `1.x` Additive)*

**Mục tiêu**: giải quyết ngay các điểm ma sát hằng ngày rõ nhất của người dùng `v1.0.0` (tìm `vis.lock` từ thư mục con, `cmd --help`, đồ thị phụ thuộc gói trong `vis.lock`) và kiểm chứng dứt điểm đường nhanh `CpuPure` cho worker pool mà không đụng bất kỳ hợp đồng §1 nào.

| Sóng | Trạng thái | Hạng mục chính | ADR / Cổng |
|---|---|---|---|
| **Sóng 80** (`ST-391a..d`) | **`DONE`** (`VD-448`) | Mở nhánh `1.1.0-dev`; triển khai **`#31` `vis.lock` parent-walk** (+12 test); profile yên tĩnh & soạn `ADR-002` (`P2b-4b`) + `ADR-003` (`cmd --help`, `#119`, đánh giá `set[T]`). | `ADR-001` (`ACCEPTED`), `ADR-002`/`003` nộp A0 |
| **Sóng 81** (`ST-392a..c`) | **`DONE` 3/4** (`VD-450`) | **W1 (`ST-392a`)**: `ADR-002` Bước 1 `spawn_cpu_batch` đạt **`pool4_none 15,0 → 3,5 ms`** (`4f4e626a`, A0 tháo HOLD tại `VD-450`). **W2 (`ST-392b`)**: `cmdsig::help_text` + seam `ha_stage` đã lên `main` (`bfcde4b1`, 3 điểm tinh chỉnh giao `ST-393b`). **W3 (`ST-392c`)**: **`#119`** `GoiKhoa.deps` per-package (ẩn khi rỗng, `LOCK_PHIEN_BAN = 2`, +3 test, `DONE` trên `main`). **W4 (`ST-392d`)**: chuyển chạy đồng bộ cùng Sóng 82. | `ADR-002` & `ADR-003` (`ACCEPTED` `VD-449`, tháo HOLD `VD-450`) |
| **Sóng 82** (`ST-393a..c` + `ST-392d`) | **Chốt 1/4 trọn vẹn (`ST-393b`), còn 4 khoảng hở sang Sóng 82b** (`VD-451`) | **`ST-393b` (`8afcd3f7`) DUYỆT SẠCH**: vá `cmdsig.rs:393`, `stage.rs` chỉ quét con trực tiếp, `hop.rs` ưu tiên `Type::Str`, +8 test E2E `cmd_help.rs`, xoá nhánh `st392b-fast`/`st392c-help`. `ST-393a` mới land Bước 1 (`pool.rs` 963 dòng + `OutcomeBoard`, chưa nối `exec.rs`/`vm/worker.rs`); `ST-393c` sửa nhầm dòng 375 `SO-NO.md` (chưa đóng dòng #119:207 & §8) và thiếu E2E `net_pkg_it`; `ST-392d` chưa cập nhật `SPEC.md`/`docs/README.md`; `ADR-004`/`005` bị bác viết lại. | `VD-451` kiểm toán mã nguồn trực tiếp |
| **Sóng 82b** (`ST-393d..g`) | **Đóng gọn tại `VD-452`** (A0 trực tiếp chốt `ADR-004`/`005` + `SPEC` §8.2/§12.1 + `SO-NO` §8) | Sóng 82b đóng `#119` ở `SO-NO.md` (`196/15`), đo corpus thật `vis test --strict-caps` (**`conformance` 573/573, `sem` 518/525**), cập nhật `SPEC` §12 & `docs/README.md`. Tại `VD-452`, A0 kiểm toán logic toàn bộ mã Sóng 81–82, **tự biên soạn & ký `ACCEPTED` `ADR-004`/`ADR-005`** (chỉ mở mã cho Track `v1.2.0` sau tag `v1.1.0`), và dời nối engine `ADR-002` Bước 2 (`exec.rs`/`vm/worker.rs`) sang `v1.2.0` để `v1.1.0` ổn định tuyệt đối. | `ADR-004`/`ADR-005` `ACCEPTED` (`VD-452`, áp cho `v1.2.0`) |
| **Sóng 83** (`ST-394a..d`) | **Pha 1 `DONE` 2/2 · Đợt 2A (`ps`+`psvn`) PASS 9/9 (`H_code 1.1.0 = f42c6c08` đóng băng); chờ `mps` rảnh chạy Đợt 2B** (`VD-457`) | **Pha 1 (`DONE` 2/2)**: `ST-394a` (`f42c6c08`) + `ST-394b` (`bab7c912`). **Pha 2A (`PASS 9/9` trên `ps`+`psvn`)**: gate `ps`, WASI `400×2`, `vis-diff 100k lech=0`, staging `vis 1.1.0` `SHA256SUMS` 3/3, `csv-join-smoke 22/22`, security (`landlock 20/20`, `security_it 79/79`), `psvn` Windows lượt 1 xanh, bench `loadavg 0,19` Q4 `0/10`. **Pha 2B (`READY` khi `mps` rảnh)**: `mps` lượt 1 + `st394c-prefreeze-v110.md` + `R44` + `tag-v110.md` → A0 cắt tag `v1.1.0`. | Luật 2 Pha `VD-444` §2 + A0 ký tag `v1.1.0` |

**Tiêu chí thoát `v1.1.0`**:
- `vis --version == vis 1.1.0`, 3-OS lượt 1 xanh 100%, 0 flake, `vis-diff 100k lech=0`.
- Hợp đồng `1.x` §1 nguyên vẹn 100% (`API-STD = 167`, `API-CODES = 56`, VBC1 `53+2`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`).
- Lock `v1.0.0` đọc và chạy trơn tru trên `v1.1.0`; lock `v1.1.0` có `deps` đọc được không lỗi trên `v1.0.0`.
- `ADR-002` đạt `≤ 1,8×` hoặc đã ghi HOLD minh bạch không đụng `unsafe`/`Box::leak`.

---

### Chân trời 2 — `v1.2.0`: Mạng Production, Siết Bảo mật & Độ tin cậy Gói *(Sóng 84–88 · SemVer `1.x` Additive · **Đang mở Sóng 84 trên nhánh cách ly `track/v1.2`**, `VD-457`)*

**Mục tiêu**: đưa lớp mạng, sandbox Linux và quản trị gói lên chuẩn vận hành sản xuất lâu dài, đóng thêm **6 mục VS3** (toàn phần hoặc pha additive `1.x`) mà vẫn bảo toàn 100% hành vi mặc định của `v1.0.0`. *(Nhánh `track/v1.2` cách ly hoàn toàn — CHỈ merge vào `main` sau khi tag `v1.1.0` được A0 cắt.)*

| Khối công việc | ADR | Mục tiêu kỹ thuật & Ràng buộc tương thích |
|---|---|---|
| **Mạng HTTP/TLS production (`#83`)** | `ADR-004` | HTTP/1.1 keep-alive pool theo phiên host (tự đóng sạch khi kết thúc phiên như `VD-241` §9); hỗ trợ `Content-Encoding: gzip` có giới hạn giải nén chống bom nén; rà soát tối ưu `rustls` (0 `unsafe`, 0 đổi chữ ký `std.net.*`, test hermetic trên loopback 3 OS). |
| **Landlock kernel hiện đại (`#127`)** | `ADR-004` | Đàm phán mềm `ABI::V5` (`IOCTL_DEV`) trên Linux kernel ≥ 6.10, tự lùi duyên dáng về `V3`/`V4` trên kernel cũ; hiển thị rõ mức ABI trong `vis run --sandbox-check`. |
| **Kiểm toán quyền opt-in (`#43`, `#120`, `#33` pha 1)** | `ADR-005` | Giữ mặc định `1.0` cho `vis run` thường; bổ sung cờ tường minh `--strict-caps` cho `--sandbox-check`, `--dry` (`#43`) và `vis test --strict-caps` (`#120`), kèm chế độ báo cáo vi phạm tiềm ẩn giúp người dùng chuẩn bị trước cho `v2.0.0`. |
| **Toàn vẹn Cache & Gói (`#114`, `#118` pha cục bộ)** | `ADR-006` | Đối chiếu `source_hash` VBC1 với khoá cache khi nạp `.visc` (`#114`, nội bộ §2); thêm siêu dữ liệu tuỳ chọn `yanked` trong manifest, lệnh `vis pkg tree` / `vis pkg verify` khai thác `GoiKhoa.deps`, và kiểm chứng chữ ký tuỳ chọn bằng khoá công khai cục bộ (`#118` pha 1 — giữ `LOCK_PHIEN_BAN = 2`, 0 phụ thuộc mạng trong test). |

**Nhịp sóng dự kiến**:
- **Sóng 84 (`ST-395a..c` · `READY` trên `track/v1.2`, `VD-457`)**: triển khai `ADR-005` trọn bộ (`#43`, `#120`, `#33` pha 1 `--audit-caps`) + `ADR-004` `#127` (Landlock `ABI::V5` đàm phán mềm) — 0 phụ thuộc Cargo mới, kiểm chứng `ps` + `psvn`.
- **Sóng 85**: triển khai `ADR-004` `#83` (`gzip` có trần chống bom nén + async HTTP/1.1 keep-alive) + nối engine `ADR-002` Bước 2 (`exec.rs`/`vm/worker.rs`, tách `pool.rs ≤ 700`) + soạn `ADR-006`.
- **Sóng 86**: triển khai `ADR-006` (`#114`, `#118` pha cục bộ, `vis pkg tree`/`verify`).
- **Sóng 87**: E2E tích hợp bảo mật/mạng/gói, đồng bộ `SPEC.md` §12 + `SO-NO.md`, soạn `ADR-007` (LSP v2 cho `v1.3.0`).
- **Sóng 88**: Pre-Freeze 2 Pha 3-OS + security/fuzz smoke + **`R45`** → **DỪNG trình A0 cắt tag `v1.2.0`**.

---

### Chân trời 3 — `v1.3.0`: Trải nghiệm Lập trình viên, LSP v2 & Mở rộng Thư viện Chuẩn *(Sóng 89–93 · SemVer `1.x` Additive)*

**Mục tiêu**: hoàn thiện hệ công cụ cho lập trình viên sử dụng ViScript hằng ngày ở quy mô dự án nhiều module, mở rộng thư viện chuẩn theo đúng quy trình VD đích danh của `COMPATIBILITY-v1.md` §1.8.

| Khối công việc | ADR | Mục tiêu kỹ thuật & Ràng buộc tương thích |
|---|---|---|
| **LSP v2 & Đóng gói VS Code** | `ADR-007` | Xây dựng trên `AnalysisHost` sẵn có: go-to-definition xuyên module (`use`), find-references, rename symbol an toàn, inlay type hints, quick-fix cho mã `VS04xx`/`VS03xx`; quy trình đóng gói `.vsix` tái lập + kiểm thử giao thức LSP 3 OS. |
| **Mở rộng `API-STD` thuần cộng** | `ADR-008` | **Mỗi hàm được VD nêu đích danh** và cộng vào `API-STD.txt` + `StdId` (0 sửa 167 hàm nền `1.0`): `std.time` (`datetime`/`instant` đơn điệu, ISO-8601 UTC chạy cả native lẫn WASI), `std.crypto` (SHA-256, HMAC-SHA256, so sánh hằng thời gian, CSPRNG qua host — 0 `unsafe`), tiện ích định dạng/phân tích dữ liệu (`std.csv`/`std.toml` an toàn). |
| **Công cụ `vis fmt` & `vis doc` thế hệ mới** | `ADR-009` | `vis fmt` định dạng sâu mức biểu thức/pipeline (giữ idempotent và hợp đồng exit `0`/`2` theo `COMPATIBILITY-v1.md` §2); hoàn thiện `vis doc --format md\|json` có liên kết chéo module và tự trích dẫn tài liệu `cmd`. |

**Nhịp sóng dự kiến**:
- **Sóng 89**: Mở `1.3.0-dev` + triển khai `ADR-007` (LSP v2 lõi).
- **Sóng 90**: Triển khai `ADR-008` (`std.time`/`datetime`, `std.crypto`, cập nhật `API-STD.txt` + WASI parity + `vis-diff 100k lech=0`).
- **Sóng 91**: Triển khai `ADR-009` (`vis fmt` nâng cao + `vis doc`) + `.vsix` tái lập.
- **Sóng 92**: Dogfooding dự án đa module thực tế + đồng bộ `SPEC.md` + soạn hồ sơ định hướng **`v2.0.0` (VS4)** & công cụ cảnh báo di trú (`vis check --v2-compat`).
- **Sóng 93**: Pre-Freeze 2 Pha 3-OS + **`R46`** → **DỪNG trình A0 cắt tag `v1.3.0`**.

---

### Chân trời 4 — `v2.0.0` / VS4: Runtime Thế hệ Mới, Đồng thời Thật & Hệ sinh thái Manifest *(Dài hạn · Major Breaking Track)*

**Nguyên tắc kích hoạt**: **KHÔNG** mở trong dòng `1.x`. Chỉ mở khi dòng `1.3.x` ổn định, có **Major ADR** được A0 + người dùng phê duyệt rõ phạm vi phá vỡ §1, và có công cụ hỗ trợ nâng cấp (`vis migrate` + hướng dẫn `MIGRATION-v1-to-v2.md`).

4 trụ cột kiến trúc của **`v2.0.0` (VS4)**:

1. **Runtime đồng thời thật & bộ nhớ an toàn chu trình (`#12`, `#71`, `#72`)**:
   - Bộ lập lịch đa luồng thật (work-stealing / M:N) vượt giới hạn run-to-completion hiện tại, giữ bất biến **0 `unsafe`** và ngân sách thực thi tất định.
   - Xử lý chu trình tham chiếu (`ref[T]` / `weak[T]` hoặc bộ thu gom chu trình) thay mô hình `Rc` thuần của `1.x`.
   - Kênh rendezvous `chan(0)` (`#71`) và wait-set drain tác vụ (`#72`).
2. **Hệ sinh thái Gói Thế hệ 2 (`vis.toml`, MVS, `LOCK_PHIEN_BAN = 3`, `#115`, `#118` mạng)**:
   - Tệp khai báo dự án chuẩn `vis.toml`, bộ giải phụ thuộc MVS, định dạng **`LOCK_PHIEN_BAN = 3`**.
   - Quy ước SemVer chặt bỏ "điền 0" cho thành phần thiếu (`#115`), registry mạng chính thức + checksum database (`sum.vifast.org`) + xác thực chữ ký bắt buộc (`#118` đầy đủ).
3. **Tiến hoá Ngôn ngữ, Hệ kiểu & Bảo mật Mặc định**:
   - `dyn Trait` (đa hình động), `stream` / `Future` lười.
   - Kiểu `set[T]` tách biệt khỏi `list[T]` (hoặc quyết định giữ mô hình tường minh, bảo toàn đường di trú từ `set{…}` của `1.x`).
   - `Error.span: Span` có cấu trúc thay chuỗi (`VD-231`).
   - Siết `--strict-caps` làm mặc định toàn cục (`#33` đầy đủ) và `NamePolicy::Strict` nhất quán trên toàn bộ chương trình (`#143`).
4. **Hạ tầng Compiler, Chẩn đoán & ABI v2**:
   - Cấp phát khối mã `next_block()` phủ sạch khối `07xx` không phải chọn tay (`#109a`, `#116`).
   - Ràng buộc `TEN_THE` tại thời điểm biên dịch (`#113`), `VIS_PLUGIN_ABI_V2` (song song hoặc kế nhiệm `V1`), VBC2 (nếu cần opcode cho `dyn`/`stream`/`set`).

---

## 3. Bảng Phân bổ Toàn bộ 16 Mục VS3 & Hạng mục Hoãn *(0 Mục Mồ côi)*

Mọi mục trong danh sách 16 mục VS3 của [`agent/SO-NO.md`](../agent/SO-NO.md) và [`COMPATIBILITY-v1.md`](COMPATIBILITY-v1.md) §3 đều được gán đích rõ ràng:

| Mã / Mục | Mô tả ngắn | Đích phát hành | ADR | Phân loại SemVer |
|---|---|---|---|---|
| **`#119`** | `vis.lock` ghi quan hệ phụ thuộc giữa các gói (`GoiKhoa.deps`) | **`v1.1.0`** | `ADR-003` B (`ACCEPTED`) | `1.x` Additive (`LOCK_PHIEN_BAN = 2`) |
| **`#83`** | HTTP/1.1 keep-alive + `Content-Encoding: gzip` + tối ưu TLS | **`v1.2.0`** | `ADR-004` | `1.x` Additive |
| **`#127`** | Landlock `ABI::V5` (`IOCTL_DEV`) đàm phán mềm Linux ≥ 6.10 | **`v1.2.0`** | `ADR-004` | `1.x` Additive |
| **`#43`** | `--sandbox-check`/`--dry` hỗ trợ `--strict-caps` tường minh | **`v1.2.0`** | `ADR-005` | `1.x` Additive |
| **`#120`** | `vis test` / host suite hỗ trợ `--strict-caps` opt-in | **`v1.2.0`** | `ADR-005` | `1.x` Additive |
| **`#114`** | Đối chiếu `source_hash` VBC1 với khoá cache khi nạp `.visc` | **`v1.2.0`** | `ADR-006` | `1.x` Nội bộ (§2) |
| **`#118`** | Yanked, chữ ký cục bộ (`v1.2.0`) → registry mạng đầy đủ (`v2.0.0`) | **`v1.2.0`** / **`v2.0.0`** | `ADR-006` / VS4 | Pha 1 Additive / Pha 2 Major |
| **`#33`** | Audit `--strict-caps` opt-in (`v1.2.0`) → mặc định toàn cục (`v2.0.0`) | **`v1.2.0`** / **`v2.0.0`** | `ADR-005` / VS4 | Pha 1 Additive / Pha 2 Breaking |
| **`#12`** | Async đa luồng thật + GC xử lý chu trình `Rc` | **`v2.0.0` / VS4** | Major ADR | Breaking runtime |
| **`#71`** | Rendezvous `chan(0)` + wait-set | **`v2.0.0` / VS4** | Major ADR | Breaking semantics |
| **`#72`** | Wait-set cho drain tác vụ | **`v2.0.0` / VS4** | Major ADR | Breaking runtime |
| **`#109a`** | Bộ cấp khối mã `next_block()` phủ `07xx` | **`v2.0.0` / VS4** | Major ADR | Nội bộ / Diagnostics v2 |
| **`#116`** | Hệ quả `#109a` ở khối `07xx` | **`v2.0.0` / VS4** | Major ADR | Nội bộ / Diagnostics v2 |
| **`#113`** | Ràng buộc `TEN_THE` tại thời điểm biên dịch | **`v2.0.0` / VS4** | Major ADR | Nội bộ / VBC2 |
| **`#115`** | Bỏ quy ước "điền 0" khi so sánh phiên bản thiếu thành phần | **`v2.0.0` / VS4** | Major ADR | Breaking SemVer parser |
| **`#143`** | `NamePolicy::Strict` đồng nhất toàn bộ tệp nguồn | **`v2.0.0` / VS4** | Major ADR | Breaking module naming |

Các tính năng mở rộng ngoài danh sách 16 mục VS3 (`COMPATIBILITY-v1.md` §3.2):

| Tính năng | Đích phát hành | ADR / Trạng thái |
|---|---|---|
| `#31` `vis.lock` parent-walk an toàn có biên | **`v1.1.0`** | **`DONE`** tại Sóng 80 (`ADR-001`, `ST-391b`) |
| Worker envelope `P2b-4b` (`CpuPure` chunk-local fast path) | **`v1.1.0`** | **`ACCEPTED`** tại `VD-449` (`ADR-002`, Sóng 81–82) |
| `cmd` tự sinh `--help` / `-h` | **`v1.1.0`** | **`ACCEPTED`** tại `VD-449` (`ADR-003` A, Sóng 81) |
| `datetime` / `instant`, `std.crypto`, LSP v2, `vis fmt`/`doc` | **`v1.3.0`** | `ADR-007`..`ADR-009` (`1.x` Additive) |
| `set[T]` tách khỏi `list[T]` | **`v2.0.0` / VS4** | Giữ `set{…} = list[T]` suốt `1.x` (`ADR-003` C, `VD-449`) |
| `ref[T]`/`weak[T]`, `dyn Trait`, `stream`/`Future` lười, `vis.toml`/MVS/`sum.vifast.org`, `Error.span: Span`, `VIS_PLUGIN_ABI_V2` | **`v2.0.0` / VS4** | Major ADR riêng sau dòng `1.3.x` |

---

## 4. Mô hình Vận hành Tự trị, Nhịp Phát hành & Cổng Chất lượng

### 4.1 Chu kỳ chuẩn của một bản Minor `1.x` (4–5 Sóng)

1. **Sóng Thiết kế & Mở nhánh `-dev`**: bump `1.x.0-dev` + re-pin cache `PHIEN_BAN`; soạn ADR đối chiếu mã thật (có đo yên tĩnh `loadavg < 2,0` nếu liên quan hiệu năng) → **Agent 0 phê duyệt ADR**.
2. **Sóng Triển khai Song song (1–2 Sóng, 4 luồng W1..W4 disjoint 100%)**: tối thiểu **3/4 luồng mã/test thật**; mọi lát vượt `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech = 0` khi đụng compiler/runtime/VM/cache).
3. **Sóng Gia cố & Chuẩn bị ADR kế tiếp**: kiểm thử E2E liên phiên bản, đồng bộ `SPEC.md` §12 và `SO-NO.md`, đồng thời soạn sẵn ADR cho bản minor kế tiếp để loại bỏ thời gian chờ giữa các chu kỳ.
4. **Sóng Pre-Freeze 2 Pha (`VD-444` §2)**:
   - **Pha 1**: bump `1.x.0-dev → 1.x.0`, re-pin cache, cập nhật `CHANGELOG`/`README`/`CHEAT-SHEET`/`editors/vscode`, vá script harness nếu có → **merge lên `main` trước**.
   - **Pha 2 (tuần tự sau Pha 1)**: 3-OS full gate lượt 1 (`ps`/`mps`/`psvn`), WASI `400×2`, staging `bin/vis-release` + `SHA256SUMS`, bench yên tĩnh tuần tự (`loadavg < 2,0`), nộp báo cáo `R<n>` + `JOURNAL/tag-v1x0.md` → **DỪNG trình Agent 0 ký cắt tag**.

### 4.2 Phân quyền Tự trị Builder ↔ Agent 0

- **Builder chạy tự trị liên hoàn** qua toàn bộ các sóng thuộc một track minor đã có ADR được A0 phê duyệt (không cần dừng xin phép từng lát).
- **3 điểm dừng bắt buộc trình Agent 0**:
  1. Trước khi viết mã cho bất kỳ mục nào cần ADR chưa được A0 đổi trạng thái sang `ACCEPTED`.
  2. Khi chạm ngưỡng **`HOLD`** (ví dụ `ADR-002` không đạt `≤ 1,8×`) hoặc phát sinh lỗi **P0/P1** vượt phạm vi lát.
  3. Trước khi gắn & đẩy bất kỳ **tag phát hành** nào (`v1.1.0`, `v1.1.1`, `v1.2.0`, …).

### 4.3 Chính sách Bản vá `1.x.z` (Patch Releases)

- Chỉ mở khi có lỗi P0/P1 bảo mật, rò tài nguyên, hoặc hồi quy hành vi `1.x`.
- Giữ 100% hợp đồng §1 (không thêm API, không đổi mã/opcode/lock); chỉ cần 1 sóng 2 Pha gọn (Pha 1 vá + test hồi quy → Pha 2 3-OS + `vis-diff 100k` + báo cáo `R<n>`) → A0 cắt tag `v1.x.z`.

### 4.4 6 Bất biến Vận hành & Ngưỡng Sức khoẻ Vĩnh viễn

| Bất biến / Chỉ số | Nguồn luật | Ngưỡng cứng |
|---|---|---|
| Tách vai `[ST-00]` (docs/quản trị) ↔ `[ST-###]` (mã) | `VD-279` | Tuyệt đối 100% commit |
| Điều độ khung giờ DeepSeek Cao/Thấp điểm (tải nặng 0-LLM vào giờ cao điểm) | `VD-287` | Theo `AGENTS.md` §5 |
| Vòng đời nhánh/worktree & chống phình test binary | `VD-288`, `VD-290` | ≤ 8 worktree, dọn 24h, **R8 ≤ 40** (`vis-cli/tests ≤ 15`), đĩa > 10 GB |
| Cấm VS3-HOLD lặp, cấm rustdoc tay, cấm đuổi hash `HEAD` | `VD-419` §2 | ≥ 3/4 luồng giá trị thật mỗi sóng; 23/23 crate rustdoc khoá ở `bin/vis-dev` |
| Cấm chạy bench song song gate/fuzz | `VD-439` Q4 | Bench/profile luôn chạy tuần tự khi `loadavg < 2,0`, 0 ca hồi quy > +2,0% |
| Luật 2 Pha Pre-Freeze & Chất lượng mã lõi | `VD-444` §2, R1..R10 | **0 `unsafe`**, **5 tầng DAG / 0 cạnh cấm**, `vis-diff 100k lech = 0`, `R1 ≤ 1.500` (mềm < 1.000), `BLOCK_COUNT = 31` (chỉ tăng có chủ đích) |
