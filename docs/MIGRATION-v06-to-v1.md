<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp ViScript `v0.6` → `v1.0`

> **Trạng thái**: hướng dẫn phát hành cho dòng `1.x` đang feature-freeze theo [`COMPATIBILITY-v1.md`](COMPATIBILITY-v1.md). Tag annotated `v1.0.0-rc1` đã có trên origin (`VD-439`, `ST-309` = `DONE`); `v1.0.0` GA do A0 ký chốt. Áp dụng cho dự án đang dùng `v0.5.5` hoặc `v0.6.0`.
> **Đọc nhanh**: nâng cấp **không cần sửa mã nguồn**. Cache `.visc` tự hết hiệu lực, API đóng băng giữ nguyên, tính năng mới là tuỳ chọn.

## 1. Tóm tắt thay đổi

| Khía cạnh | `v0.6.0` | `v1.0.0-rc1` / `v1.0.0` | Việc cần làm |
|---|---|---|---|
| Mã `.vis` / `.vish` | chạy được | chạy y hệt (100% tương thích nguồn) | **Không có** |
| Cache `.visc` | nhãn `PHIEN_BAN` `0.6.0+…` | nhãn `PHIEN_BAN` `1.0.0-rc1+…` | **Không có** — artifact cũ tự vô hiệu |
| Thư viện chuẩn | 167 hàm | 167 hàm | Không có |
| Mã chẩn đoán | 56 mã `VSxxyy` | 56 mã `VSxxyy` | Không có |
| Bytecode VBC1 | 53 opcode nền + 2 thẻ cộng | giữ nguyên, kể cả `Span.file_id` | Không có |
| Plugin | `VIS_PLUGIN_ABI_V1 = 1` | `VIS_PLUGIN_ABI_V1 = 1` | Không có |
| `vis.lock` | `LOCK_PHIEN_BAN = 2` | `LOCK_PHIEN_BAN = 2` | Không có (khoá mức thấp hơn tự nâng) |
| Tính năng Sóng 69 | `int()`/`float()`, `Shape.Circle(r)`, completion LSP sau `.` **đã có từ `0.6.0`** | giữ nguyên, không đổi cú pháp | Tuỳ chọn, không bắt buộc |
| 16 mục VS3 | hoãn | hoãn chính thức `v1.1+`/VS4 | Đừng giả định đã có |

Nguyên tắc nguồn sự thật: code + test là nguồn số 1, `SPEC`/`SPEC-lex` là nguồn số 2, `agent/DECISIONS.md` là nguồn số 3. Tệp này **không định nghĩa lại** hành vi; nó chỉ tóm tắt cái đã chốt trong [`COMPATIBILITY-v1.md`](COMPATIBILITY-v1.md) và [`CHANGELOG.md`](../CHANGELOG.md).

## 2. Trước khi nâng

```bash
vis --version                 # bản đang dùng, ví dụ 0.6.0
vis version --json            # cùng phiên bản, dạng máy đọc được
vis cache --path              # tuỳ chọn: biết thư mục cache hiện tại
```

Ghi nhớ 3 điều **không nên phụ thuộc** (được phép đổi trong `1.x`, xem `COMPATIBILITY-v1.md` §2):

- layout nhị phân của tệp cache `.visc` và nhãn `PHIEN_BAN`;
- câu chữ giải thích đi kèm mã `VSxxyy` (chỉ dựa vào **mã** và mức `error`/`warning`);
- thứ tự lặp của `Map` và định dạng text của `vis fmt`.

Script/CI nên phân nhánh theo bảng mã thoát `0 / 1 / 2 / 101 / 130` (`COMPATIBILITY-v1.md` §1.6) và mã `VSxxyy` (§1.2), không so khớp toàn văn thông điệp.

## 3. Cache tự vô hiệu — không cần dọn tay

`crates/vis-loader/src/cache.rs` đặt `PHIEN_BAN` bằng `CARGO_PKG_VERSION` cộng các nhãn logic; tại mốc này giá trị bắt đầu bằng `1.0.0-rc1+` và mang nhãn `v100-rc1-2026-11-30` (`ST-386a`/`VD-435`). Khoá cache (`khoa_cache_ghim`) được re-pin theo nhãn mới, còn `VERSION` VBC1 lõi, `API-STD`, `API-CODES` và `VIS_PLUGIN_ABI_V1` **không đổi**.

Hệ quả: mọi artifact `.visc` sinh bởi `0.6.0` tự hết hiệu lực khi chạy bằng `1.0.0-rc1`/`1.0.0`. Người dùng **không cần** xoá thu công; lệnh dưới đây chỉ là tuỳ chọn khi muốn dọn sạch:

```bash
vis cache --clear             # tuỳ chọn; không bắt buộc để nâng cấp
```

Hai cơ chế tự nâng khác:

