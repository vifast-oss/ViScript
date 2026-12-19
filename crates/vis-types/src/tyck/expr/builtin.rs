// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-318c** — kiểm **`std.*`** và **tên dựng sẵn** (`kiem_std`/`kiem_builtin`, nguyên văn từ
//! `tyck/expr.rs`; 0 đổi hành vi/chẩn đoán).

use vis_hir::hir::HExpr;
use vis_hir::ty::Type;

use super::super::{thay_gen, Checker, ARG_COUNT, MISMATCH};
use super::phu::la_cap;

mod goi_y;

impl<'a> Checker<'a> {
    /// Chữ ký `std.*` (ST-26): `None` nếu `name` không phải `std.*`.
    ///
    /// **ST-58 (VD-94/VD-99)**: **hợp nhất** đối số thật với **biến kiểu** của chữ ký (trái→phải),
    /// rồi **thay** biến vào kiểu trả. `Ty::FnKhoa` là **ngoại lệ có ghi** duy nhất: lambda chưa chú
    /// thích là `{error}` và `Type` không có union `int|str` ⇒ tầng chạy kiểm (ST-56). Biến **không
    /// gán** ⇒ `{error}` (giữ `json.decode`, VD-66). Không mã mới: `VS0401` (số đối số) / `VS0412`.
    pub(super) fn kiem_std(
        &mut self,
        name: &str,
        args: &[HExpr],
        named: &[(String, HExpr)],
        span: vis_syntax::Span,
    ) -> Option<Type> {
        let ngan = name.strip_prefix("std/")?;
        let sig = vis_hir::stdlib::sig_of(ngan)?;
        // **ST-60b**: `std.*` **chỉ** có đối số **vị trí** — `--desc` (hay bất kỳ `--tên` nào) trước
        // đây bị **bỏ im lặng** (kết quả vẫn tăng dù xin giảm) ⇒ nay **từ chối** `VS0401`, nêu tên.
        if let Some((ten, a)) = named.first() {
            let sp = a.span();
            self.diag_mau(
                ARG_COUNT,
                "t0216",
                sp,
                &[(ngan).to_string(), (ten).to_string()],
            );
        }
        // **ST-682 (VD-732)**: `sum_by`/`group_by` cho lambda biết kiểu **phần tử** của list
        // (contextual typing) để khoá sai bị chối ngay tại `check`, không đợi trap.
        let mut tys: Vec<Type> = Vec::with_capacity(args.len());
        for (i, a) in args.iter().enumerate() {
            let mut ctx = false;
            // **ST-690 (VD-742)**: lambda của `FnBool`/`FnKhoa`/`FnStr` nhận kiểu phần tử
            // **list** (đối số 1) để kiểm kiểu trả ngay tại `check`.
            if i > 0
                && matches!(
                    sig.params.get(i),
                    Some(
                        vis_hir::stdlib::Ty::FnBool
                            | vis_hir::stdlib::Ty::FnKhoa
                            | vis_hir::stdlib::Ty::FnStr
                    )
                )
            {
                if let Some(Type::List(elem)) = tys.first() {
                    if !elem.is_error_or_unknown() {
                        self.muc_tieu_lambda.push((**elem).clone());
                        ctx = true;
                    }
                }
            }
            tys.push(self.kiem_expr(a));
            if ctx {
                self.muc_tieu_lambda.pop();
            }
        }
        if tys.len() != sig.so_doi() {
            self.diag_mau(
                ARG_COUNT,
                "t0199",
                span,
                &[
                    (ngan).to_string(),
                    (sig.so_doi()).to_string(),
                    (tys.len()).to_string(),
                ],
            );
        }
        let gens: Vec<String> = (0..3)
            .map(|i| vis_hir::stdlib::ten_bien(i as u8).to_string())
            .collect();
        let mut bang: Vec<(String, Type)> = Vec::new();
        // **Sóng 157 (VD-555)** — hàm lambda: kiểm tham số/kiểu trả **sau** khi `bang` đã có
        // `T`/`K`/`V` từ các đối số trước; lambda chưa chú thích vẫn là `{error}` (tầng chạy kiểm).
        let mut ham: Vec<(usize, Type)> = Vec::new();
        for (i, (that, mong)) in tys.iter().zip(sig.params.iter()).enumerate() {
            // Ngoại lệ **có ghi**: khoá `sort_by` (lambda chưa chú thích) — tầng chạy kiểm (ST-56).
            if matches!(mong, vis_hir::stdlib::Ty::FnResult) {
                if let Type::Fn(params, ret) = that {
                    if !params.is_empty() {
                        self.diag_mau(
                            ARG_COUNT,
                            "t0217",
                            args[i].span(),
                            std::slice::from_ref(&(ngan).to_string()),
                        );
                    }
                    match &**ret {
                        Type::Result(ok, _) if !ok.is_error_or_unknown() => {
                            self.hop_nhat(
                                &vis_hir::stdlib::Ty::Var(0).sang_type(),
                                ok,
                                &gens,
                                &mut bang,
                                &format!("std/{ngan} (callback trả Ok)"),
                                args[i].span(),
                            );
                        }
                        Type::Result(_, _) | Type::Error => {}
                        _ => {
                            self.diag_mau(
                                MISMATCH,
                                "t0218",
                                args[i].span(),
                                std::slice::from_ref(&(ngan).to_string()),
                            );
                        }
                    }
                }
                continue;
            }
            if matches!(
                mong,
                vis_hir::stdlib::Ty::FnKhoa
                    | vis_hir::stdlib::Ty::FnStr
                    | vis_hir::stdlib::Ty::FnBool
                    | vis_hir::stdlib::Ty::Fn2
                    | vis_hir::stdlib::Ty::Fn2Bool
            ) {
                // **ST-682 (VD-732)**: `sum_by` chỉ `int`, `group_by` chỉ `str` — chối sớm
                // thay vì `check` xanh rồi trap `VS0501` ở tầng chạy.
                if matches!(
                    mong,
                    vis_hir::stdlib::Ty::FnKhoa
                        | vis_hir::stdlib::Ty::FnStr
                        | vis_hir::stdlib::Ty::FnBool
                ) {
                    kiem_lambda_ret(self, ngan, mong, that, args[i].span());
                }
                ham.push((i, that.clone()));
                continue;
            }
            // **ST-1297 (VD-952)**: `PathLike = str | path` — hệ kiểu tĩnh không có union nên
            // kiểm riêng: chỉ nhận `str`, `path` hoặc `{error}`; `int`/`bool`/… ⇒ `VS0412`.
            // Path vẫn bị chối ở tham số chuỗi thường (`Ty::Str` đi đường `hop_nhat` bên dưới).
            if matches!(mong, vis_hir::stdlib::Ty::PathLike) {
                if matches!(that, Type::Str | Type::Path | Type::Error) {
                    continue;
                }
                let mau_s = mong.ten().to_string();
                let that_s = self.show(that);
                let msg = format!(
                    "`std/{ngan} (đối số {})`: cần `{mau_s}`, được `{that_s}`",
                    i + 1
                );
                self.diag_msg(
                    MISMATCH,
                    msg,
                    span,
                    vis_diag::MsgId::TypeMismatch,
                    vec![String::new(), mau_s, that_s],
                );
                continue;
            }
            // **ST-1304 (VD-952)**: `list[str | path]` cho `path.join_all` — chỉ nhận
            // `list[T]` với T là `str`/`path`/`{error}`; `list[int]`/không phải list ⇒ VS0412.
            if matches!(mong, vis_hir::stdlib::Ty::ListPathLike) {
                let ok = match that {
                    Type::Error => true,
                    Type::List(elem) => matches!(&**elem, Type::Str | Type::Path | Type::Error),
                    _ => false,
                };
                if ok {
                    continue;
                }
                let mau_s = mong.ten().to_string();
                let that_s = self.show(that);
                let msg = format!(
                    "`std/{ngan} (đối số {})`: cần `{mau_s}`, được `{that_s}`",
                    i + 1
                );
                self.diag_msg(
                    MISMATCH,
                    msg,
                    span,
                    vis_diag::MsgId::TypeMismatch,
                    vec![String::new(), mau_s, that_s],
                );
                continue;
            }
            // **ST-685 (VD-737)**: gợi ý cụ thể cho hai "chối oan" hay gặp thay vì câu
            // "cần float, được int" chung: `list[int]` cho hàm thống kê và `int` cho `math.*`.
            if self.goi_y_kieu(ngan, mong, that, span) {
                continue;
            }
            self.hop_nhat(
                &mong.sang_type(),
                that,
                &gens,
                &mut bang,
                &format!("std/{ngan} (đối số {})", i + 1),
                span,
            );
        }
        // **Sóng 157 (VD-555)** — ràng buộc tham số/kiểu trả lambda theo `Ty::Fn2`/`Fn2Bool`.
        // Chỉ kiểm phần **đã chú thích**; `{error}` (lambda chưa chú thích) do tầng chạy kiểm.
        for (i, that) in ham {
            let (mong_ts, mong_ret): (Vec<vis_hir::stdlib::Ty>, vis_hir::stdlib::Ty) =
                match sig.params[i] {
                    vis_hir::stdlib::Ty::Fn2 => (
                        vec![vis_hir::stdlib::Ty::Var(1), vis_hir::stdlib::Ty::Var(0)],
                        vis_hir::stdlib::Ty::Var(1),
                    ),
                    vis_hir::stdlib::Ty::Fn2Bool => (
                        vec![vis_hir::stdlib::Ty::Var(0), vis_hir::stdlib::Ty::Var(1)],
                        vis_hir::stdlib::Ty::Bool,
                    ),
                    _ => continue,
                };
            let Type::Fn(params, ret) = &that else {
                continue;
            };
            if params.len() != mong_ts.len() {
                self.diag_mau(
                    ARG_COUNT,
                    "t0219",
                    args[i].span(),
                    &[
                        (ngan).to_string(),
                        (mong_ts.len()).to_string(),
                        (params.len()).to_string(),
                    ],
                );
                continue;
            }
            for (j, (mong, that_p)) in mong_ts.iter().zip(params.iter()).enumerate() {
                if that_p.is_error() {
                    continue;
                }
                self.hop_nhat(
                    &mong.sang_type(),
                    that_p,
                    &gens,
                    &mut bang,
                    &format!("`std/{ngan}` (lambda tham số {})", j + 1),
                    args[i].span(),
                );
            }
            if !ret.is_error() {
                self.hop_nhat(
                    &mong_ret.sang_type(),
                    ret,
                    &gens,
                    &mut bang,
                    &format!("`std/{ngan}` (lambda kiểu trả)"),
                    args[i].span(),
                );
            }
        }
        Some(thay_gen(&sig.ret.sang_type(), &bang))
    }

