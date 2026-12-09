// SPDX-License-Identifier: MIT OR Apache-2.0
//! Vòng lặp **fetch–decode–execute** trên [`Module`] (ST-20).
//!
//! Ngăn xếp giá trị **động** (`Vec<Value>`), không dựa vào `max_stack` (VD-54 (2)); ngăn xếp
//! khung tách riêng để `return` lồng nhau sạch; iterator của `for` nằm ở `iters` (không lẫn với
//! ngăn xếp giá trị).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use vis_bytecode::fee::{FeeEntry, FeeTable};
use vis_bytecode::{
    Func, Instr, Module, BI_MATCH_NO_ARM, BI_MAU_LIST_GE, BI_MAU_LIST_TAIL, GLOBAL_SLOT_BASE,
};
use vis_core::trap::{Abort, Trap, R};
use vis_core::value::{self, Value, VmFunc};
use vis_core::RunOutput;
use vis_hir::stdlib::StdId;
use vis_runtime::builtin::Host;
use vis_runtime::codes::RT;
use vis_runtime::ForIter;
use vis_syntax::Span;

use crate::vm_frame::MethodLoop;

/// **VD-267** — cặp `(tên enum, tên biến thể)` đã nội bộ hoá cho cache `MakeEnum`.
type EnumTag = (value::Name, value::Name);

/// **ST-379b (VD-419 §3 / VD-421)** — builtin đã **phân loại sẵn** tại [`Vm::new`], đánh
/// chỉ số theo hằng của bytecode. Mỗi `CallBuiltin` chỉ index O(1): không cấp phát `String`,
/// không `StdId::from_name`, không so chuỗi lặp ở `exec`.
///
/// `Other` mượn nguyên chuỗi từ const pool để đường cũ (`builtin::call`) vẫn báo **y hệt**
/// thông điệp/span cho tên lạ; ba tag nội bộ được tách riêng để `exec` xử lý trực tiếp.
#[derive(Clone, Copy)]
pub(crate) enum ResolvedBuiltin<'a> {
    /// Tên thường / tag không đặc biệt — đi nguyên đường `builtin::call` cũ.
    Other(&'a str),
    /// `std.<tên>` — đã resolve `StdId`, gọi dispatcher enum có kiểm chữ ký.
    Std(StdId),
    /// `$vis_match_no_arm` — `match` rơi nhánh (trap ngay tại `exec`).
    MatchNoArm,
    /// `$mau:list-ge` — pattern list `[a, ..]`.
    MauListGe,
    /// `$mau:list-duoi` — pattern list `[a, ..r]`.
    MauListTail,
}

/// Chạy một module VBC1 (đường tắt tiện dụng).
pub fn run(m: &Module, text: &str, args: &[String]) -> RunOutput {
    Vm::new(m, text).run(args)
}

/// Cap số khung gọi lồng nhau (VD-49).
pub const MAX_FRAMES: usize = 2_000;
/// **ST-311a (#195)**: cap số bộ lặp `for` lồng nhau đồng thời trên ngăn xếp `iters`, ngăn
/// bytecode đột biến nhảy ngược về `IterInit` làm phình bộ nhớ vô hạn.
pub const MAX_ITER_DEPTH: usize = 1_024;
/// **VD-256 D8/D9**, **VS3-1a** — fuel an toàn **chỉ của VM**: không phải ngân sách ngữ nghĩa,
/// không che verifier (chạy trước ở [`Vm::run`]). Một nguồn với interp/compiler:
/// [`vis_bytecode::fee::VM_SAFETY_FUEL`] (100M) — phải lớn hơn trần ngân sách định cỡ × tỷ lệ
/// bước/lệnh trần, nếu không fuel sẽ chặn chương trình hợp lệ trước ngân sách (VS3-1a).
pub const SAFETY_FUEL: usize = vis_bytecode::fee::VM_SAFETY_FUEL as usize;
pub const MAX_STEPS: usize = SAFETY_FUEL;

pub use crate::vm_frame::{VmError, DEADLINE_CODE, SAFETY_FUEL_CODE};
mod exec;
pub(crate) mod fast_code;
mod fast_exec;
mod fast_ops;
mod host;
pub use host::{run_with_fs, run_with_full_hosts_caps, run_with_hosts, run_with_hosts_caps};
mod vm_helpers;
pub(crate) mod worker;
use vm_helpers::lit_kind;

/// **ST-238 (VD-242, ca 8)**: ô chia sẻ của closure và cặp `(ô cục bộ mirror, chỉ số ô bắt)`.
pub(crate) type ClosureCells = Rc<RefCell<Vec<Value>>>;
pub(crate) type CapturedMirror = Vec<(u16, usize)>;

/// **ST-419a (VD-501)**: môi trường biến bắt cho khung VM.
/// - `Empty`: hàm thường hoặc closure không dùng biến bắt (0 alloc).
/// - `Shared(Rc<VmFunc>)`: closure **chỉ đọc** biến bắt (`closure_mirrors` rỗng) ⇒ chỉ `Rc::clone`
///   1 lần, 0 alloc `Vec`, 0 `HashMap` `closure_cells`, vẫn đọc được đủ `captured` khi fallback.
/// - `Owned(Vec<Value>)`: closure có ghi ngược biến bắt (`writeback = Some`).
pub(crate) enum CapturedEnv {
    Empty,
    Shared(Rc<VmFunc>),
    Owned(Vec<Value>),
}

impl CapturedEnv {
    #[inline(always)]
    pub(crate) fn as_slice(&self) -> &[Value] {
        match self {
            Self::Empty => &[],
            Self::Shared(vf) => &vf.captured,
            Self::Owned(v) => v,
        }
    }

    #[inline(always)]
    pub(crate) fn len(&self) -> usize {
        self.as_slice().len()
    }
}

