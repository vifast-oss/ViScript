// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — arm `expr` Var/Bin tách cơ cấu từ `codegen/expr.rs`.
use super::*;

impl<'g> Emit<'g> {
    pub(super) fn expr_var(
        &mut self,
        sym: &Option<u32>,
        name: &str,
        span: &Span,
    ) -> Result<(), CodegenError> {
        // **VD-208 (2)**: builtin là **giá trị dựng sẵn** (dùng được như hàm ở cả hai đường).
        if let Some(id) = sym {
            if self.gia_tri_builtin_var(*id, *span)? {
                return Ok(());
            }
        }
        // **R2a (VD-178)**: `None` là **biến thể** của `Option`, không phải biến/hàm.
        if name == "None" && !self.g.fmap.contains_key(&sym.unwrap_or(u32::MAX)) {
            self.f.push(Instr::MakeNone, *span, 1);
            return Ok(());
        }
        // **ST-238 (VD-242, ca 4)**: `const` cấp tệp — inline giá trị như interp nạp lúc load.
        if let Some(id) = sym {
            if let Some((v, ty)) = self.g.hconsts.get(id).cloned() {
                // **ST-314a**: `const A = B + 1` / `const B = A + 1` từng đệ quy vô hạn
                // (VM stack overflow). Theo dõi đường inline; gặp lại ⇒ lỗi codegen.
                if !self.g.hconsts_dang.insert(*id) {
                    return Err(CodegenError::ConstCycle(*span));
                }
                let kq = self.expr(&v);
                self.g.hconsts_dang.remove(id);
                kq?;
                // **ST-812**: lift `Option` **đúng lớp khai báo** (luật nâng 1 lớp chia
                // sẻ với `let`/tyck). `lift_opt` luỹ đẳng theo độ sâu đích nên hằng
                // lồng nhau không bị bọc chồng.
                return self.lift_to_annot(Some(&ty), *span);
            }
        }
        match sym {
            Some(id) if self.g.fmap.contains_key(id) => {
                // Tên hàm dùng như **giá trị** ⇒ closure 0 biến bắt.
                let fi = self.g.fmap[id];
                self.f.push(Instr::MakeClosure(fi, 0), *span, 1);
            }
            Some(id) => {
                // **ST-319a (#206)**: closure đã chụp global thành **ô cục bộ riêng**
                // ⇒ ưu tiên ô cục bộ (đọc theo by-value tại điểm tạo closure); ngoài
                // closure, biến cấp tệp vẫn dùng ô chung như VD-242.
                if let Some(s) = self.captured.get(id).copied() {
                    self.f.push(Instr::LoadCaptured(s), *span, 1);
                } else if let Some(s) = self.f.locals.get(id).copied() {
                    self.f.push(Instr::LoadLocal(s), *span, 1);
                } else if let Some(s) = self.g.globals.get(id).copied() {
                    self.f.push(Instr::LoadLocal(s), *span, 1);
                } else {
                    let slot = self.f.slot(*id, *span)?;
                    self.f.push(Instr::LoadLocal(slot), *span, 1);
                }
            }
            None => {
                // **ST-888**: thành viên `std.*` dùng như giá trị ⇒ dựng `Value::Builtin`
                // qua `$value:` (payload ngắn), không gọi 0 đối số.
                if let Some(f) = name.strip_prefix("std/").and_then(vis_hir::stdlib::sig_of) {
                    let n = self.g.cst_str(&format!("$value:{}", f.name));
                    self.f.push(Instr::CallBuiltin(n, 0), *span, 1);
                } else {
                    // Tên dựng sẵn / hàm chưa rõ: gọi theo tên 0 đối số (VM phân giải).
                    let n = self.g.cst_str(name);
                    self.f.push(Instr::CallBuiltin(n, 0), *span, 1);
                }
            }
        }
        Ok(())
    }

    pub(super) fn expr_bin(
        &mut self,
        op: &vis_hir::BinOp,
        lhs: &HExpr,
        rhs: &HExpr,
        span: &Span,
    ) -> Result<(), CodegenError> {
        use vis_hir::BinOp;
        match op {
            // `and`/`or`/`??` **đoản mạch** — không gọi bảng ngữ nghĩa (interp cũng vậy).
            BinOp::And => {
                self.expr(lhs)?;
                self.f.push(Instr::Dup, *span, 1);
                let j = self.f.here();
                self.f.push(Instr::JumpIfFalse(0), *span, -1);
                self.f.push(Instr::Pop, *span, -1);
                self.expr(rhs)?;
                let end = self.f.here();
                self.f.patch(j, end);
                Ok(())
            }
            BinOp::Or => {
                self.expr(lhs)?;
                self.f.push(Instr::Dup, *span, 1);
                self.f.push(Instr::Un(vis_hir::UnOp::Not), *span, 0);
                let j = self.f.here();
                self.f.push(Instr::JumpIfFalse(0), *span, -1);
                self.f.push(Instr::Pop, *span, -1);
                self.expr(rhs)?;
                let end = self.f.here();
                self.f.patch(j, end);
                Ok(())
            }
            BinOp::Coalesce => {
                self.expr(lhs)?;
                self.f.push(Instr::Dup, *span, 1);
                let jn = self.f.here();
                self.f.push(Instr::JumpIfNone(0), *span, -1);
                self.f.push(Instr::UnwrapOpt, *span, 0);
                let jend = self.f.here();
                self.f.push(Instr::Jump(0), *span, 0);
                let lnone = self.f.here();
                self.f.patch(jn, lnone);
                self.f.push(Instr::Pop, *span, -1);
                self.expr(rhs)?;
                let end = self.f.here();
                self.f.patch(jend, end);
                Ok(())
            }
            _ => {
                self.expr(lhs)?;
                self.expr(rhs)?;
                self.f.push(Instr::Bin(*op), *span, -1);
                Ok(())
            }
        }
    }
}
