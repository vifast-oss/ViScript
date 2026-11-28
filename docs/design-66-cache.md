<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Thiết kế: cache `ThanhVien` trong `AnalysisHost` cho fix `#66`

> **Trạng thái: ĐÃ FIX (ST-364a / VD-390).** Thiết kế dưới đây đã được hiện thực và merge vào
> `main` tại `6450bb33`; tài liệu này vẫn là **docs-only**, **không** chứa mã sản phẩm.
> Mã do `ST-364a` thực hiện ở lane khác (`crates/vis-lsp/**`); `ST-365c` **không** đụng `crates/`,
> không merge/push/tag. Nguồn sự thật: `agent/DECISIONS.md` **VD-389** (dòng 5164–5172) và
> **VD-390** (dòng 5175–5184: chốt Sóng 53, HEAD `6450bb33`, gate **3969/3969**, đóng `#66` bằng
> FIX THẬT), `agent/QUEUE.md`, và các log bằng chứng nêu dưới đây. Phần caveat (§4) giữ nguyên.

## 1. Vấn đề

`textDocument/completion` sau dấu `.` đi theo đường:

```text
server/run.rs:185-190
  ├─ host.phan_tich(&uri)                     → Rc<KetQua>   (đã cache theo (uri, text) — ST-283)
  └─ goi_y::tra_loi_completion(&kq, byte, &id)                (chữ ký public, giữ nguyên)
       └─ ds_goi_y(kq, byte)                                  (chữ ký public, giữ nguyên)
            └─ goi_y_thanh_vien(kq, byte, tien_to)  goi_y.rs:227-241
                 └─ thanh_vien::tu_van_ban_sua(&kq.text, byte)  thanh_vien.rs:143-161
                      ├─ chèn sentinel "__vis" tại byte
                      ├─ vis_syntax::lex  +  vis_syntax::parse_voi
                      ├─ vis_types::lower_into (Symbols + TypeTable mới)
                      └─ gom(...) → ThanhVien
```

`p.` một mình là cú pháp dở nên HIR gốc trống; sentinel làm cây hợp lệ rồi mới lấy thành viên
(ST-91/VD-110). **Chi phí nằm ở chỗ đường này chạy lại toàn bộ lex/parse/lower trên toàn văn bản
cho mỗi lần completion**, dù cache `KetQua` của host đã hit.

### 1.1 Bằng chứng đo được

| Ca (cùng một `(uri, text, byte)`) | Median | Min | Max | Kết quả |
|---|---|---|---|---|
| Completion sau `.` (`DOT`, 6 lần) | **63,502 ms** | 58,037 ms | 181,737 ms | `['hien', 'ten', 'x']` |
| Completion thường (`PLAIN`, 6 lần) | **0,925 ms** | 0,899 ms | 0,990 ms | `['panic', 'print', 'pub']` |

**Tỷ lệ 68,64×**; `all_equal_result=True` ở cả hai nhóm ⇒ đây là **gap hiệu năng, không phải
sai kết quả**. Năm lần `DOT` sau lần lạnh vẫn 58–64 ms, **không giảm dần** ⇒ không có cache hit
trên đường sentinel.

Nguồn: `/home/ps/vislogs/st354a-repro-66.log` (sha256
`137aa08f2e41fa76cc4c17fe9f4e9842ac620ba782bdcd729c8139e0d99d1ce8`, driver
`6bf335a4…13d`) và `/home/ps/vislogs/st360a-evidence-66.log` (sha256
`8e04ada7b0024e0dfaf430ef68356f347a67e7e8e41bb30de604db04ff49e363`). Log đối chứng
`st354a-repro-66b.log` (sha256 `143d51c4…a824`) cho thấy latency tăng gần tuyến tính theo số
dòng: 11 → 161 → 611 → 1211 dòng cho 1,224 → 12,105 → 43,760 → 83,121 ms trong khi kết quả
không đổi.

Trạng thái nợ: `#66` **GIỮ MỞ** qua VD-370/372/376/378/380/382/386; VD-389 chuyển từ repro
sang **tài trợ sửa thật** (Sóng 53, chế độ Phát triển Kiến trúc VD-289). **VD-390 đã đóng `#66`
bằng FIX THẬT** — số đo sau fix ở §1.2.

### 1.2 Số đo thực sau fix (ST-364a, VD-390)

| Ca | Trước fix — baseline `f48930ce` | Sau fix trên branch (`f48930ce` + fix) | Sau fix trên cây gộp (`main` `6450bb33`) |
|---|---|---|---|
| `DOT` median | **15,480 ms** | **0,384 ms** | **0,470 ms** |
| `PLAIN` median | 0,278 ms | **0,239 ms** | 0,366 ms |
| Tỷ lệ `DOT`/`PLAIN` | **55,73×** | 1,61× | **1,28×** |

