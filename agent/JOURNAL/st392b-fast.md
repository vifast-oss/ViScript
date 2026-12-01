# ST-392b / ADR-002 Step 1 — chunk-local CPU fast path (envelope) — **HOLD**

**Ngày**: 2026-12-01 (Sóng 81, autonomous per A0 directive).
**Nhánh**: `st392b-fast`, commit `4f4e626a` (chưa merge vào `main`).
**Phạm vi**: `crates/vis-runtime/src/worker/pool.rs` + `crates/vis-cli/examples/vs3_worker_eval_p2b_overhead.rs`. Không chạm `agent/**`/`docs/adr/**`/`Cargo.toml`.

## Thay đổi

- Additive `#[doc(hidden)]` `spawn_cpu_batch` + `FastChunk`/`Slot` (`Arc<[OnceLock<Slot>]>`, 512/chunk) + `Arc<[AtomicBool]>` cho cancel; join đọc slot theo `self.order` rồi chuyển một lần sang `TaskOutcome`; board publish đúng một lần.
- 3 unit test trong `pool.rs`: `fast_slot_order`, `fast_cancel`, `fast_pre_cancelled`.
- Đường general giữ nguyên (default); VS0506/VS0509/VS0510 byte-identical; 0 `unsafe`; R8 39/40.

## Bằng chứng

- `cargo test -p vis-runtime` → **298 pass** (incl. 3 fast_*), 0 fail.
- `cargo clippy -p vis-runtime -p vis-cli --all-targets -- -D warnings` → PASS.
- `./vis-dev gate --fast` → **PASS**, log `/home/ps/vislogs/st392b-gate.log`, sha256 `9b87d18950bbf50c4fefc11565c647b3338f814d1386ec4eaaaca1c82792a5e2`.
- Đo (`VS3_P2B_N=10000`, `REPS=3`, load 1.52): `pool4_none` **15.0 → 3.5 ms** (target ≤4.3 ms **ĐẠT**); `W4/W1 = 3.3/1.2 = 2.75×` (target ≤1.8× **CHƯA ĐẠT**). Log `/home/ps/vislogs/st392b-profile.log`, sha256 `d4241015cce355ece24c3efd1a3d0327be4277aa4696139f0b0285664baa96af`.

## Kết luận

**HOLD** theo ADR-002 §3.4 ngưỡng dừng (W4/W1 > 1.8×). Không tự mở rộng sang `unsafe`/`Box::leak`/`reset_for_task`. Báo A0 quyết định có tiếp tục Bước 2 (engine wiring) hay điều chỉnh ngưỡng. Commit `4f4e626a` để A0 review.