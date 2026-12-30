// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-422 (VD-505)** — khung gọi của `vis-vm`: `Frame` (6 trường nóng), `FrameExtras` (dữ liệu
//! hiếm: capture/writeback/loop_ends), `CapturedEnv` và các bí danh ô closure.
//!
//! Tách khỏi `vm.rs` để giữ mỗi tệp `src/` ≤ 1.000 dòng (R1) mà **0 đổi ngữ nghĩa**: mọi đường
//! dẫn cũ `crate::vm::{Frame, FrameExtras, CapturedEnv, ClosureCells, CapturedMirror}` vẫn dùng
//! được qua re-export ở `vm.rs`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use vis_core::value::{Value, VmFunc};
use vis_syntax::Span;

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
/// Bảng vòng `for` mở của khung: `end_pc -> (độ sâu iterator, là vòng?)` (`ST-1709`).
pub(crate) type LoopEnds = HashMap<usize, (usize, bool)>;

pub(crate) struct FrameExtras {
    pub(crate) captured: CapturedEnv,
    pub(crate) writeback: Option<(ClosureCells, CapturedMirror)>,
    /// **ST-1709 (v0.91.0, VD-1209)**: `pc -> (độ_sâu_iter, giữ_lại)` — `end_pc` của vòng `for`
    /// (xoá sau khi dọn) và điểm `IterNext`/continue (giữ để `continue <nhãn>` từ vòng trong
    /// cắt iterator trong về đúng độ sâu vòng đích).
    #[allow(clippy::box_collection)]
    pub(crate) loop_ends: Option<Box<LoopEnds>>,
    /// **ST-1416 (0.15-1A)**: stack `defer` runtime của khung (đăng ký tăng dần, LIFO khi lấy).
    pub(crate) defer: Option<Vec<(Value, Span)>>,
}

/// **ST-421c (VD-504)** — cấp `FrameExtras` **lười**: khung không capture & không writeback
/// (mọi lời gọi hàm/lambda thường) dùng `None`, tránh 1 `malloc`+`free` mỗi lời gọi.
/// `Frame::captured()` / `writeback()` / `has_writeback()` đã trả mặc định khi `None`, còn
/// `loop_ends_mut()` / `writeback_mut()` tự cấp phát khi thật sự cần.
#[inline]
pub(crate) fn frame_extras(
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
            defer: None,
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
    /// **ST-844b (ADR-022 §3)**: độ sâu scope của owner lúc vào khung — `return`/`?`
    /// huỷ mọi scope mở thêm bên trong khung này.
    pub(crate) scope_base: usize,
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
                defer: None,
            }));
        }
        Some(&mut self.extras.as_mut().unwrap().writeback)
    }
    #[inline(always)]
    #[allow(clippy::box_collection)]
    pub(crate) fn loop_ends_mut(&mut self) -> Option<&mut Option<Box<LoopEnds>>> {
        if self.extras.is_none() {
            self.extras = Some(Box::new(FrameExtras {
                captured: CapturedEnv::Empty,
                writeback: None,
                loop_ends: None,
                defer: None,
            }));
        }
        Some(&mut self.extras.as_mut().unwrap().loop_ends)
    }
    /// **ST-1416**: stack `defer` của khung (cấp `extras` lười khi cần).
    #[inline]
    pub(crate) fn defer_mut(&mut self) -> &mut Vec<(Value, Span)> {
        if self.extras.is_none() {
            self.extras = Some(Box::new(FrameExtras {
                captured: CapturedEnv::Empty,
                writeback: None,
                loop_ends: None,
                defer: None,
            }));
        }
        self.extras
            .as_mut()
            .unwrap()
            .defer
            .get_or_insert_with(Vec::new)
    }

    /// **ST-1416**: lấy defer kế tiếp (LIFO) khỏi khung, rỗng ⇒ `None`.
    #[inline]
    pub(crate) fn pop_defer(&mut self) -> Option<(Value, Span)> {
        self.extras
            .as_mut()
            .and_then(|e| e.defer.as_mut())
            .and_then(|d| d.pop())
    }

    /// **ST-1416**: lấy toàn bộ defer còn treo của khung (đăng ký cũ → mới).
    #[inline]
    pub(crate) fn take_defers(&mut self) -> Vec<(Value, Span)> {
        self.extras
            .as_mut()
            .and_then(|e| e.defer.take())
            .unwrap_or_default()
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