    /// Chữ ký 8 tên dựng sẵn (VD-44 #3): đối số đúng số lượng + đúng kiểu.
    pub(super) fn kiem_builtin(
        &mut self,
        name: &str,
        args: &[HExpr],
        span: vis_syntax::Span,
    ) -> Option<Type> {
        // **ST-293 (VD-274/VD-280)**: `select_recv*`/`select_send*` — kiểu kênh + phần tử
        // suy từ `list[Chan[T]]`; logic ở `expr/kenh.rs` (R1), không đổi parser/EBNF.
        if matches!(
            name,
            "select_recv" | "select_recv_timeout" | "select_send" | "select_send_timeout"
        ) {
            return Some(self.kiem_select(name, args, span));
        }
        // **ST-844 (ADR-022/VD-875)** — structured concurrency phase A. Không thêm `std.*`;
        // kết quả suy từ `Task[T]`/`list[Task[T]]`.
        if matches!(
            name,
            "task_cancel" | "task_await_timeout" | "task_all" | "task_race"
        ) {
            let can = match name {
                "task_cancel" => 1,
                "task_await_timeout" => 2,
                _ => 1,
            };
            if args.len() != can {
                self.diag_mau(
                    ARG_COUNT,
                    "t0199",
                    span,
                    &[
                        (name).to_string(),
                        (can).to_string(),
                        (args.len()).to_string(),
                    ],
                );
                return Some(Type::Error);
            }
            let t0 = self.kiem_expr(&args[0]);
            let trong = |t: &Type| -> Option<Type> {
                match t {
                    Type::TypeRef { name, args }
                        if (name == "Task" || name == "task") && args.len() == 1 =>
                    {
                        Some(args[0].clone())
                    }
                    _ => None,
                }
            };
            if name == "task_all" || name == "task_race" {
                let Type::List(el) = &t0 else {
                    self.diag_mau(
                        MISMATCH,
                        "t0220",
                        span,
                        std::slice::from_ref(&(name).to_string()),
                    );
                    return Some(Type::Error);
                };
                let Some(inner) = trong(el) else {
                    self.diag_mau(
                        MISMATCH,
                        "t0220",
                        span,
                        std::slice::from_ref(&(name).to_string()),
                    );
                    return Some(Type::Error);
                };
                return Some(if name == "task_all" {
                    Type::List(Box::new(inner))
                } else {
                    inner
                });
            }
            let Some(inner) = trong(&t0) else {
                self.diag_mau(
                    MISMATCH,
                    "t0221",
                    span,
                    std::slice::from_ref(&(name).to_string()),
                );
                return Some(Type::Error);
            };
            if name == "task_await_timeout" {
                let t1 = self.kiem_expr(&args[1]);
                if !matches!(t1, Type::Int | Type::Error) {
                    self.diag_mau(MISMATCH, "t0222", span, &[]);
                }
                return Some(Type::Opt(Box::new(inner)));
            }
            return Some(Type::Bool);
        }
        // ST-42: `ls` ⇒ `list[FileEntry]` (tra bản ghi **theo tên** trong bảng kiểu); `open` ⇒ `str`.
        if name == "ls" || name == "open" {
            let mut tys: Vec<Type> = Vec::new();
            for a in args {
                tys.push(self.kiem_expr(a));
            }
            if name == "open" {
                if tys.len() != 1 {
                    self.diag_mau(
                        ARG_COUNT,
                        "t0223",
                        span,
                        std::slice::from_ref(&(tys.len()).to_string()),
                    );
                }
                return Some(Type::Str);
            }
            if tys.len() > 3 {
                self.diag_mau(
                    ARG_COUNT,
                    "t0224",
                    span,
                    std::slice::from_ref(&(tys.len()).to_string()),
                );
            }
            let el = match self.types.rec_by_name("FileEntry") {
                Some(id) => Type::Record(id),
                None => Type::Error,
            };
            return Some(Type::List(Box::new(el)));
        }
        // ST-40b: `get`/`select` — kiểu ra = `list[<kiểu thân lambda>]` (một lần kiểm thân).
        if name == "get" || name == "select" {
            let xs_ty = args
                .first()
                .map(|a| self.kiem_expr(a))
                .unwrap_or(Type::Error);
            let mut body_ty = Type::Error;
            if let Some(f) = args.get(1) {
                body_ty = match f {
                    HExpr::Lambda { body, .. } => match body {
                        vis_hir::hir::HBody::Expr(e) => self.kiem_expr(e),
                        vis_hir::hir::HBody::Stmts(_) => Type::Unit,
                    },
                    other => self.kiem_expr(other),
                };
            }
            if args.len() != 2 {
                self.diag_mau(
                    ARG_COUNT,
                    "t0225",
                    span,
                    &[(name).to_string(), (args.len()).to_string()],
                );
            }
            let _ = xs_ty;
            return Some(Type::List(Box::new(body_ty)));
        }
        // ST-39: `sort_by` (chế độ shell) — kiểm **khoá** **một lần** trên thân lambda (không kiểm lại
        // qua `tys`), từ chối khoá không so được (`bool`, `map`, `record`, `list`) ⇒ `VS0412`.
        // Runtime có chốt thứ hai (`VS0501`). **Chỉ** khi có ≥ 2 đối số: pipeline `.vis` cũ dùng
        // `sort_by` như **chương trình ngoài** 1 đối số phải giữ nguyên hành vi (không báo arity).
        if name == "sort_by" && args.len() >= 2 {
            let xs_ty = args
                .first()
                .map(|a| self.kiem_expr(a))
                .unwrap_or(Type::Error);
            if let Some(f) = args.get(1) {
                let kt = match f {
                    HExpr::Lambda { body, .. } => match body {
                        vis_hir::hir::HBody::Expr(e) => self.kiem_expr(e),
                        vis_hir::hir::HBody::Stmts(_) => Type::Unit,
                    },
                    other => self.kiem_expr(other),
                };
                let khong_so = matches!(&kt, Type::Bool | Type::Unit)
                    || matches!(&kt, Type::Map(..) | Type::Record(..) | Type::List(..));
                if khong_so {
                    self.diag_mau(
                        MISMATCH,
                        "t0122",
                        span,
                        std::slice::from_ref(&(self.show(&kt)).to_string()),
                    );
                }
            }
            if let Some(d) = args.get(2) {
                let dt = self.kiem_expr(d);
                if !matches!(dt, Type::Bool | Type::Error) {
                    self.diag_mau(
                        MISMATCH,
                        "t0226",
                        span,
                        std::slice::from_ref(&(self.show(&dt)).to_string()),
                    );
                }
            }
            if args.len() > 3 {
                self.diag_mau(
                    ARG_COUNT,
                    "t0227",
                    span,
                    std::slice::from_ref(&(args.len()).to_string()),
                );
            }
            return Some(match xs_ty {
                Type::List(e) => Type::List(e),
                other => Type::List(Box::new(other)),
            });
        }
        // ST-50: `where` — kiểm **thân vị từ** ra `bool` **kể cả** lambda trong ngoặc
        // (`where ( x => 1 )` ⇒ `VS0412`); `{error}` ⇒ kiểm động (không đỏ oan).
        if name == "where" && args.len() >= 2 {
            let xs_ty = args
                .first()
                .map(|a| self.kiem_expr(a))
                .unwrap_or(Type::Error);
            let el = match xs_ty {
                Type::List(e) => *e,
                Type::Error => Type::Error,
                _ => Type::Error,
            };
            let kt = match &args[1] {
                HExpr::Lambda { body, params, .. } => {
                    for p in params {
                        let t = self.resolve_ann(&p.ty, p.span);
                        let co = super::super::ty_chua_gen(&t, &self.generic_scope);
                        self.set_ty(p.sym, t);
                        self.set_gen(p.sym, co);
                    }
                    match body {
                        vis_hir::hir::HBody::Expr(e) => self.kiem_expr(e),
                        vis_hir::hir::HBody::Stmts(_) => Type::Unit,
                    }
                }
                f => self.kiem_expr(f),
            };
            if !matches!(kt, Type::Bool | Type::Error | Type::Unknown | Type::Fn(..)) {
                self.diag_mau(
                    MISMATCH,
                    "t0228",
                    args[1].span(),
                    std::slice::from_ref(&(self.show(&kt)).to_string()),
                );
            }
            if args.len() != 2 {
                self.diag_mau(
                    ARG_COUNT,
                    "t0229",
                    span,
                    std::slice::from_ref(&(args.len()).to_string()),
                );
            }
            return Some(Type::List(Box::new(el)));
        }
        let tys: Vec<Type> = args.iter().map(|a| self.kiem_expr(a)).collect();
        let arity = |n: usize| args.len() == n;
        let sai_so = format!("`{name}` cần {} đối số, được {}", 0, args.len());
        let _ = sai_so;
        let t0 = || tys.first().cloned().unwrap_or(Type::Error);
        match name {
            "stream" => {
                if !arity(1) {
                    self.diag_mau(
                        ARG_COUNT,
                        "t0230",
                        span,
                        std::slice::from_ref(&(args.len()).to_string()),
                    );
                }
                let t = t0();
                Some(match t {
                    Type::List(e) | Type::Set(e) => Type::Stream(e),
                    Type::TypeRef { name: rn, args: ra } if rn == "range" => {
                        let inner = ra.first().cloned().unwrap_or(Type::Int);
                        Type::Stream(Box::new(inner))
                    }
                    Type::Error => Type::Error,
                    other => {
                        self.diag_mau(
                            MISMATCH,
                            "t0231",
                            span,
                            std::slice::from_ref(&(self.show(&other)).to_string()),
                        );
                        Type::Error
                    }
                })
            }
            "print" => {
                // **ST-72 (VD-106 (1))**: `cap` chỉ dùng làm tham số — không in được.
                // **R6d (VD-178)**: `print(a, b, …)` hợp lệ (cách nhau 1 dấu cách); `print()` ⇒ `\n`.
                for t in &tys {
                    if la_cap(t) {
                        self.diag_mau(
                            MISMATCH,
                            "t0232",
                            span,
                            std::slice::from_ref(&(self.show(t)).to_string()),
                        );
                    }
                }
                Some(Type::Unit)
            }
            "str" => {
                if !arity(1) {
                    self.diag_mau(
                        ARG_COUNT,
                        "t0233",
                        span,
                        std::slice::from_ref(&(args.len()).to_string()),
                    );
                }
                Some(Type::Str)
            }
            // **ST-1292 (VD-950, 0.12-1)**: chuyển đổi tường minh `path(str) -> path` theo
            // thiết kế §3.5 — chỉ nhận `str`; sai kiểu `VS0412`, sai arity `VS0401`.
            // `p"..."` vẫn là literal `path`; `path(...)` dùng khi chuỗi đến từ biểu thức.
            "path" => {
                if !arity(1) {
                    self.diag_mau(
                        ARG_COUNT,
                        "t0234",
                        span,
                        &[(name).to_string(), (args.len()).to_string()],
                    );
                } else if let Some(t) = tys.first() {
                    if !matches!(t, Type::Str | Type::Error) {
                        let shown = self.show(t);
                        self.diag_msg(
                            MISMATCH,
                            format!("`path` chỉ nhận `str`, được `{shown}`"),
                            span,
                            vis_diag::MsgId::TypeMismatch,
                            vec![String::new(), "str".to_string(), shown],
                        );
                    }
                }
                Some(Type::Path)
            }
            // **ST-380a** — ép kiểu lõi `int(x)`/`float(x)`: nhận `int`/`float`/`bool`.
            // `str` bị **từ chối tĩnh** (`VS0412`) — đã có `str.parse_int`/`str.parse_float`
            // trả `int?`/`float?` (VD-270) nên không cần trap ngầm ở runtime.
            "int" | "float" => {
                if !arity(1) {
                    self.diag_mau(
                        ARG_COUNT,
                        "t0234",
                        span,
                        &[(name).to_string(), (args.len()).to_string()],
                    );
                } else if let Some(t) = tys.first() {
                    if !matches!(t, Type::Int | Type::Float | Type::Bool | Type::Error) {
                        let t = t.clone();
                        let goi_y = if matches!(t, Type::Str) {
                            format!(" — dùng `str.parse_{name}()`")
                        } else {
                            String::new()
                        };
                        self.diag_mau(
                            MISMATCH,
                            "t0235",
                            span,
                            &[
                                (name).to_string(),
                                (self.show(&t)).to_string(),
                                (goi_y).to_string(),
                            ],
                        );
                    }
                }
                Some(if name == "int" {
                    Type::Int
                } else {
                    Type::Float
                })
            }
            "assert" => {
                // **ST-623 (VD-689)**: `assert` là lệnh gọi-được gọi qua đường builtin, nên
                // trước đây `assert 1`/`assert true, 1` **check xanh** rồi trap `VS0501` lúc chạy.
                // Nhận 1 hoặc 2 đối số: điều kiện `bool`, thông điệp tuỳ chọn `str` (R20a).
                if !matches!(args.len(), 1 | 2) {
                    self.diag_mau(
                        ARG_COUNT,
                        "t0236",
                        span,
                        std::slice::from_ref(&(args.len()).to_string()),
                    );
                } else {
                    if !matches!(t0(), Type::Bool | Type::Error) {
                        self.diag_mau(MISMATCH, "t0237", span, &[(self.show(&t0())).to_string()]);
                    }
                    if let Some(t1) = tys.get(1) {
                        if !matches!(t1, Type::Str | Type::Error) {
                            self.diag_mau(
                                MISMATCH,
                                "t0238",
                                args[1].span(),
                                std::slice::from_ref(&(self.show(t1)).to_string()),
                            );
                        }
                    }
                }
                Some(Type::Unit)
            }
            // **ST-878 (VD-904)** — assert_eq/ne/err trả unit; kiểm thông điệp tuỳ chọn `str`.
            "assert_eq" | "assert_ne" => {
                if !(2..=3).contains(&args.len()) {
                    self.diag_mau(
                        ARG_COUNT,
                        "t0239",
                        span,
                        &[(name).to_string(), (args.len()).to_string()],
                    );
                } else {
                    for t in tys.iter().take(2) {
                        let _ = t;
                    }
                    if let Some(t2) = tys.get(2) {
                        if !matches!(t2, Type::Str | Type::Error) {
                            self.diag_mau(
                                MISMATCH,
                                "t0240",
                                args[2].span(),
                                &[(name).to_string(), (self.show(t2)).to_string()],
                            );
                        }
                    }
                }
                Some(Type::Unit)
            }
            "assert_err" => {
                if !(1..=2).contains(&args.len()) {
                    self.diag_mau(
                        ARG_COUNT,
                        "t0241",
                        span,
                        std::slice::from_ref(&(args.len()).to_string()),
                    );
                } else if let Some(t1) = tys.get(1) {
                    if !matches!(t1, Type::Str | Type::Error) {
                        self.diag_mau(
                            MISMATCH,
                            "t0242",
                            args[1].span(),
                            std::slice::from_ref(&(self.show(t1)).to_string()),
                        );
                    }
                }
                Some(Type::Unit)
            }
            // ST-18: 3 lệnh builtin chế độ lệnh — chữ ký như `sig_builtin()` ở `lower/cmd.rs`.
            "echo" => {
                if tys.len() > 4 {
                    self.diag_mau(
                        ARG_COUNT,
                        "t0243",
                        span,
                        std::slice::from_ref(&(tys.len()).to_string()),
                    );
                }
                Some(Type::Str)
            }
            "lines" => {
                if !arity(1) {
                    self.diag_mau(ARG_COUNT, "t0244", span, &[]);
                }
                Some(Type::List(Box::new(Type::Str)))
            }
            "take" => {
                if !arity(2) {
                    self.diag_mau(ARG_COUNT, "t0245", span, &[]);
                } else {
                    if let Some(t) = tys.first() {
                        if !matches!(t, Type::List(_) | Type::Error) {
                            self.diag_mau(MISMATCH, "t0246", span, &[]);
                        }
                    }
                    if let Some(t) = tys.get(1) {
                        if !matches!(t, Type::Int | Type::Error) {
                            self.diag_mau(MISMATCH, "t0247", span, &[]);
                        }
                    }
                }
                Some(Type::List(Box::new(Type::Str)))
            }
            "len" => {
                if !arity(1) {
                    self.diag_mau(
                        ARG_COUNT,
                        "t0248",
                        span,
                        std::slice::from_ref(&(args.len()).to_string()),
                    );
                } else if let Some(t) = tys.first() {
                    let ok = matches!(
                        t,
                        Type::Str
                            | Type::List(_)
                            | Type::Set(_)
                            | Type::Map(..)
                            | Type::Bytes
                            | Type::Error
                    );
                    if !ok {
                        let t = t.clone();
                        self.diag_mau(
                            MISMATCH,
                            "t0249",
                            span,
                            std::slice::from_ref(&(self.show(&t)).to_string()),
                        );
                    }
                }
                Some(Type::Int)
            }
            "Some" => {
                if !arity(1) {
                    self.diag_msg(
                        ARG_COUNT,
                        "`Some` cần 1 đối số",
                        span,
                        vis_diag::MsgId::Arity,
                        vec!["Some".to_string(), "1".to_string(), args.len().to_string()],
                    );
                }
                Some(Type::Opt(Box::new(t0())))
            }
            "None" => {
                if !args.is_empty() {
                    self.diag_mau(ARG_COUNT, "t0250", span, &[]);
                }
                Some(Type::Opt(Box::new(Type::Unknown)))
            }
            "Ok" => {
                if !arity(1) {
                    self.diag_mau(ARG_COUNT, "t0251", span, &[]);
                }
                Some(Type::Result(Box::new(t0()), Box::new(Type::Unknown)))
            }
            "Err" => {
                if !arity(1) {
                    self.diag_mau(ARG_COUNT, "t0252", span, &[]);
                }
                Some(Type::Result(Box::new(Type::Unknown), Box::new(t0())))
            }
            "ref" => {
                if !arity(1) {
                    self.diag_mau(ARG_COUNT, "t0253", span, &[]);
                }
                Some(Type::TypeRef {
                    name: "ref".into(),
                    args: vec![t0()],
                })
            }
            // **ST-1369**: `weak(x)` — hạ cấp `ref[T]` thành `weak[T]`.
            "weak" => Some(self.kiem_weak_builtin(args, &tys, span)),
            _ => None,
        }
    }
}

