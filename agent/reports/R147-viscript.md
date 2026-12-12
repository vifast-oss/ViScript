<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R147 — Báo cáo ViScript (API xoá thư mục · bốn FastOp map/trim · đồng bộ docs)

- **Round:** R147
- **HEAD:** `cb1e4b8b` (ST-559b; ST-559 `9d95d806`; ST-558 `ac2ebbc7`; ST-557 `627f4f49`; ST-554 `6b7fabb6`; ST-556 `0e38bec7`)
- **Ngày:** 2026-12-12
- **Phạm vi:** bảy lát sau R146 — parity method `first/last/get`, đồng bộ số liệu 340, hai API xoá thư mục (API-STD 342), bốn FastOp mới (trim bitmap, `?? const`, mapbench, map_lookup, opt-bench), giữ 0 `unsafe`/VBC1=2.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`; `API-STD = 342`; 1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

### ST-553b — parity method `first`/`last`/`get`

- Khoá interp≡VM cho dạng method `xs.first()`, `xs.last()`, `m.get(k)` trong `st553_common`; khoá thêm nhánh `None`/rỗng; **không** đổi API.

### ST-555a — đồng bộ current-state

- README/CHEAT-SHEET/BLOCKED/COMPATIBILITY/thu-vien/SPEC/web về **340**; sửa `SPEC.md:14` thành “main 340 / release `v0.4.0` đóng băng 318”; docs-check **220 liên kết OK**.

### ST-554a F3 (VD-635) — bitmap BMP cho `str.trim*_matches`

- `TapBmp` 64K bit cho BMP + `Vec<char>` đã sắp cho scalar astral; chỉ dùng khi `chars > 8` **và** `s.len() > 4096` (chuỗi ngắn giữ nhị phân).
- A/B release `ps` (median 7): `trim-matches` **22→8 ms (−63,6%)**; 6 bench còn lại 0,0%; 1 test tuyến tính astral.

### ST-557a (VD-637) — `fs.remove_dir` / `fs.remove_all` (API 340→342)

- `remove_dir` xoá thư mục **rỗng**; `remove_all` xoá **đệ quy**; gốc phải thư mục thật, symlink bên trong bị xoá **chính nó**. Có `openat` (`unlinkat(REMOVEDIR)`, `statat(SYMLINK_NOFOLLOW)`, `VS0604` khi thoát cap), mock, wrapper CLI, dispatch, registry append cuối.
- Test `st557_fs_remove` (2 ca interp≡VM: non-empty/rỗng/tệp + symlink trong cây và ở gốc); host-parity 83→85 hàm. `vi-du/tep-walk.vis` dọn cây bằng `remove_all`.

### ST-556a F4 (VD-636) — `UnwrapOrConstInt`

- FastOp 6 lệnh `Dup; JumpIfNone; UnwrapOpt; Jump; Pop; Const(c)`; non-Option ⇒ bail giữ trap. A/B: `opt-bench` **20→17 ms (−15%)**.

### ST-558a F5 (VD-638) — gộp 10 lệnh mapbench

- `AddMapIndexInterpRemAssignToSlot` cho `acc += m[prefix + str(idx % c)]`; âm/0/tràn/miss ⇒ bail giữ trap. A/B: `mapbench` **16→5 ms (−68,8%)**; 3 unit test. Lát hẹp “Map hit trong `try_fast_index`” đo **0,0%** ⇒ hoàn nguyên.

### ST-559a F6 (VD-639) — gộp 18 lệnh map_lookup

- `MapGetInterpRemAddAssignToSlot`: dựng khoá + `m.get(k) ?? def` + cộng; hai nhánh đúng 16 bước. A/B: `map_lookup` **21→12 ms (−42,9%)**.

### ST-559b F7 (VD-640) — gộp 13 lệnh opt-bench

- `MapGetInterpAddAssignToSlot` với map/acc **local hoặc global** (`vm.globals`). A/B: `opt-bench` **17→9 ms (−47,1%)**; 2 test local/global.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại ST-556/557/558/559/559b (smoke **132/132**, host-parity **13/13**) |
| `vis-diff` 100000 | **lech=0** ×6 lát: F3 72,7 s · F4 71,0 s · ST-557 69,9 s · F5 69,4 s · F6 70,6 s · F7 69,0 s (seed `3523158054`) |
| Test đích | `trim` 27 ca; `st557_fs_remove` 2 ca; `fast_*` 7 ca (tách `vm/tests_fastops.rs` giữ R1) |
| `api_std_khop_code` | **PASS** (API-STD 342 khớp registry) |
| Docs | `vis-docs-check` **220 liên kết**, 68 tệp archive |

## 3. Việc đã xong

- 2 API mới (342 hàm/26 module) + 4 FastOp (F3..F7), tất cả **không** bump VBC1.
- 7 test đích mới; host-parity mở rộng 85 hàm; test VM tách tệp giữ R1.
- Đồng bộ docs 340→342 + ngữ nghĩa `remove_dir/remove_all` + ví dụ dọn cây.

## 4. Sổ nợ

- SO-NO giữ **252 = 6 mở / 241 đóng / 0 VS3 / 4 không làm / 1 điều hướng**; còn mở **#225, #234, #235, #237, #249, #250**.
- #250 vẫn chỉ chặn phần hẹp ctor trực tiếp `Box[dyn]`.

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=342/26; 1 dependency ngoài (`regex-lite`).
- Review cặp `VD-511`: fs.remove_dir (Iceman+Muse đồng thuận GO, Muse nêu 4 điểm cứng đã vá đủ), mapbench (hai báo cáo độc lập, phiên chính đo lại 0,0% cho lát hẹp và chọn lát fusion).
- Mọi lát chạm VM/runtime: `gate --fast` + `vis-diff 100000`; `psvn`/3-OS hoãn tới Pha Phát hành (`VD-618`). Sự cố `/tmp` đầy đĩa (`Disk quota exceeded` ở `vis-up`) đã xử lý bằng dọn cache tạm, không phải lỗi logic.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo (ưu tiên):
  1. Audit API thường dùng còn thiếu + docs chi tiết (cặp Iceman/Muse, ST-560/561).
  2. Cân nhắc thêm hàm thư viện từ kết quả audit (giữ append-cuối, test interp≡VM).
  3. Bổ sung ví dụ/cookbook cho `fs.remove_all`, `map.get`, `list.first/last`.
  4. Nợ #249/#250/#234/#237 khi có thiết kế.

## Phụ lục kiểm chứng (ST-562, Iceman + Muse)

- HEAD thật khi kiểm: `0034d207` (sau các commit docs R147); số smoke lúc đó **138/138** (R147 ghi 132 tại head `cb1e4b8b` — đúng lịch sử, đã tăng do `vi-du/don-thu-muc.vis`).
- Nhãn `ST-554a/556a/557a/558a/559a` là **commit con** của hàng QUEUE `ST-554/556/557/558/559`; không phải task mới.
- “0 `unsafe`” = **0 unsafe block/fn/impl** trong `crates/` (grep thô còn comment/`forbid(unsafe_code)`).
- “1 dependency ngoài” = ngoài các crate workspace chỉ có `regex-lite`; 14 dep workspace nội bộ không tính.