/// **ST-420c (VD-503)** — dữ liệu **hiếm** của khung: môi trường biến bắt, ghi ngược closure
/// và ánh xạ vòng `for`. Gom vào một `Box` để khung thường (không capture/loop) chỉ còn 48 byte
/// (6 trường nóng: `fi`, `pc`, `st_base`, `local_base`, `local_len`, `iter_base`).
pub(crate) struct FrameExtras {
    pub(crate) captured: CapturedEnv,
    pub(crate) writeback: Option<(ClosureCells, CapturedMirror)>,
    #[allow(clippy::box_collection)]
    pub(crate) loop_ends: Option<Box<HashMap<usize, usize>>>,
}

/// **ST-421c (VD-504)** — cấp `FrameExtras` **lười**: khung không capture & không writeback
/// (mọi lời gọi hàm/lambda thường) dùng `None`, tránh 1 `malloc`+`free` mỗi lời gọi.
/// `Frame::captured()` / `writeback()` / `has_writeback()` đã trả mặc định khi `None`, còn
/// `loop_ends_mut()` / `writeback_mut()` tự cấp phát khi thật sự cần.
#[inline]
fn frame_extras(
    captured: CapturedEnv,
    writeback: Option<(ClosureCells, CapturedMirror)>,
) -> Option<Box<FrameExtras>> {
    if captured.as_slice().is_empty() && writeback.is_none() {
        None
    } else {
        Some(Box::new(FrameExtras {
            captured,
            writeback,
            loop_ends: None,
        }))
    }
}

pub(crate) struct Frame {
    pub(crate) fi: u32,
    pub(crate) pc: usize,
    /// **ST-419a (VD-501)**: đáy ngăn xếp toán hạng của khung này trong `Th::st` (ngăn xếp phẳng).
    pub(crate) st_base: usize,
    /// **ST-419a (VD-501)**: vị trí bắt đầu & độ dài ô cục bộ của khung này trong `Th::locals`.
    pub(crate) local_base: usize,
    pub(crate) local_len: usize,
    /// **ST-311a (#195)**: độ sâu `Th::iters` lúc vào khung để `pop_frame` dọn sạch khi `return`/`?`
    /// sớm từ bên trong vòng `for`.
    pub(crate) iter_base: usize,
    /// **ST-420c (VD-503)**: dữ liệu hiếm (capture/writeback/loop_ends); `None` cho khung thường.
    pub(crate) extras: Option<Box<FrameExtras>>,
}

impl Frame {
    #[inline(always)]
    pub(crate) fn captured(&self) -> &CapturedEnv {
        self.extras
            .as_ref()
            .map(|e| &e.captured)
            .unwrap_or(&CapturedEnv::Empty)
    }
    #[inline(always)]
    pub(crate) fn writeback(&self) -> Option<&(ClosureCells, CapturedMirror)> {
        self.extras.as_ref().and_then(|e| e.writeback.as_ref())
    }
    #[inline(always)]
    pub(crate) fn writeback_mut(&mut self) -> Option<&mut Option<(ClosureCells, CapturedMirror)>> {
        if self.extras.is_none() {
            self.extras = Some(Box::new(FrameExtras {
                captured: CapturedEnv::Empty,
                writeback: None,
                loop_ends: None,
            }));
        }
        Some(&mut self.extras.as_mut().unwrap().writeback)
    }
    #[inline(always)]
    #[allow(clippy::box_collection)]
    pub(crate) fn loop_ends_mut(&mut self) -> Option<&mut Option<Box<HashMap<usize, usize>>>> {
        if self.extras.is_none() {
            self.extras = Some(Box::new(FrameExtras {
                captured: CapturedEnv::Empty,
                writeback: None,
                loop_ends: None,
            }));
        }
        Some(&mut self.extras.as_mut().unwrap().loop_ends)
    }
    #[inline(always)]
    pub(crate) fn has_loop_ends(&self) -> bool {
        self.extras
            .as_ref()
            .map(|e| e.loop_ends.is_some())
            .unwrap_or(false)
    }
    #[inline(always)]
    pub(crate) fn has_writeback(&self) -> bool {
        self.extras
            .as_ref()
            .map(|e| e.writeback.is_some())
            .unwrap_or(false)
    }
    #[inline(always)]
    pub(crate) fn iter_base(&self) -> usize {
        self.iter_base
    }
}

