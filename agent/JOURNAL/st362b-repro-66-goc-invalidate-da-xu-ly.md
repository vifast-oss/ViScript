<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-362b — Repro-first `#66` góc MỚI: `didChange` invalidate cache completion — **đã xử lý (đúng thiết kế)**, `#66` GIỮ MỞ

- **Nhánh** `plan/st362b`, worktree `/home/ps/viswt/st362b`, HEAD
  `9ddced922f419729b99255a644b370fc729acb55` (`[ST-00] VD-384: chot Song 50 ... + VD-385 mo Song 51`).
  Nền giao `main` `ac0918ac80bed794adde27194494e7290f80061b` là **con trực tiếp** của HEAD
  (`ahead 0 / behind 1`, `merge-base = HEAD`). `git status --porcelain` rỗng,
  `git diff --stat main...HEAD` rỗng ⇒ **0 dòng mã sản phẩm**. **Không** đụng repo chính, **không**
  merge/push/tag/rebase.
- **Lane** (R7 — log nằm **ngoài repo**): `/home/ps/vislogs/st362b-evidence-66-invalidate.log`
  (bằng chứng audit mã, **không build nặng/ssh**), gate `/home/ps/vislogs/st362b-gate-fast.log`.
  **0 dòng mã sản phẩm**, **0 test mới**, **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40** = 38 tệp
  `crates/*/tests/` cấp 1 + 1 `vis-host-linux/tests/`; `crates/vis-cli/tests` **8/15**). **Không**
  sửa `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279 — quyền A0). **Không** chạy
  `vis-diff` (không đổi mã).
- **Môi trường**: đĩa đầu **13 G** (> ngưỡng dừng 5 G ⇒ không HOLD); `rustc 1.100.0` /
  `cargo 1.100.0` từ `/home/ps/.cargo/bin`; `TMPDIR=/home/ps/vistmp/st362b-tmp`,
  `CARGO_TARGET_DIR=/home/ps/vistmp/st362b-target` (đều **đĩa**, ngoài repo), `CARGO_BUILD_JOBS=2`.

## 1. Câu hỏi và kết quả audit (chỉ đọc mã)

Góc mới (`agent/SO-NO.md:153`): **"`didChange` có invalidate cache completion không?"** — kiểm
đường `didChange`/`AnalysisHost` có xoá cache `KetQua` theo `(uri,text)` trên thay đổi văn bản, đối
chiếu ST-354a (cache `KetQua` tồn tại, `tu_van_ban_sua` chạy lại mỗi completion).

| Vị trí @HEAD | Hành vi |
|---|---|
| `server/run.rs:144-163` | `didChange` → `sua::ap_dung(&cu,&thay_doi)` (`protocol/sua.rs:16`, full/incremental) → **`host.mo(&uri,&moi)`** khi byte đổi; `moi == cu` bỏ qua, `Err` giữ buffer cũ. |
| `analysis/host.rs:64-70` (`mo`) | Comment gốc: *"`didOpen`/`didChange` … xoá cache phân tích/module/tệp phụ của host này"*; thân: `van_ban.insert` → `dat_overlay` → **`xoa_cache()`**. `dong()` (`:73-78`) cũng gọi. |
| `analysis/host.rs:138-143` (`xoa_cache`) | **`kq_cache.clear()` + `mod_cache.clear()` + `load.xoa_cache_phu()`**. `vis-loader/src/modules/state.rs:53-55` = `cache_phu.clear()` (*"mọi thay đổi văn bản"*). |
| `analysis/host.rs:41-46,119-136` (`phan_tich`) | Cache `HashMap<uri,(text,Rc<KetQua>)>` khoá **`(uri,text)`**, trả hit chỉ khi `cu == &text`; ngược lại phân tích lại. Lớp bảo vệ thứ hai. |

**Kết luận: CÓ — invalidate đúng, kép lớp (xoá toàn bộ + soá `(uri,text)`), không rò giữa 2 host
(ST-317c). Không có stale-completion do `didChange`.** Bằng chứng hành vi có sẵn (không chạy lại):
`lsp_part2.rs:497-522` (5 `didChange` ⇒ hover byte y hệt),
`lsp_da_tep.rs:259-320` (*"cache module bị xoá đúng lúc"* / *"hover sau đổi lại phải thấy str (cache
đã xoá)"*), `lsp_incremental.rs:305-320` (hover sau đổi thấy kiểu mới), `host.rs:173-227`
(isolation 2 host).

## 2. Đối chiếu ST-354a — gap KHÔNG nằm ở invalidate

- `analysis/thanh_vien.rs:140-161` `tu_van_ban_sua` vẫn là hàm **thuần**, chèn `__vis` (`:147`),
  lex/parse/lower mỗi lần gọi; `features/goi_y.rs:227-240` gọi vô điều kiện tại `:230`, `ds_goi_y:295`
  đi đường này trước. `host.rs` **không** có cache theo `byte`.
- Re-parse sentinel là **đúng thiết kế ST-91** (`p.` cú pháp dở ⇒ HIR rỗng ⇒ chèn tên giả), và
  nằm **ngoài** cache `KetQua`. Invalidate đúng trên `didChange` ⇒ **không phải nguyên nhân** của
  68,64×. ST-354a/ST-360a vẫn đo `63,502 ms` DOT vs `0,925 ms` PLAIN, tăng tuyến tính 11→1211 dòng.

## 3. Quyết định: nhánh **"đúng thiết kế/hết hạn"** cho góc invalidate — KHÔNG sửa mã

1. **`didChange` invalidate cache `KetQua` đúng** ⇒ góc này **đã xử lý**, đề xuất A0 **đóng góc
   invalidate** (không phát sinh nợ correctness, không cần task fix riêng cho invalidate).
2. **Caveat bắt buộc**: **`#66` VẪN GIỮ `mở`** do gap hiệu năng re-parse sentinel **68,64×**
   (xác minh ST-354a/ST-360a); A0 quyết riêng (fix cache `ThanhVien` theo `(uri,text,byte)` + đổi
   chữ ký completion + test hit/miss/isolation, **chỉ `vis-lsp`**, hoặc chấp nhận chi phí dạng đúng
   thiết kế kèm caveat). Builder **không tự đóng `#66`**, không tự đổi LSP (VD-279/VD-289).
