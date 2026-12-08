// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-310a** — bảng kết quả + `WorkerPool` (tách từ `rt/worker.rs`, nguyên văn).

use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

use crate::rt::fee::{BudgetSnapshot, SharedBudget};

use super::board::{OutcomeBoard, TaskWaitBoard};
use super::ctx::WorkerCtx;
use super::proto::*;

/// **VS3-3b** — buffer `print` của **một task** (worker pool opt-in). Task chỉ ghi vào buffer
/// riêng; worker pool merge theo **thứ tự spawn** để W=1/W>1 byte-identical (VD-271 B3).
#[doc(hidden)]
#[derive(Debug, Default)]
pub struct TaskOutput {
    buf: String,
}

impl TaskOutput {
    pub fn push_str(&mut self, s: &str) {
        self.buf.push_str(s);
    }

    pub fn into_string(self) -> String {
        self.buf
    }
}

/// Kết quả một task, giữ output riêng để merge theo spawn order.
#[doc(hidden)]
#[derive(Debug, Clone)]
pub struct TaskOutcome {
    pub id: TaskId,
    pub result: Result<SendValue, String>,
    pub output: String,
    pub cancelled: bool,
    /// Top-level `var` task đã ghi (chỉ W>1; W=1 ghi trực tiếp env chung).
    pub dirty: Vec<String>,
    pub budget_used: i64,
}

/// Kết quả `join`: output đã merge, outcome theo spawn order, env cuối (W=1), budget cuối.
#[doc(hidden)]
#[derive(Debug)]
pub struct PoolResult {
    pub output: String,
    pub outcomes: Vec<TaskOutcome>,
    pub env: EnvMap,
    pub budget: Option<BudgetSnapshot>,
}

/// Handle trả cho caller; `cancel()` là **hợp tác** (task phải gọi `ctx.check_cancel()`).
#[doc(hidden)]
#[derive(Clone)]
pub struct TaskHandle {
    pub(crate) id: TaskId,
    pub(crate) cancel: CancelRef,
}

#[derive(Clone)]
pub(crate) enum CancelRef {
    Single(Arc<AtomicBool>),
    Chunk {
        chunk: Arc<[AtomicBool]>,
        index: usize,
    },
}

impl TaskHandle {
    pub fn id(&self) -> TaskId {
        self.id
    }

    pub fn cancel(&self) {
        self.cancel_flag().store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel_flag().load(Ordering::Acquire)
    }

    fn cancel_flag(&self) -> &AtomicBool {
        match &self.cancel {
            CancelRef::Single(a) => a,
            CancelRef::Chunk { chunk, index } => &chunk[*index],
        }
    }
}

pub(crate) type TaskFn = Box<dyn FnOnce(&mut WorkerCtx) -> Result<SendValue, String> + Send>;

/// **ST-291 (P2b-1)** — closure của một job trong lô gửi pool (payload `Arc` + fn).
pub(crate) type SharedFn =
    Box<dyn FnOnce(&mut WorkerCtx, &SendValue) -> Result<SendValue, String> + Send>;

/// Số task con tối đa trong một message `Job` (batch). 512 đủ cắt chi phí channel cho
/// 10k task mà vẫn cân tải tốt khi task không đều.
pub(crate) const BATCH_CHUNK: usize = 512;

/// Một task con trong job lô: giữ `TaskId`/cờ huỷ riêng để `await`/cancel từng task.
pub(crate) struct BatchItem {
    pub id: TaskId,
    pub cancel: Arc<AtomicBool>,
    pub payload: Arc<SendValue>,
    pub f: SharedFn,
}

pub(crate) struct QueuedTask {
    pub id: TaskId,
    pub cancel: Arc<AtomicBool>,
    pub task: TaskFn,
}

/// **ST-291 (P2b-1)**: job đơn (đường cũ) hoặc **một lô** task con. Lô chỉ gửi `workers`
/// message thay vì N message, cắt chi phí channel/wakeup cho 10k task cực nhỏ.
pub(crate) enum JobKind {
    One {
        id: TaskId,
        cancel: Arc<AtomicBool>,
        task: TaskFn,
    },
    Batch(Vec<BatchItem>),
    /// **ADR-002 Step1**: lô task CPU thuần, không WorkerCtx/TaskOutcome per task.
    FastBatch(FastJob),
}

