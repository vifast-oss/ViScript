// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-868 (VD-894)** — tên kiểu **nội bộ** cho runtime `Record`/`Enum` khi hai module
//! cùng khai một tên (`Config` của `a.vis` và `b.vis`).
//!
//! `Value::Record.name` / `Value::Enum.enum_name` và khoá dispatch động `MethodRet`/VM
//! `dyn_methods` đều dùng tên này; `vis_core::value::ten_hien_thi` cắt hậu tố `#R<id>`/`#E<id>`
//! để `Show` vẫn in tên trần sạch. Tên duy nhất giữ nguyên (không đổi byte hành vi cũ).

use std::collections::HashMap;

use crate::hir::{HItem, Hir};

/// Bảng `RecId`/`EnumId` → tên runtime nội bộ.
#[derive(Debug, Clone, Default)]
pub struct TenNoiBo {
    rec: HashMap<u32, String>,
    en: HashMap<u32, String>,
}

impl TenNoiBo {
    /// Dựng từ HIR: chỉ đánh dấu hậu tố khi tên xuất hiện > 1 lần trong các `type`/`enum`.
    pub fn tu_hir(hir: &Hir) -> Self {
        let mut dem: HashMap<&str, usize> = HashMap::new();
        for it in &hir.items {
            match it {
                HItem::Rec(r) => *dem.entry(r.name.as_str()).or_default() += 1,
                HItem::Enum(e) => *dem.entry(e.name.as_str()).or_default() += 1,
                _ => {}
            }
        }
        let mut rec = HashMap::new();
        let mut en = HashMap::new();
        for it in &hir.items {
            match it {
                HItem::Rec(r) => {
                    let ten = if dem.get(r.name.as_str()).copied().unwrap_or(0) > 1 {
                        format!("{}#R{}", r.name, r.id.0)
                    } else {
                        r.name.clone()
                    };
                    rec.insert(r.id.0, ten);
                }
                HItem::Enum(e) => {
                    let ten = if dem.get(e.name.as_str()).copied().unwrap_or(0) > 1 {
                        format!("{}#E{}", e.name, e.id.0)
                    } else {
                        e.name.clone()
                    };
                    en.insert(e.id.0, ten);
                }
                _ => {}
            }
        }
        Self { rec, en }
    }

    /// Tên runtime nội bộ của `RecId` (fallback `ten_hien` nếu id không khai trong HIR).
    pub fn rec(&self, id: u32, ten_hien: &str) -> String {
        self.rec
            .get(&id)
            .cloned()
            .unwrap_or_else(|| ten_hien.to_string())
    }

    /// Tên runtime nội bộ của `EnumId`.
    pub fn enum_(&self, id: u32, ten_hien: &str) -> String {
        self.en
            .get(&id)
            .cloned()
            .unwrap_or_else(|| ten_hien.to_string())
    }

    /// Tra ngược `RecId` từ tên runtime nội bộ.
    pub fn rec_id(&self, ten: &str) -> Option<u32> {
        self.rec
            .iter()
            .find(|(_, v)| v.as_str() == ten)
            .map(|(k, _)| *k)
    }

    /// Tra ngược `EnumId` từ tên runtime nội bộ.
    pub fn enum_id(&self, ten: &str) -> Option<u32> {
        self.en
            .iter()
            .find(|(_, v)| v.as_str() == ten)
            .map(|(k, _)| *k)
    }
}
