// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-315b (VD-291 §3.2)** — `VisMap`: bảng khoá → giá trị **giữ thứ tự chèn**, chia sẻ qua
//! `Rc` + copy-on-write (`Value::Map(Rc<VisMap>)`), chỉ mục băm **lười** cho map đủ lớn.
//!
//! # Hợp đồng ngữ nghĩa (chốt Q1–Q3 của `VD-291` §3.2)
//!
//! - **Q1**: khoá trùng theo [`Value::eq_value`] (`1`/`1.0`, `0.5`/`50pct`, `NaN` không bằng
//!   chính nó) ⇒ [`VisMap::insert`] cập nhật **giá trị tại chỗ**, giữ **khoá gốc** và **vị trí
//!   chèn đầu**. `NaN` không khớp chính nó nên mỗi lần chèn `NaN` là một entry mới — y hệt hành vi
//!   quét tuyến tính trước đây.
//! - **Q2**: `json.decode` last-wins — dựng map qua [`VisMap::from_pairs`] nên chỉ còn **một**
//!   entry cho mỗi khoá, giá trị cuối, vị trí đầu; bỏ vòng quét O(N²) ở decoder.
//! - **Q3**: `Show`/`keys()` theo thứ tự chèn; [`VisMap::remove`] bỏ mục, [`VisMap::insert`] lại
//!   chèn **cuối** — byte-for-byte như `Vec<(Value, Value)>` cũ.
//!
//! # Chỉ mục băm
//!
//! [`MapIndex`] chỉ dựng khi `entries.len() >= NGUONG_CHI_MUC` **và** có ít nhất một khoá băm
//! được (map nhỏ như JSON-RPC của LSP không cấp phát thêm). Chỉ mục phủ mọi khoá `bam_khoa`
//! băm được (`Some`) ở [`super::show_eq`] — nhất quán `eq_value` (`Int`/`Float`/`Percent`
//! cùng miền số, `-0.0 == +0.0`, trùng băm do bucket `eq_value` quyết). Khoá `None`
//! (Dyn/Range/Fn/task…, record trùng tên trường) rơi về quét tuyến tính; khi chỉ mục chứa
//! entry `None` nào (`so_none > 0`) thì **mọi** tra đều quét để giữ ngữ nghĩa `eq` không
//! đối xứng, nên chỉ mục **không thể** trả sai.
//!
//! Đột biến nào cũng giữ chỉ mục đồng bộ: [`VisMap::insert`] nối thêm vào bucket, [`VisMap::remove`]
//! dựng lại (hoặc bỏ) chỉ mục. **ST-421e (VD-504)**: `Clone` **chép cả** chỉ mục — bản cũ bỏ
//! chỉ mục rồi `insert` dựng lại (băm lại N khoá + N `HashMap::insert`) sau mỗi `Rc::make_mut`;
//! chép `HashMap` là memcpy nên luôn rẻ hơn. Chỉ mục chỉ chứa `u64`/`usize` (không có `Value`)
//! nên không thêm cạnh GC.

use std::fmt;
use std::ops::Deref;

use super::show_eq::{bam_khoa, bam_str, EqMemo};
use super::Value;

/// Ngưỡng dựng chỉ mục băm (số entry). Dưới ngưỡng, quét tuyến tính rẻ hơn cấp phát `HashMap`.
///
/// Chọn `8` sau khi đo `N = 1, 4, 8, 16, 79, 316` (`agent/JOURNAL/st315b-map-cow.md`): map nhỏ
/// (JSON-RPC của LSP, `{}`/`{a: 1}`) không cấp phát phụ; từ 8 khoá trở lên chỉ mục đã thắng rõ.
pub const NGUONG_CHI_MUC: usize = super::hash_index::NGUONG_CHI_MUC;

/// Chỉ mục băm của [`VisMap`] — wrapper mỏng quanh lõi `HashIndex` dùng chung.
#[derive(Default, Clone)]
pub struct MapIndex {
    pub(super) ix: super::hash_index::HashIndex,
}

impl MapIndex {
    fn dung(entries: &[(Value, Value)]) -> Option<Box<MapIndex>> {
        // **ST-858/859**: dưới ngưỡng thì khỏi băm lại toàn bộ khoá để đếm (đường nóng map
        // nhỏ 1–7 khoá, vd JSON object 3 trường).
        if entries.len() < NGUONG_CHI_MUC {
            return None;
        }
        let so_khoa_bam = entries
            .iter()
            .filter(|(k, _)| bam_khoa(k).is_some())
            .count();
        super::hash_index::HashIndex::dung(entries.len(), so_khoa_bam, |i| bam_khoa(&entries[i].0))
            .map(|h| Box::new(MapIndex { ix: *h }))
    }