use super::fast::*;

pub(crate) struct Job {
    pub kind: JobKind,
    pub snapshot: EnvMap,
    pub wait_board: Option<Arc<TaskWaitBoard>>,
    pub outcome_board: Option<Arc<OutcomeBoard>>,
}

pub(crate) struct CompletionBoard {
    pub(crate) rx: mpsc::Receiver<TaskOutcome>,
    pub(crate) pending: HashMap<TaskId, TaskOutcome>,
}

impl CompletionBoard {
    fn wait(&mut self, id: TaskId) -> Result<TaskOutcome, WorkerError> {
        if let Some(o) = self.pending.remove(&id) {
            return Ok(o);
        }
        loop {
            match self.rx.recv() {
                Ok(o) if o.id == id => return Ok(o),
                Ok(o) => {
                    self.pending.insert(o.id, o);
                }
                Err(_) => return Err(WorkerError::ChannelClosed),
            }
        }
    }
}

pub(crate) enum PoolMode {
    Sequential {
        queue: Vec<QueuedTask>,
    },
    Parallel {
        steal: Arc<super::steal::StealPool<Job>>,
        board: CompletionBoard,
        workers: Vec<std::thread::JoinHandle<()>>,
    },
}

/// Worker pool **opt-in/test-only**. `workers == 1` chạy tuần tự trên caller (shared env);
/// `workers > 1` chạy N thread, mỗi task nhận snapshot top-level `var`.
pub struct WorkerPool {
    pub(crate) workers: usize,
    pub(crate) root: EnvMap,
    pub(crate) budget: Option<Arc<SharedBudget>>,
    pub(crate) wait_board: Option<Arc<TaskWaitBoard>>,
    pub(crate) outcome_board: Option<Arc<OutcomeBoard>>,
    pub(crate) mode: Option<PoolMode>,
    pub(crate) next: u64,
    pub(crate) order: Vec<TaskId>,
    pub(crate) fast_slot_of: Vec<Option<FastSlotRef>>,
    pub(crate) fast_batches: Vec<FastBatch>,
}

impl WorkerPool {
    pub fn new(workers: usize, root: EnvMap) -> Result<Self, WorkerError> {
        Self::new_inner(workers, root, None)
    }

    pub fn with_budget(
        workers: usize,
        root: EnvMap,
        budget: Arc<SharedBudget>,
    ) -> Result<Self, WorkerError> {
        Self::new_inner(workers, root, Some(budget))
    }

    fn new_inner(
        workers: usize,
        root: EnvMap,
        budget: Option<Arc<SharedBudget>>,
    ) -> Result<Self, WorkerError> {
        if workers == 0 {
            return Err(WorkerError::InvalidWorkers);
        }
        #[cfg(target_arch = "wasm32")]
        let workers = 1usize;
        let mode = if workers == 1 {
            PoolMode::Sequential { queue: Vec::new() }
        } else {
            #[cfg(target_arch = "wasm32")]
            {
                // WASI: không spawn thread OS, fallback tuần tự.
                let _ = workers;
                let _ = budget;
                PoolMode::Sequential { queue: Vec::new() }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let (out_tx, out_rx) = mpsc::channel::<TaskOutcome>();
                let steal = Arc::new(super::steal::StealPool::<Job>::new(workers));
                let mut handles = Vec::with_capacity(workers);
                for wi in 0..workers {
                    let steal = Arc::clone(&steal);
                    let out_tx = out_tx.clone();
                    let budget = budget.clone();
                    handles.push(std::thread::spawn(move || {
                        worker_loop(wi, steal, out_tx, budget)
                    }));
                }
                drop(out_tx);
                PoolMode::Parallel {
                    steal,
                    board: CompletionBoard {
                        rx: out_rx,
                        pending: HashMap::new(),
                    },
                    workers: handles,
                }
            }
        };
        Ok(Self {
            workers,
            root,
            budget,
            wait_board: None,
            outcome_board: None,
            mode: Some(mode),
            next: 0,
            order: Vec::new(),
            fast_slot_of: Vec::new(),
            fast_batches: Vec::new(),
        })
    }

