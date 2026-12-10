// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-411b (ADR-012 Pha 2B / VD-479)** — work-stealing deque thuần `std`.
//! Không `unsafe`, không dep mới.

use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

pub(crate) struct GlobalQueue<T> {
    pub queue: VecDeque<T>,
    pub closed: bool,
    pub pending: usize,
}

pub(crate) struct StealPool<T> {
    locals: Vec<Mutex<VecDeque<T>>>,
    global: Mutex<GlobalQueue<T>>,
    cv: Condvar,
}

impl<T> StealPool<T> {
    pub fn new(workers: usize) -> Self {
        let n = workers.max(1);
        let mut locals = Vec::with_capacity(n);
        for _ in 0..n {
            locals.push(Mutex::new(VecDeque::new()));
        }
        Self {
            locals,
            global: Mutex::new(GlobalQueue {
                queue: VecDeque::new(),
                closed: false,
                pending: 0,
            }),
            cv: Condvar::new(),
        }
    }

    pub fn push_global(&self, item: T) {
        let mut g = self.global.lock().unwrap_or_else(|e| e.into_inner());
        g.pending += 1;
        g.queue.push_back(item);
        drop(g);
        self.cv.notify_one();
    }

    /// Chỉ dùng trong unit test của pool.
    #[cfg(test)]
    pub fn push_many_balanced(&self, items: Vec<T>) {
        if items.is_empty() {
            return;
        }
        let mut g = self.global.lock().unwrap_or_else(|e| e.into_inner());
        g.pending += items.len();
        drop(g);
        for (i, item) in items.into_iter().enumerate() {
            let idx = i % self.locals.len();
            self.locals[idx]
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push_back(item);
        }
        self.cv.notify_all();
    }

    fn finish_one(&self) {
        let mut g = self.global.lock().unwrap_or_else(|e| e.into_inner());
        g.pending = g.pending.saturating_sub(1);
        if g.pending == 0 {
            self.cv.notify_all();
        }
    }

    pub fn pop_or_steal(&self, worker_idx: usize) -> Option<T> {
        let n = self.locals.len();
        let i = worker_idx % n;
        loop {
            if let Some(v) = self.locals[i]
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .pop_front()
            {
                self.finish_one();
                return Some(v);
            }
            {
                let mut g = self.global.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(v) = g.queue.pop_front() {
                    let take = ((g.queue.len() / n).clamp(0, 8)).min(g.queue.len());
                    if take > 0 {
                        let mut local = self.locals[i].lock().unwrap_or_else(|e| e.into_inner());
                        for _ in 0..take {
                            if let Some(x) = g.queue.pop_front() {
                                local.push_back(x);
                            }
                        }
                    }
                    drop(g);
                    self.finish_one();
                    return Some(v);
                }
                if g.pending == 0 && g.closed {
                    return None;
                }
                if g.pending == 0 && !g.closed {
                    // chưa đóng: chờ việc mới hoặc close
                }
            }
            // steal (không giữ 2 khóa locals cùng lúc — tránh ABBA)
            let mut stolen: Option<T> = None;
            for k in 1..n {
                let victim = (i + k) % n;
                let mut vq = match self.locals[victim].try_lock() {
                    Ok(g) => g,
                    Err(_) => continue,
                };
                if vq.is_empty() {
                    continue;
                }
                let mut moved: Vec<T> = Vec::new();
                if vq.len() >= 4 {
                    let half = vq.len() / 2;
                    for _ in 0..half {
                        if let Some(x) = vq.pop_back() {
                            moved.push(x);
                        }
                    }
                }
                stolen = vq.pop_back();
                drop(vq);
                if !moved.is_empty() {
                    let mut local = self.locals[i].lock().unwrap_or_else(|e| e.into_inner());
                    // moved lấy từ pop_back() theo thứ tự; push_front đảo lại để giữ thứ tự gần đúng
                    for x in moved {
                        local.push_front(x);
                    }
                }
                if stolen.is_some() {
                    break;
                }
            }
            if let Some(v) = stolen {
                self.finish_one();
                return Some(v);
            }

            let g = self.global.lock().unwrap_or_else(|e| e.into_inner());
            if g.pending == 0 && g.closed {
                return None;
            }
            // quick recheck
            let has_local = !self.locals[i]
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .is_empty();
            if has_local || !g.queue.is_empty() {
                continue;
            }
            let (_ng, _) = self
                .cv
                .wait_timeout(g, Duration::from_millis(2))
                .unwrap_or_else(|e| e.into_inner());
            drop(_ng);
        }
    }

    pub fn close(&self) {
        let mut g = self.global.lock().unwrap_or_else(|e| e.into_inner());
        g.closed = true;
        self.cv.notify_all();
    }
}
