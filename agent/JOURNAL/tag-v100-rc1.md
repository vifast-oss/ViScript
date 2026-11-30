<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Tag `v1.0.0-rc1` — message chính thức & hồ sơ A0 đã ký (`VD-439`, 2026-11-30)

> **Trạng thái: ĐÃ KÝ GO (`VD-439`) — A0 ĐÃ CẮT & ĐẨY TAG ANNOTATED `v1.0.0-rc1` TRÊN COMMIT `[ST-00]` `VD-439` VÀ CHUYỂN `ST-309`: `BLOCKED → DONE`.**
> `H_code` giữ **đồng nhất 100%** với cây Sóng 75–76 đã verify tại `e5294ccd` (0 byte đổi trong `crates/`/`vis-host-linux/`/`vis-host-wasm/`/`bin/`/`test/`/`Cargo.toml`).
> Căn cứ: `VD-434` (tag `v0.6.0`), `VD-436` (chốt Sóng 75, baseline **3997**), `VD-438` (chốt Sóng 76, `R41` PASS 39/648), `VD-439` (A0 ký Q1–Q7). Tag trước: `v0.6.0`. Mốc kế tiếp: **`v1.0.0` GA** (Sóng 77–78, feature-freeze).

## 1. Tag message chính thức (nguyên văn, dùng cho `git tag -a v1.0.0-rc1`)

```text
ViScript v1.0.0-rc1 — 2026-11-30 (Release Candidate dòng 1.x, 0 Nợ Mở, Hợp đồng Ổn định 1.x)

- Phiên bản & cache: workspace 0.6.0 -> 1.0.0-rc1 (Cargo.toml + 2 Cargo.lock);
  cache::PHIEN_BAN = "1.0.0-rc1+...+v100-rc1-2026-11-30", re-pin khoa_cache_ghim
  + assert_ne! khoá 0.6.0 để cache cũ tự vô hiệu. Không đổi API-STD (167 hàm),
  API-CODES (56 mã), API-VBC1 (53 opcode nền + Format/IndexOpt + Span.file_id),
  VIS_PLUGIN_ABI_V1 (= 1), LOCK_PHIEN_BAN (= 2), exit CLI 0/1/2/101/130, cap[*].
- Sóng 75 (VD-435/VD-436, 4/4 luồng thật):
  + ST-386a: bump 1.0.0-rc1 + vô hiệu cache 0.6.0;
  + ST-386b: +8 ca VBC1 Span.file_id crafted/truncated (0 panic) & diff
    int(x)/float(x) (VS0507/NaN) + Shape.Circle(r), parity interp == VM;
  + ST-386c: đồng bộ README, CHEAT-SHEET, editors/vscode (1.0.0-rc1),
    readme-examples 20/20;
  + ST-386d: docs/COMPATIBILITY-v1.md hợp đồng ổn định & SemVer 1.x
    (BLOCK_COUNT = 31 giữ nguyên).
- Sóng 76 (VD-437/VD-438, kiểm chứng RC1 trên cùng H_code):
  + Linux ps: 3997 passed / 4 skipped (rustdoc OK, release OK, exit 0);
  + macOS mps: 3968 passed / 3 skipped (.exit = 0);
  + Windows psvn: 3911 passed / 3 skipped (.exit = 0 sau 1 re-run; lượt 1 flake
    os error 10053 ở net_http.rs đã xác định root cause set_nonblocking(false)
    để vá dứt điểm ở Sóng 77);
  + WASI: 400x2 (373 .out + 27 .trap) / sem 390/390; vis-diff 100k lech=0;
  + Smoke bảo mật/độ bền (ST-387b): st309_fuzz_verify 200.000 ca vi_pham=0,
    fuzz_mutate 5p 636.997 ca vi_pham=0, worker_leak_it 2/2 (50k task, 0 rò),
    landlock 20/20 (ABI::V3 kernel-enforced), security_it 79/79;
  + Bench: lượt ST-387c bị nhiễu tải nền (ST-387a/b chạy đồng thời) nên không
    dùng chứng nhận; rc1 kế thừa ST-383b (0/10 ca > +1%, load phẳng 1.42->1.43)
    vì 0 dòng mã engine/runtime/compiler đổi từ v0.6.0; bench yên tĩnh tuần tự
    bắt buộc chạy lại ở Pre-Freeze v1.0.0 GA (Sóng 78);
  + Báo cáo R41-viscript.{md,json}: PASS (39 báo cáo / 648 hàng QUEUE).
- Sổ nợ SO-NO.md: 215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng;
  0 unsafe; DAG 23 crate / 5 tầng OK; R8 = 39/40; 23/23 crate rustdoc sạch.
  16 mục VS3 + tính năng nặng hoãn chính thức sang v1.1+/VS4 (VD-419/VD-434).
- ST-309: A0 chuyển BLOCKED -> DONE tại VD-439 (hoàn tất v0.6.0 & v1.0.0-rc1).
  Kích hoạt feature-freeze 1.x hướng tới v1.0.0 GA (Sóng 77-78). Tag trước: v0.6.0.
```