**Số chốt**: DOT median **15,48 → 0,384 ms (branch) / 0,470 ms (cây gộp)**; PLAIN **0,239 ms**;
ratio **55,73 → 1,28**. Kết quả `['hien', 'ten', 'x']` / `['panic', 'print', 'pub']` và
`all_equal_result=True` không đổi ở mọi ca ⇒ fix hiệu năng, **không đổi ngữ nghĩa**. Mục tiêu §2
(đưa DOT về xấp xỉ mức `PLAIN`) đã đạt: 0,384/0,470 ms so với 0,239/0,366 ms.

- Baseline trước fix: `/home/ps/vislogs/st364a-baseline-66.log` (sha256
  `f34fce38c2e792b460c33000cdbdb9ec4aab4d25c530d28d5fe21e17db14f3f3`).
- Sau fix trên branch: `/home/ps/vislogs/st364a-after-66.log` (sha256
  `dd7498052ceae62f471ad3767a0a30a4353b0dca19e78bda411a96532ebbc7dc`).
- Sau fix trên cây gộp (log chốt): `/home/ps/vislogs/final-main-st364a-after-66.log` (sha256 hiện
  tại `daa57d22bdd1a548de462657c7577e88a14a4aed84b5dcb655903993b49d5f33`).
- **Merge** `6450bb33`. Gate cuối `/home/ps/vislogs/final-main-st364a-fix-gate.log`:
  **3969 passed / 4 skipped** (baseline mới theo VD-390; cũ 3965). **vis-diff 100k được miễn** vì
  fix chỉ đụng `crates/vis-lsp/**`, không compiler/runtime/VM (VD-289); ca `vis-vm::diff_100k`
  trong gate vẫn chạy và PASS. R8: 39/40 tệp `.rs` cấp 1, **0** `#![allow]`, **0** API công khai đổi.

## 2. Mục tiêu và bất biến

1. Giảm completion sau `.` về xấp xỉ mức cache `KetQua` (~0,925 ms) khi lặp cùng vị trí.
2. **Trong suốt về kết quả**: `label`, `kind`, `detail`, thứ tự và giới hạn 200 của `GoiY` không đổi.
3. **Không đổi chữ ký public**: `tra_loi_completion`, `ds_goi_y`, `phan_tich`, `vis_lsp::run` giữ
   nguyên để tránh cascade (VD-389 §1). Đây là lý do bắt buộc dùng **interior mutability**.
4. Cache **thuộc về từng `AnalysisHost`**, không rò giữa hai phiên/test chạy song song (bài học
   ST-317c/VD-294 khi bỏ `thread_local!` cache toàn cục).
5. Invalidate đúng trên `didChange`/`didClose`; không tạo tệp `.rs` cấp 1 mới (R8); không thêm
   `#![allow(...)]`; blast radius chỉ `crates/vis-lsp/**`.

## 3. Thiết kế (đã hiện thực bởi ST-364a)

> Phần này giữ nguyên bản đề xuất làm bằng chứng thiết kế. Cách hiện thực cuối cùng (VD-390 §1):
> `analysis/thanh_vien.rs` định nghĩa `CacheThanhVien = Rc<RefCell<HashMap<(uri, text, byte), Rc<ThanhVien>>>>`
> với `tu_van_ban_sua_voi_cache`; `analysis/host.rs` để host sở hữu cache và clear trong
> `xoa_cache()`; `analysis/phan_tich.rs` thêm 2 field `pub(crate)`; `features/goi_y.rs` gọi hàm cache.
> Đúng nguyên tắc §3.1/§3.2: interior mutability ⇒ **không đổi chữ ký public**.

### 3.1 Cấu trúc

Thêm một trường cache vào `AnalysisHost` (`crates/vis-lsp/src/analysis/host.rs:40-46`), cạnh
`kq_cache` đã có:

```rust
// Minh hoạ — ST-364a chốt tên/kiểu cụ thể.
type KhoaThanhVien = (String, String, usize); // (uri, kq.text, byte)

pub struct AnalysisHost {
    // ... các trường hiện có ...
    tv_cache: RefCell<HashMap<KhoaThanhVien, Rc<ThanhVien>>>,
}
```

- `text` trong khoá **phải là `kq.text` đã chuẩn hoá** (NFC + CRLF→LF, `phan_tich.rs:1-10`),
  không phải buffer gốc: mọi `span` và `byte` đều tính trên chuỗi đã chuẩn hoá. Dùng buffer gốc
  sẽ tạo khoá lệch và có thể trả thành viên của vị trí khác.