/// Máy ảo: giữ module + văn bản nguồn + `stdout` + số bước.
pub struct Vm<'a> {
    pub(crate) m: &'a Module,
    pub(crate) text: &'a str,
    pub(crate) out: String,
    pub(crate) steps: usize,
    /// **ST-311a (#195)**: fuel an toàn có thể đặt cho phép đo/fuzz (mặc định [`SAFETY_FUEL`]).
    pub(crate) safety_fuel: usize,
    /// **ST-311a (#195)**: deadline wall-clock monotonic tuỳ chọn (mặc định `None`).
    pub(crate) deadline: Option<std::time::Instant>,
    pub(crate) depth: usize,
    /// Độ sâu ngăn xếp giá trị **lớn nhất đã dùng** (bất biến của fuzz ST-21).
    pub(crate) dinh: usize,
    /// Host hệ thống tệp (ST-33); `None` ⇒ `VS0604` — VM **không** biết `std::fs`.
    pub(crate) fs: Option<&'a mut dyn vis_core::host::FsHost>,
    /// **ST-63 (VD-105)**: host mạng; `None` ⇒ `VS0604` — VM **không** biết `std::net`.
    pub(crate) net: Option<&'a mut dyn vis_core::host::NetHost>,
    /// **ST-89 (VD-110)**: host **chương trình ngoài** — VM **không** gọi `std::process`, chỉ qua
    /// trait của `vis-interp`; `None` ⇒ `exec.*` ⇒ `VS0604`.
    pub(crate) ngoai: Option<&'a mut dyn vis_core::host::Ngoai>,
    /// **VD-241 (Gate 1)**: host **cơ sở dữ liệu** — VM **không** biết backend native; `None` ⇒
    /// `std.sqlite.*` ⇒ `VS0604`.
    pub(crate) db: Option<&'a mut dyn vis_core::host::DbHost>,
    /// **ST-60**: hàng đợi tác vụ `async` — cùng runtime với interp (`vis_runtime`).
    pub(crate) sched: std::cell::RefCell<vis_runtime::Scheduler>,
    /// **VS3-3b/W5 (P3)**: evaluator worker VM (CPU-only, opt-in); mặc định Off.
    pub(crate) worker: std::cell::RefCell<crate::vm::worker::WorkerState>,
    /// **ST-72b (VD-103/VD-106)**: quyền `main` — `(chỉ số tham số, giá trị)`.
    pub(crate) caps: Vec<(u32, Value)>,
    /// **ST-238 (VD-242, ca 3)**: kho biến cấp tệp, ánh xạ từ ô `>= GLOBAL_SLOT_BASE`.
    ///
    /// **ST-250 (VD-245)**: mỗi ô là `Option<Value>` — `None` = **chưa khởi tạo**, `Some(v)` = đã
    /// ghi (kể cả `v == Value::Unit`). Trạng thái khởi tạo được tách khỏi giá trị ngôn ngữ: `Unit`
    /// hợp lệ không bao giờ bị nhầm với ô chưa có giá trị, và sentinel `None` không lọt vào
    /// `Value`/`show`/phép toán/serialization. Độ dài được cấp **theo module đã verify** ở đầu mỗi
    /// lần chạy, không tự resize theo chỉ số bytecode trong lúc chạy.
    pub(crate) globals: Vec<Option<Value>>,
    /// **ST-238 (VD-242, ca 8)**: ô chia sẻ của từng closure, khoá bằng địa chỉ `Rc<VmFunc>`.
    pub(crate) closure_cells: HashMap<usize, ClosureCells>,
    /// **VD-267** — nhớ `(tên enum, tên biến thể)` theo **chỉ số hằng** của `MakeEnum`. Mỗi hằng
    /// chỉ tách + nội bộ hoá tên một lần; các lần dựng sau chỉ clone `Name` (refcount), hết cảnh
    /// `ten_str → String` + hai `String` mỗi giá trị enum.
    pub(crate) enum_tags: Vec<std::cell::OnceCell<EnumTag>>,
    /// **ST-379b** — bảng builtin đã resolve theo **chỉ số hằng**, dựng **một lần** ở [`Self::new`].
    pub(crate) resolved_builtins: Vec<ResolvedBuiltin<'a>>,
    /// **ST-418b (VD-499)**: hằng đã giải mã sẵn; chỉ báo lỗi khi `lit()` thực sự được gọi.
    /// `None` = kind/index không hợp lệ (hong), `Some(Err(e))` = lỗi parse literal (trap TYPE).
    pub(crate) decoded_consts: Vec<Option<Result<Value, String>>>,
    /// **ST-418b (VD-499)**: mirror closure (ô cục bộ -> ô bắt) theo func index, dựng 1 lần.
    pub(crate) closure_mirrors: Vec<Vec<(u16, usize)>>,
    /// **ST-419a (VD-501)**: hàm có thực sự dùng `LoadCaptured` hay không (tránh clone `captured`
    /// cho các lambda không dùng biến ngoài như `x => x % 3 == 0` trong `stream_pipeline`).
    pub(crate) func_uses_captured: Vec<bool>,
    /// **ST-419a (VD-501)**: pool tái dùng `Th` cho `goi_ham_bytecode` (0 alloc cho callback).
    pub(crate) reusable_th: Vec<Th<'a>>,
    // ST-276/VD-256 — ngân sách ngữ nghĩa; `None` ⇒ KHÔNG charge (khi `--unlimited-budget`
    // hoặc đường API thấp không kèm bảng phí).
    pub(crate) budget_fee: Option<FeeTable>,
    pub(crate) budget_remaining: i64,
    pub(crate) budget_trace: Vec<FeeEntry>,
    pub(crate) budget_hit: bool,
    /// **ST-290 (VD-273)** — chỉ test-hook mới lưu trace; chạy mặc định (40M) **không** lưu.
    pub(crate) budget_trace_on: bool,
    /// **ST-315a (VD-291)** — chỉ mục `hàm → pc → (start, len)` vào [`Self::budget_flat`], dựng
    /// **một lần** lúc `budget_enable`; `budget_charge` tra O(1) thay vì quét toàn bộ entry của hàm.
    pub(crate) budget_idx: Vec<Vec<(u32, u32)>>,
    /// **ST-419a (VD-501)**: tổng trọng số phí tại `(fi, pc)` cho đường nhanh O(1) không vòng lặp.
    pub(crate) budget_fast_w: Vec<Vec<u32>>,
    /// **ST-419a (VD-501)**: `true` khi chạy thường (có budget, không trace/quota/worker).
    pub(crate) budget_fast_ok: bool,
    /// **ST-419a (VD-501)**: `true` khi được phép chạy lớp `FastOp` trong RAM.
    pub(crate) fast_code_ok: bool,
    /// **ST-419a (VD-501)**: bảng superinstructions dựng sẵn trong RAM theo `(fi, pc)`.
    pub(crate) fast_code: Vec<Vec<fast_code::FastOp>>,
    /// Vùng phẳng các sự kiện phí; mỗi `(start, len)` trỏ vào đây, giữ nguyên thứ tự gốc trong
    /// từng `pc` (bằng chứng `budget_trace_for_test` không đổi).
    pub(crate) budget_flat: Vec<FeeEntry>,
    /// **ST-315a (VD-291)** — tổng đơn vị đã charge trong lần chạy; flush TLS **một lần** lúc thoát
    /// `run()`/`run_frame*` thay vì ghi TLS mỗi sự kiện.
    pub(crate) budget_used: i64,
    // VD-257/D — hạn ngạch lượt THỬ NGHIỆM (test-hook), RIÊNG khỏi budget tổng.
    // `quota_active = false` (mặc định) ⇒ mọi thao tác quota là no-op.
    pub(crate) quota_active: bool,
    pub(crate) quota_limit: i64,
    pub(crate) quota_remaining: i64,
    pub(crate) quota_hit: bool,
    pub(crate) quota_yields: u64,
    /// ST-412c: bảng dispatch động `(type_name, method) -> func_idx`.
    pub(crate) dyn_methods: std::collections::HashMap<(String, String), u32>,
}

