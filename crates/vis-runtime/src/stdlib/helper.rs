// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-296c** — gom các module `stdlib` miền `helper` (giữ nguyên nội dung/đường dẫn).

pub(crate) use vis_core::limits::BYTES_MAX_LEN as MAX_BYTES;
pub(crate) use vis_core::limits::LIST_MAX_ELEMS as MAX_LIST_ELEMS;
/// **ST-897** — trần thống nhất kích thước chuỗi/bytes (10^7 byte) và danh sách (10^7 phần tử)
/// cho các phép ghép/thay/lặp để chặn DoS cấp phát khổng lồ (cùng ngưỡng `str.repeat`/`list.repeat`).
pub(crate) use vis_core::limits::STR_MAX_BYTES as MAX_STR_BYTES;

/// **ST-518a (VD-611)** — chuẩn hoá chỉ số `slice` kiểu Python: âm tính từ cuối,
/// clamp vào `0..=len`; `start >= end` ⇒ rỗng. Dùng chung cho `bytes.slice`,
/// `str.slice` (theo scalar Unicode) và `list.slice` (theo phần tử).
pub(crate) fn chuan_hoa_chi_so(i: i64, len: usize) -> usize {
    if i < 0 {
        let x = len as i64 + i;
        if x < 0 {
            0
        } else {
            x as usize
        }
    } else if i >= len as i64 {
        len
    } else {
        i as usize
    }
}

pub(crate) mod bisect {
    //! **VD-270 (binary-search)** — tìm kiếm nhị phân trong danh sách **đã sắp tăng**:
    //! `std.list.binary_search`.
    //!
    //! Hợp đồng (một hiện thực dùng chung interp + VM):
    //! - **Điều kiện tiên quyết**: `xs` đã sắp **tăng dần** theo **cùng** thứ tự `list.sort`/
    //!   `list.min`/`list.max` (so bằng [`Value::cmp_value`]). Hàm **không** kiểm lại thứ tự:
    //!   danh sách chưa sắp là **hành vi không xác định** — vẫn chạy, không trap, nhưng kết quả có
    //!   thể `None` dù phần tử có mặt hoặc trả một vị trí bất kỳ.
    //! - Trả **`Some(i)`** với `i` là **biên dưới** (lower-bound): vị trí **đầu tiên** trong dãy
    //!   phần tử bằng `value`. Có trùng lặp ⇒ luôn là vị trí **đầu** của cụm bằng nhau; không có
    //!   ⇒ `None`; danh sách rỗng ⇒ `None` (không trap).
    //! - **Thuật toán tất định**: vòng `while lo < hi`, `mid = lo + (hi - lo) / 2`; nếu
    //!   `xs[mid] < value` thì `lo = mid + 1`, ngược lại (bằng **hoặc** lớn hơn) `hi = mid`.
    //!   Kết thúc kiểm `xs[lo] == value` theo **thứ tự** (`cmp_value == Equal`), không dùng `eq`
    //!   cấu trúc — nhờ vậy `int` ↔ `float` so được như `list.sort` (`1` và `1.0` là cùng một giá
    //!   trị theo thứ tự).
    //! - Phần tử **không so được** (NaN hoặc kiểu chưa có thứ tự như list/bản ghi) tại một điểm
    //!   giữa ⇒ `None` ngay, **không** trap: điều kiện "sắp theo thứ tự" đã không thể đúng, nên
    //!   không có vị trí đáng tin để trả.
    //! - Chi phí `O(log n)` phép so, không cấp phát.

    use vis_core::value::Value;

