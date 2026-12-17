// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — arm `Instr::MakeRecord`/`MakeEnum` tách cơ cấu khỏi vòng `exec.rs` (giữ `#[inline]`).

use super::*;

impl<'m> Th<'m> {
    #[inline]
    pub(super) fn make_record(&mut self, vm: &mut Vm<'_>, t: u32, n: u16, sp: Span) -> R<()> {
        // **ST-860**: tên kiểu lấy từ cache `Name` (nội bộ hoá) — 0 `String`/bản ghi.

        let ten = match vm
            .record_tags
            .get(t as usize)
            .and_then(|c| c.get())
            .cloned()
        {
            Some(n) => n,

            None => {
                let n = vis_core::value::Name::new(vm.ten_str(t, sp)?);

                if let Some(c) = vm.record_tags.get(t as usize) {
                    let _ = c.set(n.clone());
                }

                n
            }
        };

        // **ST-860 (sort_records)**: bốc thẳng cặp (khoá, giá trị) từ đỉnh `st`,

        // bỏ `Vec` trung gian của `pop_n` và **move** chuỗi khoá `Value::Str` thay

        // vì `k.show()` chép thêm một `String` cho mỗi trường mỗi bản ghi.

        let base = self.st_base();

        if self.st.len() < base + 2 * n as usize {
            return Err(vm.hong(VmError::StackUnderflow, sp));
        }

        let mut fields: Vec<(String, Value)> = Vec::with_capacity(n as usize);

        for _ in 0..n {
            let v = self.st.pop().expect("đã kiểm đủ 2n");

            let k = self.st.pop().expect("đã kiểm đủ 2n");

            let ten_truong = match k {
                Value::Str(s) => s,

                other => other.show(),
            };

            fields.push((ten_truong, v));
        }

        fields.reverse();

        self.st.push(Value::record_ten(ten, fields));

        Ok(())
    }

    #[inline]
    pub(super) fn make_enum(&mut self, vm: &mut Vm<'_>, v: u32, n: u16, sp: Span) -> R<()> {
        let tag = match vm.enum_tags.get(v as usize).and_then(|c| c.get()).cloned() {
            Some(t) => t,

            None => {
                let duong = vm.ten_str(v, sp)?;

                let t = match duong.rsplit_once('.') {
                    Some((a, b)) => (value::Name::new(a), value::Name::new(b)),

                    None => (value::Name::new(""), value::Name::new(duong)),
                };

                if let Some(c) = vm.enum_tags.get(v as usize) {
                    let _ = c.set(t.clone());
                }

                t
            }
        };

        let args = self.pop_n(vm, n as usize, sp)?;

        self.st.push(Value::enum_val(tag.0, tag.1, args));

        Ok(())
    }
}
