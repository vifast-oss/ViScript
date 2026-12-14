// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-424 (VD-505)** — bảng kiểu so sánh + enum `FastOp` của lớp superinstruction trong RAM.
//!
//! Tách khỏi `fast_code.rs` để giữ mỗi tệp `src/` ≤ 1.000 dòng (R1) sau khi thêm 5 mẫu
//! `ST-421b` và bảng "lambda tí hon" `ST-423`; `fast_code` re-export nguyên vẹn
//! (`fast_code::{FastOp, CmpKind}`) nên mọi đường dẫn cũ không đổi.

use vis_hir::hir::BinOp;

#[derive(Clone, Copy, Debug)]
pub(crate) enum CmpKind {
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
}

impl CmpKind {
    pub(crate) fn from_bin(op: BinOp) -> Option<Self> {
        Some(match op {
            BinOp::Lt => Self::Lt,
            BinOp::Le => Self::Le,
            BinOp::Gt => Self::Gt,
            BinOp::Ge => Self::Ge,
            BinOp::Eq => Self::Eq,
            BinOp::Ne => Self::Ne,
            _ => return None,
        })
    }

    #[inline(always)]
    pub(crate) fn eval(self, a: i64, b: i64) -> bool {
        match self {
            Self::Lt => a < b,
            Self::Le => a <= b,
            Self::Gt => a > b,
            Self::Ge => a >= b,
            Self::Eq => a == b,
            Self::Ne => a != b,
        }
    }
}

