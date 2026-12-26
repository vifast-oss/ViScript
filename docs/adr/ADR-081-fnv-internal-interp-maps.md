<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-081 — Băm FNV cho các bảng ký hiệu nội bộ interpreter (`fns`/`tags`/`sym_ty`/`fn_rets`/`mutable`/`enum_tags`/`rec_ghi`) (`v0.50.0`)

- **Trạng thái:** chấp nhận (`VD-1124`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp.rs`, `interp/{infer.rs, goi.rs}`, `frame/{state.rs, params.rs, worker.rs, step.rs, work.rs, eval.rs}`, `ST-1583`..`ST-1585`

## 1. Bối cảnh

Hồ sơ `perf` sau `v0.49.0` (bản release debug symbol, `listbench` interpreter) vẫn cho thấy `RandomState::hash_one::<&u32>` + SipHash ~9% self-time: ngoài `Env` (đã FNV từ `v0.47.0`), các bảng ký hiệu nội bộ của `Interp` (`fns`, `lam_params`, `consts`, `tags`, `sym_ty`, `fn_rets`, `mutable`, `enum_tags`, `rec_ghi`) vẫn dùng `HashMap`/`HashSet` SipHash mặc định; `mutable.contains(&sym)` và `sym_ty.get(&sym)` nằm trên mọi câu lệnh gán vòng lặp.

## 2. Quyết định

- Định nghĩa `FnvMap<K,V>`/`FnvSet<T>` (dùng `vis_core::value::Fnv` FNV-1a đã có) trong `interp.rs`; đổi các bảng ký hiệu nội bộ của `Interp` và `mutable` của frame sang FNV; chuyển kết quả `lambda_params::gom`/`collect_fn_rets`/`collect_sym_tys` qua `FnvMap` (`.into_iter().collect()` / trả `FnvMap`), cập nhật chữ ký `infer_ty`/`do_if`/`do_match`/`bind_pat_ty`/`walk_stmts` và frame `mutable` dùng `FnvSet<u32>`.
- Giữ nguyên 100% semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 5 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `180 → 168 ms` (**−6,67%**); `opt-bench` (stdout `38995450`): `32 → 31 ms` (**−3,12%**); `mapbench` (stdout `15737616`): `28 → 27 ms` (**−3,57%**); `showbench46` (stdout `29888890`): `554 → 552 ms` (−0,36%, trong nhiễu — không tuyên bố). Log `/home/ps/vislogs/release-v0.50.0/ab-fnv-maps.log`.

## 4. Hệ quả

- Giảm băm SipHash trên các bảng ký hiệu nội bộ interpreter, giữ nguyên hành vi; toàn bộ test/parity giữ xanh. Tài liệu: upgrade guide `docs/vi/nang-cap-0.49-len-0.50.md` (ST-1584).