    /// Vị trí **biên dưới** của `value` trong `xs` (đã sắp tăng theo `cmp_value`); `None` nếu
    /// không có hoặc gặp phần tử không so được.
    pub(crate) fn tim(xs: &[Value], value: &Value) -> Option<usize> {
        let mut lo = 0usize;
        let mut hi = xs.len();
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            match xs[mid].cmp_value(value)? {
                std::cmp::Ordering::Less => lo = mid + 1,
                // Bằng **hoặc** lớn hơn đều thu hẹp về nửa trái để tìm **biên dưới**.
                std::cmp::Ordering::Equal | std::cmp::Ordering::Greater => hi = mid,
            }
        }
        // `lo` là vị trí chèn đầu tiên; chỉ là khớp khi phần tử tại đó **bằng** `value`.
        (lo < xs.len() && xs[lo].cmp_value(value) == Some(std::cmp::Ordering::Equal)).then_some(lo)
    }

    /// Dispatch chung: `xs` đã sắp tăng, trả `Some(vị trí biên dưới)` hoặc `None`.
    pub(crate) fn goi(xs: &[Value], value: &Value) -> Value {
        Value::opt(tim(xs, value).map(|i| Value::Int(i as i64)))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn ds(xs: &[i64]) -> Vec<Value> {
            xs.iter().copied().map(Value::Int).collect()
        }

        #[test]
        fn dau_giua_cuoi() {
            let xs = ds(&[10, 20, 30, 40, 50]);
            assert_eq!(tim(&xs, &Value::Int(10)), Some(0));
            assert_eq!(tim(&xs, &Value::Int(30)), Some(2));
            assert_eq!(tim(&xs, &Value::Int(50)), Some(4));
        }

        #[test]
        fn khong_co_va_rong() {
            let xs = ds(&[10, 20, 30]);
            assert_eq!(tim(&xs, &Value::Int(5)), None);
            assert_eq!(tim(&xs, &Value::Int(35)), None);
            assert_eq!(tim(&xs, &Value::Int(25)), None);
            assert_eq!(tim(&[], &Value::Int(1)), None);
        }

        #[test]
        fn trung_lap_tra_bien_duoi() {
            let xs = ds(&[1, 2, 2, 2, 3]);
            assert_eq!(tim(&xs, &Value::Int(2)), Some(1));
            assert_eq!(tim(&ds(&[2, 2, 2]), &Value::Int(2)), Some(0));
            assert_eq!(tim(&ds(&[1, 2, 2]), &Value::Int(3)), None);
        }

        #[test]
        fn so_am_va_str() {
            let am = ds(&[-9, -5, -5, -1, 0]);
            assert_eq!(tim(&am, &Value::Int(-5)), Some(1));
            assert_eq!(tim(&am, &Value::Int(-6)), None);
            let chu = vec![
                Value::Str("a".into()),
                Value::Str("b".into()),
                Value::Str("b".into()),
            ];
            assert_eq!(tim(&chu, &Value::Str("b".into())), Some(1));
            assert_eq!(tim(&chu, &Value::Str("c".into())), None);
        }

        #[test]
        fn khong_so_duoc_tra_none_khong_trap() {
            // List lồng nhau không có thứ tự trong `cmp_value` ⇒ `None`, không panic.
            let xs = vec![Value::list(vec![Value::Int(1)])];
            assert_eq!(tim(&xs, &Value::list(vec![Value::Int(1)])), None);
        }

        #[test]
        fn ket_qua_la_option_that() {
            let v = goi(&ds(&[5]), &Value::Int(5));
            assert!(v.is_some());
            assert!(matches!(v.opt_payload(), Some(Value::Int(0))));
            let n = goi(&ds(&[5]), &Value::Int(6));
            assert!(n.is_none());
        }
    }
}

pub(crate) mod chung;

pub(crate) mod flatten {
    //! **VD-270 (flatten)** — nối các list con thành **một** list: `std.list.flatten`.
    //!
    //! Hợp đồng (một hiện thực dùng chung interp + VM):
    //! - `xs: list[list[T]]` ⇒ `list[T]`: nối các list con **theo thứ tự**, **một cấp** duy nhất.
    //! - `xs` rỗng ⇒ `[]`; list con rỗng không đóng góp phần tử nào (không sinh phần tử giả).
    //! - Phần tử của list con **vốn là list** được giữ **nguyên** làm phần tử — **không** làm phẳng
    //!   đệ quy: `[[[1], [2]], [[3]]]` ⇒ `[[1], [2], [3]]`.
    //! - Không có trần riêng: một lượt quét, cấp phát đúng `tổng độ dài các list con`.
    //!
    //! `xs` do checker buộc là `list[list[T]]`; tầng chạy vẫn kiểm **động** từng phần tử phải là
    //! `list` (dữ liệu không kiểu tới được đây) — sai ⇒ `Err(msg)` cho [`super::super::loi`] dựng trap
    //! `VS0501`, không panic Rust.

