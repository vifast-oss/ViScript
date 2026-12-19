// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-310a** — kiểu/handle worker pool (tách từ `rt/worker.rs`, nguyên văn).

#[cfg(feature = "taskid-proto")]
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
#[cfg(feature = "taskid-proto")]
use std::rc::Rc;
/// Handle **opaque** của một task (u64); không phải `Rc<Task>`/con trỏ heap.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskId(pub(crate) u64);

impl TaskId {
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    pub fn as_u64(self) -> u64 {
        self.0
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

/// Env top-level dạng Sendable (không `Rc`/`RefCell`), dùng cho snapshot worker.
pub type EnvMap = HashMap<String, SendValue>;

/// Dữ liệu **gửi được** qua biên worker (tập con của `Value` theo VD-178 QĐ-1).
/// Re-export từ `vis-core` (ST-411a, zero-copy Arc + SharedChan).
#[doc(hidden)]
pub use vis_core::value::{SendValue, SharedChan, SharedChanErr};

/// **Prototype VS3-3b TaskId trong `Value`** — hình dạng đề xuất: mọi biến thể của
/// `Value` giữ nguyên, riêng `Task` là `TaskId` (u64) thay `Rc<Task>`; completion/proxy
/// nằm ở `WorkerPool` (không `Arc<Mutex<Task>>`).
///
/// **Chưa phải `Value` production**: `interp.rs`/`vm.rs`/`frame/**` vẫn khớp
/// `Value::Task(Rc<Task>)`; đổi enum cần W1/A0 duyệt. Default `Value`/ABI **không đổi**.
/// Type này để test chuyển đổi/`Show`/eq và làm hợp đồng patch W1.
#[cfg(feature = "taskid-proto")]
#[doc(hidden)]
#[derive(Clone, Debug)]
pub enum ProtoValue {
    Unit,
    Int(i64),
    Float(f64),
    Size(i64),
    Duration(i64),
    Percent(f64),
    Str(String),
    Bool(bool),
    Bytes(Vec<u8>),
    Char(char),
    Path(String),
    List(Vec<ProtoValue>),
    Set(Vec<ProtoValue>),
    Map(Vec<(ProtoValue, ProtoValue)>),
    Record(String, Vec<(String, ProtoValue)>),
    Enum(String, String, Vec<ProtoValue>),
    Range(i64, i64, bool),
    Builtin(&'static str),
    Fn(Rc<vis_core::value::Closure>),
    Vm(Rc<vis_core::value::VmFunc>),
    Task(TaskId),
    Chan(Rc<RefCell<crate::rt::Chan>>),
    Cap {
        kind: String,
        root: String,
        write: bool,
    },
}

#[cfg(feature = "taskid-proto")]
impl ProtoValue {
    /// Chuyển `Value` → prototype. `Value::Task(Rc<Task>)` **không** tự map được: W1 phải
    /// có registry `Rc<Task> ↔ TaskId`; trả lỗi rõ thay vì bịa id.
    pub fn from_value(v: &vis_core::value::Value) -> Result<Self, String> {
        use vis_core::value::Value as V;
        Ok(match v {
            V::Unit => Self::Unit,
            V::Int(i) => Self::Int(*i),
            V::Float(f) => Self::Float(*f),
            V::Size(i) => Self::Size(*i),
            V::Duration(i) => Self::Duration(*i),
            V::Percent(f) => Self::Percent(*f),
            V::Str(s) => Self::Str(s.clone()),
            V::Bool(b) => Self::Bool(*b),
            V::Bytes(b) => Self::Bytes(b.clone()),
            V::Char(c) => Self::Char(*c),
            V::Path(s) => Self::Path(s.clone()),
            V::List(xs) => Self::List(
                xs.iter()
                    .map(Self::from_value)
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            V::Set(xs) => Self::Set(
                xs.iter()
                    .map(Self::from_value)
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            V::Map(kv) => Self::Map(
                kv.iter()
                    .map(|(k, v)| Ok((Self::from_value(k)?, Self::from_value(v)?)))
                    .collect::<Result<Vec<_>, String>>()?,
            ),
            V::Record(r) => Self::Record(
                r.name.to_string(),
                r.fields
                    .iter()
                    .map(|(k, v)| Ok((k.clone(), Self::from_value(v)?)))
                    .collect::<Result<Vec<_>, String>>()?,
            ),
            V::Enum(e) => Self::Enum(
                e.enum_name.as_ref().to_string(),
                e.variant.as_ref().to_string(),
                e.args
                    .iter()
                    .map(Self::from_value)
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            V::Time(_) => {
                return Err(
                    "`Time` chưa hỗ trợ trong prototype taskid (dùng SendValue cho worker)".into(),
                )
            }
            V::Sync(_) => {
                return Err(
                    "`Sync` chưa hỗ trợ trong prototype taskid (dùng SendValue cho worker)".into(),
                )
            }
            V::Range(a, b, c) => Self::Range(*a, *b, *c),
            V::Builtin(n) => Self::Builtin(n),
            V::Fn(c) => Self::Fn(Rc::clone(c)),
            V::Vm(f) => Self::Vm(Rc::clone(f)),
            V::Task(_) => {
                return Err(
                    "prototype: `Value::Task(Rc<Task>)` cần registry map sang TaskId".to_string(),
                )
            }
            V::Chan(c) => Self::Chan(Rc::clone(c)),
            V::Stream(_) => {
                return Err(
                    "`stream` không Sendable (VS0508): không thể gửi stream sang worker".into(),
                )
            }
            // **ST-1369**: `ref`/`weak` gắn heap một luồng — từ chối rõ qua prototype.
            V::Ref(_) | V::Weak(_) => {
                return Err(
                    "`ref`/`weak` không Sendable (VS0508): không thể gửi sang worker".into(),
                )
            }
            V::Cap(c) => Self::Cap {
                kind: c.kind.clone(),
                root: c.root.clone(),
                write: c.write,
            },
        })
    }

    /// Chuyển prototype → `Value`; `Task(TaskId)` cần registry proxy của W1, nên trả lỗi.
    pub fn to_value(&self) -> Result<vis_core::value::Value, String> {
        use vis_core::value::Value as V;
        Ok(match self {
            Self::Unit => V::Unit,
            Self::Int(i) => V::Int(*i),
            Self::Float(f) => V::Float(*f),
            Self::Size(i) => V::Size(*i),
            Self::Duration(i) => V::Duration(*i),
            Self::Percent(f) => V::Percent(*f),
            Self::Str(s) => V::Str(s.clone()),
            Self::Bool(b) => V::Bool(*b),
            Self::Bytes(b) => V::Bytes(b.clone()),
            Self::Char(c) => V::Char(*c),
            Self::Path(s) => V::Path(s.clone()),
            Self::List(xs) => V::list(
                xs.iter()
                    .map(Self::to_value)
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            Self::Set(xs) => V::set(
                xs.iter()
                    .map(Self::to_value)
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            Self::Map(kv) => V::map(
                kv.iter()
                    .map(|(k, v)| Ok((Self::to_value(k)?, Self::to_value(v)?)))
                    .collect::<Result<Vec<_>, String>>()?,
            ),
            Self::Record(n, fs) => V::record(
                n.clone(),
                fs.iter()
                    .map(|(k, v)| Ok((k.clone(), Self::to_value(v)?)))
                    .collect::<Result<Vec<_>, String>>()?,
            ),
            Self::Enum(a, b, args) => V::enum_val(
                vis_core::value::Name::new(a),
                vis_core::value::Name::new(b),
                args.iter()
                    .map(Self::to_value)
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            Self::Range(a, b, c) => V::Range(*a, *b, *c),
            Self::Builtin(n) => V::Builtin(n),
            Self::Fn(c) => V::Fn(Rc::clone(c)),
            Self::Vm(f) => V::Vm(Rc::clone(f)),
            Self::Task(_) => {
                return Err(
                    "prototype: `TaskId` cần registry/proxy để dựng `Value::Task`".to_string(),
                )
            }
            Self::Chan(c) => V::Chan(Rc::clone(c)),
            Self::Cap { kind, root, write } => V::cap(kind.clone(), root.clone(), *write),
        })
    }

    pub fn task_id(&self) -> Option<TaskId> {
        match self {
            Self::Task(id) => Some(*id),
            _ => None,
        }
    }

    /// `Show`: cây **không có** `Task` dùng đúng `Value::show` (một nguồn sự thật);
    /// cây có `Task` render tại chỗ với `<tác vụ>` (không dựng được `Value`).
    pub fn show(&self) -> String {
        if let Ok(v) = self.to_value() {
            return v.show();
        }
        match self {
            Self::Task(_) => "<tác vụ>".to_string(),
            Self::List(xs) => {
                let ds: Vec<String> = xs.iter().map(Self::show).collect();
                format!("[{}]", ds.join(", "))
            }
            Self::Map(kv) => {
                let ds: Vec<String> = kv
                    .iter()
                    .map(|(k, v)| {
                        let key = match k {
                            Self::Str(s) => format!("\"{s}\""),
                            other => other.show(),
                        };
                        format!("{key}: {}", v.show())
                    })
                    .collect();
                format!("{{{}}}", ds.join(", "))
            }
            Self::Record(n, fs) => {
                let ds: Vec<String> = fs
                    .iter()
                    .map(|(k, v)| format!("{k}: {}", v.show()))
                    .collect();
                if n.is_empty() {
                    format!("{{{}}}", ds.join(", "))
                } else {
                    format!("{n}({})", ds.join(", "))
                }
            }
            Self::Enum(_, b, args) => {
                if args.is_empty() {
                    b.clone()
                } else {
                    let ds: Vec<String> = args.iter().map(Self::show).collect();
                    format!("{b}({})", ds.join(", "))
                }
            }
            other => other
                .to_value()
                .map(|v| v.show())
                .unwrap_or_else(|_| "<giá trị>".to_string()),
        }
    }

    /// Task không bằng bất kỳ giá trị nào (kể cả Task/TaskId khác); còn lại dùng `Value::eq_value`.
    pub fn eq_value(&self, other: &Self) -> bool {
        if matches!(self, Self::Task(_)) || matches!(other, Self::Task(_)) {
            return false;
        }
        match (self.to_value(), other.to_value()) {
            (Ok(a), Ok(b)) => a.eq_value(&b),
            _ => false,
        }
    }
}

/// **ST-310a** — mở rộng `vis_core::value::Value` (kiểu ngoại crate) bằng trait địa phương
/// thay cho inherent impl (Rust cấm impl inherent trên kiểu ngoại crate).
/// **ST-1228 (VD-927 Tier-1)** — loại giá trị không Sendable; `Display` tái tạo **nguyên văn**
/// ba chuỗi lỗi cũ của `to_send` (byte-identical). Gộp closure/handle/Task/cap thành `Closure`
/// như trước (1:1 với thông tin hiện có).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendKind {
    Range,
    Stream,
    Closure,
    /// **ST-1369**: `ref`/`weak` là ô nhớ một luồng (`Rc<RefCell<…>>`), không gửi được.
    Ref,
}

impl SendKind {
    /// Token hợp đồng cho `MsgId::NotSendable` (`kind`).
    pub fn token(self) -> &'static str {
        match self {
            SendKind::Range => "range",
            SendKind::Stream => "stream",
            SendKind::Closure => "closure",
            SendKind::Ref => "ref",
        }
    }
}

impl std::fmt::Display for SendKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SendKind::Range => "`Range` nội bộ không gửi được sang worker (VS0508)",
            SendKind::Stream => {
                "`stream` không Sendable (VS0508): không thể gửi stream sang worker"
            }
            SendKind::Closure => "giá trị không Sendable (VS0508): closure/handle/Task/cap",
            SendKind::Ref => {
                "`ref`/`weak` không Sendable (VS0508): chỉ dùng trong một luồng — chia sẻ qua kênh hoặc sync.Mutex[T]"
            }
        })
    }
}

/// **ST-1232 (VD-927 Tier-2)** — lỗi outcome của task worker. `Raw` giữ nguyên chuỗi cũ
/// (mọi producer khác); `NotSendable` mang `kind` + câu legacy nguyên văn do runner dựng
/// (interp/VM khác nhau ở chữ "VM") để tầng await gắn `MsgId::NotSendable` mà không đổi
/// một byte tiếng Việt nào.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskErr {
    Raw(String),
    NotSendable {
        kind: SendKind,
        legacy: String,
    },
    /// **ST-1246** — ngân sách worker cạn; `legacy` là chuỗi cũ ("VS0510: … (còn N)").
    Budget {
        remaining: i64,
        legacy: String,
    },
}

impl std::fmt::Display for TaskErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskErr::Raw(s) => f.write_str(s),
            TaskErr::NotSendable { legacy, .. } => f.write_str(legacy),
            TaskErr::Budget { legacy, .. } => f.write_str(legacy),
        }
    }
}