impl<'a> Vm<'a> {
    /// VM cho một module + văn bản nguồn (để đổi span byte → `dòng:cột`).
    pub fn new(m: &'a Module, text: &'a str) -> Self {
        let decoded_consts: Vec<Option<Result<Value, String>>> = m
            .consts
            .iter()
            .map(|c| {
                let kind = lit_kind(c.kind)?;
                let lit = vis_hir::hir::Lit {
                    kind,
                    text: c.text.clone(),
                };
                Some(vis_runtime::lit::lit_value(&lit))
            })
            .collect();
        let fast_code = fast_code::compile_fast_code(m, &decoded_consts, &[]);
        Self {
            m,
            text,
            out: String::new(),
            steps: 0,
            safety_fuel: SAFETY_FUEL,
            deadline: None,
            depth: 0,
            dinh: 0,
            fs: None,
            net: None,
            db: None,
            ngoai: None,
            sched: std::cell::RefCell::new(vis_runtime::Scheduler::new()),
            worker: std::cell::RefCell::new(Default::default()),
            caps: Vec::new(),
            globals: Vec::new(),
            closure_cells: HashMap::new(),
            enum_tags: (0..m.consts.len())
                .map(|_| std::cell::OnceCell::new())
                .collect(),
            dyn_methods: m
                .funcs
                .iter()
                .enumerate()
                .filter_map(|(i, f)| {
                    let (ty, mname) = f.name.rsplit_once("::")?;
                    Some(((ty.to_string(), mname.to_string()), i as u32))
                })
                .collect(),
            // **ST-379b**: resolve tên builtin một lần cho toàn bộ const pool. Dùng cùng phép
            // đọc tên với `ten_str` (kind 5 = chuỗi, bỏ cặp nháy) để không đổi ngữ nghĩa.
            resolved_builtins: m
                .consts
                .iter()
                .map(|c| {
                    let ten = if c.kind == 5 {
                        c.text.trim_matches('"')
                    } else {
                        c.text.as_str()
                    };
                    match ten {
                        BI_MATCH_NO_ARM => ResolvedBuiltin::MatchNoArm,
                        BI_MAU_LIST_GE => ResolvedBuiltin::MauListGe,
                        BI_MAU_LIST_TAIL => ResolvedBuiltin::MauListTail,
                        ten => match ten.strip_prefix("std.") {
                            // `builtin::call` dùng `trim_start_matches("std.")` — giữ y hệt
                            // (kể cả bytecode đột biến có tiền tố lặp).
                            Some(_) => StdId::from_name(ten.trim_start_matches("std."))
                                .map_or(ResolvedBuiltin::Other(ten), ResolvedBuiltin::Std),
                            None => ResolvedBuiltin::Other(ten),
                        },
                    }
                })
                .collect(),
            decoded_consts,
            // **ST-418b (VD-499) + ST-419a (VD-501)**: mirror closure theo func index, dựng 1 lần.
            // Chỉ giữ các ô cục bộ thật sự bị ghi (`Assign`/`StoreLocal`) sau prologue — các ô chỉ
            // đọc ghi ngược lại vào `cells` là no-op tuyệt đối, nhờ đó closure chỉ đọc đi đường
            // `CapturedEnv::Shared` (0 alloc Vec, 0 HashMap `closure_cells`, 0 writeback).
            closure_mirrors: m
                .funcs
                .iter()
                .map(|f| {
                    let mut goc_ghi: HashMap<u16, usize> = HashMap::new();
                    let mut k = 0usize;
                    while k + 1 < f.code.len() {
                        if let (Instr::LoadCaptured(i), Instr::Assign(slot)) =
                            (f.code[k], f.code[k + 1])
                        {
                            goc_ghi.insert(slot, i as usize);
                            k += 2;
                        } else {
                            break;
                        }
                    }
                    if goc_ghi.is_empty() {
                        return Vec::new();
                    }
                    let mut da_ghi: std::collections::HashSet<u16> =
                        std::collections::HashSet::new();
                    for ins in &f.code[k..] {
                        match *ins {
                            Instr::Assign(s) | Instr::StoreLocal(s) | Instr::BindLocal(s) => {
                                da_ghi.insert(s);
                            }
                            _ => {}
                        }
                    }
                    let mut v: Vec<(u16, usize)> = goc_ghi
                        .into_iter()
                        .filter(|(slot, _)| da_ghi.contains(slot))
                        .collect();
                    v.sort_unstable_by_key(|x| x.0);
                    v
                })
                .collect(),
            func_uses_captured: m
                .funcs
                .iter()
                .map(|f| {
                    f.code
                        .iter()
                        .any(|ins| matches!(ins, Instr::LoadCaptured(_)))
                })
                .collect(),
            reusable_th: Vec::new(),
            budget_fee: None,
            budget_remaining: 0,
            budget_trace: Vec::new(),
            budget_hit: false,
            budget_trace_on: false,
            budget_idx: Vec::new(),
            budget_fast_w: Vec::new(),
            budget_fast_ok: false,
            fast_code_ok: true,
            fast_code,
            budget_flat: Vec::new(),
            budget_used: 0,
            quota_active: false,
            quota_limit: 0,
            quota_remaining: 0,
            quota_hit: false,
            quota_yields: 0,
        }
    }

    /// **ST-419a (VD-501)**: đồng bộ cờ đường nhanh `budget_fast_ok` / `fast_code_ok` mỗi khi
    /// thay đổi cấu hình budget, trace, quota, frame hoặc worker.
    pub(crate) fn cap_nhat_fast_flags(&mut self) {
        let worker_active = {
            let w = self.worker.borrow();
            w.task_cancel.is_some() || w.task_deadline.is_some()
        };
        let frame_on = self.sched.borrow().frame.enabled;
        let simple = !self.budget_trace_on && !self.quota_active && !worker_active;
        self.budget_fast_ok = simple && self.budget_fee.is_some();
        self.fast_code_ok = simple && !frame_on;
    }

