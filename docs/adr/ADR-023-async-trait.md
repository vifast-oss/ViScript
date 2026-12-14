<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-023 — `async fn` trong trait & dispatch `dyn Trait` async

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-875`; thi công `ST-845` (`spawn d.m()` ở `ST-845b`) |
| **Căn cứ** | `VD-875` §4; `VD-284`/`ST-302` (`async` cho `impl`); `ST-412c`/`ADR-014` (`dyn`); `docs/xu-ly-trait.md` |
| **Phạm vi** | **0** API mới; **0** dep; **0** `unsafe`; **giữ `VBC1 VERSION = 2`**; `Value = 32B`; `API-STD = 420/27`; `API-CODES = 57` |

---

## 1. Cú pháp

`async fn` được phép **trong thân `trait`**:

```python
trait Kho:
    async fn tai(self, id: int) -> str
    async fn luu(self, id: int, gia_tri: str) -> ():
        self.ghi(id, gia_tri)          # thân mặc định async
```

- `async trait T:` (async trên **khai báo trait**) vẫn là **`VS0415`** — không mở.
- `async fn` cấp tệp/`impl`/`cmd` giữ nguyên như `ST-302`.
- Parser `trait_item` ăn vòng `pub`/`async` trước `fn` (cùng mẫu cấp tệp); HIR `HFn.is_async`
  đã có, không đổi cấu trúc.

## 2. Chữ ký & kiểm khớp

- `TraitMethodSig` thêm `is_async: bool` (`vis-hir/src/ty.rs`).
- `PhuongThucTrait` thêm phần tử cuối `is_async: bool`; cập nhật `collect_trait`, `kiem`,
  `sieu` (flatten sao `sig.clone()`), `co_so` (Show/Error `false`), loader xuyên module.
- Tyck gọi qua `dyn Trait` và qua bound `[T: Trait]` bọc `Task[ret]` khi `is_async`.
- Gỡ chặn `VS0415` cho `FnKind::TraitMethod`.
- Lệch `async` giữa trait và impl ⇒ **`VS0412`** (lệch chữ ký), không thêm mã:
  - trait async, impl sync ⇒ "thiếu `async` như trait `T`";
  - trait sync, impl async ⇒ "thừa `async` — trait khai `fn` đồng bộ".
- `--tên` trên lời gọi async dùng **cùng luật** hàm async cấp tệp (ST-844 đã mở).

## 3. Runtime `call_dyn_method`

- **Interp**: có `HFn.is_async`; nếu async ⇒ `Scheduler::tao(sym, all, ten, span)` trả
  `Value::Task`, **không** `goi_than`.
- **VM**: `Module` không mang cờ async và không được đổi bố cục artifact (`VBC1 = 2`). Dùng
  **hậu tố `$async` trong `Func.name`**:
  - codegen đặt tên `ImplMethod`/wrapper mặc định async thành `{Type}::{method}$async`;
    `fmap_ten`/compiler vẫn dùng tên trơn, call-site tĩnh không đổi;
  - `Vm::new` bóc hậu tố khi dựng `dyn_methods`, ghi cờ vào bảng RAM `dyn_async`;
  - `call_dyn_method` thấy cờ ⇒ `sched.tao(fi, all, ten, span)`;
  - `ten_than` bóc `$async` để thông điệp `VS0506` sạch.
- `encode_func` đã serialize `Func.name`, nên metadata sống qua cache mà **không** thêm trường
  `Module`/`Func`, không đổi `MAGIC`/`VERSION`/bảng thẻ.
- Cache label/`PHIEN_BAN` đổi để artifact cũ (tên trơn) tự vô hiệu. Binary cũ đọc artifact mới
  sẽ không khớp `dyn_methods` cho method async (trap rõ), không chạy sai lặng — ghi nhận đánh đổi.

## 4. Default async & supertrait

- Wrapper mặc định clone nguyên `HFn` từ `trait_defaults` (đã giữ `is_async` + `self: dyn Trait`);
  codegen nhận diện async qua `HItem::Impl` như mọi method.
- Flatten supertrait sao `TraitMethodSig` (đã có `is_async`) — không thêm cơ chế.
- Gọi `d.m()` tĩnh trên `dyn Trait` trả `Task[ret]`; `await d.m()` chạy thân đúng.

## 5. `spawn d.m()` — `ST-845b` (đã xong)

`spawn` trước đây chỉ nhận `Call` có callee `Var` (tên hàm async). `spawn d.m()` đã có đường
`$spawn_dyn` + `Host::spawn_dyn_method` + nhánh frame evaluator, xuyên parser/tyck/lower/codegen/
interp/VM. `ST-845` chốt ADR và làm async trait + dyn await; `ST-845b` hoàn tất `spawn d.m()`.
Đối số `--tên` cho `spawn d.m()` vẫn báo `VS0412` rõ (closure đã nhận ở `ST-844c2`).

## 6. Test đỏ-trước

1. `trait` async + `impl` async; `await d.m()` qua `dyn` trả đúng; interp ≡ VM.
2. Trait async, impl sync ⇒ `VS0412`; trait sync, impl async ⇒ `VS0412`.
3. Default async trong trait (không override) chạy đúng.
4. Supertrait async gọi qua `dyn Sub`.
5. `async trait T:` vẫn `VS0415`.
6. Cache-hit: chạy `--vm` hai lần không `--no-cache`, lần hai vẫn tạo `Task` (hậu tố `$async`
   sống qua encode/decode).
7. `spawn d.m()` chạy đúng, parity interp ≡ VM (đã xanh ở `ST-845b`).

## 7. Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Hậu tố `$async` lộ trong thông điệp | bóc ở `ten_than`; test `VS0506` |
| Artifact cũ đọc bởi binary mới | `PHIEN_BAN` mới; method async không có hậu tố sẽ được coi là sync — nhưng tyck mới từ chối trait async trước khi sinh artifact cũ; ghi nợ |
| Quên bọc `Task` ở bound `T: Trait` | test riêng `let t: Task[int] = x.m()` |
| Default async gọi `self.m` | test default + dyn |
| `spawn d.m()` đã có | `ST-845b` DONE, test parity interp ≡ VM + `VS0508` workers > 1 |