3. **Không DỪNG HOLD**: blast radius 0 dòng mã; đĩa 13 G > 5 G. Không gộp vào `#81`/`#65`/
   `#28`/`#67`; không mở/đóng nợ khác.

## 4. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` → **PASS** (`GATE_EXIT=0`, log
`/home/ps/vislogs/st362b-gate-fast.log` sha256
`a95498c6cce1cd7209f0a3de0b960e33ae05a9ea7229cf18a66ebeab008119db`; bằng chứng audit
`/home/ps/vislogs/st362b-evidence-66-invalidate.log` sha256
`cd497edfa784133e5cb7165751a2e7f58bfa439118b31c3be73d86be0ce671f1`; cả 2 kèm
`/home/ps/vislogs/st362b-sha256.txt`): fmt / clippy / R1..R10 (R8 39/40 xanh) / DAG / self-test
case âm / toolchain / release / build / doc-examples / readme-examples / báo cáo R* đều OK;
nextest **3965 run / 3965 passed / 4 skipped** (85,344 s) + doc-test 0 fail; dòng cuối
`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.

`git status --porcelain` chỉ chứa đúng tệp journal này sau khi viết (rỗng trước gate, không có tệp
nào khác sinh ra); `git diff --name-only main...HEAD` rỗng trước commit ⇒ **0 dòng mã sản phẩm**.
Chỉ commit `[ST-362b]` mang đúng tệp journal này; **không** `vis-diff` vì không đổi mã.
Đĩa cuối **9,0 G** (> ngưỡng dừng 5 G ⇒ không HOLD; có lát `st362c` chạy `cargo doc` song song).

## 5. Đề xuất A0 (tóm tắt)

**Đóng góc "`didChange` invalidate cache completion"** — mã hiện hành xoá `kq_cache`/`mod_cache`/
cache tệp phụ trên mọi `didChange` và `phan_tich` soá `(uri,text)`, có test hành vi chứng minh.
**Không đóng `#66`**: giữ `mở` do gap 68,64× của re-parse sentinel, chờ A0 quyết riêng.
