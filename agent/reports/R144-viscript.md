<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R144 — Báo cáo ViScript (ST-532 perf · ST-533 docs · ST-536 math)

- **Round:** R144
- **HEAD:** `d0fc2d7d` (ST-536a; ST-532a `59d28edd`; ST-533 `6bf1783c`)
- **Ngày:** 2026-12-12
- **Phạm vi:** ba lát liên tiếp — **ST-532** tối ưu interp `set.add/remove` (O(n²)→O(1) khi tự gán), **ST-533** vá tài liệu API mới, **ST-536** thêm 6 hàm `math.*` hyperbolic/exp2 (API-STD 331→337).
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`; `API-STD = 337`; 1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

### ST-532a (VD-626) — perf interp `set.add/remove`

- `crates/vis-interp/src/interp/goi_ham.rs`: mở rộng guard tách ô đích (mẫu VD-561) thêm `(Value::Set(_), "add" | "remove")`, dùng `tach_o`/`tach_neu_cung_rc`.
- **A/B release (`ps`, 5 lần)**: micro `set.add 8k` **332 → 3 ms** (−99%); micro add 8k + remove 7999 **636 → 76 ms** (−88%); `vis-bench-compare --only set_ops` interp runtime **10,53 → 2,93 ms** (−72%), wall **13,01 → 5,86 ms**; VM không đổi.
- 5 test `lang_it/st532_set_cow.rs` khoá alias/CoW; review cặp Iceman+Muse LGTM (ghi nhận latent: trap sau tách để lại ô `Unit`, cùng lớp map VD-561, tyck chặn trước).

### ST-533 — tài liệu API mới

- `docs/thu-vien-chuan.md`: `signum(-0.0)` in `-0` (không còn `== 0.0` che dấu), `is_finite` nói rõ `±inf/NaN ⇒ false`; `bytes.from_hex` nêu **vị trí byte 0-based** + `"" ⇒ Ok`; NDJSON nêu **`list[Json]`** + dòng trắng vẫn đếm; `is_alphabetic("a b") ⇒ false` + `is_ascii("") ⇒ true`; §5 trỏ đúng tệp ví dụ.
- `CHEAT-SHEET`: thêm `signum/is_finite/gcd/lcm/is_prime` + ngữ nghĩa.

### ST-536a (VD-627) — 6 hàm `math.*`

- Append **cuối** registry: `math.sinh`, `math.cosh`, `math.asinh`, `math.acosh`, `math.atanh`, `math.exp2` (`(float)->float`), route `stdlib.rs`, arm `dispatch/math.rs`; giữ nguyên `index()` cũ.
- Test `math_hyperbolic_va_exp2` 20 assert: `-0.0`, `±inf`, `NaN`, `acosh(<1)`, `atanh(±1)`, `exp2(1024)`, `exp2(-inf)`; docs/API/web đồng bộ 337 (40 hàm math).
- Hoãn: `math.log(x, base)`, `list.first/last`, `str.split_at` (lý do trong VD-627).

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `d0fc2d7d`; smoke 126/126 |
| `./vis-dev check` sau vá docs | **PASS** (readme 11/11) |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`, 68,3 s (ST-532) và 68,4 s (ST-536) |
| `lang_it` | **636 passed** (5 test `st532_set_cow`) |
| `stdlib_it` | **351 passed** (test math mới 20 assert) |
| `types_it` | **221 passed** (đếm chữ ký 337) |
| `api_std_khop_code` | **PASS** (API-STD 337 khớp registry) |
| `vis-docs-check` | **OK** (215 liên kết / 58 tệp) |

## 3. Việc đã xong

- `goi_ham.rs` guard Set add/remove; `st532_set_cow.rs` + aggregator.
- 6 hàm math: registry/runtime/dispatch/count; `stdlib_it/math.rs`; `types_it/stdlib_ty.rs`; API-STD 337.
- Docs: `thu-vien-chuan`, CHEAT-SHEET, COMPATIBILITY, SPEC, `web/guide/tra-cuu.html` (337/40), `web/index.html`.
- Ghi sổ: `VD-626`, `VD-627`; QUEUE thêm ST-532/536 (+ST-533 docs).

## 4. Sổ nợ

- **251 = 6 mở / 240 đóng / 0 VS3 / 4 không làm / 1 điều hướng** — không đổi (ST-532/536 là perf/thư viện, ST-533 là tài liệu).
- Còn mở: **#225**, **#234**, **#235**, **#237**, **#249**, **#250**.
- Fleet đang chạy: ST-538 VM fusion F1 (GO 3–10%), ST-543 `HashIndex::xoa` xoá-cuối (LÀM), ST-541 smoke khối ```python (LÀM), ST-534 test âm #250, tài liệu sqlite/net/fs.

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=337/26; 1 dependency ngoài (`regex-lite`).
- Review cặp `VD-511`: ST-532 có Muse đo + Iceman/Muse review LGTM; ST-536 có Iceman/Muse ma trận edge + Muse audit (phát hiện 5 chỗ còn 331, đã vá); ST-533 có Iceman/Muse rà độc lập.
- `gate --fast` + `vis-diff 100000 lech=0`; `psvn`/3-OS hoãn tới Pha Phát hành (`VD-618`); commit `[ST-00]` tách khỏi mã.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo (ưu tiên):
  1. **ST-538 VM F1** `IncGlobalListIndexLocalConst` cho `listbench` — A/B trước khi nhận (dừng nếu <5% hoặc hồi quy >2%).
  2. **ST-543 HashIndex::xoa** fast-path cuối — drain giảm dần, kèm control tăng dần.
  3. **ST-541 docs smoke** 12 khối ```python + **ST-534 test âm #250** + tài liệu sqlite/net/fs.
- Câu hỏi mã lỗi đa ngữ: giữ kết luận `docs/chan-doan-da-ngu.md`; phase 1 chỉ nên test/gợi ý, **không mở `VIS_LANG`** (Iceman/Muse đồng thuận).
