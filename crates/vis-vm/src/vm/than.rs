// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — khởi chạy/cấu hình Vm tách cơ cấu từ `vm.rs` (không đụng vòng dispatch nóng).
use super::*;

impl<'a> Vm<'a> {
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
                    suggestion: None,
                    msg_id: None,
                    args: Vec::new(),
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
}