    /// **ST-419a (VD-501)**: dựng lại bảng `FastOp` với trọng số `budget_fast_w` hiện hành.
    pub(crate) fn rebuild_fast_code(&mut self) {
        self.fast_code =
            fast_code::compile_fast_code(self.m, &self.decoded_consts, &self.budget_fast_w);
    }

    /// **ST-311a (#195)**: đặt deadline wall-clock monotonic cho lần chạy VM.
    pub fn set_deadline(&mut self, deadline: Option<std::time::Instant>) {
        self.deadline = deadline;
    }

    /// **ST-311a (#195)**: đặt thời lượng chạy tối đa (wall-clock monotonic) theo kiểu builder.
    pub fn with_timeout(mut self, dur: std::time::Duration) -> Self {
        self.deadline = Some(std::time::Instant::now() + dur);
        self
    }

    /// **ST-311a (#195)**: đặt giới hạn safety fuel cho đo lường/fuzz (mặc định [`SAFETY_FUEL`]).
    pub fn set_safety_fuel(&mut self, fuel: usize) {
        self.safety_fuel = fuel;
    }

    /// Độ sâu ngăn xếp **lớn nhất** đã dùng trong lần chạy.
    pub fn max_stack_used(&self) -> usize {
        self.dinh
    }

    /// Lấy `stdout` đã in.
    pub fn take_stdout(&mut self) -> String {
        std::mem::take(&mut self.out)
    }

    /// Chạy `main` của module.
    pub fn run(&mut self, args: &[String]) -> RunOutput {
        // **ST-315a (VD-291)**: bộ đếm ngân sách theo **lần chạy**; flush TLS một lần lúc thoát.
        self.budget_used = 0;
        // **Bắt buộc** xác minh trước khi chạy (VD-52 #3): bytecode có thể đến từ cache.
        if let Err(e) = vis_bytecode::verify(self.m) {
            self.ket_thuc_ngan_sach();
            return RunOutput {
                stdout: String::new(),
                diagnostics: vec![vis_syntax::Diagnostic {
                    code: &vis_diag::RUNTIME_CODES[0],
                    message: format!("bytecode hỏng: {e}"),
                    span: Span::new(0, 0),
                    line: 1,
                    col: 1,
                }],
                value: None,
                exit: 1,
                steps: 0,
            };
        }
        self.steps = 0; // VD-256 D8: fuel reset mỗi lần chạy, không cộng dồn.
                        // **ST-290 (VD-273)** — ngân sách phiên (mặc định 40M): lấy bảng phí
                        // CLI đặt cho đúng lần chạy này; không có bảng phí ⇒ không charge (API thấp).
        crate::vm_frame::bat_dau_ngan_sach_vm(self);
        // **ST-250 (VD-245)**: reset + cấp phát kho global **theo module** ở đầu mỗi lần chạy.
        // Mọi ô bắt đầu `None` (chưa khởi tạo) — lần chạy trước không thể che lỗi lần sau, và kích
        // thước bị chặn bởi miền đã verify (không grow không giới hạn theo chỉ số bytecode).
        self.init_globals();
        let argv = Value::list(args.iter().map(|s| Value::Str(s.clone())).collect());
        // **ST-60 (VD-90/VD-95)**: join mọi tác vụ **theo thứ tự tạo**, **chỉ khi main thành công**
        // (và **trước** `take_stdout` ⇒ thân tác vụ in vẫn vào stdout, đúng thứ tự).
        let kq = match self.chay_chuong_trinh(&argv) {
            Ok(v) => match self.join_tasks() {
                Ok(()) => Ok(v),
                Err(e) => Err(e),
            },
            Err(e) => Err(e),
        };
        let out = match kq {
            Ok(v) => {
                let exit = value::exit_code(&v);
                RunOutput {
                    stdout: self.take_stdout(),
                    diagnostics: Vec::new(),
                    value: Some(v),
                    exit,
                    steps: self.steps,
                }
            }
            Err(Abort::Trap(t)) => RunOutput {
                stdout: self.take_stdout(),
                diagnostics: vec![t.to_diag(self.text)],
                value: None,
                exit: 1,
                steps: self.steps,
            },
            Err(Abort::Ret(v)) => {
                // **VD-241 §3/T5 (A0, 2026-11-19)** — `Result::Err` ⇒ exit 1; dùng chung `value::exit_code`.
                let exit = value::exit_code(&v);
                RunOutput {
                    stdout: self.take_stdout(),
                    diagnostics: Vec::new(),
                    value: Some(v),
                    exit,
                    steps: self.steps,
                }
            }
            // Chỉ đường test/frame — `run()` mặc định không bật frame; driver có entry riêng.
            Err(Abort::Pending(_)) => RunOutput {
                stdout: self.take_stdout(),
                diagnostics: Vec::new(),
                value: None,
                exit: 1,
                steps: self.steps,
            },
        };
        self.ket_thuc_ngan_sach();
        out
    }

