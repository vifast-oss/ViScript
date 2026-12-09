<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-534` · **HOÀN TẤT SÓNG 136 `ST-450a..b` · `json.pointer/merge_patch` · API-STD 287/24 module · 8/8 CỔNG · `839` QUEUE · SÓNG 137 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-534` | **ỔN ĐỊNH** | Sóng 136 ghép `--ff-only` từ `plan/std-json-patch`; `ST-450a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-json-patch`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 287`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 136 đã hoàn tất (`VD-534` — `json.pointer` + `json.merge_patch`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-534`) · [`reports/R70-viscript.md`](reports/R70-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-450a`** | **DONE** | `json.pointer` (RFC 6901) + `json.merge_patch` (RFC 7386); khoá chứa `.`/rỗng truy cập được; `Null` trong patch ⇒ xoá; API-STD 287/24. |
| **`ST-450b`** | **DONE** | Tài liệu API-STD 287/24 + pointer/merge_patch; VD-534 + 839 hàng QUEUE. |

- **API-STD**: 285 → **287 hàm**, 24 module; `stdid_tests` 287; `stdlib_ty` 287; `api_dong_bang` 3/3.
- **Test**: 2 unit core (pointer/merge RFC) + CLI parity interp ≡ VM; 8/8 cổng `ps`+`psvn` @ `b113a23e`.
- **Bài học**: `json.decode` trả enum `Json` qua `decode_strict_boc`; core test phải dùng đúng cửa đó, không dùng `json::decode` thô.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 137 (`plan/std-csv-delim`, đang chạy)**: `csv.parse_with`/`csv.encode_with` delimiter tuỳ chỉnh, API-STD 289/24.