- `vis.lock` có `phien_ban < LOCK_PHIEN_BAN (2)` được bổ sung `version_req` cho từng gói rồi ghi lại ở mức `2`; khoá mức `2` giữ nguyên qua mọi patch/minor.
- Plugin biên dịch cho `VIS_PLUGIN_ABI_V1 = 1` chạy được trên `rc1`, `1.0.0` và mọi `1.x` (ABI mới, nếu có, sẽ là hằng số song song).

## 4. API đóng băng — y hệt `v0.6.0`

| Hạng mục | Số cam kết | Nguồn kiểm chứng |
|---|---|---|
| Thư viện chuẩn | **167** hàm (tên, số/kiểu đối số, kiểu trả) | `agent/API-STD.txt`, `crates/vis-types/src/stdlib.rs::FUNCS` |
| Mã chẩn đoán | **56** mã `VSxxyy` đang phát | `agent/API-CODES.txt`, `crates/vis-diag/src/lib.rs::all_codes()` |
| Bytecode VBC1 | **53 opcode nền** + 2 cộng đã duyệt (`Format` thẻ `53`, `IndexOpt` thẻ `54`) = 55 thẻ; mỗi span mang `Span.file_id` | `agent/API-VBC1.txt`, `crates/vis-bytecode/src/format.rs` |
| Plugin ABI | `VIS_PLUGIN_ABI_V1 = 1` | `crates/vis-plugin-abi/src/lib.rs` |
| Khoá phiên bản | `LOCK_PHIEN_BAN = 2` | `crates/vis-loader/src/lock_meta.rs` |
| Mã thoát CLI | `0 / 1 / 2 / 101 / 130` | `docs/COMPATIBILITY-v1.md` §1.6 |
| Mô hình quyền | `cap[Dir/Net/Env/Proc]` (cộng `File`/`Term` theo cùng cơ chế) | `docs/SPEC.md` §5/§6 |

Trong feature-freeze `1.x`, mọi mục trên chỉ được **cộng** thêm khi có VD nêu đích danh; không xoá, không đổi tên, không đổi nghĩa, không tái dùng số mã/số thẻ. Chi tiết: `COMPATIBILITY-v1.md` §1 và §4.2.

Một miễn trừ đã chốt cần nhớ khi viết công cụ: trường `span` của bản ghi lỗi std là **[không ổn định]** (`VD-231`), và `AnyError` là alias của bản ghi `Error` (`RecId(0)`), không phải dạng `{error}`.

## 5. Tính năng Sóng 69 — đã có từ `v0.6.0`, giữ nguyên ở `v1.0` (mới nếu lên từ `v0.5.5`)

Không yêu cầu sửa mã cũ; các mục dưới chỉ để biết chỗ dựa khi nâng cấp và khi dùng extension.

### 5.1 Ép kiểu `int()` / `float()` (`ST-380a`, `VD-423`)

```text
print(int(3.9))          # 3   (float → int, cắt về 0)
print(float(3))          # 3
print(int(true))         # 1
```

Nhận `int`, `float`, `bool`; `str` ⇒ `VS0412`; kết quả tràn miền hoặc `NaN` ⇒ `VS0507`. Bản `0.6.0` đã có hai hàm này, `1.0.0-rc1` giữ nguyên và gia cố thêm ca diff `int`/`float` trong kiểm chứng phát hành (`ST-386b`).

### 5.2 Pattern enum có tiền tố `Shape.Circle(r)` (`ST-380b`)

```text
let hinh = Shape.Circle(2.0)
match hinh:
    Shape.Circle(r): print(r)
    Shape.Empty: print(0)
```

Dùng được trong `match`, `if let`, `while let`. Dạng cũ `Circle(r)` vẫn nhận được 100% (tương thích ngược); đây là cú pháp cộng thêm, không thay thế.

### 5.3 Completion LSP sau `.` (`ST-380c`)

`vis lsp --stdio` gợi ý phương thức của `std.str`/`list`/`map` ngay sau dấu `.`, lấy từ `vis_hir::stdlib::FUNCS`. Extension VS Code ở `editors/vscode/` dùng client này; xem phần cài đặt ở §7.

## 6. Hoãn sang `v1.1+` / VS4 — đừng thiết kế theo

16 mục VS3 bị **hoãn chính thức** (`VD-419` §5, chốt tại `VD-434` Q4); không mở lại dưới dạng `FIX có điều kiện VS3` trong `1.0`:

| # | Mục hoãn | # | Mục hoãn |
|---|---|---|---|
| `#12` | Async song song thật + GC, scheduler run-to-completion | `#33` | Siết mặc định toàn cục `--strict-caps` |
| `#43` | `--sandbox-check`/`--dry` chưa áp cờ | `#71` | Rendezvous `chan(0)` + wait-set |
| `#72` | Wait-set cho drain tác vụ | `#83` | TLS/HTTP2/keep-alive + nén cho `http.get` |
| `#109a` | `next_block()` trả `801` ở khối `07xx` | `#113` | `TEN_THE` chưa ràng buộc lúc biên dịch |
| `#114` | Hash nguồn VBC1 chưa đối chiếu khoá cache | `#115` | Quy ước điền `0` khi thiếu thành phần phiên bản |
| `#116` | Hệ quả của `#109a` ở khối `07xx` | `#118` | Yanked, registry mạng, chữ ký |
| `#119` | `vis.lock` chưa ghi quan hệ phụ thuộc giữa gói | `#120` | `vis test`/host suite chưa áp strict-caps |
| `#127` | ABI Landlock mới (`IOCTL_DEV`, ≥ `V5`) | `#143` | `NamePolicy::Strict` chỉ bật trong cây module |