    use vis_core::limits::LIST_MAX_ELEMS as MAX_LIST_ELEMS;
    use vis_core::value::Value;

    /// Nối **một cấp** các list con của `xs`; `name` là tên đầy đủ `"list.flatten"`.
    ///
    /// `Err` là câu lỗi (chưa kèm span) khi một phần tử không phải `Value::List`; caller bọc thành
    /// trap `VS0501` với span lời gọi.
    pub(crate) fn goi(name: &str, xs: &[Value]) -> Result<Value, String> {
        let mut tong: usize = 0;
        for x in xs {
            tong = tong.saturating_add(do_dai(x));
            if tong > MAX_LIST_ELEMS {
                return Err(format!("`{name}`: kết quả quá lớn ({tong} phần tử > 10^7)"));
            }
        }
        let mut out: Vec<Value> = Vec::with_capacity(tong);
        for x in xs {
            match x {
                Value::List(inner) => out.extend_from_slice(inner),
                other => {
                    return Err(format!(
                        "`{name}`: mỗi phần tử cần `list`, được `{}`",
                        other.show()
                    ));
                }
            }
        }
        Ok(Value::list(out))
    }

    /// Độ dài dự phòng cho cấp phát: list con ⇒ số phần tử, còn lại ⇒ 0 (sẽ báo lỗi sau).
    fn do_dai(v: &Value) -> usize {
        match v {
            Value::List(inner) => inner.len(),
            _ => 0,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn ds(xs: &[i64]) -> Value {
            Value::list(xs.iter().copied().map(Value::Int).collect())
        }

        fn phang(xs: Vec<Value>) -> Vec<Value> {
            match goi("list.flatten", &xs).expect("flatten hợp lệ") {
                Value::List(out) => std::rc::Rc::unwrap_or_clone(out).into_vec(),
                other => panic!("phải trả list, được {other:?}"),
            }
        }

        /// `Value` không có `PartialEq` (so bằng [`vis_core::value::eq`] như `==` của ngôn ngữ).
        fn bang(out: &[Value], mong: &[Value]) {
            assert_eq!(out.len(), mong.len(), "độ dài lệch: {out:?} vs {mong:?}");
            for (i, (a, b)) in out.iter().zip(mong).enumerate() {
                assert!(
                    vis_core::value::eq(a, b),
                    "phần tử {i} lệch: {a:?} vs {b:?}"
                );
            }
        }

        #[test]
        fn noi_theo_thu_tu_va_bo_list_con_rong() {
            let out = phang(vec![ds(&[1, 2]), ds(&[]), ds(&[3]), ds(&[4, 5])]);
            bang(
                &out,
                &[
                    Value::Int(1),
                    Value::Int(2),
                    Value::Int(3),
                    Value::Int(4),
                    Value::Int(5),
                ],
            );
        }

        #[test]
        fn xs_rong_va_toan_list_con_rong() {
            bang(&phang(Vec::new()), &[]);
            bang(&phang(vec![ds(&[]), ds(&[])]), &[]);
        }

        #[test]
        fn chi_mot_cap_khong_de_quy() {
            // `[[[1], [2]], [[3]]]` ⇒ `[[1], [2], [3]]`: phần tử list được giữ nguyên.
            let out = phang(vec![
                Value::list(vec![ds(&[1]), ds(&[2])]),
                Value::list(vec![ds(&[3])]),
            ]);
            bang(&out, &[ds(&[1]), ds(&[2]), ds(&[3])]);
        }

        #[test]
        fn phan_tu_khong_phai_list_la_loi() {
            let e = goi("list.flatten", &[ds(&[1]), Value::Int(2)]).expect_err("phải báo lỗi");
            assert!(e.contains("list.flatten"), "câu lỗi thiếu tên hàm: {e}");
            assert!(e.contains("list"), "câu lỗi thiếu kiểu cần: {e}");
        }
    }
}

pub(crate) mod indexof {
    //! **VD-270 (indexof)** — vị trí phần tử trong danh sách: `std.list.index_of` /
    //! `std.list.last_index_of`.
    //!
    //! Hợp đồng (một hiện thực dùng chung interp + VM):
    //! - Chỉ số **0-based**; so bằng [`eq`] — **cùng** ngữ nghĩa `==` (cấu trúc: list/map/record/
    //!   enum lồng nhau, `int` ↔ `float` theo tỉ lệ như `==`).
    //! - `index_of` trả vị trí **đầu tiên**, `last_index_of` vị trí **cuối cùng**; không có phần
    //!   tử bằng `value` ⇒ `None`; danh sách rỗng ⇒ `None` (không trap).
    //! - Quét tuyến tính, không cấp phát danh sách kết quả; không có trần riêng.
    //!
    //! `value` **không** bị ép kiểu ở tầng chạy: checker đã buộc `T` từ `xs`; lời gọi thủ công vẫn
    //! so **cấu trúc** và trả `None` khi không bằng.

