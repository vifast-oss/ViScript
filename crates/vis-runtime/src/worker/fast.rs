// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ADR-002 Step1/Step2** — lõi fast path CPU thuần (`CpuPure`): slot/chunk/job/batch.
//! Tách khỏi `pool.rs` để giữ `pool.rs` dưới trần mềm 1.000 dòng (VD-450, R1).

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use super::ctx::WorkerCtx;
use super::pool::{
    BatchItem, CancelRef, Job, JobKind, PoolMode, QueuedTask, SharedFn, TaskFn, TaskHandle,
    BATCH_CHUNK,
};
use super::proto::WorkerError;
use super::proto::{EnvMap, SendValue, TaskId};

/// **ADR-002 Step1** — closure CPU thuần (không WorkerCtx).
pub(crate) type FastFn = Box<dyn FnOnce(&SendValue) -> Result<SendValue, String> + Send>;

/// **ADR-002 Step1** — một item trong lô CPU thuần.
#[doc(hidden)]
pub struct FastItem {
    pub id: TaskId,
    pub payload: Arc<SendValue>,
    pub f: FastFn,
}

/// **ADR-002 Step1** — outcome slot ghi một lần bởi worker, đọc ở join.
#[doc(hidden)]
#[derive(Debug)]
pub struct Slot {
    pub value: Result<SendValue, String>,
    pub cancelled: bool,
}

/// **ADR-002 Step1** — tham chiếu slot trong chunk.
pub(crate) type FastSlotRef = (Arc<[OnceLock<Slot>]>, usize);

/// **ADR-002 Step1** — một chunk <= 512 task CPU thuần.
#[doc(hidden)]
pub struct FastChunk {
    pub items: Vec<FastItem>,
    pub slots: Arc<[OnceLock<Slot>]>,
    pub cancel: Arc<[AtomicBool]>,
}

/// **ADR-002 Step1** — job gửi xuống worker (FastBatch).
pub(crate) struct FastJob {
    pub items: Vec<FastItem>,
    pub slots: Arc<[OnceLock<Slot>]>,
    pub cancel: Arc<[AtomicBool]>,
}

/// **ADR-002 Step1** — lô fast đang chờ join.
pub(crate) struct FastBatch {
    pub items: Vec<FastItem>,
    pub slots: Arc<[OnceLock<Slot>]>,
    pub cancel: Arc<[AtomicBool]>,
    pub dispatched: bool,
}