    /// Xoá entry `i` khỏi chỉ mục (đi trước dịch chuyển `entries`).
    fn xoa(&mut self, i: usize, h: Option<u64>) {
        self.ix.xoa(i, h);
    }

    /// Nối entry `i` vào đầu bucket của nó (nhận sẵn băm).
    fn them_bam(&mut self, h: Option<u64>, i: usize) {
        self.ix.them_bam(h, i);
    }

    /// Vị trí entry khớp `h` + `k` (**cũ nhất** trong bucket — chuỗi mới→cũ, nên ghi đè lần
    /// khớp cuối), đúng `find` tuyến tính cũ.
    fn tim(&self, entries: &[(Value, Value)], h: u64, k: &Value) -> Option<usize> {
        let mut i = *self.ix.dau.get(&h)?;
        let mut tim = None;
        while i != usize::MAX {
            if entries[i].0.eq_value(k) {
                tim = Some(i);
            }
            i = self.ix.sau[i];
        }
        tim
    }

    /// `true` nếu bucket `h` có entry khớp **cả** khoá `k` lẫn giá trị `v`
    /// (dùng chung memo của lần `eq_value` gốc quanh nó — ST-928).
    fn co_cap_voi(
        &self,
        entries: &[(Value, Value)],
        h: u64,
        k: &Value,
        v: &Value,
        memo: &mut EqMemo,
    ) -> bool {
        let Some(mut i) = self.ix.dau.get(&h).copied() else {
            return false;
        };
        while i != usize::MAX {
            let (k2, v2) = &entries[i];
            if k2.eq_voi(k, memo) && v2.eq_voi(v, memo) {
                return true;
            }
            i = self.ix.sau[i];
        }
        false
    }
}

/// Bảng khoá → giá trị giữ **thứ tự chèn**, chia sẻ qua `Rc` + CoW.
///
/// Bất biến: mỗi khoá (theo [`Value::eq_value`]) xuất hiện **tối đa một** lần. Mọi đường dựng
/// (`Value::map`, `from_pairs`, deserialize) đều đi qua [`VisMap::insert`].
pub struct VisMap {
    entries: Vec<(Value, Value)>,
    index: Option<Box<MapIndex>>,
}

impl Default for VisMap {
    fn default() -> Self {
        VisMap::new()
    }
}

impl Clone for VisMap {
    /// Bản sao cho `Rc::make_mut`: chép entry **và** chỉ mục (memcpy, rẻ hơn băm lại N khoá).
    fn clone(&self) -> Self {
        VisMap {
            entries: self.entries.clone(),
            index: self.index.clone(),
        }
    }
}

impl fmt::Debug for VisMap {
    /// `Debug` chỉ in entry (không in chỉ mục) để đầu ra tất định như `Vec` cũ.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.entries.iter()).finish()
    }
}

impl Deref for VisMap {
    type Target = [(Value, Value)];

    /// Cho phép mọi thao tác **chỉ đọc** của slice (`iter`, `len`, `is_empty`, `first`, `[i]`…)
    /// trên `Rc<VisMap>` mà không phải sửa 45 điểm khớp mẫu.
    fn deref(&self) -> &[(Value, Value)] {
        &self.entries
    }
}

impl<'a> IntoIterator for &'a VisMap {
    type Item = &'a (Value, Value);
    type IntoIter = std::slice::Iter<'a, (Value, Value)>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

impl VisMap {
    /// Map rỗng, **không** cấp phát.
    pub fn new() -> Self {
        VisMap {
            entries: Vec::new(),
            index: None,
        }
    }

    /// Map rỗng với sức chứa `n` entry.
    pub fn with_capacity(n: usize) -> Self {
        VisMap {
            entries: Vec::with_capacity(n),
            index: None,
        }
    }

    /// **ST-859**: map rỗng cấp sẵn `n` entry **và** chỉ mục băm `n` bucket khi bulk ≥ 64 —
    /// chèn tuần tự khỏi rehash/tăng bảng; vẫn giữ nguyên `insert` (last-wins/NaN/eq).
    pub fn with_capacity_indexed(n: usize) -> Self {
        if n >= 64 {
            VisMap {
                entries: Vec::with_capacity(n),
                index: Some(Box::new(MapIndex {
                    ix: super::hash_index::HashIndex::with_capacity(n),
                })),
            }
        } else {
            VisMap::with_capacity(n)
        }
    }

