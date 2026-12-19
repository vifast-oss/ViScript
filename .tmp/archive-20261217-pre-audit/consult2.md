# Bối cảnh & Mục tiêu
- Dự án: ViScript (`/home/ps/ViScript`, `main`, HEAD `18786b13`).
- Vừa cập nhật sổ agent (VD-929, KE-HOACH §4c, ACTIVE/ROADMAP/QUEUE) theo kế hoạch W0..W11 mà bạn (antigravity-planner/A0) vừa lập ở `.tmp/plan.md` (conversation_id=2e06da37-c525-4c48-86fe-c09794e0284e).
- **Phát hiện mâu thuẫn quan trọng ngay sau đó** (user nhắc): thực tế **đã có tag `v0.8.0`** và tài liệu phát hành đã ghi v0.8.0 phát hành 2026-12-17.

## Bằng chứng (đã kiểm tra)
- `git tag -l` có `v0.8.0`.
- `git show --no-patch v0.8.0` => tag `v0.8.0` trên commit `ffe0a462` ("[ST-00] Cập nhật tài liệu cho phát hành v0.8.0", 2026-12-17 03:39:45 +0900, message "ViScript v0.8.0").
- HEAD hiện tại `18786b13` (sau tag, các commit [ST-00] viết lại ADR).
- `CHANGELOG.md` đầu file: `## v0.8.0 — 2026-12-17` (phát hành 4 host + VSIX + visup ký Ed25519, API-STD 461/29, có `proc.spawn_with`, HTTP/1.1 keep-alive+chunked, vis.toml/lock v4, ST-993..1166, ST-1213..1229... "không có vis migrate").
- `docs/COMPATIBILITY.md`: "bản phát hành công khai hiện hành là `v0.8.0` (2026-12-17, `VD-927`)".
- Nhưng `agent/ACTIVE.md/ROADMAP.md/STATE.md` (sổ agent) trước khi sửa đang ghi "v0.7.0 ĐÃ PHÁT HÀNH LATEST..." và "kế hoạch v0.8.0..." => sổ agent bị lệch với thực tế tag/tài liệu phát hành.
- Tôi vừa (sai) cập nhật sổ theo hướng "kế hoạch thực thi v0.8.0 W0..W11" (VD-929) — điều này càng làm mâu thuẫn rõ hơn.

## Câu hỏi cần A0 quyết định
1. Xác nhận thực tế: `v0.8.0` đã phát hành chưa? Nếu đã phát hành (theo tag + CHANGELOG/COMPAT), thì tên phiên bản đích cho lộ trình W0..W11 nên là gì (`v0.8.1` patch, `v0.9.0` minor, hay `v1.0.0`?) và phạm vi có cần đổi không?
2. Sổ agent nào là nguồn sự thật cần sửa ngay để hết mâu thuẫn? (ACTIVE/ROADMAP/STATE/KE-HOACH/DECISIONS/QUEUE có đang ghi sai "v0.7.0 latest / kế hoạch v0.8.0").
3. VD-929 tôi vừa ghi nên được hiệu chỉnh thế nào (đổi tên "thực thi v0.8.0" thành "hậu v0.8.0 / đích v0.9.0"? hay rút lại)?
4. Kế hoạch W0..W11 có cần điều chỉnh vì v0.8.0 đã gồm một phần (CHANGELOG nói có proc.spawn_with, HTTP keep-alive+chunked, store lock, cache v3 một phần, vis pkg shim đã dọn, path.is_abs đã bỏ, MsgId 27->34...)? Hãy rà các mục W1b/W2/W5/W6/W7/W8/W10 xem cái nào đã xong một phần trong v0.8.0 để tránh làm lại/sai giả định.
5. Đề xuất cụ thể: danh sách dòng/sổ cần sửa ngay (tối thiểu) + quyết định phiên bản đích + chỉnh sửa cho VD-929/KE-HOACH §4c.

Hãy trả lời ngắn, quyết đoán, có căn cứ từ bằng chứng trên. Không cần viết code.