impl super::pool::WorkerPool {
    /// **ST-291 (P2b-1)** — gửi **một lô** job `(payload, f)` xuống pool, trả handle đúng thứ tự.
    ///
    /// Gộp phần dựng `TaskId`/cờ huỷ/board vào một lần gọi; W=1 vẫn chạy tuần tự trong
    /// `join` như `spawn_shared`. Không đổi semantics `spawn`: task chưa chạy tới `await`/join.
    pub fn spawn_shared_batch<F>(
        &mut self,
        jobs: Vec<(Arc<SendValue>, F)>,
        cancelled: bool,
    ) -> Result<Vec<TaskHandle>, WorkerError>
    where
        F: FnOnce(&mut WorkerCtx, &SendValue) -> Result<SendValue, String> + Send + 'static,
    {
        let mut handles = Vec::with_capacity(jobs.len());
        match self.mode.as_mut().ok_or(WorkerError::ChannelClosed)? {
            PoolMode::Sequential { queue } => {
                let wait_board = self.wait_board.clone();
                for (payload, f) in jobs {
                    let id = TaskId(self.next);
                    self.next += 1;
                    let cancel = Arc::new(AtomicBool::new(cancelled));
                    let wb = wait_board.clone();
                    let task: TaskFn = Box::new(move |ctx| {
                        let result = f(ctx, &payload);
                        if let Some(board) = &wb {
                            board.publish(id, result.clone());
                        }
                        result
                    });
                    queue.push(QueuedTask {
                        id,
                        cancel: Arc::clone(&cancel),
                        task,
                    });
                    self.order.push(id);
                    self.fast_slot_of.push(None);
                    handles.push(TaskHandle {
                        id,
                        cancel: CancelRef::Single(cancel),
                    });
                }
            }
            PoolMode::Parallel { txs, .. } => {
                let n = txs.len();
                let wait_board = self.wait_board.clone();
                let outcome_board = self.outcome_board.clone();
                // **ST-411b (VD-479 / Bẫy 1)**: chunk động — n_jobs nhỏ => chunk_size=1 để rải đều.
                let n_jobs = jobs.len();
                let chunk_size = if n_jobs <= n * 8 {
                    1
                } else {
                    (n_jobs.div_ceil(n * 4)).clamp(1, BATCH_CHUNK)
                };
                let mut chunks: Vec<Vec<BatchItem>> = (0..n).map(|_| Vec::new()).collect();
                for (i, (payload, f)) in jobs.into_iter().enumerate() {
                    let id = TaskId(self.next);
                    self.next += 1;
                    let cancel = Arc::new(AtomicBool::new(cancelled));
                    let f: SharedFn = Box::new(f);
                    let chunk = (i / chunk_size) % n;
                    chunks[chunk].push(BatchItem {
                        id,
                        cancel: Arc::clone(&cancel),
                        payload,
                        f,
                    });
                    self.order.push(id);
                    self.fast_slot_of.push(None);
                    handles.push(TaskHandle {
                        id,
                        cancel: CancelRef::Single(cancel),
                    });
                }
                for (ci, items) in chunks.into_iter().enumerate() {
                    if items.is_empty() {
                        continue;
                    }
                    txs[ci]
                        .send(Job {
                            kind: JobKind::Batch(items),
                            snapshot: self.root.clone(),
                            wait_board: wait_board.clone(),
                            outcome_board: outcome_board.clone(),
                        })
                        .map_err(|_| WorkerError::ChannelClosed)?;
                }
            }
        }
        Ok(handles)
    }