    pub fn workers(&self) -> usize {
        self.workers
    }

    /// Env chung của main (W=1 đọc/ghi trực tiếp khi join; W>1 vẫn là mốc snapshot).
    pub fn set_env(&mut self, name: impl Into<String>, value: SendValue) {
        self.root.insert(name.into(), value);
    }

    pub fn get_env(&self, name: &str) -> Option<&SendValue> {
        self.root.get(name)
    }

    /// Gắn **bảng completion proxy** (opt-in) để `await` theo `TaskId`; gọi trước `spawn`.
    /// Một board dùng cho một pool; kết quả đã publish vẫn đọc được sau `join`.
    pub fn attach_wait_board(&mut self, board: Arc<TaskWaitBoard>) {
        self.wait_board = Some(board);
    }

    /// **P2**: gắn board outcome đầy đủ (result/output/dirty) để `await` trước `join`.
    pub fn attach_outcome_board(&mut self, board: Arc<OutcomeBoard>) {
        self.outcome_board = Some(board);
    }

    /// Spawn một task; closure phải `Send` và không được giữ `Value`/`Rc`.
    pub fn spawn<F>(&mut self, f: F) -> Result<TaskHandle, WorkerError>
    where
        F: FnOnce(&mut WorkerCtx) -> Result<SendValue, String> + Send + 'static,
    {
        self.spawn_inner(f, false)
    }

    /// **P2b/test**: spawn với cờ huỷ **bật trước khi job vào queue**. Dùng cho
    /// `cancel_before`: worker kiểm cờ trước khi chạy nên không có race
    /// “check false → main cancel → chạy task”.
    pub fn spawn_cancelled<F>(&mut self, f: F) -> Result<TaskHandle, WorkerError>
    where
        F: FnOnce(&mut WorkerCtx) -> Result<SendValue, String> + Send + 'static,
    {
        self.spawn_inner(f, true)
    }

    fn spawn_inner<F>(&mut self, f: F, cancelled: bool) -> Result<TaskHandle, WorkerError>
    where
        F: FnOnce(&mut WorkerCtx) -> Result<SendValue, String> + Send + 'static,
    {
        let id = TaskId(self.next);
        self.next += 1;
        let cancel = Arc::new(AtomicBool::new(cancelled));
        let wait_board = self.wait_board.clone();
        let task: TaskFn = Box::new(move |ctx| {
            let result = f(ctx);
            if let Some(board) = &wait_board {
                board.publish(id, result.clone());
            }
            result
        });
        let snapshot = self.root.clone();
        let mode = self.mode.as_mut().ok_or(WorkerError::ChannelClosed)?;
        match mode {
            PoolMode::Sequential { queue } => queue.push(QueuedTask {
                id,
                cancel: Arc::clone(&cancel),
                task,
            }),
            PoolMode::Parallel { steal, .. } => {
                steal.push_global(Job {
                    kind: JobKind::One {
                        id,
                        cancel: Arc::clone(&cancel),
                        task,
                    },
                    snapshot,
                    wait_board: self.wait_board.clone(),
                    outcome_board: self.outcome_board.clone(),
                });
            }
        }
        self.order.push(id);
        self.fast_slot_of.push(None);
        Ok(TaskHandle {
            id,
            cancel: CancelRef::Single(cancel),
        })
    }

    /// **Move payload**: chuyển hẳn `payload` vào task, không copy trên producer.
    /// Dùng khi caller không còn cần giá trị (payload dựng mới hoặc đã tách ownership);
    /// handler nhận payload trong heap của worker (W=1: ngay trên caller).
    pub fn spawn_with_payload<F>(
        &mut self,
        payload: SendValue,
        f: F,
    ) -> Result<TaskHandle, WorkerError>
    where
        F: FnOnce(&mut WorkerCtx, SendValue) -> Result<SendValue, String> + Send + 'static,
    {
        self.spawn(move |ctx| f(ctx, payload))
    }

