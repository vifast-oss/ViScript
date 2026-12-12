<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R145 — Báo cáo ViScript (docs SQLite/Net/FS · perf HashIndex/listbench · soundness generic)

- **Round:** R145
- **HEAD:** `29261027` (ST-538a; ST-549a `072ec820`; ST-546a `209db10e`; ST-543a `d270593c`; docs `b851f43e`)
- **Ngày:** 2026-12-12
- **Phạm vi:** sáu lát liên tiếp — tài liệu sử dụng SQLite/Net/FS (ST-545/547/548), fast-path `HashIndex::xoa` (ST-543), soundness generic upcast (ST-546), suy instantiation ctor generic đóng #252 (ST-549), ghim Tier B #250 (ST-534), cổng smoke khối ```python (ST-541), fusion VM `listbench` (ST-538 F1).
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`; `API-STD = 337`; 1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

### ST-545/547/548 — tài liệu sử dụng (VD không đổi API)

- `docs/thu-vien-chuan.md`: thêm **§4.10 SQLite** (open/execute/query/RowSet/`SqlValue.Null()`/journal_mode/Err), **§4.11 Net & HTTP** (loopback, timeout 1000/5000 ms, EOF `Ok("")`, trần 8 MiB, `HttpResp`, `get` theo redirect ≤5 còn `get_resp`/`request`/`post*` không), mở rộng **§4.4 FS/path** (walk bỏ symlink trong nhưng theo root, glob, copy đích tồn tại ⇒ Err, write_bytes kiểm hết phần tử, 6 hàm path).
- `CHEAT-SHEET` + `docs/SPEC.md` + bảng module: bổ sung tên/ngữ nghĩa còn thiếu; mọi khối ```python đã **chạy thật** interp≡VM (SQLite in-memory, mock TCP/HTTP 8765, cây `demo-fs`).

### ST-543a (VD-628) — `HashIndex::xoa` xoá-phần-tử-cuối

- Fast-path `cuoi = i + 1 == sau.len()`; chỉ chạy hai vòng dịch chỉ số khi `!cuoi`; giữ **một điểm thoát** (bản `return` sớm hồi quy interp +4,7% ở control tăng dần nên loại).
- A/B: drain giảm dần 20k **map 371→21 ms (−94,3%)**, **set 353→13 ms (−96,3%)**; VM ≈ −95%; control tăng/ngẫu nhiên ~0%; 2 unit test mới.

### ST-546a (VD-629) — soundness generic upcast

- `coerce` thêm `generic_family()` so `(tên, đối số)` của Record/Enum instantiation + `TypeRef` generic; khác đối số ⇒ `VS0412` "đối số generic khác nhau" thay vì hạ base `{error}` wildcard. `Tuple`/`cap` không bị ảnh hưởng.
- Sửa lỗi `check` xanh rồi trap `VS0501` cho `let b: Box[dyn Base] = wrap(M(...))`; 4 ca `st546_generic_sound`; tách `la_kieu_khoa_hop_le` sang `hop_khoa.rs` giữ R1.

### ST-549a (VD-630, đóng #252) — ctor generic suy instantiation

- `goi.rs`: `suy_inst_rec_tu_truong`/`suy_inst_enum_tu_bien` + `hop_generic_ha`; bind `T` từ field đã hạ, đệ quy record lồng, int-literal tại vị trí float nâng `Float`, xung đột **first-wins** để tyck chối đúng field.
- Pass sibling `viet_lai_record_generic` nâng lại id sau khi literal int→float (`Hop[int]→Hop[float]`), giữ `[Hop(v:1.0), Hop(v:1)]` xanh; 5 ca `st549_ctor_infer`; #252 **đóng**.

### ST-534a + ST-541a

- 4 test `st534_dyn_neg250` ghim Tier B #250 (`Box[N]→Box[dyn]`, `map[dyn,…]`, `set[dyn]` âm; `map[str,dyn]` dương).
- `test/doc-python-smoke.py`: `vis check` **25/25** khối ```python trong `docs/*.md`, hook `vis-dev check` — bù lỗ cổng QD chỉ nhận ```vis.

### ST-538a (VD-631) — fusion VM `listbench`

- FastOp RAM `IncGlobalListIndexLocalConst` cho 9 lệnh `xs[i] = xs[i] + c` trên ô global; **không bump VBC1**; bail trước mọi ghi khi âm/OOB/tràn/global None/không list/không Int/`has_writeback`/có đích nhảy giữa chuỗi; `take()` + `Rc::make_mut` giữ COW.
- A/B release `ps`: bản ×20 **259→134 ms (−48,3%)**, canonical **13→6 ms (−53,8%)**; control `fib_rec/sieve/mapbench/writebench/stream_pipeline/set_ops` trong nhiễu (±2%); 4 unit test mới.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `29261027`; smoke 126/126; doc-python-smoke 25/25 |
| `./vis-dev check` | **PASS** (readme 11/11, doc-examples, R1..R10) |
| `vis-diff` 100000 | **lech=0** các lần: ST-543 (68,1 s), ST-546 (70,0 s), ST-549 (68,0 s), ST-538 (71,7 s); seed `3523158054` |
| `lang_it` | **649 passed** (+4 ST-534, +5 ST-549, +4 ST-546) |
| `stdlib_it` / `types_it` | **351** / **221 passed** |
| `vis-docs-check` | **OK** (215 liên kết / 58 tệp) |
| A/B perf | `set_ops` drain −94…−96%; `listbench` VM −48% |

## 3. Việc đã xong

- Docs: §4.4/§4.10/§4.11 + CHEAT-SHEET/SPEC/web (§331→337 cho math từ R144 giữ nguyên).
- `hash_index.rs` fast-path; `hop.rs` generic-family + `hop_khoa.rs`; `goi.rs` ctor inference + sibling pass.
- 4 test ST-534, 4 test ST-546, 5 test ST-549, 4 unit VM ST-538; `test/doc-python-smoke.py` + hook `vis-dev`.
- Ghi sổ: VD-628..631; QUEUE 1084 hàng; SO-NO **252 = 6 mở / 241 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.

## 4. Sổ nợ

- **252 = 6 mở / 241 đóng / 0 VS3 / 4 không làm / 1 điều hướng** (đóng #252 ở ST-549a).
- Còn mở: **#225**, **#234**, **#235**, **#237**, **#249**, **#250**.
- #250 vẫn mở phần hẹp (ctor trực tiếp `Box[dyn]` được nhận; ST-546 chặn coerce họ generic khác đối số).

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=337/26; 1 dependency ngoài (`regex-lite`).
- Review cặp `VD-511`: ST-543 (Iceman+Muse cùng LÀM, Iceman đo), ST-546/ST-549 (Iceman+Muse blueprint độc lập), ST-538 (Beam+Muse blueprint, A/B do phiên chính đo), ST-534/545/547/548 (Muse audit + Iceman/Muse đối chiếu).
- Mọi lát chạm compiler/runtime/VM: `gate --fast` + `vis-diff 100000`; `psvn`/3-OS hoãn tới Pha Phát hành (`VD-618`).

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo (ưu tiên):
  1. **i18n phase 1** (không mở `VIS_LANG`): catalog mã lỗi + `vis explain --lang vi|en|ja` + test.
  2. Tài liệu sử dụng sâu hơn: `vi-du/` cho net/http/fs/sqlite; smoke chạy thật có mock.
  3. Perf F2: đọc `tong = tong + xs[i]` (6 lệnh) nếu A/B còn ≥5%; audit `mapbench`/`writebench`.
  4. Nợ #249/#250/#234/#237 khi có thiết kế; #225/#235 giữ.