Cùng nhóm hoãn: `ref[T]`/`weak[T]`, `dyn Trait`, `stream`/`Future` lười, `datetime`/`instant`, `vis.toml`/MVS/`sum.vifast.org`, `#31` parent-walk của `vis.lock`, và redesign worker P2b-4b. Mục nào muốn vào `1.x` phải có ADR duyệt đổi API/SPEC riêng do A0 chốt. Danh sách đầy đủ kèm diễn giải: `COMPATIBILITY-v1.md` §3.

## 7. Cài đặt, build & xác minh

Nâng cấp từ tag (thay `v1.0.0-rc1` bằng `v1.0.0` sau khi A0 ký chốt GA):

```bash
git fetch --tags
git checkout v1.0.0-rc1
cargo build --release -p vis-cli --bin vis
vis --version                          # 1.0.0-rc1 (hoặc 1.0.0 sau GA)
vis version --json
```

Đóng gói phát hành bằng `bin/vis-release`; bản GA sinh thêm `SHA256SUMS` cạnh binary và giấy phép — đối chiếu checksum trước khi phân phối:

```bash
./bin/vis-release --out-dir target/vis-release-check --force
(cd target/vis-release-check && sha256sum -c SHA256SUMS)
```

> `SHA256SUMS` và hậu tố `.exe` trên Windows là một phần của công tác đóng gói GA (Sóng 77 / `ST-388b`). Với tag `rc1` trước công tác đó, dùng `sha256sum` trực tiếp trên từng artifact. **Không tự cắt tag** `v1.0.0`: việc ký chốt phát hành thuộc A0.

Nếu là người phát triển/góp phần, chạy cổng tối thiểu sau khi đổi tài liệu hoặc mã:

```bash
./vis-dev doc-examples                  # BLOCK_COUNT = 31
./vis-dev rules                         # R1..R10 OK
./vis-dev gate --fast                   # baseline 3997/3997
```

Chạm compiler/runtime/VM thì bổ sung `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech = 0`); bản docs-only như tệp này thì **không** chạy `vis-diff`.

### VS Code extension

```bash
cd editors/vscode
npm install                             # cần vscode-languageclient
```

Rồi mở thư mục này trong VS Code và nhấn F5. Extension khai language `viscript` (`.vis`, `.vish`), grammar TextMate, client LSP gọi `vis lsp --stdio` và version `1.0.0-rc1` (sẽ là `1.0.0` ở GA). Nếu `vis` không có trên `PATH`, đặt `viscript.serverPath` tới binary đã build ở bước trên. Completion sau `.` và chẩn đoán đa tệp (`Span.file_id`) hoạt động qua cùng phiên LSP.

## 8. Checklist & xử lý sự cố

- [ ] `vis --version` và `vis version --json` trả đúng phiên bản đích.
- [ ] Mã `.vis` cũ chạy không đổi; không cần sửa nguồn khi nâng `0.6.0 → rc1 → 1.0.0`.
- [ ] Script/CI chỉ dùng mã thoát và mã `VSxxyy`, không so khớp câu chữ chẩn đoán hay thứ tự `Map`.
- [ ] `./vis-dev doc-examples` giữ `BLOCK_COUNT = 31`, `./vis-dev rules` PASS, `./vis-dev gate --fast` xanh.
- [ ] Không tự tag; GA do A0 quyết.

Nếu hành vi nhìn có vẻ "cũ" sau khi nâng: đó gần như chắc chắn là artifact cache đã tự hết hiệu lực chưa được sinh lại — chạy lại lệnh, và tuỳ ý `vis cache --clear` rồi chạy lại. Nếu gặp lỗi `VS0412` khi ép kiểu chuỗi hoặc `VS0507` ở biên `int()`/`float()`, xem §5.1; nếu cần tính năng đang hoãn, xem §6 trước khi mở issue.

## 9. Tham chiếu

- [`COMPATIBILITY-v1.md`](COMPATIBILITY-v1.md) — hợp đồng ổn định `1.x` (đóng băng §1, không cam kết §2, hoãn §3, nâng cấp §4).
- [`SPEC.md`](SPEC.md) / [`SPEC-lex.md`](SPEC-lex.md) — hành vi chuẩn tắc và từ vựng.
- [`CHANGELOG.md`](../CHANGELOG.md) — mục `v1.0.0-rc1` và `v0.6.0`.
- [`docs/README.md`](README.md) — chỉ mục tài liệu; [`editors/vscode/README.md`](../editors/vscode/README.md) — extension VS Code.