    /// **ADR-002 Step1** — lô task CPU thuần, không `WorkerCtx`/`TaskOutcome` per task.
    /// Additive, `#[doc(hidden)]`; đường general vẫn là mặc định.
    #[doc(hidden)]
    pub fn spawn_cpu_batch<F>(
        &mut self,
        jobs: Vec<(Arc<SendValue>, F)>,
        cancelled: bool,
    ) -> Result<Vec<TaskHandle>, WorkerError>
    where
        F: FnOnce(&SendValue) -> Result<SendValue, String> + Send + 'static,
    {
        let mut handles = Vec::with_capacity(jobs.len());
        match self.mode.as_mut().ok_or(WorkerError::ChannelClosed)? {
            PoolMode::Sequential { .. } => {
                let njobs = jobs.len();
                let slots: Arc<[OnceLock<Slot>]> = (0..njobs)
                    .map(|_| OnceLock::new())
                    .collect::<Vec<_>>()
                    .into();
                let cancel: Arc<[AtomicBool]> = (0..njobs)
                    .map(|_| AtomicBool::new(cancelled))
                    .collect::<Vec<_>>()
                    .into();
                let mut items = Vec::with_capacity(njobs);
                for (i, (payload, f)) in jobs.into_iter().enumerate() {
                    let id = TaskId(self.next);
                    self.next += 1;
                    items.push(FastItem {
                        id,
                        payload,
                        f: Box::new(f),
                    });
                    self.order.push(id);
                    self.fast_slot_of.push(Some((Arc::clone(&slots), i)));
                    handles.push(TaskHandle {
                        id,
                        cancel: CancelRef::Chunk {
                            chunk: Arc::clone(&cancel),
                            index: i,
                        },
                    });
                }
                self.fast_batches.push(FastBatch {
                    items,
                    slots,
                    cancel,
                    dispatched: false,
                });
            }
            PoolMode::Parallel { txs, .. } => {
                let n = txs.len();
                let wait_board = self.wait_board.clone();
                let outcome_board = self.outcome_board.clone();
                let mut worker_items: Vec<Vec<FastItem>> = (0..n).map(|_| Vec::new()).collect();
                let mut worker_slots: Vec<Vec<OnceLock<Slot>>> =
                    (0..n).map(|_| Vec::new()).collect();
                let mut worker_cancel: Vec<Vec<AtomicBool>> = (0..n).map(|_| Vec::new()).collect();
                let fast_base = self.fast_slot_of.len();
                let n_jobs = jobs.len();
                let chunk_size = if n_jobs <= n * 8 {
                    1
                } else {
                    (n_jobs.div_ceil(n * 4)).clamp(1, BATCH_CHUNK)
                };
                let mut task_info: Vec<(TaskId, usize, usize)> = Vec::with_capacity(jobs.len());
                for (ti, (payload, f)) in jobs.into_iter().enumerate() {
                    let id = TaskId(self.next);
                    self.next += 1;
                    let worker = (ti / chunk_size) % n;
                    let local = worker_items[worker].len();
                    worker_items[worker].push(FastItem {
                        id,
                        payload,
                        f: Box::new(f),
                    });
                    worker_slots[worker].push(OnceLock::new());
                    worker_cancel[worker].push(AtomicBool::new(cancelled));
                    task_info.push((id, worker, local));
                    self.order.push(id);
                    self.fast_slot_of.push(None);
                }
                let worker_slot_arcs: Vec<Arc<[OnceLock<Slot>]>> =
                    worker_slots.into_iter().map(|v| v.into()).collect();
                let worker_cancel_arcs: Vec<Arc<[AtomicBool]>> =
                    worker_cancel.into_iter().map(|v| v.into()).collect();
                for (ti, (id, worker, local)) in task_info.iter().enumerate() {
                    self.fast_slot_of[fast_base + ti] =
                        Some((Arc::clone(&worker_slot_arcs[*worker]), *local));
                    handles.push(TaskHandle {
                        id: *id,
                        cancel: CancelRef::Chunk {
                            chunk: Arc::clone(&worker_cancel_arcs[*worker]),
                            index: *local,
                        },
                    });
                }
                for (wi, items) in worker_items.into_iter().enumerate() {
                    if items.is_empty() {
                        continue;
                    }
                    let slots = Arc::clone(&worker_slot_arcs[wi]);
                    let cancel = Arc::clone(&worker_cancel_arcs[wi]);
                    txs[wi]
                        .send(Job {
                            kind: JobKind::FastBatch(FastJob {
                                items,
                                slots,
                                cancel,
                            }),
                            snapshot: EnvMap::new(),
                            wait_board: wait_board.clone(),
                            outcome_board: outcome_board.clone(),
                        })
                        .map_err(|_| WorkerError::ChannelClosed)?;
                }
            }
        }
        Ok(handles)
    }
}

/// Chạy các lô CPU thuần (W=1) trước khi đọc slot (tách từ pool.rs để giữ ≤700 dòng).
impl Drop for super::pool::WorkerPool {
    fn drop(&mut self) {
        if let Some(super::pool::PoolMode::Parallel {
            txs,
            workers,
            board,
        }) = self.mode.take()
        {
            drop(txs);
            drop(board);
            for h in workers {
                let _ = h.join();
            }
        }
        if let Some(board) = &self.wait_board {
            board.close();
        }
        if let Some(board) = &self.outcome_board {
            board.close();
        }
    }
}

pub(crate) fn run_fast_batches_sequential(fast_batches: Vec<FastBatch>) {
    for batch in fast_batches {
        if batch.dispatched {
            continue;
        }
        let items = batch.items;
        for (i, item) in items.into_iter().enumerate() {
            if batch.cancel[i].load(std::sync::atomic::Ordering::Acquire) {
                let _ = batch.slots[i].set(Slot {
                    value: Err("tác vụ bị huỷ".to_string()),
                    cancelled: true,
                });
                continue;
            }
            let result = (item.f)(&item.payload);
            let cancelled = batch.cancel[i].load(std::sync::atomic::Ordering::Acquire);
            let _ = batch.slots[i].set(Slot {
                value: result,
                cancelled,
            });
        }
    }
}