    /// **Worker-copy**: gửi `Arc<SendValue>` (O(1)); worker tự clone payload vào heap
    /// của mình khi chạy task. Tránh copy tuần tự trên producer cho payload lớn
    /// (list10k/map1k); `Arc` chỉ là template bất biến, không shared mutable heap.
    pub fn spawn_worker_copy<F>(
        &mut self,
        payload: Arc<SendValue>,
        f: F,
    ) -> Result<TaskHandle, WorkerError>
    where
        F: FnOnce(&mut WorkerCtx, SendValue) -> Result<SendValue, String> + Send + 'static,
    {
        self.spawn(move |ctx| {
            let payload = (*payload).clone();
            f(ctx, payload)
        })
    }

    /// **Shared read-only**: task giữ `Arc<SendValue>` và chỉ nhận `&SendValue`; **không**
    /// deep clone payload. Producer clone `Arc` O(1), worker đọc trực tiếp.
    ///
    /// Chỉ dùng khi task **không sửa** payload (kiểu `&` chặn mutation). Cần sở hữu/sửa
    /// payload thì dùng [`Self::spawn_worker_copy`] hoặc [`Self::spawn_with_payload`].
    /// Opt-in/test-only; W=1/W>1, print merge, cross-write, budget giữ nguyên như `spawn`.
    pub fn spawn_shared<F>(
        &mut self,
        payload: Arc<SendValue>,
        f: F,
    ) -> Result<TaskHandle, WorkerError>
    where
        F: FnOnce(&mut WorkerCtx, &SendValue) -> Result<SendValue, String> + Send + 'static,
    {
        self.spawn(move |ctx| f(ctx, &payload))
    }

    /// Như [`Self::spawn_shared`] nhưng cờ huỷ **true từ trước khi gửi job**.
    pub fn spawn_shared_cancelled<F>(
        &mut self,
        payload: Arc<SendValue>,
        f: F,
    ) -> Result<TaskHandle, WorkerError>
    where
        F: FnOnce(&mut WorkerCtx, &SendValue) -> Result<SendValue, String> + Send + 'static,
    {
        self.spawn_shared_with_cancel(payload, f, true)
    }

    /// Như [`Self::spawn_shared`] với cờ huỷ chọn trước (`cancelled=true` ⇒ pre-cancelled).
    pub fn spawn_shared_with_cancel<F>(
        &mut self,
        payload: Arc<SendValue>,
        f: F,
        cancelled: bool,
    ) -> Result<TaskHandle, WorkerError>
    where
        F: FnOnce(&mut WorkerCtx, &SendValue) -> Result<SendValue, String> + Send + 'static,
    {
        self.spawn_inner(move |ctx| f(ctx, &payload), cancelled)
    }