/// **ST-682 (VD-732)** — khoá **riêng** của `list.sum_by` (`int`) và `list.group_by` (`str`):
/// `FnKhoa`/`FnStr` vốn là ngoại lệ "tầng chạy kiểm", nên trước đây `check` xanh rồi trap
/// `VS0501`. Chỉ chối khi kiểu trả **đã biết** và sai; `{error}`/`{unknown}` giữ nguyên.
pub(super) fn kiem_lambda_ret(
    c: &mut Checker,
    full: &str,
    mong: &vis_hir::stdlib::Ty,
    that: &Type,
    span: vis_syntax::Span,
) {
    let Type::Fn(_, ret) = that else {
        return;
    };
    if ret.is_error_or_unknown() || c.la_than(ret) {
        return;
    }
    let (dung, msg) = match mong {
        vis_hir::stdlib::Ty::FnBool => {
            (matches!(**ret, Type::Bool), "hàm điều kiện phải trả `bool`")
        }
        vis_hir::stdlib::Ty::FnStr => (matches!(**ret, Type::Str), "khoá phải `str`"),
        vis_hir::stdlib::Ty::FnKhoa => match full {
            "list.sum_by" => (matches!(**ret, Type::Int), "khoá phải `int`"),
            "list.sort_by" | "list.sort_by_desc" | "list.min_by" | "list.max_by" => (
                matches!(
                    **ret,
                    Type::Int
                        | Type::Float
                        | Type::Str
                        | Type::Size
                        | Type::Duration
                        | Type::Percent
                        | Type::Char
                        | Type::Bytes
                        | Type::Path
                        | Type::Instant
                        | Type::DateTime
                        | Type::TimeZone
                        | Type::ZonedDateTime
                        | Type::PlainDate
                        | Type::PlainTime
                        | Type::PlainDateTime
                ),
                "khoá phải so sánh được (`int`/`float`/`str`/…)",
            ),
            _ => return,
        },
        _ => return,
    };
    if dung {
        return;
    }
    let goi_y = match mong {
        vis_hir::stdlib::Ty::FnBool => " — gợi ý: `x => x > 0`",
        vis_hir::stdlib::Ty::FnStr => " — đổi khoá bằng `str(x)`",
        vis_hir::stdlib::Ty::FnKhoa if full == "list.sum_by" && matches!(**ret, Type::Float) => {
            " — khoá `float` dùng `list.sum_float(xs.map(f))`"
        }
        _ => "",
    };
    c.diag_mau(
        MISMATCH,
        "t0254",
        span,
        &[
            (full).to_string(),
            (msg).to_string(),
            (c.show(ret)).to_string(),
            (goi_y).to_string(),
        ],
    );
}
