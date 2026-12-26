<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-080 — Đường nóng interpreter: kiểm `steps & 1023` trước `worker_tick` + index nhanh `list`/`bytes`/`map` (`v0.49.0`)

- **Trạng thái:** chấp nhận (`VD-1122`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/eval.rs`, `ST-1580`..`ST-1582`

## 1. Bối cảnh

Sau `v0.48.0`, hồ sơ và đọc mã `Interp::eval` cho thấy hai chi phí còn lại trên đường nóng interpreter: (a) mỗi nút biểu thức gọi `worker_tick` dù hàm chỉ làm việc mỗi 1.024 bước; (b) `HExpr::Index` luôn gọi `index_of` → `runtime::value_ops::chi_so` với match đầy đủ + closure lỗi cho trường hợp phổ biến `list[int]`/`bytes[int]`/`map[k]` trong biên.

## 2. Quyết định

- `vao_expr`: chỉ gọi `self.worker_tick(e.span())` khi `self.steps & 1023 == 0` (đúng điều kiện đầu của `vis_runtime::worker::worker_tick`; giữ nguyên mốc bước, trap huỷ, tín hiệu OS/deadline/cancel).
- `HExpr::Index`: đường nhanh trực tiếp `Value::List(xs)` + `Value::Int(n >= 0)` trong biên, `Value::Bytes(bs)` + `Int(n >= 0)` trong biên, `Value::Map(kv)` có khoá; mọi trường hợp sai kiểu/âm/ngoài biên/thiếu khoá rơi về `index_of` để giữ nguyên mã/thông điệp trap byte-exact.
- 0 đổi semantics/API/ABI/format (`API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`).

## 3. Đo A/B (binary release, `taskset -c 2`, 5 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `193 → 183 ms` (**−5,18%**); `showbench46` (stdout `29888890`): `584 → 545 ms` (**−6,68%**); `opt-bench` (stdout `38995450`): `35 → 32 ms` (**−8,57%**). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.49.0/ab-index-fast.log`.

## 4. Hệ quả

- Giảm overhead gọi/tra index trên đường nóng interpreter, không đổi hành vi; toàn bộ test interp≡VM/parity giữ xanh. Tài liệu: upgrade guide `docs/vi/nang-cap-0.48-len-0.49.md` (ST-1581).