    fn chay_chuong_trinh(&mut self, argv: &Value) -> R<Value> {
        let entry = self.m.entry;
        // **ST-157 (nợ #110, VD-156)**: codegen bọc `fn main` của người dùng trong một hàm "vỏ"
        // `Call(main, 0); Halt` có **0 tham số** (`vis-bytecode/src/codegen.rs`, mục `main`) ⇒ vỏ
        // không nhận được `argv`. Khi `main` có tham số, chạy **thẳng** `main` để đặt `argv`/`cap`
        // vào đúng ô tham số như interp (`interp.rs:221-234`); `main` **không** tham số giữ nguyên
        // đường cũ (chạy vỏ) nên không đổi cách gọi.
        let vo = self.func(entry)?;
        let fi = match vo.code.as_slice() {
            [Instr::Call(fi, 0), Instr::Halt] if vo.nparams == 0 => {
                let g = self.func(*fi)?;
                if g.name == "main" && g.nparams > 0 {
                    *fi
                } else {
                    entry
                }
            }
            _ => entry,
        };
        let f = self.func(fi)?;
        let mut locals = vec![Value::Unit; f.nlocals.max(1) as usize];
        let nparams = f.nparams as usize;
        let mut la_cap = vec![false; nparams];
        // **ST-72b**: đặt `Value::Cap` đúng **chỉ số** tham số.
        for (pos, v) in &self.caps {
            if let Some(l) = locals.get_mut(*pos as usize) {
                *l = v.clone();
                if let Some(c) = la_cap.get_mut(*pos as usize) {
                    *c = true;
                }
            }
        }
        // **ST-157 (nợ #110)**: tham số **không** `cap` của `main` nhận `argv` (`list[str]`) **như
        // interp** — trước đây điều kiện `arity == 0` khiến `main(args: list[str])` nhận `()` trên
        // VM. Không có `cap` ⇒ interp truyền **một** đối số vị trí `argv` (tham số sau lấy mặc
        // định): VM giữ đúng cách gọi đó ở tham số 0.
        if self.caps.is_empty() {
            if nparams > 0 {
                if let Some(l) = locals.first_mut() {
                    *l = argv.clone();
                }
            }
        } else {
            for i in 0..nparams.min(locals.len()) {
                if !la_cap[i] {
                    locals[i] = argv.clone();
                }
            }
        }
        let mut th = Th::new(self.m, fi, locals, CapturedEnv::Empty);
        let v = th.exec(self)?;
        Ok(v)
    }

    pub(crate) fn func(&self, i: u32) -> R<&Func> {
        self.m
            .funcs
            .get(i as usize)
            .ok_or_else(|| self.hong(VmError::BadIdx(i), Span::new(0, 0)))
    }

    /// **ST-250 (VD-245)**: đặt lại kho global cho **một lần chạy** — mọi ô `None` (chưa khởi tạo).
    ///
    /// Kích thước lấy từ chính module đã verify: `1 + max(s - GLOBAL_SLOT_BASE)` trên mọi lệnh ghi
    /// vùng global. Vì `verify()` đã chặn `s - BASE >= nglobals`, số ô này bị giới hạn bởi số global
    /// thật của module; VM **không** resize bộ nhớ theo một chỉ số bytecode tùy ý lúc chạy.
    pub(crate) fn init_globals(&mut self) {
        let mut n = 0usize;
        for f in &self.m.funcs {
            for ins in &f.code {
                let off = match *ins {
                    Instr::StoreLocal(s) | Instr::Assign(s) | Instr::BindLocal(s)
                        if s >= GLOBAL_SLOT_BASE =>
                    {
                        s - GLOBAL_SLOT_BASE
                    }
                    _ => continue,
                };
                n = n.max(off as usize + 1);
            }
        }
        self.globals = vec![None; n];
    }

    /// **ST-250 (VD-245)**: **mọi đường đọc global** đi qua đây — ô được ghi (`Some(v)`, kể cả
    /// `v == Unit`) mới trả giá trị; còn lại (chưa khởi tạo, kể cả ô ngoài kho hiện tại) ⇒ trap
    /// có chẩn đoán, không trả giá trị mặc định. Dùng mã runtime hiện hành `RT` (`VS0501`), không
    /// thêm mã chẩn đoán mới.
    fn doc_global(&self, k: usize, span: Span) -> R<Value> {
        match self.globals.get(k) {
            Some(Some(v)) => Ok(v.clone()),
            _ => Err(Abort::Trap(Trap::new(
                RT,
                format!(
                    "global chưa được khởi tạo tại ô {} (chỉ số bytecode {})",
                    k,
                    k + GLOBAL_SLOT_BASE as usize
                ),
                span,
            ))),
        }
    }

    /// **ST-252 (VD-246)**: mọi đường đọc ô cục bộ (non-global) đi qua đây — chỉ số phải nằm
    /// trong **khung thực tế**, nếu không trap có chẩn đoán bằng mã runtime hiện hành (`RT`),
    /// không trả `Value::Unit` mặc định. `Unit` là giá trị **hợp lệ** đã được khởi tạo sẵn ở dựng
    /// khung, nên một ô trong khung chứa `Unit` vẫn trả `Unit` bình thường (không nhầm với lỗi).
    fn doc_local(&self, locals: &[Value], i: u16, span: Span) -> R<Value> {
        locals.get(i as usize).cloned().ok_or_else(|| {
            Abort::Trap(Trap::new(
                RT,
                format!("biến cục bộ {i} ngoài khung ({} ô)", locals.len()),
                span,
            ))
        })
    }

    /// **ST-252 (VD-246)**: mọi đường đọc biến bắt đi qua đây — chỉ số phải nằm trong **môi
    /// trường capture thực tế** của khung, nếu không trap có chẩn đoán (`RT`). Capture chứa `Unit`
    /// là hợp lệ ⇒ trả `Unit` bình thường; chỉ có truy cập ngoài miền mới là lỗi.
    fn doc_captured(&self, captured: &[Value], i: u16, span: Span) -> R<Value> {
        captured.get(i as usize).cloned().ok_or_else(|| {
            Abort::Trap(Trap::new(
                RT,
                format!(
                    "biến bắt {i} ngoài môi trường capture ({} ô)",
                    captured.len()
                ),
                span,
            ))
        })
    }

    /// **ST-252 (VD-246)**: ghi ô cục bộ có kiểm tra — chỉ số ngoài khung ⇒ trap, **không**
    /// `resize` khung (cùng bản chất với đọc fallback: ô ngoài miền không được âm thầm mở rộng).
    fn ghi_local(&self, locals: &mut [Value], i: u16, v: Value, span: Span) -> R<()> {
        let n = locals.len();
        let slot = locals.get_mut(i as usize).ok_or_else(|| {
            Abort::Trap(Trap::new(
                RT,
                format!("ghi biến cục bộ {i} ngoài khung ({n} ô)"),
                span,
            ))
        })?;
        *slot = v;
        Ok(())
    }

    pub(crate) fn hong(&self, e: VmError, span: Span) -> Abort {
        Abort::Trap(Trap::new(RT, format!("bytecode hỏng: {e}"), span))
    }