    /// Join tất cả task; merge output theo **spawn order**. W>1 có ghi chéo ⇒ `CrossWrite`.
    pub fn join(mut self) -> Result<PoolResult, WorkerError> {
        // **VD-453**: chỉ bỏ qua publish fast ở nhánh `Parallel` (worker_loop đã publish); ở
        // `Sequential`, worker_loop không chạy ⇒ phải publish ở đây.
        let is_parallel = matches!(self.mode, Some(PoolMode::Parallel { .. }));
        let mode = self.mode.take().ok_or(WorkerError::ChannelClosed)?;
        let mut outcomes = Vec::with_capacity(self.order.len());
        let mut env = self.root.clone();
        let fast_batches = std::mem::take(&mut self.fast_batches);
        match mode {
            PoolMode::Sequential { queue } => {
                let mut general_outcomes: HashMap<TaskId, TaskOutcome> = HashMap::new();
                for q in queue {
                    if q.cancel.load(Ordering::Acquire) {
                        general_outcomes.insert(q.id, cancelled_outcome(q.id));
                        continue;
                    }
                    let mut ctx = WorkerCtx::new(
                        env.clone(),
                        true,
                        Arc::clone(&q.cancel),
                        self.budget.clone(),
                    );
                    let result = (q.task)(&mut ctx);
                    env = ctx.globals().clone();
                    general_outcomes.insert(q.id, ctx.into_outcome(q.id, result));
                }
                // Chạy các lô CPU thuần (W=1) trước khi đọc slot.
                super::fast::run_fast_batches_sequential(fast_batches);
                for (idx, id) in self.order.iter().enumerate() {
                    if let Some(Some((slots, slot_idx))) = self.fast_slot_of.get(idx) {
                        let slot = slots[*slot_idx].get().expect("fast slot filled");
                        outcomes.push(TaskOutcome {
                            id: *id,
                            result: slot.value.clone(),
                            output: String::new(),
                            cancelled: slot.cancelled,
                            dirty: Vec::new(),
                            budget_used: 0,
                        });
                    } else if let Some(o) = general_outcomes.remove(id) {
                        outcomes.push(o);
                    }
                }
            }
            PoolMode::Parallel {
                steal,
                mut board,
                workers,
            } => {
                steal.close();
                for h in workers {
                    h.join().map_err(|_| WorkerError::ChannelClosed)?;
                }
                for (idx, id) in self.order.iter().enumerate() {
                    if let Some(Some((slots, slot_idx))) = self.fast_slot_of.get(idx) {
                        let slot = slots[*slot_idx].get().expect("fast slot filled");
                        outcomes.push(TaskOutcome {
                            id: *id,
                            result: slot.value.clone(),
                            output: String::new(),
                            cancelled: slot.cancelled,
                            dirty: Vec::new(),
                            budget_used: 0,
                        });
                    } else {
                        outcomes.push(board.wait(*id)?);
                    }
                }
            }
        }

        // Công bố nốt kết quả cho proxy (W=1, task huỷ trước khi chạy, hoặc task đã xong
        // trước khi caller kịp chờ); `publish` là first-wins nên không ghi đè.
        // **VD-452**: fast tasks đã publish trong worker_loop ⇒ bỏ qua ở đây để tránh double-publish.
        if let Some(board) = &self.wait_board {
            for (i, o) in outcomes.iter().enumerate() {
                // **VD-453**: chỉ bỏ qua fast ở nhánh `Parallel` (worker_loop đã publish);
                // ở `Sequential`, worker_loop không chạy ⇒ phải publish ở đây.
                if is_parallel
                    && self
                        .fast_slot_of
                        .get(i)
                        .map(|x| x.is_some())
                        .unwrap_or(false)
                {
                    continue;
                }
                board.publish(o.id, o.result.clone());
            }
        }
        if let Some(board) = &self.outcome_board {
            for (i, o) in outcomes.iter().enumerate() {
                if is_parallel
                    && self
                        .fast_slot_of
                        .get(i)
                        .map(|x| x.is_some())
                        .unwrap_or(false)
                {
                    continue;
                }
                board.publish(o.clone());
            }
        }

        // Parallel: bất kỳ dirty nào ⇒ từ chối, main env không đổi.
        if self.workers > 1 {
            let mut vars = BTreeSet::new();
            let mut tasks = BTreeSet::new();
            for o in &outcomes {
                if !o.dirty.is_empty() {
                    tasks.insert(o.id);
                    vars.extend(o.dirty.iter().cloned());
                }
            }
            if !vars.is_empty() {
                return Err(WorkerError::CrossWrite {
                    vars: vars.into_iter().collect(),
                    tasks: tasks.into_iter().collect(),
                });
            }
        }

        let output = outcomes.iter().map(|o| o.output.as_str()).collect();
        Ok(PoolResult {
            output,
            outcomes,
            env,
            budget: self.budget.as_ref().map(|b| b.snapshot()),
        })
    }
}

fn cancelled_outcome(id: TaskId) -> TaskOutcome {
    TaskOutcome {
        id,
        result: Err("tác vụ bị huỷ".to_string()),
        output: String::new(),
        cancelled: true,
        dirty: Vec::new(),
        budget_used: 0,
    }
}