- `byte` là offset do `vi_tri::byte_tu_vi_tri(&kq.text, line, ch)` tính ra (`server/run.rs:189`),
  cùng miền với `tu_van_ban_sua` (hàm này đã `byte.min(text.len())`).
- `Rc<ThanhVien>` cho clone rẻ; `ThanhVien` chứa các `String` đã `show` nên **không** tự do khi
  chia sẻ, nhưng là bất biến sau khi `gom` ⇒ an toàn khi đọc đồng thời qua `Rc`.
- `RefCell` cho phép tra cứu **và ghi** qua `&self`, nhờ vậy không cần thêm `&mut self` vào
  `ds_goi_y`/`tra_loi_completion`. `AnalysisHost` hiện không `Send`/`Sync` (dùng `Rc`) và vòng
  lặp LSP là đơn luồng ⇒ `RefCell` đủ. Nếu sau này host được dùng song song, đổi sang
  `Mutex<HashMap<…, Arc<ThanhVien>>>` — nhưng đó là thay đổi riêng, không nằm trong fix này.

### 3.2 Đường đi khi có cache

1. `server/run.rs` gọi `host.phan_tich(&uri)` như cũ để lấy `Rc<KetQua>` (cache ST-283).
2. Trước khi gọi `tra_loi_completion`, request thiết lập một **context cache của chính host đó**
   (guard RaII, `Drop` trả lại ngay sau khi gửi response) để `tu_van_ban_sua` tra cứu mà **không
   nhận thêm tham số**. ST-364a có thể chọn cách dẫn context này phù hợp nhất; nguyên tắc là
   context trỏ tới `tv_cache` của host hiện hành, **không** phải biến toàn cục dùng chung.
3. `tu_van_ban_sua` tra `(uri, kq.text, byte)`:
   - **hit** ⇒ clone `Rc<ThanhVien>`, bỏ qua lex/parse/lower;
   - **miss** ⇒ chạy đúng pipeline hiện có rồi cắm vào cache.
4. **Cache lưu `ThanhVien` thô, chưa lọc tiền tố.** Việc `ds.retain(|g| g.label.starts_with(tien_to))`,
   `sort_by`, `truncate(200)` vẫn nằm **sau** cache trong `goi_y_thanh_vien`. Nếu cache `Vec<GoiY>`
   đã lọc thì gõ tiếp chữ cái khác tại cùng vị trí sẽ trả sai tập gợi ý. `gom` đã khử trùng theo
   `(kiểu, label)` và giữ thứ tự khai ⇒ hit và miss cho cùng khoá là **tất định, bằng nhau**.

> **Phương án đã cân nhắc:** gắn `RefCell<HashMap<usize, Rc<ThanhVien>>>` thẳng vào `KetQua`
> (khoá rút gọn còn `byte` vì `(uri, text)` đã do `kq_cache` lo). Dây dẫn ngắn hơn nhưng không
> khớp mô tả "khoá `(uri, text, byte)` trong `AnalysisHost`" của VD-389 và làm `KetQua` nặng thêm.
> Giữ lại đây để A0 so sánh; đề xuất chọn phương án host-owned ở trên.

### 3.3 Invalidate

`AnalysisHost::mo()` (`didOpen`/`didChange`) và `dong()` (`didClose`) đã gọi `xoa_cache()`
(`host.rs:64-78, 138-143`); chỉ cần mở rộng hàm này để `tv_cache.borrow_mut().clear()`.

- Vì khoá đã chứa toàn bộ `text`, một `didChange` làm các entry cũ **tự không còn truy cập được**;
  correctness được giữ ngay cả khi quên clear. Clear là để **giới hạn bộ nhớ**, không phải để sửa
  kết quả (ST-362b/VD-386 đã xác nhận góc `didChange` invalidate của đường `KetQua`).
- Giữ nhất quán với `kq_cache`: clear **toàn bộ cache của host**, không chỉ uri đổi. Hệ quả: sửa một tệp
  làm mất cache của các tệp khác cùng host — chấp nhận được (hiếm, và hit lại rất rẻ), đồng thời
  tránh phải theo dõi uri→khoá phức tạp.
- `didClose` cũng xoá overlay + `KetQua` của uri đó; `tv_cache` theo đó cũng sạch.

## 4. Caveat / rủi ro

