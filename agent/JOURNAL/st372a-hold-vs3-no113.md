# ST-372a — FIX có điều kiện VS3 #113 (`TEN_THE` không ràng buộc lúc biên dịch) → **HOLD**

- **VD**: VD-406 (mở Sóng 61) · nợ **#113** (nguồn `st126-dong-bang-api.md` §8 / #105)
- **Worktree**: `/home/ps/viswt/st372a`, nhánh `plan/st372a`, HEAD `b6bb7562` (= `main`, sạch)
- **Vai**: Builder Agent 2 — **không** đóng nợ (A0-owned), không merge/push/tag, không đụng docs/sổ/QUEUE
- **Đĩa**: 12 G available (ngưỡng dừng < 5 G — không chạm)
- **Log repro**: `/home/ps/vislogs/st372a-repro-20261129-110044.log`, sha256
  `cef095295fd188ce79930ed9abee9434476887a3875cda9d71088924a37226e3` (352 dòng, trích mã tĩnh — **không** build nặng)

## 1. Repro (trước khi sửa) — nợ có thật, nhưng là "thu hẹp một phần"

| Đối tượng | Vị trí | Bản chất |
|---|---|---|
| `moi_lenh()` | `crates/vis-conformance/tests/misc_api_it/api_dong_bang.rs:232-293` | `Vec<Instr>` **viết tay 55 phần tử** |
| `ds_the()` assert | `api_dong_bang.rs:297` `len == TEN_THE.len()`; `:305` `tag()==index`; `:309` `ten_the(tag)` | khoá **runtime**, không phải biên dịch |
| `pub enum Instr` | `crates/vis-bytecode/src/format.rs:150-261` | **viết tay**, public |
| `Instr::tag()` | `format.rs:265-322` | **match tay**, public |
| `pub const TEN_THE: [&str; 55]` | `format.rs:386-442` | **viết tay**, public |
| `SO_THE` / `ten_the()` | `format.rs:445` / `:448` | `TEN_THE.len()` / `TEN_THE.get()` |
| bảng `tag → Instr` thứ 3 | `vis-bytecode/src/decode.rs:119-181` | **viết tay** (decode artifact) |
| tệp đóng băng | `agent/API-VBC1.txt` | sinh từ `TEN_THE` + `tag()` (VD-129) |

**Lỗ hổng đúng như ST-371b**: nếu thêm biến thể `Instr` mà quên ở **cả** `TEN_THE` lẫn `moi_lenh()` thì
`len == len`, `tag()==index`, `ten_the(tag)` vẫn khớp ⇒ test xanh. Ngoài ra thứ tự khai báo enum **khác**
thứ tự tag (`IndexOpt` khai ngay sau `Index` nhưng `tag()=54`; `Format` `tag()=53`) ⇒ không thể sinh danh
sách bằng thứ tự khai báo.

## 2. Đánh giá blast radius — **vượt ngưỡng "bounded"**

1. **`std::mem::variant_count` không dùng được**: probe trên toolchain repo (`rustc 1.93.1`, ghim
   `1.100.0`) trả `E0658 ... not yet stable as a const fn`, issue rust-lang/rust#73662. Con đường "const"
   trong VD-406 bị loại.
2. **Con đường còn lại duy nhất để khoá BIÊN DỊCH thật là `macro_rules!` sinh lại `pub enum Instr`**
   (cùng lúc sinh `tag()` + `TEN_THE` từ một danh sách). Dù public API có giữ nguyên, đây vẫn là **đổi
   định nghĩa enum `Instr` công khai** — đúng **HOLD trigger** đã nêu trong nhiệm vụ: *"nếu sửa đòi đổi
   enum `Instr` công khai, macro proc-macro mới, SPEC, hoặc >6 tệp ⇒ KHÔNG sửa, DỪNG HOLD"*.
3. **Không thực sự bounded dù chỉ đụng 1 tệp nguồn**: `TEN_THE` là thành phần khoá cache bytecode
   (`format::bang_the_hash` → `vis-loader/src/cache.rs:68-72,124`), bị khoá `SO_THE == 55` tại
   `vis-bytecode/tests/bytecode_it/st246_version_compat.rs:67`, và có bảng decode tay thứ 3
   (`decode.rs:119-181`). Sửa sai ⇒ đổi hash cache / lệch VBC1 ⇒ bắt buộc `gate --fast` + `vis-diff`
   100k `lech=0`; đây là rủi ro định dạng, không phải refactor gọn.
4. `#![allow]` bị cấm, crate mới bị cấm, test phải nằm trong aggregator có sẵn (`lib_api_it.rs:79-80`
   đã khai `misc_api_it/api_dong_bang.rs`) — nhưng các điều kiện đó không gỡ được trigger ở (2).

## 3. Quyết định

**DỪNG HOLD — giữ nguyên VS3 #113.** Theo VD-406 đây là **lựa chọn hợp lệ**; không tự đóng nợ
(A0-owned), không sửa code/test/SPEC/docs/sổ/QUEUE. Không chạy `vis-dev gate --fast` hay `vis-diff`
vì **không có thay đổi mã** (chỉ journal này); con số baseline 3973/3971 không bị biến đổi.

## 4. Gợi ý cho A0 (không tự thực hiện)

Nếu vẫn muốn chốt #113, cần VD riêng **cho phép đổi định nghĩa enum `Instr` công khai** (macro nội bộ
sinh enum + `tag()` + `TEN_THE` + bảng decode từ một nguồn), kèm bắt buộc `gate --fast` và
`VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` để chứng minh không đổi VBC1/khoá cache.
