<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-087 — Tách `charge` thành fast path inline + `charge_cham` `#[inline(never)]` (`v0.56.0`)

- **Trạng thái:** chấp nhận (`VD-1136`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/frame/core.rs`, `ST-1601`..`ST-1603`

## 1. Bối cảnh

Sau v0.55.0, `Interp::charge` có `#[inline]` nhưng thân còn chứa nhánh worker lease và format trap ngân sách, nên LLVM không inline ở mọi call-site; mỗi nút/stmt vẫn là lời gọi hàm dù ngân sách tắt.

## 2. Quyết định

- Tách `Interp::charge` thành wrapper nhỏ `#[inline]`: nếu `!budget_on && worker_budget.is_none()` trả `None` ngay; ngược lại gọi `charge_cham(kind, span)` (`#[inline(never)]`) chứa toàn bộ logic worker lease/`fee::charge`/trap cũ.
- 0 đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 11 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `126 → 120 ms` (**−4,76%**); `showbench46` `546 → 511 ms` (**−6,41%**); `opt-bench` `31 → 29 ms` (**−6,45%**); `mapbench` `27 → 25 ms` (**−7,41%**). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.56.0/ab-chargesplit.log`.

## 4. Hệ quả

- Fast path `charge` đủ nhỏ để inline tại call-site, bỏ hẳn lời gọi hàm khi tắt ngân sách; nhánh bật ngân sách/worker lease giữ nguyên qua `charge_cham`. Tài liệu: `docs/vi/nang-cap-0.55-len-0.56.md` (ST-1602).
