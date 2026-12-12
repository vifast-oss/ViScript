# Bảng fleet `ACTIVE.md` §0.1 — trạng thái 2026-12-10..13

> Trích nguyên văn từ `agent/ACTIVE.md` khi tối gọn 2026-12-13 (`VD-764`, A7).
> Fleet **tạm dừng** từ 2026-12-13: `iceman-contributor-free` trả 429 tới ~9,5 giờ;
> phiên chính tự làm, guard automation 2 phút quét session kẹt (§0.1 giữ nếp cũ).

| Model | Session đang chạy | Ghi chú |
|---|---|---|
| `opencode-go/subq-savant-1.4-free` | fast-path `map.insert` `ses_da313a7ceffeMwlqKw2ne6Rb3p` · tests `VS0415`/`VS0205` `ses_da313a7cdffeej9qzHc0QI4Spv` | S158 design `ses_da3351474...` **DONE** — **P1 `m = m.insert` O(n)/lần** · dead code **DONE** — P2 StdId/resolver/metadata · P0 repro **DONE** — async_net reachable, worker/VM không · API consistency/R1–R9 **DONE** |
| `opencode-go/iceman-contributor-free` | săn phá chốt ST-514n `ses_d9bb76363ffeg4Ej54n0D5e67c` · tái kiểm 2 ca `ses_d9bb0044bffe378lG7ZceOnUQC` | docs recheck **DONE** (317/887/546 khớp) · S158 Iceman **DONE** · fs.walk repro **DONE** (đã vá S159) · list perf **DONE** · security/docs/examples/tests/errors **DONE** |
| `opencode/*`, Beam và mọi model ngoài `opencode-go/*` | **không dùng** | Từ `VD-600`: fleet **chỉ** model `opencode-go/*` (free); kết quả cũ parity/perf của `opencode/iceman-free` giữ làm tham chiếu (`/tmp/opencode/audit-fleet/{parity,perf}.md`) |
