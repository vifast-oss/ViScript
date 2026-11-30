<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Tag `v0.6.0` — message chính thức & checklist 4/4 (`VD-434`, 2026-11-30)

> **Trạng thái: ĐỦ 4/4 — A0 ĐÃ KÝ GO (`VD-434`) & TAG ANNOTATED `v0.6.0` TRÊN COMMIT `[ST-00]` `VD-434`.**
> `H_code` giữ **giống hệt** cây gộp đã qua full gate 3-OS tươi tại `f354867f` (0 byte đổi trong `crates/`/`vis-host-linux/`/`vis-host-wasm/`/`bin/`/`test/`/`Cargo.toml`).
> Tag trước: `v0.5.5` @ `3d85bd2`. Mốc kế tiếp: `v1.0.0-rc1` (Sóng 75–76, `VD-435`).

## 1. Tag message (nguyên văn, dùng cho `git tag -a v0.6.0`)

```text
ViScript v0.6.0 — 2026-11-30 (Kiến trúc 5 Tầng DAG, 0 Nợ Mở, 3-OS Tier 1 Xanh)

- Kiến trúc 5 tầng DAG: 23 crate/5 tầng (vis-dag-check OK, 0 cạnh cấm) +
  vis-host-wasm; 0 unsafe toàn workspace; 0 tệp > 1.000 dòng (R1 max 958);
  R8 = 39/40; 23/23 crate rustdoc sạch (727 link, 0 hỏng), đã khoá vĩnh viễn
  vào bin/vis-dev (ST-379a).
- Lõi thực thi & hiệu năng: Value nén 64 -> 32 B + true O(1) CoW Rc::ptr_eq
  (writebench ~240x, listbench 13-21x); vis-runtime::value_ops & worker
  orchestration một nguồn; StdId đóng băng 167 hàm; VM CallBuiltin pre-resolved
  (ST-379b, 0 đổi VBC1); lowering O(N) (ST-316b); Span.file_id VBC1 đa tệp
  (#99, ST-367a); cache LSP ThanhVien 55.73x -> 1.28x (#66, ST-364a).
- Công thái học & ngôn ngữ: int(x)/float(x) (ST-380a), pattern enum có tiền tố
  Shape.Circle(r) (ST-380b), LSP completion std.str/list/map (ST-380c),
  map.get_or/remove Var(1) (#9, ST-365a); docs/SPEC.md §12 đồng bộ.
- Sổ nợ SO-NO.md: 215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng
  (VD-403..VD-434). 16 mục VS3 + tính năng nặng (ref/weak, dyn, stream/Future,
  vis.toml/MVS, #31 parent-walk, P2b-4b worker envelope) hoãn chính thức sang
  v1.1+/VS4 (VD-419 §5, VD-434 Q4).
- Bằng chứng 4/4 tiêu chí thoát VD-289 (VD-431/VD-433/ST-385a):
  + Linux ps: 3989 passed / 4 skipped (rustdoc OK, release OK, exit 0);
  + macOS mps: 3960 passed / 3 skipped (sau fix ST-384a, .exit = 0);
  + Windows psvn: 3903 passed / 3 skipped + release PASS (ST-384b, .exit = 0);
  + WASI: 400x2 / sem 390/390; vis-diff 100k lech=0;
  + Bench yên tĩnh ST-383b: 10 ca, 0 ca hồi quy > +1%, load phẳng 1.42->1.43
    (kết luận trung thực: không hồi quy, không tuyên bố cải thiện);
  + Báo cáo R40-viscript.{md,json}: PASS (38 báo cáo / 640 hàng QUEUE).
- Phiên bản: Cargo.toml 0.6.0, cache PHIEN_BAN 0.6.0+...; tag trước v0.5.5.
- ST-309 giữ BLOCKED cho tới khi cắt xong v1.0.0-rc1 (Sóng 75-76, VD-435).
```

## 2. Checklist 4/4 (A0 ký `VD-434`)

- [x] **1. Sổ `SO-NO.md` = `0 mở`** (`215 = 0/195/16/3/1`, R5 OK).
- [x] **2. `≥3/4` luồng mã thật liên tiếp** (Sóng 68–73, gồm 2 FIX đa nền Sóng 73).
- [x] **3. Full gate 3-OS tươi exit `0` thật từ `.exit`** (`ps` 3989/4 · `mps` 3960/3 · `psvn` 3903/3 · WASI 400×2).
- [x] **4. Bench yên tĩnh không hồi quy** (`ST-383b`: 0/10 ca `> +1%`, `vis-diff 100k lech=0`) + `R40` PASS + `docs/SPEC.md` §12 & `CHANGELOG.md` đồng bộ.
