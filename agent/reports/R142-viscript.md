<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R142 — Báo cáo ViScript (Sóng ST-529a: chặn trùng method generic khác trait)

- **Round:** R142
- **HEAD:** `400d7a65` (tip ST-529a; sóng mở ở `5f0520a8`)
- **Ngày:** 2026-12-12
- **Phạm vi:** P0 phòng thủ cho nợ **#225/#235** — ca `impl A for Hop[T]` + `impl B for Hop[int]`
  từng lọt `check`, interp in sai lặng, VM crash; nay `VS0302`.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  `API-STD = 331`; 1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

- **Điểm B** (`lower/trait_impl/kiem.rs`): bỏ điều kiện `(mac || der)` — prior
  `Some(ta) ≠ tb` cùng `ten_chuan` ⇒ `VS0302` kể cả prior là **bản ghi đè thật**,
  không chỉ wrapper/derives. Thêm nhánh thông điệp "đã có bản ghi đè của trait …".
- **`lower_fn`** (`lower/khai_bao.rs`): ưu tiên khớp **full `Type`** (hai instantiation
  khác nhau không dùng chung sym), fallback `ten_kieu` cho ca pass 1b còn giữ RecId khai
  báo — nhờ vậy không hồi quy `impl Hop[T]`/`impl Hop[int]` có **method tên khác nhau**.
- **Kết quả**: c3 (`Hop[T]` + `Hop[int]`, cùng `m`) thành `VS0302` cả hai engine; c4 và
  `impl Hop[T]` một trait vẫn chạy đúng (`A-gen`). **#235 vẫn mở** vì fallback `ten_kieu`
  chưa phải khoá bộ ba; **#225 vẫn mở** (lát full cần VD đảo Q-F/Q-A).

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `400d7a65`; smoke 126/126, 0 fail |
| `psvn` | **hoãn** theo `VD-618` |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`, 68,0 s |
| `lang_it` | **611 passed** (thêm `generic_impl_khac_trait_trung_ten_vs0302`, `generic_impl_mot_trait_chay_dung`) |
| Ca c3 | `check` + interp + VM đều từ chối `VS0302`, không còn in sai/`VS0501 hàm 0 rỗng` |
| Ca c4 + generic một trait | vẫn chạy `A-override:An` / `A-gen` |
| `stdlib_it` | **350 passed** (không đổi) |

## 3. Việc đã xong

- `lower/trait_impl/kiem.rs` điểm B: `if ta != tb` (bỏ `mac || der`) + 3 nhánh thông điệp
  (`derives`, thân mặc định, bản ghi đè thật).
- `lower/khai_bao.rs::lower_fn`: full `Type` trước, fallback `ten_kieu`; comment ghi rõ
  #235 chưa đóng.
- Test vào `lang_it/dyn_ret_bprime.rs` (file 1494 dòng, dưới trần R1 1500).
- Ghi sổ: `VD-623` + Iceman đối chiếu (B1/B3; #225 full hoãn).

## 4. Sổ nợ

- **251 = 8 mở / 238 đóng / 0 VS3 / 4 không làm / 1 điều hướng** — không đổi.
- **#235 vẫn mở**: Iceman đề xuất B1 thêm `trait_name` vào lookup local
  (`impls`/`lower_fn`, không đụng bytecode) ~40–80 dòng, nhưng cần A0 xác nhận không
  vi phạm **VD-600 Q-A** trước khi làm.
- **#225 vẫn mở**: khoá dyn `(trait, type, method)` cần VD mới đảo Q-F/Q-A.
- Còn mở khác: **#234**, **#237**, **#245**, **#249**, **#250**, **#251**.

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=331/26; 1 dependency ngoài.
- Review cặp `VD-511`: Muse tái hiện c3 + đề xuất P0; Iceman đối chiếu B1/B3 và chốt
  hoãn full B2. Quyết định `VD-623`.
- `gate --fast` + `vis-diff 100000 lech=0`; `psvn`/3-OS hoãn tới Pha Phát hành (`VD-618`);
  commit `[ST-00]` tách khỏi `[ST-529a]`.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo có hai hướng:
  1. **B1 (#235)** nếu chủ dự án/A0 xác nhận không vi phạm Q-A — thêm trait vào lookup
     local, không đụng VBC1/ABI.
  2. **#251/#245** (contextual typing / phần sót #242) hoặc một sóng tối ưu hiệu năng.
- Câu hỏi mã lỗi đa ngữ: giữ kết luận tại `docs/chan-doan-da-ngu.md`; dùng
  `vis explain --lang vi|en|ja` cho 57 mã.
