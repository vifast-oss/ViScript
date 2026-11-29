# ST-367a — FIX THẬT #99: bytecode `Span` mang `file_id`

- Ngày: 2026-11-29 (UTC)
- Nhánh/worktree: `plan/st367a` @ `/home/ps/viswt/st367a`, nền `main` `fa6a694d`
- Quyết định: **VD-396** (A0 giao Builder sửa thật, không phải repro/docs-only như VD-395)
- Phạm vi: **8 tệp sản phẩm** + 17 tệp test (cơ học thêm `file_id: 0`) — nằm trong ngưỡng HOLD (~10 tệp sản phẩm / golden churn > 20). **Golden churn = 0** (không có `.out` nào trong `test/` chứa tên tệp chẩn đoán).

## 1. Ca đỏ (trước fix)

Driver: `/home/ps/vislogs/st353a-repro-99.sh` + `st362a-repro-99.sh` → bản gộp `/home/ps/vislogs/st367a-repro-99.sh` (3 ca / 8 lệnh).
Log: `/home/ps/vislogs/st367a-repro-before-fix.log`, sha256 `f0cd2943cdd9e5f316a93b2a7f21c8df3b816723e82eaa44a16a28caabb9f782`.
Binary trước: `/home/ps/vistmp/st367a-target/debug/vis` sha256 `f5cf3fa52b65c0a81822c455bf37b726100fb2b7e67ae80065ef47383568c5d9`.

| Ca | VM | interp | kết luận |
|---|---|---|---|
| `mot-module` | `util.vis:3:5` | `util.vis:3:5` | đúng (heuristic ST-240 còn gặp may) |
| `covered` (ST-362a) | **`main.vis:1:23`** | `util.vis:1:23` | **sai tệp** |
| `hai-module` (ST-353a) | **`main.vis:4:5`** | `util.vis:3:5` | **sai tệp** |

## 2. Root cause & cách sửa

`format::Span` chỉ có `{start:u32, end:u32}`; `Gen::push` (`codegen/f.rs`) bỏ `vis_syntax::Span.file`;
VM (`vm/exec.rs`) dựng span bằng `Span::new(start,end)` ⇒ `file = 0`. CLI `vi_tri_runtime`
(`run_cmd/ho_tro.rs`, ST-240/#177) vì thế phải đoán tệp theo độ dài byte: tệp chính che được
byte-span ⇒ không map sang module ⇒ báo sai (`hai-module` hai module còn trùng byte-span nên
điều kiện "duy nhất" cũng không cứu được).

Sửa (8 tệp sản phẩm):

1. `vis-bytecode/src/format.rs` — thêm `pub file_id: u16` vào `Span` (khớp `vis_syntax::Span.file`
   / chỉ số `file_rel`, chính = 0). Cập nhật doc bố cục artifact.
2. `vis-bytecode/src/encode.rs` / `decode.rs` — ghi/đọc thêm `u16` mỗi span; thêm `span_file()`
   cho test. **Bố cục +2 byte/span**.
3. `vis-bytecode/src/codegen/f.rs` — `F::push` gắn `file_id: span.file`.
4. `vis-bytecode/src/verify.rs` — ghi rõ bảng span 3 trường vẫn phải khớp `code` (không đổi kiểm).
5. `vis-vm/src/vm/exec.rs` — `Span::new_file(s.file_id, …)` thay `Span::new(…)`.
6. `vis-cli/src/cli/run_cmd/ho_tro.rs` — heuristic chỉ chạy cho span **tổng hợp `(0,0)`**;
   span thật tin `d.span.file`.
7. `vis-loader/src/cache.rs` — nhãn `+st367a-span-file-id-2026-11-29` trong `PHIEN_BAN` +
   ghim lại hash khoá; cache 2-field cũ tự vô hiệu (nếu không, `decode` đọc `file_id` từ byte của span kế).

**Không** thêm opcode/tag ⇒ `MAGIC`/`VERSION = 2`/`INSTRUMENTED_VERSION = 3`/`SO_THE = 55`/`API-VBC1.txt` giữ nguyên ("VBC1 53→54" của lệnh giao không phát sinh); dùng nhãn cache theo tiền lệ VD-129/ST-319d.

Test mới (2, đặt trong aggregator có sẵn — **0 `.rs` cấp 1 mới**):
- `vis-bytecode/tests/bytecode_it/roundtrip.rs::span_file_id_song_sinh_qua_encode_decode` —
  hai span cùng byte-span nhưng `file_id` 0/1 sống qua `encode`/`decode` + kiểm 10 byte/span.
- `vis-cli/tests/cli_it/modules.rs::vm_trap_module_trung_byte_span_bao_dung_tep` — cả 2 góc đỏ,
  VM và interp cùng báo đúng tệp.

**0 crate mới, 0 `#![allow]` mới, 0 API Rust công khai đổi** (chỉ thêm field công khai vào `Span`).

## 3. Ca xanh (sau fix)

Log: `/home/ps/vislogs/st367a-repro-after-fix.log`, sha256 `a22dd02ab3ff94c7e73b03567a12018207f2d4ea772492cd56d4c8a9ceb11a72`.
Binary sau: sha256 `bc442b0859bb9213b4a06e37a4aff82cfbcfb9602cafc004a597ae182e8f1908`.

| Ca | VM | interp |
|---|---|---|
| `mot-module` | `util.vis:3:5` | `util.vis:3:5` |
| `covered` | **`util.vis:1:23`** | `util.vis:1:23` |
| `hai-module` | **`util.vis:3:5`** | `util.vis:3:5` |

VM ≡ interp ở cả 3 ca; exit 101 / VS0502 không đổi.

## 4. Cổng & đo

- `./vis-dev gate --fast`: **PASS**, fmt OK, clippy OK, luật R1..R10 OK, DAG OK, build OK,
  **3973 passed / 4 skipped** (= baseline 3971 + 2 test mới).
  Log `/home/ps/vislogs/st367a-gate.log`, sha256 `0859d563de78f901b21648a87f4be0f4aed5a0425777250911a4056e5f7ccb65`.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**, `tong=100000`, `chay=94425`, `loi_tinh=5575`, 59,7 s.
  Log `/home/ps/vislogs/st367a-diff-100k.log`, sha256 `60729a2e5d07653ba0d542bc572cd443a6a3f272c9f252a6981a0305aa8262ed`.
- Đĩa: 11G → **6,0G** trống sau gate/diff (vẫn > ngưỡng dừng 5G; target riêng
  `/home/ps/vistmp/st367a-target`, không đụng repo chính).

## 5. Bất biến

Không merge/push/tag; không đụng repo chính; không đụng `docs/`, sổ nợ `SO-NO.md`, `QUEUE.md`,
`DECISIONS.md`, `ACTIVE/STATE/ROADMAP`. Không soak/fuzz dài (VD-289). `#99` để A0 chốt đóng/mở
ở Sóng 56; A0 quyết riêng phần sổ/báo cáo.
