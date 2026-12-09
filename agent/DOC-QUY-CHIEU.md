<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Bản đồ dẫn chiếu — tài liệu đã gộp/gỡ

Tài liệu này giữ **bản đồ chuyển hướng** cho các đường dẫn cũ từng xuất hiện trong
`docs/`/`agent/` nhưng đã được gộp hoặc gỡ trong các đợt dọn kho (đặc biệt Sóng 107,
`ST-416a..d`/`VD-493`). Nội dung lịch sử **không bị xoá khỏi git**; các tệp archive
(`agent/archive/**`) là bất biến theo `VD-142` và không được sửa.

| Đường dẫn cũ | Trạng thái hiện tại |
|---|---|
| `docs/ROADMAP-LONG-TERM.md` | Đã gỡ ở Sóng 107 (`ST-416b`/`VD-493`). Lịch sử còn trong git; hiện trạng ở [`ROADMAP.md`](ROADMAP.md), định hướng dài hạn ở [`DECISIONS.md`](DECISIONS.md). |
| `docs/COMPATIBILITY-v1.md` | Đã gộp vào [`docs/COMPATIBILITY.md`](../docs/COMPATIBILITY.md) (hợp đồng `0.x` hiện hành; lịch sử `1.x` giữ trong git). |
| `docs/MIGRATION-v1-to-v2.md` | Đã gỡ ở Sóng 107; xem [`CHANGELOG.md`](../CHANGELOG.md) và lịch sử git. |
| `docs/viscript/ViScript-thiet-ke.md` | Đổi thành [`docs/ViScript-thiet-ke.md`](../docs/ViScript-thiet-ke.md) (gốc repo là cây ViScript, không còn tiền tố `viscript/`). |
| `docs/QUYET-DINH-sau-review.md` | Thuộc repo `ViFastOs` (luật chung); quyết định ViScript hiện hành ở [`DECISIONS.md`](DECISIONS.md). |
| `review/agent0/...` | Không còn trong repo này; hồ sơ review lịch sử tra git/`agent/archive/`. |
| `crates/vis-cli/src/cli/v2_compat.rs` | Đã gỡ ở Sóng 107 (`ST-416a`/`VD-493`); lịch sử xem [`QUEUE.md`](QUEUE.md) và git. |
| `agent/archive/journal-pre-v040/` | Đã xoá ở Sóng 107 (`ST-416b`/`VD-493`); tệp còn lại tra [`archive/INDEX.md`](archive/INDEX.md). |
| `agent/JOURNAL/<tên>` (đã chuyển) | Đã chuyển vào `agent/archive/journal-pre-v040/<tên>` hoặc gỡ cùng Sóng 107; tra [`archive/INDEX.md`](archive/INDEX.md). |

## Quy ước

- Không sửa nội dung `agent/archive/**` (`VD-142`). Nếu cần đính chính, viết tệp mới ở
  `agent/` hoặc `docs/` rồi trỏ về đây.
- Liên kết trong tài liệu **đang hiệu lực** phải trỏ tới đích còn tồn tại; liên kết lịch sử
  trong `agent/archive/**`, `agent/reports/**`, `agent/JOURNAL/**` được giữ nguyên.
- Khi thêm tệp điều khiển mới, cập nhật bảng này nếu nó thay thế một đường dẫn cũ.
