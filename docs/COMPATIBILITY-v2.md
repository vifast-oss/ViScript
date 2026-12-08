<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hợp đồng Ổn định & Tương thích SemVer `2.x`

> **Trạng thái**: sản phẩm của `ST-414c/d` (Sóng 105, `VD-488/VD-489`) trên nền `v2.0.0-beta.1` (tag `v2.0.0-beta.1`, `061f37a9`). Cập nhật khi cắt GA `v2.0.0` (Sóng 106).
> **Phạm vi**: dòng phát hành `2.x` của ViScript (`.vis`, lệnh `vis`). ViShell (`.vish`) dùng chung hợp đồng này (VD-434).
> **Nguyên tắc nguồn sự thật**: code + test là nguồn số 1; `SPEC`/`SPEC-lex` là nguồn số 2; `agent/DECISIONS.md` là nguồn số 3. Tệp này cam kết cái gì giữ ổn định trong `2.x`, không định nghĩa lại hành vi.

## 1. Cam kết ổn định trong `2.x`

Nguyên tắc (VD-129/VD-435): **KHÔNG xoá, KHÔNG đổi tên, KHÔNG đổi nghĩa, KHÔNG tái dùng số mã/số thẻ** trong `2.x`. Thêm mới chỉ khi có VD nêu đích danh (phép cộng).

### 1.1 Thư viện chuẩn — `API-STD = 176`

- Nguồn: `agent/API-STD.txt`, sinh từ `crates/vis-types/src/stdlib.rs::FUNCS` (`StdId`). 176 hàm = **167 hàm lõi `1.0` + 9 hàm từ `v1.3.0`** (`ADR-008`, `ST-400a..d`, `VD-462`: 3 hàm `std.time` UTC + 6 hàm `std.crypto`). Chữ ký (tên nhóm, số/kiểu đối số, kiểu trả) là hợp đồng.
- **Không có `std.stream.*`** trong `FUNCS`: `stream[T]` là kiểu giá trị lõi có 9 phương thức lõi (`next`/`map`/`filter`/`take`/`skip`/`collect`/`count`/`fold`/`for_each`).
- Miễn trừ đã chốt: `Error.span` là `Span?` (Option, ST-410b/VD-477); `AnyError` là alias của bản ghi `Error` (`RecId(0)`).

### 1.2 Mã chẩn đoán — 57 mã đang phát

- Nguồn: `agent/API-CODES.txt` (sinh từ `crates/vis-diag/src/lib.rs::all_codes()`), đối chiếu `docs/SPEC.md` §7.2 qua luật R10.
- 2.x: **56 mã `1.x` + 1 mã mới `VS0708`** (`E_PKG_VERIFY` — lỗi xác minh chữ ký số/khoá tin cậy registry gói, `ST-412a`, VD-481). Số hiệu `VSxxyy` và phân loại error/warning ổn định; chuỗi giải thích không thuộc hợp đồng (§2). Không cấp lại số đã huỷ (`VS0111`, `VS0209`).

### 1.3 Bytecode VBC1 — `VERSION = 2`, 55 thẻ (0..54)

- Nguồn: `agent/API-VBC1.txt`, `crates/vis-bytecode/src/format.rs`.
- Lõi đóng băng 53 thẻ `00..52` (VD-129) + 2 phép cộng đã duyệt: `53 Format` (ST-183), `54 IndexOpt` (ST-191). `TEN_THE: [&str; 55]`, `SO_THE = 55`. Không tái dùng số thẻ.
- **VBC1 `VERSION = 2`** giữ từ `ST-246`/`VD-244` (thêm `type_id` cho `NewRec/NewEnum`); **không** bump `VERSION` ở ST-413a. Cache cũ tự vô hiệu qua nhãn `PHIEN_BAN`/khoá cache (`ST-413a` re-pin cache), không đọc chéo.

### 1.4 ABI plugin — `VIS_PLUGIN_ABI_V2 = 2` (tương thích V1)

- `crates/vis-plugin-abi/src/lib.rs`: `VIS_PLUGIN_ABI_V1 = 1`, `VIS_PLUGIN_ABI_V2 = 2` (`ST-412b`, VD-481/VD-483). Host chấp nhận plugin khai báo ABI V1 hoặc V2; không sửa giá trị V1, không đổi chữ ký bản ghi/kiểu giá trị plugin V1 trong `2.x`. ABI mới phải là hằng số mới, song song.

### 1.5 Khóa phiên bản `vis.lock` — `LOCK_PHIEN_BAN = 3`

