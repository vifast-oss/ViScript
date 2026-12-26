<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.43.0` lên `v0.44.0` (bản chuẩn bị phát hành 2026-12-26) — kiến trúc & hiệu năng

> **Trạng thái**: **bản chuẩn bị phát hành `v0.44.0`** (2026-12-26, `VD-1112`, `ST-1565`..`ST-1567`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.44.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.43.0`. Bản phát hành công khai trước là `v0.43.0` (2026-12-26, `VD-1056`/`VD-1110`/`VD-1111`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

Refactor hot path kéo `stream`: `crates/vis-runtime/src/builtin/stream_pull.rs` tách `pull_ops(host, src: &mut StreamSrc, ops: &mut [StreamOp], span)` dùng `ops.split_last_mut()` để op cuối và upstream là hai lát cắt mượn rời. Nhờ vậy:

- **Bỏ `enum Buoc`** dựng mỗi phần tử và **bỏ clone `Value` callback** (`Map`/`Filter`/`FilterMap`/`TakeWhile`/`DropWhile`) cùng clone `Rc<VisList>`/`Value` ở `FlatMap`; callback được mượn trực tiếp từ `StreamOp` khi gọi `host.call_1`. File gọn hơn (~634 → 563 dòng).
- **Giữ nguyên 100% ngữ nghĩa**: lười, thứ tự kéo, `ST-1409` (zip kéo phía ngắn trước), `flat_map` trả list/stream, `chain`/`zip`/`take_while`/`drop_while`/`enumerate`/`skip`/`take`/`filter_map`, trap/reentry; `stream_pull_ops` wrapper giữ nguyên chữ ký, `stream_next`/`stream_next_rc` không đổi.
- **0 `unsafe`**, 0 dependency mới; **không đổi** `API-STD`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`, giữ ghim `rusqlite =0.37.0`.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: cùng máy `ps`, `taskset -c 2`, `vis run --time --no-cache --unlimited-budget` trên `streambench` mở rộng 2000 vòng (kỳ vọng `94864000`), 5 cặp xen kẽ A = baseline `v0.43.0` vs B = refactor; log `/home/ps/vislogs/release-v0.44.0/ab-stream-pull.log`.
- Kết quả median: **VM `847 → 819 ms` (−3,31%)**; **interp `1894 → 1840 ms` (−2,85%)**; stdout khớp `94864000` mọi lượt.
- Toàn bộ 11 bài `bin/vis-bench --runs 2` (A/B): stdout khớp **11/11**; các bài không đi qua stream nằm trong nhiễu ±1–2 ms (số nguyên ms), không tuyên bố vượt trội ngoài streambench. Log: `bench-base-all.json`, `bench-new-all.json`.
- **Trung thực**: đây là micro-benchmark một pipeline stream; không đại diện mọi workload, không hứa hẹn hồi quy âm cho mọi chương trình.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi** so với `v0.43.0`; reference 5 ngữ/static web giữ nguyên 665.
- Không cần sửa mã ViScript hiện có; hành vi `stream` giữ nguyên (unit stream 6/6, parity interp≡VM, `vis-diff` 100k `lech=0`).

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa refactor các hot path khác (VM dispatch, JSON, map) trong bản này.
- Các non-goal còn lại của `v0.43.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1565`)

- `cargo fmt --check` PASS; `cargo test -p vis-runtime --lib` 500/500 PASS (stream 6/6: `map_filter_fold`, `flat_map_luoi_va_noi_dung`, `take_while_drop_while_va_thu_tu`, `enumerate_chain_zip_parity_noi_bo`, `try_collect_try_for_each_dung_som`, `tieu_thu_fold_any_all_find_last_nth`); `cargo clippy --workspace --all-targets -- -D warnings` PASS.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.44.0`; ghi trong báo cáo R234 và journal.
