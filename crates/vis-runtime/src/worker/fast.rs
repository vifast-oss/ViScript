// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ADR-002 Step1/Step2** — lõi fast path CPU thuần (`CpuPure`): slot/chunk/job/batch.
//! Tách khỏi `pool.rs` để giữ `pool.rs` dưới trần mềm 1.000 dòng (VD-450, R1).

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use super::proto::{SendValue, TaskId};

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