    use vis_core::value::{eq, Value};

    /// Vị trí **đầu tiên** (`cuoi == false`) hoặc **cuối cùng** (`cuoi == true`) có phần tử `==`
    /// `value`; `None` nếu không có (kể cả danh sách rỗng).
    pub(crate) fn tim(xs: &[Value], value: &Value, cuoi: bool) -> Option<usize> {
        if cuoi {
            xs.iter().rposition(|x| eq(x, value))
        } else {
            xs.iter().position(|x| eq(x, value))
        }
    }

    /// Dispatch chung; `name` là `"list.index_of"` hoặc `"list.last_index_of"`.
    pub(crate) fn goi(name: &str, xs: &[Value], value: &Value) -> Value {
        let i = tim(xs, value, name == "list.last_index_of");
        Value::opt(i.map(|i| Value::Int(i as i64)))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn ds(xs: &[i64]) -> Vec<Value> {
            xs.iter().copied().map(Value::Int).collect()
        }

        #[test]
        fn dau_cuoi_va_trung_lap() {
            let xs = ds(&[10, 20, 30, 20]);
            assert_eq!(tim(&xs, &Value::Int(20), false), Some(1));
            assert_eq!(tim(&xs, &Value::Int(20), true), Some(3));
            assert_eq!(tim(&xs, &Value::Int(10), true), Some(0));
            assert_eq!(tim(&xs, &Value::Int(30), false), Some(2));
        }

        #[test]
        fn khong_co_va_danh_sach_rong() {
            assert_eq!(tim(&ds(&[1, 2, 3]), &Value::Int(9), false), None);
            assert_eq!(tim(&ds(&[1, 2, 3]), &Value::Int(9), true), None);
            assert_eq!(tim(&[], &Value::Int(1), false), None);
            assert_eq!(tim(&[], &Value::Int(1), true), None);
        }

        #[test]
        fn so_cau_truc_long_nhau() {
            // Cùng `eq_value` với `==`: list lồng nhau và record so theo **trường**, không theo
            // thứ tự khai báo.
            let xs = vec![
                Value::list(vec![Value::Int(1), Value::Int(2)]),
                Value::list(vec![Value::Int(3), Value::Int(4)]),
                Value::list(vec![Value::Int(1), Value::Int(2)]),
            ];
            let can = Value::list(vec![Value::Int(1), Value::Int(2)]);
            assert_eq!(tim(&xs, &can, false), Some(0));
            assert_eq!(tim(&xs, &can, true), Some(2));

            let a = Value::record(
                "P",
                vec![("x".into(), Value::Int(1)), ("y".into(), Value::Int(2))],
            );
            let b = Value::record(
                "P",
                vec![("y".into(), Value::Int(2)), ("x".into(), Value::Int(1))],
            );
            assert_eq!(tim(&[a], &b, false), Some(0));
        }

        #[test]
        fn ket_qua_la_option_that() {
            let v = goi("list.index_of", &ds(&[5]), &Value::Int(5));
            assert!(v.is_some());
            assert!(matches!(v.opt_payload(), Some(Value::Int(0))));
            let n = goi("list.last_index_of", &ds(&[5]), &Value::Int(6));
            assert!(n.is_none());
        }
    }
}