    fn lit(&self, i: u32, span: Span) -> R<Value> {
        let Some(entry) = self.decoded_consts.get(i as usize) else {
            return Err(self.hong(VmError::BadIdx(i), span));
        };
        match entry {
            Some(Ok(v)) => Ok(v.clone()),
            Some(Err(e)) => Err(Abort::Trap(Trap::new(
                &vis_diag::TYPE_CODES[0],
                e.clone(),
                span,
            ))),
            None => Err(self.hong(VmError::BadIdx(i), span)),
        }
    }

    fn ten(&self, i: u32, span: Span) -> R<String> {
        Ok(self.ten_str(i, span)?.to_string())
    }

    /// **VD-267** — như [`Self::ten`] nhưng **mượn** chuỗi trong bảng hằng, không cấp phát
    /// `String`. Dùng cho chỗ chỉ cần đọc tên (vd. `MakeEnum` nội bộ hoá [`Name`]).
    fn ten_str(&self, i: u32, span: Span) -> R<&'a str> {
        let c = self
            .m
            .consts
            .get(i as usize)
            .ok_or_else(|| self.hong(VmError::BadIdx(i), span))?;
        Ok(match c.kind {
            5 => c.text.trim_matches('"'),
            _ => c.text.as_str(),
        })
    }

    /// **ST-379b** — builtin đã resolve theo chỉ số hằng: O(1), không so chuỗi. Chỉ số lạ
    /// vẫn trap `VmError::BadIdx` như `ten`/`ten_str` (phòng thủ bytecode đột biến).
    fn resolved_builtin(&self, i: u32, span: Span) -> R<ResolvedBuiltin<'a>> {
        self.resolved_builtins
            .get(i as usize)
            .copied()
            .ok_or_else(|| self.hong(VmError::BadIdx(i), span))
    }
}

/// Trạng thái thực thi của **một** lần gọi (khung + ngăn xếp giá trị phẳng + kho `locals` phẳng).
pub(crate) struct Th<'m> {
    pub(crate) m: &'m Module,
    pub(crate) frames: Vec<Frame>,
    pub(crate) st: Vec<Value>,
    /// **ST-419a (VD-501)**: kho biến cục bộ phẳng dùng chung cho mọi khung đang sống.
    pub(crate) locals: Vec<Value>,
    /// **VD-264**: bộ lặp dùng chung với interp — range duyệt lười (không còn `Vec<Value>`).
    pub(crate) iters: Vec<ForIter>,
    /// **VD-258**: các vòng callback đang mở (chỉ khác rỗng trên đường frame test).
    pub(crate) methods: Vec<MethodLoop>,
}

impl<'m> Th<'m> {
    pub(crate) fn new(m: &'m Module, fi: u32, locals: Vec<Value>, captured: CapturedEnv) -> Self {
        let local_len = locals.len();
        Self {
            m,
            frames: vec![Frame {
                fi,
                pc: 0,
                st_base: 0,
                local_base: 0,
                local_len,
                iter_base: 0,
                extras: frame_extras(captured, None),
            }],
            st: Vec::with_capacity(16),
            locals,
            iters: Vec::new(),
            methods: Vec::new(),
        }
    }

    /// **ST-419a (VD-501)**: nạp lại `Th` đã dọn để tái dùng buffer (0 alloc mới).
    pub(crate) fn reset(
        &mut self,
        fi: u32,
        nlocals: usize,
        args: Vec<Value>,
        captured: CapturedEnv,
        writeback: Option<(ClosureCells, CapturedMirror)>,
    ) {
        self.frames.clear();
        self.st.clear();
        self.locals.clear();
        self.iters.clear();
        self.methods.clear();
        let copy_n = args.len().min(nlocals);
        self.locals.extend(args.into_iter().take(copy_n));
        if nlocals > copy_n {
            self.locals.resize(nlocals, Value::Unit);
        }
        self.frames.push(Frame {
            fi,
            pc: 0,
            st_base: 0,
            local_base: 0,
            local_len: nlocals,
            iter_base: 0,
            extras: frame_extras(captured, writeback),
        });
    }

    /// **ST-419a (VD-501)**: nạp lại `Th` cho lời gọi 1 đối số (0 alloc `Vec`).
    pub(crate) fn reset_1(
        &mut self,
        fi: u32,
        nlocals: usize,
        arg: Value,
        captured: CapturedEnv,
        writeback: Option<(ClosureCells, CapturedMirror)>,
    ) {
        self.frames.clear();
        self.st.clear();
        self.locals.clear();
        self.iters.clear();
        self.methods.clear();
        self.locals.push(arg);
        if nlocals > 1 {
            self.locals.resize(nlocals, Value::Unit);
        }
        self.frames.push(Frame {
            fi,
            pc: 0,
            st_base: 0,
            local_base: 0,
            local_len: nlocals,
            iter_base: 0,
            extras: frame_extras(captured, writeback),
        });
    }

    /// Dọn giá trị trước khi cất vào pool (tránh giữ `Rc` sống ngoài thời gian chạy).
    pub(crate) fn clear_for_reuse(&mut self) {
        self.frames.clear();
        self.st.clear();
        self.locals.clear();
        self.iters.clear();
        self.methods.clear();
    }

    #[inline(always)]
    pub(super) fn f(&self) -> &Func {
        // `fi` do `Vm::func` đã kiểm trước khi dựng khung.
        &self.m.funcs[self.frames.last().expect("khung").fi as usize]
    }

    #[inline(always)]
    pub(super) fn st_base(&self) -> usize {
        self.frames.last().map_or(0, |fr| fr.st_base)
    }

    #[inline(always)]
    pub(super) fn cur_locals(&self) -> &[Value] {
        let fr = self.frames.last().expect("khung");
        &self.locals[fr.local_base..fr.local_base + fr.local_len]
    }

    #[inline(always)]
    pub(super) fn cur_locals_mut(&mut self) -> &mut [Value] {
        let fr = self.frames.last().expect("khung");
        &mut self.locals[fr.local_base..fr.local_base + fr.local_len]
    }

