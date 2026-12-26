<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-075 — Refactor `stream_pull`: bỏ `Buoc` + clone callback mỗi phần tử (`v0.44.0`)

- **Trạng thái:** chấp nhận (`VD-1112`, 2026-12-26, Agent 0/2 theo `VD-1056`; định hướng kiến trúc & hiệu năng của chủ dự án)
- **Liên quan:** `crates/vis-runtime/src/builtin/stream_pull.rs`, `ST-1565`..`ST-1567`

## 1. Bối cảnh

`stream_pull_ops` cũ dựng `enum Buoc` mỗi phần tử, clone `Value` callback (`Map`/`Filter`/`FilterMap`/`TakeWhile`/`DropWhile`) và clone `Rc<VisList>`/`Value` ở `FlatMap` để né borrow `&mut VisStream` trước khi gọi đệ quy upstream. Với pipeline 3 op (streambench), mỗi phần tử chịu thêm enum + clone Rc; đây là nợ kiến trúc trong hot path stream.

## 2. Quyết định

- Tách `pull_ops(host, src: &mut StreamSrc, ops: &mut [StreamOp], span)` dùng `ops.split_last_mut()` để op cuối và upstream là hai lát cắt mượn rời; giữ callback mượn trực tiếp từ `StreamOp` khi gọi `host.call_1` (không clone `Value`, không dựng `Buoc`), giữ nguyên ngữ nghĩa mọi op có trạng thái (`flat_map`, `chain`, `zip`, `take_while`, `drop_while`, `enumerate`, `skip`, `take`, `filter_map`) và thứ tự kéo lười/`ST-1409`, thông điệp trap, reentry.
- Wrapper `stream_pull_ops(host, st, k, span)` giữ nguyên chữ ký; `stream_next`/`stream_next_rc` không đổi. 0 `unsafe`, 0 dependency mới.
- **Không đổi API/ABI/format**: `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B; không bump reference/API; đây là bản phát hành **kiến trúc & hiệu năng** (có thể refactor sâu, giữ bất biến).
- Đo A/B thật trước/sau trên binary release (`streambench` mở rộng 2000 vòng, `--unlimited-budget`, `taskset -c 2`, 5 cặp xen kẽ, stdout khớp `94864000`): median VM `847 → 819 ms` (−3,31%), interp `1894 → 1840 ms` (−2,85%); 11 bài `bin/vis-bench --runs 2` stdout khớp 11/11, các bài khác trong nhiễu ±1–2 ms (số nguyên ms), không tuyên bố vượt trội ngoài streambench.

## 3. Hệ quả

- `stream_pull.rs` gọn hơn (~634 → 563 dòng), bỏ `enum Buoc`; unit stream 6/6, parity interp≡VM, `vis-diff` 100k `lech=0`, 3-OS full, soak 10 vòng.
- Tài liệu: upgrade guide `docs/vi/nang-cap-0.43-len-0.44.md` (bản kiến trúc & hiệu năng, không đổi API), CHANGELOG/COMPATIBILITY/SPEC/README 5 ngữ.