    /// Dựng từ danh sách cặp, **last-wins** tại chỗ (giữ khoá gốc + vị trí đầu) — nguồn duy nhất
    /// cho literal `{}`, `Instr::MakeMap` của VM, `json.decode`, snapshot worker.
    pub fn from_pairs(pairs: impl IntoIterator<Item = (Value, Value)>) -> Self {
        let it = pairs.into_iter();
        let (lo, hi) = it.size_hint();
        let cap = hi.unwrap_or(lo);
        // **ST-859**: bulk lớn + mọi khoá băm được ⇒ dựng sẵn chỉ mục `cap` bucket + `Vec`
        // `cap` entry rồi `insert` (tránh `HashMap` tăng dần/rehash từng chặng 8→…→n và
        // tránh `MapIndex::dung` đếm lại toàn bộ); khoá không băm được (record trùng trường…)
        // rơi về đường tuần tự cũ đúng ngữ nghĩa.
        if cap >= 64 {
            let mut m = VisMap::with_capacity_indexed(cap);
            for (k, v) in it {
                m.insert(k, v);
            }
            return m;
        }
        let mut m = VisMap::with_capacity(cap);
        for (k, v) in it {
            m.insert(k, v);
        }
        m
    }

    /// **ST-864a**: như [`Self::from_pairs`] nhưng nhận lát phẳng `[k0, v0, k1, v1, …]` —
    /// bỏ `Vec<(Value, Value)>` trung gian cho literal map từ stack VM / interp.
    pub fn from_flat(flat: Vec<Value>) -> Self {
        let n = flat.len() / 2;
        let mut m = if n >= 64 {
            VisMap::with_capacity_indexed(n)
        } else {
            VisMap::with_capacity(n)
        };
        let mut it = flat.into_iter();
        while let (Some(k), Some(v)) = (it.next(), it.next()) {
            m.insert(k, v);
        }
        m
    }

    /// Số entry.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Không có entry nào.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Toàn bộ entry theo thứ tự chèn.
    pub fn as_slice(&self) -> &[(Value, Value)] {
        &self.entries
    }

    /// Entry theo thứ tự chèn (tường minh — `Deref` cũng cho `iter()`).
    pub fn iter(&self) -> std::slice::Iter<'_, (Value, Value)> {
        self.entries.iter()
    }

    /// Khoá theo thứ tự chèn.
    pub fn keys(&self) -> impl Iterator<Item = &Value> {
        self.entries.iter().map(|(k, _)| k)
    }

