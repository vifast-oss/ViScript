<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-096 — Đường nhanh `map.get(k)`/`map.has(k)` một đối số (`v0.65.0`)

- **Trạng thái:** chấp nhận (`VD-1154`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1628`..`ST-1630`

## 1. Bối cảnh

Trong interpreter, `m.get(k)`/`m.has(k)` một đối số đi qua `eval_call`: eval receiver → dựng `Vec` đối số → `builtin::method` → `map_method`. `opt-bench` gọi `m.get("{k}") ?? 0` 100.000 lần. Đường nhanh `.len()` (`v0.64.0`) đặt trong `eval_call` rất nhạy cảm với phình mã nóng, nên phần mới phải tách khỏi thân hàm.

## 2. Quyết định

- Thêm helper `#[inline(never)] map_get_has_nhanh(&mut self, recv, name, arg)` trong `crates/vis-interp/src/interp/goi_ham.rs`; trong `eval_call`, sau eval receiver, nếu `recv` là `Value::Map`, `name` là `"get"`/`"has"`, `args.len() == 1` và `named.is_empty()`: eval đối số đúng một lần, trả `Value::opt(kv.get(&k).cloned())` cho `get` hoặc `Value::Bool(kv.contains_key(&k))` cho `has`. Sai số đối số, có named, kiểu khác hoặc tên khác rơi về `builtin::method` cũ nguyên vẹn. Đặt helper ngoài thân `eval_call` để hạn chế ảnh hưởng layout/không phình mã đường `.len()`.
- Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `opt-bench` (stdout `38995450`): `24 → 23 ms` (**−4,17%**); `listbench47` (`731224000`): `107 → 107 ms` (0,00%); `mapbench` (`15737616`): `19 → 19 ms` (0,00%); `showbench46` (`29888890`): `365 → 368 ms` (+0,82%, 3 ms — ghi nhận trung thực như nhiễu/layout khi thêm nhánh helper; helper `#[inline(never)]` đã giảm từ +1,92% còn +0,82%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.65.0/ab-mapget2.log`.

## 4. Hệ quả

- Bỏ `Vec` đối số + dispatch `builtin::method` cho `map.get/has` một đối số; `opt-bench` −4,17%; `listbench47`/`mapbench` giữ 0,00%; `showbench46` +0,82% (3 ms) được báo cáo công khai, không giấu. Test mới `st1628_map_get_has_nhanh` kiểm `Some`/`None`/`true`/`false`. Tài liệu: `docs/vi/nang-cap-0.64-len-0.65.md` (ST-1629).
