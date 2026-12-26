<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-078 — Băm FNV cho bảng môi trường ký hiệu interpreter (`EnvMap`) (`v0.47.0`)

- **Trạng thái:** chấp nhận (`VD-1118`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-core/src/value/mod.rs`, `crates/vis-core/src/value/ten.rs`, `crates/vis-core/src/value/gc.rs`, `crates/vis-interp/src/{interp.rs, frame.rs, frame/worker.rs, frame/work.rs, pat.rs, phien.rs}`, `ST-1574`..`ST-1576`

## 1. Bối cảnh

Hồ sơ `perf` (bản release có debug symbol, workload `listbench` mở rộng trên interpreter) cho thấy `HashMap<u32, Value>` của `Env` dùng `RandomState`/SipHash chiếm khoảng 24% self-time (`hash_one` + `SipHash` + `get`), cộng thêm chi phí lặp vòng lặp. Khoá `Env` là `u32` `sym` nội bộ do frontend sinh, không phải dữ liệu người dùng nên không cần kháng HashDoS; `vis-core` đã có sẵn `Fnv` (FNV-1a) dùng cho bảng tên enum/biến thể với đúng lý do này.

## 2. Quyết định

- Đặt kiểu `pub type EnvMap = HashMap<u32, Value, BuildHasherDefault<Fnv>>` và `pub type Env = Rc<RefCell<EnvMap>>` trong `vis-core::value`; công khai `Fnv` (`#[doc(hidden)]`) để alias dùng được. `Fnv` vẫn là FNV-1a một nguồn, 0 dependency mới.
- Cập nhật các chỗ dựng `Env`/`EnvMap` (`Interp::new`, frame worker/frame tests, `pat`, `phien`, `gc.rs` Weak/Strong và test) dùng `Default::default()`/`EnvMap`; giữ nguyên toàn bộ ngữ nghĩa `sym → Value`, snapshot `Work::MatchGuard`, REPL `nap_env_theo_ten`/`gom_env_theo_ten`, GC tracking.
- Không đổi API ngôn ngữ/ABI/format: `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`. Không đổi VM (VM không dùng `Env`).

## 3. Đo A/B (binary release, `taskset -c 2`, 5 cặp xen kẽ, `--time --no-cache --unlimited-budget`)

- `listbench47` (listbench mở rộng 2.000 vòng, stdout `731224000`): interp median `251 → 220 ms` (**−12,35%**), stdout khớp.
- `listbench_orig` (200 vòng, stdout `16242400`): interp `24 → 21 ms` (**−12,50%**).
- `showbench46` (stdout `29888890`): interp `730 → 667 ms` (**−8,63%**).
- `jsonfloatbench46` (stdout `11800000`): interp `231 → 225 ms` (**−2,60%**).
- `opt-bench` (stdout `38995450`): interp `42 → 40 ms` (**−4,76%**).
- Log `/home/ps/vislogs/release-v0.47.0/ab-fnv-env.log` (`4b87c3fa…`). VM không đi qua `EnvMap`; đo VM 3 cặp dao động 20–23 ms (nhiễu số nguyên ms), không tuyên bố thay đổi VM. Micro-benchmark interpreter, không đại diện mọi workload.

## 4. Hệ quả

- Giảm chi phí băm/tra `sym` ở mọi biểu thức/câu lệnh interpreter, giữ nguyên hành vi; test `vis-core`, `vis-interp` và toàn bộ parity interp≡VM giữ xanh.
- Tài liệu: upgrade guide `docs/vi/nang-cap-0.46-len-0.47.md` (ST-1575), CHANGELOG/COMPATIBILITY/SPEC/README 5 ngữ.