fn worker_loop(
    wi: usize,
    steal: Arc<super::steal::StealPool<Job>>,
    out_tx: mpsc::Sender<TaskOutcome>,
    budget: Option<Arc<SharedBudget>>,
) {
    while let Some(job) = steal.pop_or_steal(wi) {
        let Job {
            kind,
            snapshot,
            wait_board,
            outcome_board,
        } = job;
        match kind {
            JobKind::One { id, cancel, task } => {
                if cancel.load(Ordering::Acquire) {
                    let outcome = cancelled_outcome(id);
                    if let Some(board) = &wait_board {
                        board.publish(id, outcome.result.clone());
                    }
                    if let Some(board) = &outcome_board {
                        board.publish(outcome.clone());
                    }
                    if out_tx.send(outcome).is_err() {
                        break;
                    }
                    continue;
                }
                let mut ctx = WorkerCtx::new(snapshot, false, cancel, budget.clone());
                let result = task(&mut ctx);
                let outcome = ctx.into_outcome(id, result);
                if let Some(board) = &outcome_board {
                    board.publish(outcome.clone());
                }
                if out_tx.send(outcome).is_err() {
                    break;
                }
            }
            // **ST-291 (P2b-1)**: chạy cả lô task con trên worker này; mỗi task vẫn có
            // `WorkerCtx`/cờ huỷ/outcome riêng → semantics từng task không đổi.
            JobKind::Batch(items) => {
                for item in items {
                    let BatchItem {
                        id,
                        cancel,
                        payload,
                        f,
                    } = item;
                    if cancel.load(Ordering::Acquire) {
                        let outcome = cancelled_outcome(id);
                        if let Some(board) = &wait_board {
                            board.publish(id, outcome.result.clone());
                        }
                        if let Some(board) = &outcome_board {
                            board.publish(outcome.clone());
                        }
                        if out_tx.send(outcome).is_err() {
                            return;
                        }
                        continue;
                    }
                    let mut ctx = WorkerCtx::new(snapshot.clone(), false, cancel, budget.clone());
                    let result = f(&mut ctx, &payload);
                    if let Some(board) = &wait_board {
                        board.publish(id, result.clone());
                    }
                    let outcome = ctx.into_outcome(id, result);
                    if let Some(board) = &outcome_board {
                        board.publish(outcome.clone());
                    }
                    if out_tx.send(outcome).is_err() {
                        return;
                    }
                }
            }
            JobKind::FastBatch(job) => {
                let FastJob {
                    items,
                    slots,
                    cancel,
                } = job;
                for (i, item) in items.into_iter().enumerate() {
                    let FastItem { id, payload, f } = item;
                    if cancel[i].load(Ordering::Acquire) {
                        let _ = slots[i].set(Slot {
                            value: Err("tác vụ bị huỷ".to_string()),
                            cancelled: true,
                        });
                        // **VD-452**: chỉ publish khi có board.
                        if wait_board.is_some() || outcome_board.is_some() {
                            let outcome = cancelled_outcome(id);
                            if let Some(board) = &wait_board {
                                board.publish(id, outcome.result.clone());
                            }
                            if let Some(board) = &outcome_board {
                                board.publish(outcome.clone());
                            }
                        }
                        continue;
                    }
                    let result = f(&payload);
                    let cancelled = cancel[i].load(Ordering::Acquire);
                    // **VD-453**: chỉ clone `result` khi có board; ngược lại move thẳng vào slot.
                    if wait_board.is_some() || outcome_board.is_some() {
                        let _ = slots[i].set(Slot {
                            value: result.clone(),
                            cancelled,
                        });
                        let outcome = TaskOutcome {
                            id,
                            result,
                            output: String::new(),
                            cancelled,
                            dirty: Vec::new(),
                            budget_used: 0,
                        };
                        if let Some(board) = &wait_board {
                            board.publish(id, outcome.result.clone());
                        }
                        if let Some(board) = &outcome_board {
                            board.publish(outcome.clone());
                        }
                    } else {
                        let _ = slots[i].set(Slot {
                            value: result,
                            cancelled,
                        });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "pool_tests.rs"]
mod tests;