impl From<String> for TaskErr {
    fn from(s: String) -> Self {
        TaskErr::Raw(s)
    }
}

impl From<&str> for TaskErr {
    fn from(s: &str) -> Self {
        TaskErr::Raw(s.to_string())
    }
}

pub trait ToSend {
    /// Chuyển sang dạng Sendable; closure/task/channel/capability ⇒ lỗi (VS0508).
    fn to_send(&self) -> Result<SendValue, SendKind>;
}

impl ToSend for vis_core::value::Value {
    fn to_send(&self) -> Result<SendValue, SendKind> {
        match self {
            vis_core::value::Value::Unit => Ok(SendValue::Unit),
            vis_core::value::Value::Int(i) => Ok(SendValue::Int(*i)),
            vis_core::value::Value::Float(f) => Ok(SendValue::Float(*f)),
            vis_core::value::Value::Size(i) => Ok(SendValue::Size(*i)),
            vis_core::value::Value::Duration(i) => Ok(SendValue::Duration(*i)),
            vis_core::value::Value::Percent(f) => Ok(SendValue::Percent(*f)),
            vis_core::value::Value::Str(s) => Ok(SendValue::str(s.as_str())),
            vis_core::value::Value::Bool(b) => Ok(SendValue::Bool(*b)),
            vis_core::value::Value::Bytes(b) => Ok(SendValue::bytes(b.as_slice())),
            vis_core::value::Value::Char(c) => Ok(SendValue::Char(*c)),
            vis_core::value::Value::Path(s) => Ok(SendValue::path(s.as_str())),
            vis_core::value::Value::List(xs) => Ok(SendValue::List(
                xs.iter().map(ToSend::to_send).collect::<Result<_, _>>()?,
            )),
            vis_core::value::Value::Set(xs) => Ok(SendValue::Set(
                xs.iter().map(ToSend::to_send).collect::<Result<_, _>>()?,
            )),
            vis_core::value::Value::Map(kv) => Ok(SendValue::Map(
                kv.iter()
                    .map(|(k, v)| Ok((k.to_send()?, v.to_send()?)))
                    .collect::<Result<_, SendKind>>()?,
            )),
            vis_core::value::Value::Record(r) => Ok(SendValue::Record(
                r.name.to_string(),
                r.fields
                    .iter()
                    .map(|(k, v)| Ok((k.clone(), v.to_send()?)))
                    .collect::<Result<_, SendKind>>()?,
            )),
            vis_core::value::Value::Enum(e) => Ok(SendValue::Enum(
                e.enum_name.as_ref().to_string(),
                e.variant.as_ref().to_string(),
                e.args
                    .iter()
                    .map(ToSend::to_send)
                    .collect::<Result<_, _>>()?,
            )),
            vis_core::value::Value::Chan(c) => {
                // ST-411a: promote kênh local -> SharedChan để gửi xuyên worker.
                let (shared, promote) = {
                    let ch = c.borrow();
                    if let Some(sh) = &ch.shared {
                        (Some(std::sync::Arc::clone(sh)), None)
                    } else {
                        let mut buf = std::collections::VecDeque::new();
                        for v in &ch.buf {
                            buf.push_back(v.to_send()?);
                        }
                        let sh = SharedChan::from_local(ch.id, ch.cap, ch.closed, buf);
                        (Some(std::sync::Arc::clone(&sh)), Some(sh))
                    }
                };
                if let Some(sh) = promote {
                    let mut ch = c.borrow_mut();
                    if ch.shared.is_none() {
                        ch.buf.clear();
                        ch.shared = Some(sh);
                    }
                }
                Ok(SendValue::Chan(shared.expect("shared")))
            }
            vis_core::value::Value::Time(t) => Ok(SendValue::Time((**t).clone())),
            vis_core::value::Value::Sync(sh) => Ok(SendValue::Sync(std::sync::Arc::clone(sh))),
            vis_core::value::Value::Range(_, _, _) => Err(SendKind::Range),
            vis_core::value::Value::Stream(_) => Err(SendKind::Stream),
            // **ST-1369**: `ref`/`weak` không Sendable — từ chối rõ (không panic/không rò heap).
            vis_core::value::Value::Ref(_) | vis_core::value::Value::Weak(_) => Err(SendKind::Ref),
            vis_core::value::Value::Builtin(_)
            | vis_core::value::Value::Fn(_)
            | vis_core::value::Value::Vm(_)
            | vis_core::value::Value::Task(_)
            | vis_core::value::Value::Cap(_) => Err(SendKind::Closure),
        }
    }
}

/// Lỗi của worker pool (không phải lỗi task; task trả `Err(TaskErr)` trong outcome, `Raw` khi là chuỗi).
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkerError {
    InvalidWorkers,
    ChannelClosed,
    /// Có task ghi top-level `var` khi W>1 (không cho ghi chéo worker).
    CrossWrite {
        vars: Vec<String>,
        tasks: Vec<TaskId>,
    },
}
