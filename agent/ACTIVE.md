<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-522` · **HOÀN TẤT SÓNG 125 `ST-439a..b` · `url.parse` + `url.join` · API-STD 252 · 8/8 CỔNG `ps`+`psvn` · `816` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-522` | **ỔN ĐỊNH** | Sóng 125 ghép `--ff-only` từ `plan/std-url2`; `ST-439a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/std-url2`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 252`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 125 đã hoàn tất (`VD-522` — `url.parse` + `url.join`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-522`) · [`reports/R59-viscript.md`](reports/R59-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-439a`** | **DONE** | `url.parse` map 7 thành phần (IPv6/mailto/file, port sai ⇒ `Err`) + `url.join` RFC 3986 §5.2 (merge path/remove dot, base tuyệt đối); `Ty::ResultMapStrErr`; API-STD 252. |
| **`ST-439b`** | **DONE** | Tài liệu API-STD/SPEC/CHEAT-SHEET/README/COMPAT 252 hàm + `url.parse/join`; VD-522 + 816 hàng QUEUE. |

- **API-STD**: 250 → **252 hàm**; `stdid_tests` 252/252; `api_dong_bang` 3/3; không đụng host/WASI.
- **Test**: unit 3 ca (parse, đủ 23 ca RFC §5.4, base lỗi) + CLI parity `stdlib_it/url2.rs`; 8/8 cổng.
- **Bài học**: dọn `/tmp` trước chuỗi cổng dài; test lỗi giữa chừng để lại binary copy ~33 MB/ca.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 126 (`plan/std-proc`, dự kiến)**: `proc.run(cmd, args, stdin) -> Result[map[str,str], Error]` qua `Host::ngoai_day_du`; map `{stdout, stderr, code, ok}`; timeout/allowlist do host. Sau đó mốc `v0.2.0`.