| # | Rủi ro | Giảm thiểu |
|---|---|---|
| 1 | **Bộ nhớ**: mỗi entry giữ chuỗi kiểu/gợi ý tỉ lệ với kích thước tệp; gõ qua nhiều vị trí có thể tích lũy | Clear trên `didChange`/`didClose`; nếu đo thấy lớn, giới hạn số entry/uri (LRU hoặc chỉ giữ vài vị trí gần nhất) — ST-364a quyết sau khi đo |
| 2 | **Isolation**: context request lẫn giữa hai host ⇒ trả thành viên của phiên khác | Context gắn host hiện tại, guard RaII luôn được `Drop` (kể cả early return); **không** hồi sinh cache `thread_local!` toàn cục đã bị ST-317c bỏ |
| 3 | **Correctness khi text đổi**: span/byte lệch giữa buffer gốc và `kq.text` đã NFC/CRLF | Dùng `kq.text` làm thành phần khoá; `byte` lấy từ cùng `kq.text`; giữ `byte.min(text.len())`; cache `ThanhVien` thô, lọc prefix sau cache |
| 4 | **Interior mutability**: `RefCell` vay chéo ⇒ panic; `Rc` không `Send` | Tính toán ngoài `borrow_mut()`, chỉ cắm entry trong một phạm vi vay ngắn; không dùng `unsafe`; đổi `Mutex`/`Arc` chỉ khi host thật sự song song |
| 5 | **R8**: phình test binary | Test hit/miss/invalidate/isolation đặt trong `#[cfg(test)] mod tests` có sẵn của `host.rs` hoặc aggregator/submodule `tests/<domain>/` đã khai `#[path]`; **0** tệp `.rs` cấp 1 mới (trần 15 / 40) |
| 6 | **Lint** | Cấm `#![allow(...)]`; giữ `clippy -D warnings` |
| 7 | **Blast radius** | Chạm duy nhất `crates/vis-lsp/**`; nếu lan sang compiler/runtime/VM ⇒ **DỪNG HOLD**, journal giữ nợ (VD-389 §1) |
| 8 | **Lợi ích thực tế** | Client thường chỉ gửi một completion mỗi lần gõ ⇒ 68,64× là kịch bản lặp cùng vị trí; vẫn đo log trước/sau + sha256 để A0 đánh giá, không hứa quá mức |

## 5. Kiểm chứng (ST-364a đã chạy; VD-390 chốt)

- **hit**: hai completion cùng `(uri, text, byte)` ⇒ chỉ lex/parse/lower một lần (đếm bằng
  instrumentation hoặc đo thời gian); hai kết quả `GoiY` bằng nhau từng phần.
- **miss**: đổi `byte` **hoặc** đổi `text` (cùng uri) ⇒ phải tính lại.
- **invalidate**: sau `didChange` và `didClose` ⇒ `tv_cache` rỗng; không lấy entry cũ.
- **isolation**: hai `AnalysisHost` có overlay khác nhau cho cùng `util.vis` (mô phỏng test
  `hai_host_khong_ro_overlay_va_cache` hiện có) ⇒ mỗi host chỉ thấy item của mình.
- **R8**: số tệp `.rs` cấp 1 không tăng (39/40); gate cuối **3969 passed / 4 skipped**
  (`/home/ps/vislogs/final-main-st364a-fix-gate.log`, baseline mới VD-390); `vis-diff` 100k **được
  miễn** vì chỉ đụng `vis-lsp` (VD-289) — ca `vis-vm::diff_100k` trong gate vẫn PASS.
- **Đo lường**: log completion trước/sau kèm `sha256sum`, ghi vào `agent/JOURNAL/` theo `R7` —
  đã hoàn tất, số thực ở §1.2.

## 6. Trách nhiệm và phạm vi

- `ST-364a`: hiện thực mã + test + đo lường (lane `crates/vis-lsp/**`) — **DONE**, merge `6450bb33`.
- `ST-364b`: audit rustdoc (docs-only, lane disjoint) — **DONE**.
- `ST-364c` (**bản gốc của tài liệu này**): mô tả đề xuất + caveat — **DONE** (Sóng 53).
- `ST-365c` (**cập nhật hiện tại**): đổi status sang **ĐÃ FIX**, ghi số đo thực (§1.2), ghi rõ merge
  `6450bb33` / gate 3969/3969 / vis-diff miễn; **0** dòng mã, **0** test, **0** dep, **không** đụng
  `crates/` (lane docs-only, disjoint với a/b), không merge/push/tag.
- Agent 0 đã chốt riêng `[ST-00]` (**VD-390**) và đóng nợ `#66` trong `SO-NO.md`; bản cập nhật này
  **không** đổi `DECISIONS.md`/`QUEUE.md`/`SPEC.md`/`SO-NO.md`, không merge/push/tag. Worktree/nhánh
  dọn theo VD-288 sau khi A0 merge.
