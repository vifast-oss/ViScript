// SPDX-License-Identifier: MIT OR Apache-2.0
//! Định nghĩa `Scheduler` + tạo tác vụ (`tao`/`spawn`) + hook chẩn đoán — tách khỏi `sched.rs`
//! ở `ST-317b`.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::{Rc, Weak};

use vis_core::value::{Chan, Task, TrangThai, Value};
use vis_syntax::Span;

use crate::rt::exec_state::ExecState;
use crate::rt::frame_test::{DiagSnapshot, FrameTest};
use crate::rt::sched::scope::ScopeMap;

/// Slot kênh yếu + metadata để chẩn đoán deadlock khi Rc đã bị nhả.
#[derive(Debug, Clone)]
pub struct KenhSlot {
    pub w: Weak<RefCell<Chan>>,
    pub id: u32,
    pub cap: usize,
}

/// Bộ lập lịch **một luồng, tất định**: danh sách tác vụ **theo thứ tự tạo** + hàng đợi **FIFO**
/// cho `spawn` (hàng phẳng `Vec` ⇒ 10.000 tác vụ **không** đệ quy, không tràn).
#[derive(Debug)]
pub struct Scheduler {
    pub tasks: Vec<Rc<Task>>,
    pub ready: VecDeque<usize>,
    /// Số tác vụ đã tạo (đếm để đặt `id`).
    pub tiep: u32,
    /// Độ sâu `await` đang mở (chặn lồng).
    pub sau: usize,
    /// **ST-411c (Bẫy 3)**: Weak để không giữ sống chu trình kênh.
    pub kenh: Vec<KenhSlot>,
    /// Id kênh tiếp theo (ổn định khi cắt tỉa Weak chết).
    pub next_chan_id: u32,
    /// **ST-267/VD-251 (chỉ test)**: trạng thái frame scheduler.
    #[doc(hidden)]
    pub frame: FrameTest,
    /// **VS3-3b/W5 (P1)**: chế độ evaluator (`Off` mặc định, `Local` = W=1 caller).
    pub exec: ExecState,
    /// **ST-844b (ADR-022 §3)**: scope `HStmt::Scope` đang mở, handle → instance.
    pub scopes: ScopeMap,
    /// `owner` (frame/task id, 0 = không frame) → ngăn xếp handle scope đang mở.
    pub scope_stack: std::collections::HashMap<u32, Vec<u32>>,
    /// Handle scope kế tiếp (tăng đơn điệu).
    pub next_scope: u32,
    /// **ST-844b2**: task bị scope huỷ — final join/flush không surface `VS0506` cho chúng.
    pub scope_huy: std::collections::HashSet<u32>,
}
impl Default for Scheduler {
    fn default() -> Self {
        Self {
            tasks: Vec::new(),
            ready: VecDeque::new(),
            tiep: 0,
            sau: 0,
            kenh: Vec::new(),
            next_chan_id: 1,
            frame: FrameTest::default(),
            exec: ExecState::default(),
            scopes: ScopeMap::new(),
            scope_stack: std::collections::HashMap::new(),
            next_scope: 0,
            scope_huy: std::collections::HashSet::new(),
        }
    }
}

impl Scheduler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Tạo tác vụ (chưa chạy) — trả `Task` cho chương trình.
    pub fn tao(&mut self, than: u32, args: Vec<Value>, ten: String, span: Span) -> Rc<Task> {
        self.tao_voi(than, None, args, ten, span)
    }

    /// Như [`Scheduler::tao`] nhưng thân có thể là giá trị hàm (`ST-844c`).
    fn tao_voi(
        &mut self,
        than: u32,
        ham: Option<Value>,
        args: Vec<Value>,
        ten: String,
        span: Span,
    ) -> Rc<Task> {
        self.tiep += 1;
        let id = self.tiep;
        let t = Rc::new(Task {
            id,
            than,
            ham,
            args,
            ten,
            span,
            trang_thai: Cell::new(TrangThai::Moi),
            kq: RefCell::new(None),
        });
        self.tasks.push(Rc::clone(&t));
        // **ST-844b**: mọi task tạo trong scope (spawn/$spawn/$tac_vu/await fn) là task con.
        self.scope_ghi_con(&t);
        if self.frame.enabled {
            // `await f()` cũng tạo task qua `tao` — nhận diện nguồn giả như `spawn`.
            let src = self
                .frame
                .fake_sources
                .iter()
                .find(|(n, _)| *n == t.ten)
                .map(|(_, k)| *k);
            if let Some(key) = src {
                let gen = self.frame.gen;
                self.frame.external.insert(id, (key, gen));
                self.frame
                    .log
                    .push(format!("external:{}:{}:{}", id, key, gen));
            }
        }
        t
    }

    /// Tạo + đưa vào **hàng đợi sẵn sàng** (`spawn`: chạy ở `await`/join đầu tiên gặp).
    pub fn spawn(&mut self, than: u32, args: Vec<Value>, ten: String, span: Span) -> Rc<Task> {
        let t = self.tao(than, args, ten, span);
        self.dat_ready(&t);
        t
    }

    /// **ST-844c (ADR-022 §4)**: `spawn <closure>` — task có thân là giá trị hàm.
    pub fn spawn_fn(&mut self, ham: Value, args: Vec<Value>, ten: String, span: Span) -> Rc<Task> {
        let t = self.tao_voi(u32::MAX, Some(ham), args, ten, span);
        self.dat_ready(&t);
        t
    }

    /// Đưa task vừa tạo vào hàng đợi sẵn sàng của đường frame hoặc đường phẳng.
    fn dat_ready(&mut self, t: &Rc<Task>) {
        let idx = self.tasks.len() - 1;
        if self.frame.enabled {
            // Đường frame: nhận diện nguồn giả theo **tên hàm** (không dùng địa chỉ).
            let src = self
                .frame
                .fake_sources
                .iter()
                .find(|(n, _)| *n == t.ten)
                .map(|(_, k)| *k);
            match src {
                Some(key) => {
                    let gen = self.frame.gen;
                    self.frame.external.insert(t.id, (key, gen));
                    self.frame
                        .log
                        .push(format!("external:{}:{}:{}", t.id, key, gen));
                }
                None => self.frame.ready.push_back(t.id),
            }
        } else {
            self.ready.push_back(idx);
        }
    }
}

impl Scheduler {
    /// **Chỉ test hook chẩn đoán** — đếm task/frame/waiter/ready + reactor đang sống.
    #[doc(hidden)]
    pub fn diag_snapshot(&self) -> DiagSnapshot {
        DiagSnapshot {
            live_tasks: self.tasks.len(),
            frames: self.frame.live_frames,
            waiters: self.frame.waiters.len(),
            ready: self.frame.ready.len(),
            regs: self.frame.reactor.regs.len(),
            timers: self
                .frame
                .reactor
                .events
                .iter()
                .filter(|e| e.deadline_ms.is_some())
                .count(),
        }
    }
}