## 2. Tổng kết 4 tiêu chí tại mốc `VD-439`

| # | Tiêu chí | Bằng chứng thật | Phán quyết A0 (`VD-439`) |
|---|---|---|---|
| 1 | Sổ `SO-NO.md` = `0 mở` | `215 = 0/195/16/3/1`, R5 OK | **ĐẠT** |
| 2 | `≥ 3/4` luồng thật liên tiếp | Sóng 75 **4/4** + Sóng 76 **3/4** kiểm chứng + `R41` | **ĐẠT** |
| 3 | Full gate 3-OS tươi (`.exit`) + WASI + smoke bảo mật | `ps` 3997/4 · `mps` 3968/3 · `psvn` 3911/3 (lượt 2) · WASI `400×2` · fuzz 200k + 636.997 `vi_pham=0` · `landlock` 20/20 · `security_it` 79/79 | **ĐẠT** (vá `10053` & `vis-release` `.exe`/`SHA256SUMS` ở Sóng 77) |
| 4 | Bench không hồi quy | `0` dòng mã engine đổi so với `v0.6.0` (đã qua `ST-383b` 0/10 hồi quy); `vis-diff 100k lech=0`; lượt `ST-387c` ghi caveat nhiễu | **CHẤP NHẬN CHO `rc1`**; bắt buộc bench yên tĩnh tuần tự cho GA (Sóng 78) |

## 3. Phiếu A0 đã ký (`VD-439`, 2026-11-30)

- **Q1 — Cắt tag `v1.0.0-rc1`**: **[x] A. GO** (cắt & đẩy annotated `v1.0.0-rc1` trên commit `[ST-00]` `VD-439`).
- **Q2 — Đánh giá 4/4 tiêu chí**: **[x] B. Đạt trên bằng chứng thật** (kế thừa `ST-383b` cho `rc1` do 0 dòng mã engine đổi từ `v0.6.0`; bắt buộc bench yên tĩnh tuần tự cho GA).
- **Q3 — Bằng chứng 3-OS (`ST-387a`)**: **[x] A. Chấp nhận cho `rc1`** + chuyển 2 phát hiện thật sang Sóng 77 (`ST-388a` vá `set_nonblocking(false)` ở `net_http.rs`, `ST-388b` `.exe` Windows + `SHA256SUMS` ở `bin/vis-release`).
- **Q4 — Bench (`ST-387c`)**: **[x] B. Ghi nhận caveat nhiễu**; ban hành luật cấm chạy `vis-bench` song song gate/fuzz trên cùng máy `ps`.
- **Q5 — `ST-309` / sổ nợ**: **[x] A. Chuyển `ST-309: BLOCKED → DONE`** cùng lúc cắt tag `v1.0.0-rc1`; sổ giữ `215 = 0/195/16/3/1`.
- **Q6 — Head & người thực hiện**: **[x] A. A0 tự cắt & đẩy tag annotated `v1.0.0-rc1`** trên commit `[ST-00]` `VD-439`, tách khỏi `VD-440` mở Sóng 77.
- **Q7 — Điều kiện kèm**: kích hoạt **feature-freeze `1.x`** (`docs/COMPATIBILITY-v1.md` §4.1); nếu Sóng 77 dogfooding phát hiện P0/P1 ở mã lõi thì cắt `v1.0.0-rc2` trước `v1.0.0` GA.
- **Ngày chốt**: `2026-11-30` · **Người chốt**: **Agent 0 (Architect, toàn quyền người dùng uỷ quyền)**.