- `crates/vis-loader/src/lock_meta.rs`: `LOCK_PHIEN_BAN = 3` (`ST-409c`/`ST-410a`/`ST-412a`, VD-475/477/481). Lock v2 được nâng lên v3 an toàn; `vis migrate --write` sinh/cập nhật `vis.lock` v3. Trường mới v3: `manifest_hash`, `sig`, `checksum_db`, `deps`. Không giảm phiên bản trong `2.x`.

### 1.6 Mã thoát CLI — `0 / 1 / 2 / 101 / 130`

Giữ nguyên ý nghĩa 1.x (xem `COMPATIBILITY-v1.md` §1.6). Không thêm mã thoát mới trong `2.x` mà không có VD.

### 1.7 Mô hình quyền & sandbox

- Mặc định **strict-caps bật** khi chạy chương trình (`ST-409b`/`ST-409e`, `#33`, VD-475–VD-477): truy cập tài nguyên nhạy cảm cần `cap[Dir/Net/Env/Proc]` được cấp tường minh (`--cap`/`--grant`/`--sandbox`). `--no-strict-caps` chỉ để tương thích có kiểm soát.
- `cap[Dir/Net/Env/Proc/File/Term]` giữ cơ chế 1.x; vi phạm `[quyền]` ⇒ `VS0604` (exit `2`).

### 1.8 Name policy & an toàn định danh

- `NamePolicy::Strict` bật mặc định (`ST-409b`/`ST-409e`, `#143`, VD-475–VD-477): ký tự điều khiển/định dạng Unicode trong định danh bị từ chối (`VS0301` đồng nhất theo chính sách tên). Chế độ nới lỏng chỉ khi có cờ tường minh.

### 1.9 Cú pháp/kiểu v2.0 (đóng băng nghĩa)

- `set[T]` literal `set{...}` (`ST-410c`/`ST-410d`, VD-477–VD-479) — 8 phương thức (`len/has/add/remove/union/intersect/diff/to_list`).
- `stream[T]` lazy (`ST-412b`/`ST-412e`, VD-481–VD-484) — 9 phương thức lõi (`next`/`map`/`filter`/`take`/`skip`/`collect`/`count`/`fold`/`for_each`).
- `dyn Trait` + `list[dyn Trait]` dispatch vtable 0-unsafe (`ST-412c`/`ST-412f`, VD-484–VD-486).
- `Error.span` có kiểu `Span?` (Option), truy cập an toàn bằng `e.span?.to_str()` (`ST-410b`, VD-477; `vis migrate` tự viết lại `.span` → `.span?.to_str()`).
- `chan(0)` rendezvous + wait-set drain (`ST-409f`, `#71`/`#72`, VD-477); M:N `StealPool` + `SendValue`/`SharedChan` + `CycleTracker` 0-unsafe (`ST-411a..e`, `#12`, VD-479–VD-482); vòng tham chiếu cục bộ được thu hồi (không rò).
- `size_of::<Value>() == 32` (ổn định).

### 1.10 Bộ công cụ di trú & gói

- `vis migrate [--dry-run|--write] [--json]` (`ST-412d`/`ST-412f`, VD-484–VD-486): đúng **5 luật** `V2-ERRSPAN`, `V2-CAPS`, `V2-SET`, `V2-CHAN0`, `V2-LOCK` (idempotent).
- `vis.toml` + MVS + `vis.lock` v3 + Ed25519 ký + SumDB transparency-log fail-closed (`ST-409c`/`ST-410a`/`ST-412a`, ADR-013, VD-475/477/481).

## 2. Không cam kết ổn định

Giữ nguyên như 1.x (§2 `COMPATIBILITY-v1.md`): định dạng cache `.visc`/nhãn `PHIEN_BAN`/bảng phụ, chi tiết chuỗi chẩn đoán phi-mã, thứ tự duyệt `Map` nội bộ, chi tiết định dạng `vis fmt` (chỉ cam kết idempotent + mã thoát), biểu diễn nội bộ `Value`/vtable.

## 3. Ghi chú chuyển từ 1.x

- Điểm phá vỡ tương thích và cách xử lý: xem `docs/MIGRATION-v1-to-v2.md`.
- Các mục VS3 đã đóng trong 2.0: `#109a/#116` (VS07xx, ST-409b), `#113` (TEN_THE build-assert, ST-409b), `#143` (`NamePolicy::Strict` mặc định, ST-409b/e), `#33` (strict-caps mặc định, ST-409b/e), `#115` (SemVer chặt, ST-409c), `#71/#72` (chan(0)/wait-set drain/M:N, ST-409f/ST-411a..e), `#12` (CycleTracker, ST-411c/e). `#118/#119` giải quyết một phần có kiểm soát (registry git+http, Ed25519, SumDB, lock v3) — phần còn lại (mạng nâng cao, index ký toàn phần) theo dõi tiếp.
