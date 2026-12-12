// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-412b (ADR-014 Pha 3A)** — `stream[T]` lười (lazy), 0 unsafe.

use std::rc::Rc;

use super::Value;

#[derive(Debug, Clone)]
pub enum StreamSrc {
    List {
        items: Rc<Vec<Value>>,
        idx: usize,
    },
    Set {
        items: Rc<super::VisSet>,
        idx: usize,
    },
    Range {
        cur: i64,
        end: i64,
        inclusive: bool,
    },
}

#[derive(Debug, Clone)]
pub enum StreamOp {
    Map(Value),
    FilterMap(Value),
    Filter(Value),
    Take { left: usize },
    Skip { left: usize },
}

#[derive(Debug, Clone)]
pub struct VisStream {
    pub src: StreamSrc,
    pub ops: Vec<StreamOp>,
    pub done: bool,
}