    /// Giá trị theo thứ tự chèn.
    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.entries.iter().map(|(_, v)| v)
    }

    /// `true` nếu map đang có chỉ mục băm (chỉ để test/đo).
    #[doc(hidden)]
    pub fn co_chi_muc(&self) -> bool {
        self.index.is_some()
    }

    /// Vị trí entry khớp `k` theo [`Value::eq_value`]; dùng chỉ mục khi có và khoá vô hướng.
    fn vi_tri(&self, k: &Value) -> Option<usize> {
        if let Some(ix) = &self.index {
            if ix.ix.so_none == 0 {
                if let Some(h) = bam_khoa(k) {
                    return ix.tim(&self.entries, h, k);
                }
            }
        }
        self.entries.iter().position(|(k2, _)| k2.eq_value(k))
    }

    /// Giá trị theo khoá (so [`Value::eq_value`]).
    pub fn get(&self, k: &Value) -> Option<&Value> {
        self.vi_tri(k).map(|i| &self.entries[i].1)
    }

    /// **ST-420b (VD-503)** — tra khoá `str` **không** dựng `Value::Str`: băm thẳng
    /// `bam_str` rồi so `Value::Str` trong bucket; fallback quét tuyến tính khi chưa có chỉ
    /// mục (map nhỏ). Chỉ khớp khoá `Str` — đúng `eq_value` (`Str` ≠ `Path`).
    pub fn get_str(&self, k: &str) -> Option<&Value> {
        if let Some(ix) = &self.index {
            let h = bam_str(k);
            let mut i = *ix.ix.dau.get(&h)?;
            let mut tim = None;
            while i != usize::MAX {
                if let Value::Str(s) = &self.entries[i].0 {
                    if s == k {
                        tim = Some(i);
                    }
                }
                i = ix.ix.sau[i];
            }
            return tim.map(|i| &self.entries[i].1);
        }
        self.entries.iter().find_map(|(k2, v)| match k2 {
            Value::Str(s) if s == k => Some(v),
            _ => None,
        })
    }

    /// Có khoá `k` không.
    pub fn contains_key(&self, k: &Value) -> bool {
        self.vi_tri(k).is_some()
    }

    /// **ST-928 (911-A)** — như [`Self::co_cap`] nhưng dùng chung memo của lần `eq_value`
    /// gốc quanh nó, để DAG lồng qua map không bùng nổ mũ.
    pub(super) fn co_cap_voi(&self, k: &Value, v: &Value, memo: &mut EqMemo) -> bool {
        if let Some(ix) = &self.index {
            if ix.ix.so_none == 0 {
                if let Some(h) = bam_khoa(k) {
                    return ix.co_cap_voi(&self.entries, h, k, v, memo);
                }
            }
        }
        self.entries
            .iter()
            .any(|(k2, v2)| k2.eq_voi(k, memo) && v2.eq_voi(v, memo))
    }

    /// Có **cặp** khoá `k` + giá trị `v` không (dùng cho so map: `eq_value` cũ xét *một* cặp
    /// bất kỳ khớp cả khoá lẫn giá trị, không chỉ entry đầu khớp khoá).
    pub fn co_cap(&self, k: &Value, v: &Value) -> bool {
        self.co_cap_voi(k, v, &mut EqMemo::default())
    }

    /// Chèn/cập nhật **last-wins**: khoá trùng ⇒ giá trị tại chỗ, giữ khoá gốc + vị trí đầu.
    /// Trả giá trị cũ nếu có.
    pub fn insert(&mut self, k: Value, v: Value) -> Option<Value> {
        // **ST-315b review F3**: sau `Rc::make_mut` bản sao mất chỉ mục; nếu đang cập nhật khoá
        // **đã có**, dựng lại chỉ mục trước khi tra để các lần `get` sau không quét N.
        if self.index.is_none() && self.entries.len() >= NGUONG_CHI_MUC {
            self.index = MapIndex::dung(&self.entries);
        }
        // **ST-858/859**: chưa có chỉ mục băm (map nhỏ) thì không cần băm khoá — đường quét
        // tuyến tính quyết định trùng, `them_bam` bị bỏ qua vì `index` vẫn `None`.
        let h = if self.index.is_some() {
            bam_khoa(&k)
        } else {
            None
        };
        // **ST-859**: chỉ mục sẵn + khoá băm được + không có khoá `None` ⇒ một lần dò
        // `HashMap` (`tim_hoac_them`) thay cho `tim` rồi `them_bam`.
        if let (Some(ix), Some(h)) = (self.index.as_mut(), h) {
            if ix.ix.so_none == 0 {
                let i = self.entries.len();
                let tim = {
                    let entries = &self.entries;
                    ix.ix.tim_hoac_them(h, i, |j| entries[j].0.eq_value(&k))
                };
                if let Some(j) = tim {
                    return Some(std::mem::replace(&mut self.entries[j].1, v));
                }
                self.entries.push((k, v));
                return None;
            }
        }
        let da_co = match (&self.index, h) {
            (Some(ix), Some(h)) if ix.ix.so_none == 0 => ix.tim(&self.entries, h, &k),
            _ => self.entries.iter().position(|(kk, _)| kk.eq_value(&k)),
        };
        if let Some(i) = da_co {
            return Some(std::mem::replace(&mut self.entries[i].1, v));
        }
        self.entries.push((k, v));
        let i = self.entries.len() - 1;
        match self.index.as_mut() {
            Some(ix) => ix.them_bam(h, i),
            // **ST-1299**: map nhỏ chưa tới ngưỡng thì khỏi gọi `MapIndex::dung` (vốn
            // kiểm ngưỡng rồi trả `None`) sau mỗi lần chèn — đường nóng object JSON 3 khoá.
            None if self.entries.len() >= NGUONG_CHI_MUC => {
                self.index = MapIndex::dung(&self.entries)
            }
            None => {}
        }
        None
    }

    /// **ST-884** — như [`Self::insert`] cho khoá `Str` đã sở hữu: băm thẳng `bam_str`, so trực
    /// tiếp `Value::Str` (bỏ dựng `Value::Str(k)` trung gian + `eq_value` tổng quát) — dùng cho
    /// `json.decode` và `map.from_entries`.
    ///
    /// **ST-1299**: bỏ lời gọi `MapIndex::dung` vô ích sau mỗi lần chèn khi map còn dưới ngưỡng
    /// (`json.decode` object nhỏ 1–7 khoá).
    pub fn insert_str(&mut self, k: String, v: Value) -> Option<Value> {
        if self.index.is_none() && self.entries.len() >= NGUONG_CHI_MUC {
            self.index = MapIndex::dung(&self.entries);
        }
        let h = if self.index.is_some() {
            Some(bam_str(&k))
        } else {
            None
        };
        if let (Some(ix), Some(h)) = (self.index.as_mut(), h) {
            if ix.ix.so_none == 0 {
                let i = self.entries.len();
                let tim = {
                    let entries = &self.entries;
                    ix.ix
                        .tim_hoac_them(h, i, |j| matches!(&entries[j].0, Value::Str(s) if s == &k))
                };
                if let Some(j) = tim {
                    return Some(std::mem::replace(&mut self.entries[j].1, v));
                }
                self.entries.push((Value::Str(k), v));
                return None;
            }
        }
        let da_co = self
            .entries
            .iter()
            .position(|(kk, _)| matches!(kk, Value::Str(s) if s == &k));
        if let Some(i) = da_co {
            return Some(std::mem::replace(&mut self.entries[i].1, v));
        }
        self.entries.push((Value::Str(k), v));
        let i = self.entries.len() - 1;
        match self.index.as_mut() {
            Some(ix) => ix.them_bam(h, i),
            None if self.entries.len() >= NGUONG_CHI_MUC => {
                self.index = MapIndex::dung(&self.entries)
            }
            None => {}
        }
        None
    }

    /// Xoá khoá `k`, trả giá trị cũ. Các entry còn lại **giữ nguyên thứ tự**; `set` lại sau đó
    /// chèn **cuối** (Q3).
    pub fn remove(&mut self, k: &Value) -> Option<Value> {
        let i = self.vi_tri(k)?;
        let h = bam_khoa(&self.entries[i].0);
        let (_, v) = self.entries.remove(i);
        if let Some(ix) = &mut self.index {
            ix.xoa(i, h);
        }
        Some(v)
    }

    /// Gộp `other` vào `self` (last-wins, giữ vị trí của `self` cho khoá đã có, nối cuối cho
    /// khoá mới) — đúng `map.merge` cũ.
    pub fn merge(&mut self, other: &VisMap) {
        if self.index.is_none() {
            self.index = MapIndex::dung(&self.entries);
        }
        for (k, v) in &other.entries {
            self.insert(k.clone(), v.clone());
        }
    }

    /// Biến đổi **value** tại chỗ (không di chuyển `VisMap`), giữ key/thứ tự/chỉ mục.
    pub fn map_values_mut(&mut self, mut f: impl FnMut(Value) -> Value) {
        for (_, v) in self.entries.iter_mut() {
            let old = std::mem::replace(v, Value::Unit);
            *v = f(old);
        }
    }

    /// Biến đổi **value** và trả lại `VisMap` (dùng khi đã sở hữu).
    pub fn map_values(mut self, f: impl FnMut(Value) -> Value) -> Self {
        self.map_values_mut(f);
        self
    }

    /// Bọc thành `Value::Map` chia sẻ.
    ///
    /// **ST-317a**: map rỗng dùng singleton (`{}` 0 cấp phát) — mọi đường ghi đều
    /// `Rc::make_mut` nên không thể sửa bản dùng chung.
    pub fn thanh_gia_tri(self) -> Value {
        if self.is_empty() {
            return Value::map_rong();
        }
        Value::Map(std::rc::Rc::new(self))
    }

    /// Bóc toàn bộ entry (dùng khi đã sở hữu `VisMap`, ví dụ `Rc::try_unwrap`).
    /// **ST-1407** — lấy entries ra khỏi `&mut self` (dùng cho `Drop` lặp; không rời field khi
    /// `VisMap` cài `Drop`).
    pub(crate) fn take_entries(&mut self) -> Vec<(Value, Value)> {
        std::mem::take(&mut self.entries)
    }

    pub fn into_entries(mut self) -> Vec<(Value, Value)> {
        std::mem::take(&mut self.entries)
    }
}

#[cfg(test)]
#[path = "map_tests.rs"]
mod tests;