/// Superinstruction dựng sẵn tại vị trí `orig_pc` trong hàm.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FastOp {
    None,
    /// `Const(i)` có giá trị `Int(c)` (1 lệnh).
    ConstInt {
        c: i64,
        w: u32,
    },
    /// `LoadLocal(src); Assign|StoreLocal(dst)` (2 lệnh).
    MoveLocal {
        dst: u16,
        src: u16,
        w: u32,
    },
    /// `LoadLocal(src); Pop` (2 lệnh, thường sinh sau `xs.push(...)`).
    NopLocalPop {
        src: u16,
        w: u32,
    },
    /// `LoadLocal(src); Return` (2 lệnh).
    RetLocal {
        src: u16,
        w: u32,
    },
    /// `LoadLocal(a); ConstInt(c); Bin(Sub)` (3 lệnh).
    SubLocalConst {
        a: u16,
        c: i64,
        w: u32,
    },
    /// `LoadLocal(src); ConstInt(c); Bin(Add); Assign|StoreLocal(dst)` (4 lệnh).
    AddLocalConstAssign {
        dst: u16,
        src: u16,
        c: i64,
        w: u32,
    },
    /// **Sóng 116 (VD-512)** — `LoadLocal(s); ConstStr(text); Bin(Add); Assign|StoreLocal(s)`
    /// (4 lệnh): nối **tại chỗ** buffer của local, tránh clone `String` mỗi vòng.
    StrAppendConstLocal {
        dst: u16,
        ci: u32,
        w: u32,
    },
    /// `LoadLocal(a); LoadLocal(b); Bin(Add); Assign|StoreLocal(dst)` (4 lệnh).
    AddLocalLocalAssign {
        dst: u16,
        a: u16,
        b: u16,
        w: u32,
    },
    /// `LoadLocal(a); LoadLocal(b); Bin(Add); LoadLocal(m); Bin(Rem); Assign|StoreLocal(dst)` (6 lệnh).
    AddModLocalAssign {
        dst: u16,
        a: u16,
        b: u16,
        m: u16,
        w: u32,
    },
    /// `LoadLocal(src); ConstInt(mul_c); Bin(Mul); ConstInt(mod_c); Bin(Rem); Assign|StoreLocal(dst)` (6 lệnh).
    MulRemConstAssign {
        dst: u16,
        src: u16,
        mul_c: i64,
        mod_c: i64,
        w: u32,
    },
    /// `LoadLocal(a); LoadLocal(b); Bin(cmp); JumpIfFalse(d)` (4 lệnh).
    CmpLocalLocalJumpFalse {
        a: u16,
        b: u16,
        op: CmpKind,
        target: u32,
        w: u32,
    },
    /// `LoadLocal(a); ConstInt(c); Bin(cmp); JumpIfFalse(d)` (4 lệnh).
    CmpLocalConstJumpFalse {
        a: u16,
        c: i64,
        op: CmpKind,
        target: u32,
        w: u32,
    },
    /// **ST-867** — thân đệ quy kiểu `fib`: `f(x) = if x < c { x } else { f(x - 1) ... }`
    /// (11 lệnh: cmp+JumpIfFalse+LoadLocal+Return+Jump chết+LoadLocal+Const1+Sub+Call).
    /// `w_true` 6 lệnh (base), `w_false` 8 lệnh (cmp + call).
    CmpLocalConstRetLocalOrCallSub1 {
        a: u16,
        c: i64,
        op: CmpKind,
        callee: u32,
        nlocals: u16,
        w_true: u32,
        w_false: u32,
    },
    /// `LoadLocal(a); ConstInt(c); Bin(Rem); ConstInt(0); Bin(Eq); JumpIfFalse(d)` (6 lệnh).
    RemLocalConstEqZeroJumpFalse {
        a: u16,
        c: i64,
        target: u32,
        w: u32,
    },
    /// `LoadLocal(a); ConstInt(c); Bin(Sub); Call(fi, 1)` (4 lệnh).
    CallLocalSubConst {
        fi: u32,
        nlocals: u16,
        a: u16,
        c: i64,
        w: u32,
    },
    /// `LoadLocal(list); LoadLocal(idx); Index; JumpIfFalse(d)` (4 lệnh).
    IndexListLocalJumpFalse {
        list: u16,
        idx: u16,
        target: u32,
        w: u32,
    },
    /// `LoadLocal(list); LoadLocal(idx); ConstBool(val); Set; Assign|StoreLocal(list)` (5 lệnh).
    SetListLocalConstBool {
        list: u16,
        idx: u16,
        val: bool,
        w: u32,
    },
    /// **ST-538 F1 (VD-631)** — `LoadLocal(g); LoadLocal(i); LoadLocal(g); LoadLocal(i);
    /// Index; Const(c); Bin(Add); Set; Assign|StoreLocal(g)` (9 lệnh), `g` ô global:
    /// `xs[i] = xs[i] + c` tại chỗ trên slot global (COW/tràn/biên giữ nguyên).
    IncGlobalListIndexLocalConst {
        list: u16,
        idx: u16,
        c: i64,
        w: u32,
    },
    /// **ST-550 F2 (VD-633)** — `LoadLocal(acc); LoadLocal(list); LoadLocal(idx); Index;
    /// Bin(Add); Assign|StoreLocal(acc)` (6 lệnh): `acc = acc + xs[i]`; `list`/`acc` có
    /// thể local hoặc global, chỉ đọc list (0 COW).
    /// **ST-559b F7 (VD-640)** — `acc += m[str(k)] ?? def` với **map/acc local hoặc global**
    /// (opt-bench): `LoadLocal(acc); LoadLocal(map); LoadLocal(k); Interp(1);
    /// CallMethod(get,1); Dup; JumpIfNone(3); UnwrapOpt; Jump(3); Pop; Const(def);
    /// Bin(Add); Assign(acc)` (13 lệnh).
    MapGetInterpAddAssignToSlot {
        map: u16,
        key: u16,
        acc: u16,
        map_global: bool,
        acc_global: bool,
        def: i64,
        w_hit: u32,
        w_miss: u32,
    },
    /// **ST-559 F6 (VD-639)** — `const key = prefix + str(x % n); acc += m.get(key) ?? def`
    /// (18 lệnh): `Const(prefix); LoadLocal(x); LoadLocal(n); Bin(Rem); Interp(2);
    /// StoreLocal(key); LoadLocal(acc); LoadLocal(map); LoadLocal(key); CallMethod(get,1);
    /// Dup; JumpIfNone(3); UnwrapOpt; Jump(3); Pop; Const(def); Bin(Add); Assign(acc)`.
    MapGetInterpRemAddAssignToSlot {
        x: u16,
        n: u16,
        key: u16,
        map: u16,
        acc: u16,
        ci: u32,
        def: i64,
        w_hit: u32,
        w_miss: u32,
    },
    /// **ST-570 F8 (VD-648)** — 4 lệnh `a = b; b = t` (rotate local):
    /// `LoadLocal(b_src); Assign(a_dst); LoadLocal(t_src); Assign(b_dst)`, mọi slot local.
    RotateLocalAssign {
        b_src: u16,
        a_dst: u16,
        t_src: u16,
        b_dst: u16,
        w: u32,
    },
    /// **ST-558 F5 (VD-638)** — `acc = acc + m[prefix + str(idx % c)]` (10 lệnh):
    /// `LoadLocal(acc); LoadLocal(map); Const(prefix); LoadLocal(idx); Const(c);
    /// Bin(Rem); Interp(2); Index; Bin(Add); Assign(acc)`.
    AddMapIndexInterpRemAssignToSlot {
        map: u16,
        idx: u16,
        acc: u16,
        ci: u32,
        c: i64,
        w: u32,
    },
    /// **ST-556 F4 (VD-636)** — `Dup; JumpIfNone(3); UnwrapOpt; Jump(3); Pop; Const(c)`
    /// (6 lệnh): thay `Option` trên đỉnh ngăn xếp bằng payload hoặc `Int(c)`.
    UnwrapOrConstInt {
        c: i64,
        w: u32,
    },
    AddListIndexToSlot {
        list: u16,
        idx: u16,
        acc: u16,
        list_global: bool,
        acc_global: bool,
        w: u32,
    },
    /// **Sóng 115** — vòng marking `idx` theo bước `step` (14 lệnh):
    /// `LoadLocal(idx); LoadLocal(limit); Bin(Le); JumpIfFalse(exit);
    /// LoadLocal(list); LoadLocal(idx); ConstBool(val); Set; Assign(list);
    /// LoadLocal(idx); LoadLocal(step); Bin(Add); Assign(idx); Jump(back)`.
    SetListStrideConstBool {
        list: u16,
        idx: u16,
        limit: u16,
        step: u16,
        val: bool,
        w: u32,
        w_exit: u32,
    },
    /// **ST-421d (VD-504)** — `LoadLocal(set); LoadLocal(val); CallMethod("add",1);
    /// Assign|StoreLocal(set)` (4 lệnh): chèn tại chỗ qua `Rc::make_mut` (0 `Vec` đối số).
    SetAddLocal {
        set: u16,
        val: u16,
        w: u32,
    },
    /// **ST-866** — vòng `while idx < limit: set = set.add(idx); idx = idx + 1` (13 lệnh);
    /// `limit_const = Some(c)` khi limit là hằng `Int`, `None` khi là ô local (`limit` dùng).
    SetAddIncLoop {
        set: u16,
        idx: u16,
        limit: u16,
        limit_const: Option<i64>,
        w: u32,
        w_exit: u32,
    },
    /// **ST-866** — vòng 18 lệnh `while idx < limit: if set.has(idx): count += 1; idx += 1`
    /// (shape `set_ops`); `w_miss` là trọng số nhánh không tăng `count` (13 lệnh, bỏ `Jump(1)`).
    /// `limit == u16::MAX` đánh dấu limit hằng (`limit_const`); ngược lại `limit` là ô local.
    SetHasIncCountLoop {
        set: u16,
        idx: u16,
        limit: u16,
        count: u16,
        limit_const: i64,
        w_hit: u32,
        w_miss: u32,
        w_exit: u32,
    },
    /// **ST-421d (VD-504)** — `LoadLocal(set); LoadLocal(key); CallMethod("has",1);
    /// JumpIfFalse(d)` (4 lệnh): tra chỉ mục băm trực tiếp, không dựng `Vec` đối số.
    SetHasLocalJumpFalse {
        set: u16,
        key: u16,
        target: u32,
        w: u32,
    },
    /// **ST-421d (VD-504)** — `LoadLocal(src); ConstInt(c); Bin(Rem); Assign|StoreLocal(dst)`
    /// (4 lệnh, `c > 0`; `src < 0` rơi về đường chuẩn).
    RemLocalConstAssign {
        dst: u16,
        src: u16,
        c: i64,
        w: u32,
    },
    /// **ST-421d (VD-504)** — `LoadLocal(src); ConstInt(d); Bin(FloorDiv); ConstInt(m);
    /// Bin(Rem); Assign|StoreLocal(dst)` (6 lệnh, `d > 0`, `m > 0`; `src < 0` rơi về chuẩn).
    DivRemConstAssign {
        dst: u16,
        src: u16,
        div_c: i64,
        mod_c: i64,
        w: u32,
    },
    /// **ST-421d (VD-504)** — `LoadLocal(a); LoadLocal(b); Bin(Add); ConstInt(m); Bin(Rem);
    /// Assign|StoreLocal(dst)` (6 lệnh, `m > 0`).
    AddModConstAssign {
        dst: u16,
        a: u16,
        b: u16,
        mod_c: i64,
        w: u32,
    },
    /// `LoadLocal(map); LoadLocal(key); CallMethod("get", 1); Dup; JumpIfNone(3); UnwrapOpt;
    ///  Jump(3); Pop; ConstInt(def)` (9 lệnh, chạy đúng 7 lệnh trên cả 2 nhánh `Some`/`None`).
    MapGetCoalesceInt {
        map: u16,
        key: u16,
        def: i64,
        w_hit: u32,
        w_miss: u32,
    },
    /// `Jump(d)` (1 lệnh — khép kín vòng lặp `while` ngay trong vòng trong `exec_fast_loop`).
    Jump {
        target: u32,
        w: u32,
    },
    /// `Bin(Add); Return` (2 lệnh — khép kín trả về `a + b` trong vòng trong `exec_fast_loop`).
    BinAddRet {
        w: u32,
    },
    /// Bỏ qua prologue `LoadCaptured(c); Assign(s)` tại `pc == 0` khi không có ô `s` nào được
    /// đọc/ghi trong thân hàm (giữ nguyên `steps`, `budget` và kiểm `captured.len() >= min_cap`).
    SkipDeadCapturePrologue {
        len: u16,
        min_cap: u16,
        w: u32,
    },
    /// `LoadLocal(list); LoadLocal(val); CallMethod("push", 1); Assign(list)` (+ tùy chọn
    /// `LoadLocal(list); Pop` khi `len == 6`) — đột biến tại chỗ O(1) qua `Rc::make_mut`.
    ListPushLocal {
        list: u16,
        val: u16,
        len: u8,
        w: u32,
    },
    /// `LoadLocal(list); ConstBool(val); CallMethod("push", 1); Assign(list)` (+ tùy chọn
    /// `LoadLocal(list); Pop` khi `len == 6`) — đột biến tại chỗ O(1) qua `Rc::make_mut`.
    ListPushConstBool {
        list: u16,
        val: bool,
        len: u8,
        w: u32,
    },
    /// `LoadLocal(a); LoadLocal(b); Bin(Mul); Return` (4 lệnh — vd `x => x * x`).
    MulLocalLocalRet {
        a: u16,
        b: u16,
        w: u32,
    },
    /// `LoadLocal(a); ConstInt(mod_c); Bin(Rem); ConstInt(eq_c); Bin(Eq); Return` (6 lệnh — vd `x => x % 3 == 0`).
    RemLocalConstEqConstRet {
        a: u16,
        mod_c: i64,
        eq_c: i64,
        w: u32,
    },
    /// `LoadLocal(a); Field(field_const); Return` (3 lệnh — vd `r => r.key` trên `Record`).
    FieldLocalRet {
        a: u16,
        field_const: u32,
        w: u32,
    },
    /// **ST-575 F10 (VD-650)** — 2 lệnh `IterNext; StoreLocal(s)` trên range không âm
    /// (opt-bench); 4 lệnh `LoadLocal; Const; Rem; StoreLocal` ngay sau do
    /// `RemLocalConstAssign` sẵn có gộp tiếp. Hết range ⇒ bail để đường chuẩn pop + nhảy.
    IterNextStoreLocal {
        s_dst: u16,
        w: u32,
    },
    /// `LoadLocal(src); CallBuiltin(std.str.trim|char_count, 1); StoreLocal|Assign(dst)`
    /// (3 lệnh) — **ST-863a**: gọi thẳng trên mượn local, 0 clone `String`/0 thoát vòng fast.
    /// Sai kiểu/ngoài biên/ngân sách ⇒ `false` trước mọi ghi để đường chuẩn giữ trap/span.
    StrUnaryLocalAssign {
        src: u16,
        dst: u16,
        char_count: bool,
        w: u32,
    },
    /// `LoadLocal(src); Const(from_ci); Const(to_ci); CallBuiltin(std.str.replace, 3);
    /// StoreLocal|Assign(dst)` (5 lệnh) — **ST-863b**: thay chuỗi thẳng trên mượn local.
    /// Hằng `from`/`to` phải là `Str` đã giải mã; sai kiểu/slot/ngân sách ⇒ bail trước ghi.
    StrReplaceLocalConstAssign {
        src: u16,
        dst: u16,
        from_ci: u32,
        to_ci: u32,
        w: u32,
    },
    /// 8 lệnh `LoadLocal(src); Const(sep1); CallBuiltin(std.str.split,2); StoreLocal(parts);
    /// LoadLocal(parts); Const(sep2); CallBuiltin(std.str.join,2); StoreLocal|Assign(dst)`
    /// — **ST-863c**: `join(split(s, sep1), sep2) ≡ s.replace(sep1, sep2)` khi `sep1` không rỗng
    /// (sep1 rỗng ⇒ bail về 8 lệnh gốc vì split theo scalar khác replace). `parts` chết sau mẫu.
    StrSplitJoinLocalConstAssign {
        src: u16,
        dst: u16,
        sep1_ci: u32,
        sep2_ci: u32,
        w: u32,
    },
}