    #[inline(always)]
    pub(super) fn pop(&mut self, vm: &Vm<'_>, span: Span) -> R<Value> {
        let base = self.st_base();
        if self.st.len() <= base {
            return Err(vm.hong(VmError::StackUnderflow, span));
        }
        Ok(self.st.pop().expect("đã kiểm > base"))
    }

    /// **ST-316a (VD-292 §3.1)** — tạm tách **đúng ô đích** khỏi `Rc` khi ghi `x[k] = v`.
    ///
    /// Chỉ ô mà instruction **kế tiếp** ghi lại (`Assign`/`StoreLocal`) mới được tách — nhờ vậy
    /// biến khác đang chia sẻ cùng map vẫn giữ bản cũ (ngữ nghĩa giá trị), còn biến không chia sẻ
    /// thì `Rc::make_mut` thấy `strong_count == 1` và cập nhật **tại chỗ O(1)**, 0 đổi VBC1.
    pub(crate) fn tach_dich(&mut self, vm: &mut Vm<'_>, base: &Value) -> Option<(u8, usize)> {
        vis_runtime::value_ops::ptr_rc(base)?;
        let ke = self.f().code.get(self.frames.last()?.pc).copied();
        let s = match ke {
            Some(Instr::Assign(s)) | Some(Instr::StoreLocal(s)) | Some(Instr::BindLocal(s)) => {
                s as usize
            }
            _ => return None,
        };
        let base_global = GLOBAL_SLOT_BASE as usize;
        if s >= base_global {
            let i = s - base_global;
            let o = vm.globals.get_mut(i)?.as_mut()?;
            // **ST-317a F2 (P3b)**: dùng chung `tach_neu_cung_rc` (không tự so pointer).
            if vis_runtime::value_ops::tach_neu_cung_rc(o, base) {
                return Some((2, i));
            }
            return None;
        }
        let fr = self.frames.last()?;
        if s >= fr.local_len {
            return None;
        }
        let slot = &mut self.locals[fr.local_base + s];
        if vis_runtime::value_ops::tach_neu_cung_rc(slot, base) {
            Some((0, s))
        } else {
            None
        }
    }

    /// Khôi phục **đúng ô đích** đã tách bằng chính giá trị vừa ghi (cùng `Rc`, không chép map).
    pub(crate) fn tra_dich(&mut self, vm: &mut Vm<'_>, base: &Value, da: Option<(u8, usize)>) {
        match da {
            Some((2, i)) => {
                if let Some(s) = vm.globals.get_mut(i) {
                    *s = Some(base.clone());
                }
            }
            Some((0, i)) => {
                if let Some(fr) = self.frames.last() {
                    if i < fr.local_len {
                        self.locals[fr.local_base + i] = base.clone();
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn pop_n(&mut self, vm: &Vm<'_>, n: usize, span: Span) -> R<Vec<Value>> {
        let base = self.st_base();
        if self.st.len() < base + n {
            return Err(vm.hong(VmError::StackUnderflow, span));
        }
        let start = self.st.len() - n;
        Ok(self.st.drain(start..).collect())
    }

    /// **ST-238 (VD-242, ca 1) / ST-311a (#195) / ST-419a**: đặt `pc` cho khung hiện tại, đồng
    /// thời nếu có vòng `for` mở (`loop_ends = Some`) thì dọn iterator tại `end_pc` O(1).
    #[inline(always)]
    pub(super) fn dat_pc(&mut self, pc: usize) {
        let fr = self.frames.last_mut().expect("khung");
        if let Some(slot) = fr.loop_ends_mut() {
            if let Some(le) = slot.as_mut() {
                if let Some(base) = le.remove(&pc) {
                    if self.iters.len() > base {
                        self.iters.truncate(base);
                    }
                }
            }
        }
        fr.pc = pc;
    }

    /// **ST-238 (VD-242, ca 8) / ST-311a (#190) / ST-419a**: pop khung, dọn iterator bị bỏ lại,
    /// ghi ngược mirror closure (nếu có), rồi thu gọn `self.locals` và `self.st` về đáy khung.
    pub(super) fn pop_frame(&mut self, span: Span) -> R<Option<Frame>> {
        let Some(fr) = self.frames.pop() else {
            return Ok(None);
        };
        let ib = fr.iter_base();
        if self.iters.len() > ib {
            self.iters.truncate(ib);
        }
        if let Some((cells, mirror)) = fr.writeback() {
            let fr_locals = &self.locals[fr.local_base..fr.local_base + fr.local_len];
            let mut c = cells.borrow_mut();
            for (slot, i) in mirror {
                let Some(src) = fr_locals.get(*slot as usize) else {
                    let n_loc = fr_locals.len();
                    self.locals.truncate(fr.local_base);
                    self.st.truncate(fr.st_base);
                    return Err(Abort::Trap(Trap::new(
                        RT,
                        format!(
                            "bytecode hỏng: writeback closure ô cục bộ {} ngoài khung ({} ô)",
                            slot, n_loc
                        ),
                        span,
                    )));
                };
                let Some(dst) = c.get_mut(*i) else {
                    self.locals.truncate(fr.local_base);
                    self.st.truncate(fr.st_base);
                    return Err(Abort::Trap(Trap::new(
                        RT,
                        format!(
                            "bytecode hỏng: writeback closure biến bắt {} ngoài môi trường ({} ô)",
                            i,
                            c.len()
                        ),
                        span,
                    )));
                };
                *dst = src.clone();
            }
        }
        self.locals.truncate(fr.local_base);
        self.st.truncate(fr.st_base);
        Ok(Some(fr))
    }

    pub(super) fn day(&self, fr: &Frame, pc: i64, vm: &Vm<'_>, span: Span, what: &str) -> R<()> {
        let len = vm.func(fr.fi)?.code.len() as i64;
        if pc < 0 || pc > len {
            return Err(Abort::Trap(Trap::new(
                RT,
                format!("bytecode hỏng: {} nhảy ngoài code ({pc}/{len})", what),
                span,
            )));
        }
        Ok(())
    }
}

// ST-252 (VD-246): test nội bộ cho hàng rào runtime (helper private, không gọi được từ integration test).
#[cfg(test)]
mod tests;
