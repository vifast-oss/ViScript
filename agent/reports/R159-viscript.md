<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R159 — Báo cáo ViScript (ST-806..810: vệ sinh R1-mềm, `self` thật, đóng #235/#249, kế hoạch bàn giao Agent 2)

- **Round:** R159 (nối R158; `VD-840`..`VD-845`)
- **HEAD:** `5b2c4319` (`git rev-parse --short HEAD` — báo cáo không ghim HEAD hiện tại)
- **Ngày:** 2026-12-13
- **Phạm vi:** Pha 1 Core Soundness — tách dự phòng 2 tệp R1-mềm, sửa chẩn đoán `enumerate` & kiểu dựng sẵn thiếu tham số, định kiểu `self` thật + kiểm kiểu phép gán trong phương thức, đóng `#235` (tra `sym` `impl` O(1) theo `Span`) + vá phòng thủ `#225` xuyên module, và đóng `#249` (ràng buộc generic trait bounds `[T: Trait + ...]`); kèm lập kế hoạch bàn giao thực thi bản phát hành cho Agent 2 tại [`../KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](../KE-HOACH-PHAT-HANH-VA-TOI-UU.md).
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-STD = 419/27`; `API-CODES = 57`; 1 dependency ngoài (`regex-lite`); `R8 = 37/40`; `SO-NO = 4/243/0/4/1 = 252`.

## 1. Việc đã xong

| Task | Commit | Nội dung | Bằng chứng |
|---|---|---|---|
| **ST-806** | `37900f9d` | Tách cơ học dự phòng R1-mềm: `lower/expr.rs` (999→786) → `lower/expr/khoi.rs` và `vm_frame.rs` (985→766) → `vm_frame/vong_pt.rs`; miễn subagent (`VD-511`) | `vis-dev check` PASS; 0 đổi hành vi |
| **ST-807** | `d384866c` | Sửa gợi ý `enumerate` sang `xs.enumerate()`; bỏ `cap`/`set`/`stream` khỏi `la_kieu_ngoai_vs0`; `VS0303` rõ ràng khi kiểu dựng sẵn thiếu/sai số tham số kiểu | `st805_kieu_tham_so_thieu_doi_so_bao_ro`; `types_it` 229/229 |
| **ST-808** | `8a7d2ef3` | Định kiểu `self` thật từ `im.ty` cho mọi `ImplMethod` (`TraitMethod` giữ `{error}`); `kiem_dich_trong_pt` kiểm kiểu đích & vế phải của `HStmt::Assign` trong phương thức (khử trùng `VS0413`); `match self` xét hết `VS0402` | 5 ca `st806_*` (`vd262_method.rs`); mốc fixture tĩnh `70→71` (`bytecode_it` 110/110) |
| **ST-809** | `a94bf335` | Map `impl_method_syms: HashMap<Span, u32>` bỏ hoàn toàn `.find()` trong `lower_fn`/`chuan_bi_impl` (**đóng `#235`**); kiểm `tim_cung_cap` cả khi `diff_type_same_name` (vá phòng thủ `#225` xuyên module, giữ `VD-93`) | 4 ca `st807_*`; `types_it` 229/229; `vm_it` 57/57 |
| **ST-810** | `c3c988a0` | Đa bound `[T: A + B]` lossless + `vis fmt` roundtrip; `generic_bounds` ở `HFn`/`HRec`/`HEnum`/`FnSig`; kiểm `VS0303` trait tồn tại, kiểm `VS0412` tại call-site/method/`type`/`enum` (hỗ trợ `Show`/`Eq`/`Json`/`derives`/siêu-trait); gọi method trên `T` có bound (`VS0403`/`VS0401`); upcast `T → dyn Trait`; `impl Box[T]` thừa kế bound + `Lowerer::static_ty` qua `TypeRef` (**đóng `#249`**) | 6 ca `st808_*` interp≡VM (`generic_cli.rs`); `lang_it` 739/739; `vis-diff 100k` lech=0 |

Tài liệu & kế hoạch (`[ST-00]` `5b2c4319`): chốt `VD-840..845`, `DECISIONS-INDEX.md` (834 mục), `QUEUE.md` (`1345` hàng, cuối `ST-810` DONE), `SO-NO.md` (`252 = 4 mở / 243 đóng`), và [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](../KE-HOACH-PHAT-HANH-VA-TOI-UU.md) (lộ trình bàn giao Agent 2 `ST-811..ST-826` → `v0.5.0`, Pre-Freeze 3-OS và hậu-`v0.5.0` `ST-827..ST-840`).

## 2. Bất biến & phạm vi

Không đổi `VBC1 VERSION = 2`, `Value` 32 B, `API-STD = 419/27`, `API-CODES = 57`, `PHIEN_BAN` cache, schema JSON diagnostics hay ABI plugin. Toàn bộ kiểm tra bound generic `ST-810` thực thi tĩnh ở frontend (`vis-syntax` → `vis-hir` → `vis-types`) và tái sử dụng hạ tầng `TraitCall` / `UpcastDyn` có sẵn; không sửa VM hay bytecode. `ST-808` chuyển 1 fixture có sẵn (`test/sem/ban-ghi/self-amp-thieu-truong.err`) từ trap runtime `VS0501` lên lỗi tĩnh `VS0405` (mốc `tin_tyck.rs` `70→71`).

## 3. Đóng nợ `SO-NO` & bàn giao kế hoạch

- **`#235` (`mở → đóng` ở `ST-809`)**: bỏ tra cứu tuyến tính `.find()` khi ánh xạ `impl` method sang `sym`, thay bằng `HashMap<Span, u32>` O(1).
- **`#249` (`mở → đóng` ở `ST-810`)**: hỗ trợ đầy đủ `[T: Trait + ...]` (đơn/đa bound, hàm/bản ghi/enum, phương thức trên `T`, upcast `T → dyn Trait`, thừa kế bound cho `impl Box[T]`).
- **`#225` (vá phòng thủ ở `ST-809`, giữ `mở`)**: bịt khe lọt `VS0302` xuyên module khi `diff_type_same_name == true`; phần thiết kế lớn hơn (hợp đồng đầy đủ cho `#225`, `#234`, `#237`, `#250`) giao Agent 2 tại `ST-811..ST-813`.
- Số nợ mở giảm từ **6 → 4** (`#225, #234, #237, #250`); số đóng tăng **241 → 243**.

## 4. Cổng và kiểm chứng

Đo trực tiếp trên chuỗi commit đã rebase `c3c988a0` (`ST-806..ST-810` trên nền `origin/main` `43249a2c`):
- `cargo test -p vis-cli --test lang_it`: **739 passed; 0 failed**.
- `cargo test -p vis-bytecode --test bytecode_it`: **110 passed; 0 failed**.
- `cargo test -p vis-vm --test vm_it`: **57 passed; 0 failed**.
- `cargo test -p vis-types --test types_it`: **229 passed; 0 failed**.
- `./bin/vis-parity-sem --with-conformance --jobs 8 </dev/null`: **1074 ca, lệch 0** (`interp ↔ VM`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **10 passed; 0 failed** (`DIFF tong=100000 loi_tinh=6360 chay=93640 lech=0 seed=3523158054`).
- `./vis-dev check </dev/null`, `./bin/vis-state-check`, `./bin/vis-docs-check`, `python3 test/report/check_report.py --all`: chạy kiểm chứng cuối trên `HEAD` sau khi chốt `R159`.
- Ghi chú môi trường devbox: kernel container không bật LSM Landlock nên 25 ca Landlock trong `vis-host-linux`/`vis-host-native` cần chạy lại trên máy `ps` (Linux host đầy đủ) ở Pha Pre-Freeze.

## 5. Ghi nợ (không chặn)

- 4 nợ `SO-NO` còn mở: `#225` (đã bịt khe xuyên module ở `ST-809`), `#234` (lồng trait/impl), `#237` (kiểm xét hết `match` tại instantiation), `#250` (concrete → `dyn` trong container).
- `crates/vis-vm/src/vm/fast_exec.rs` (1.130 dòng) giữ nguyên allowlist duy nhất R1-mềm vì A/B tách làm `fib_iter` chậm hơn ngưỡng 2%.
- `tag/release` giữ trạng thái **PAUSED** cho đến khi Agent 2 hoàn tất sóng `ST-811..ST-826` và Pre-Freeze 3-OS.

## 6. Kế tiếp

- Agent 2 nhận bàn giao theo [`../KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](../KE-HOACH-PHAT-HANH-VA-TOI-UU.md) từ **`ST-811`**:
  1. Đợt 1 (`ST-811..ST-813`): hoàn tất 4 nợ mở còn lại (`#237`, `#250`, `#234`/`#225`) về **SO-NO 0 mở**.
  2. Đợt 2 (`ST-814..ST-822`): công thái học ngôn ngữ (`main() -> Result`, destructuring/spread, pipe/method ergonomics, chẩn đoán) mà không phá `VBC1 = 2`.
  3. Đợt 3 (`ST-823..ST-826`): chuẩn bị phát hành `v0.5.0` (bump phiên bản, CHANGELOG, tài liệu, Pre-Freeze 3-OS `ps`/`mps`/`psvn`).
