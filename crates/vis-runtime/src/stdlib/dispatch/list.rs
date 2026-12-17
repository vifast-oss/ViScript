// SPDX-License-Identifier: MIT OR Apache-2.0
use super::super::*;

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        // ----- std.list -----
        StdId::ListGetOr => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let n = so(name, &args[1], 1, span)?;
            if n >= 0 {
                if let Ok(i) = usize::try_from(n) {
                    if let Some(v) = xs.get(i) {
                        return Ok(v.clone());
                    }
                }
            }
            Ok(args[2].clone())
        }
        // **VD-270 (strlen)**: danh sách rỗng (0 phần tử) ⇒ `bool`.
        StdId::ListIsEmpty => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            Ok(Value::Bool(xs.is_empty()))
        }
        StdId::ListSort | StdId::ListSortDesc => {
            let desc = id == StdId::ListSortDesc;
            // **ST-421b (VD-504)** — bản cũ chép **hai** lần (`.to_vec()` rồi `xs.clone()`);
            // kiểm `cmp_value(x, x)` trước rồi sắp **tại chỗ** trên `Vec` vừa chép.
            let mut ds = danh_sach(name, &args[0], 0, span)?.to_vec();
            // Phần tử đơn cũng phải kiểm: `sort_by` không gọi comparator cho danh sách 1 phần tử.
            if ds.iter().any(|x| x.cmp_value(x).is_none()) {
                return Err(loi(
                    format!("`{name}`: không so được các phần tử (NaN hoặc kiểu chưa có thứ tự)"),
                    span,
                ));
            }
            // **ST-240 / VD-242 §3.5 (nợ #168)**: không được `unwrap_or(Equal)` — đó là im lặng
            // giữ nguyên thứ tự khi gặp `NaN` (hoặc kiểu chưa có thứ tự). Báo lỗi theo cơ chế
            // hiện hành (`VS0501`, cùng `sort_by`). Kết quả sắp một phần bị **huỷ hoàn toàn**
            // (trả `Err`, không trả danh sách), nên không có "sắp nửa rồi mới báo lỗi".
            let mut khong_so_duoc = false;
            // **Sóng 149 (VD-547)**: giảm dần dùng **cùng** `cmp_value`, đảo hai vế; phần tử
            // bằng nhau vẫn `Equal` nên sort ổn định giữ nguyên thứ tự gốc.
            ds.sort_by(|a, b| {
                let cmp = if desc { b.cmp_value(a) } else { a.cmp_value(b) };
                match cmp {
                    Some(o) => o,
                    None => {
                        khong_so_duoc = true;
                        std::cmp::Ordering::Equal
                    }
                }
            });
            if khong_so_duoc {
                return Err(loi(
                    format!("`{name}`: không so được các phần tử (NaN hoặc kiểu chưa có thứ tự)"),
                    span,
                ));
            }
            Ok(Value::list(ds))
        }
        // ST-53: **cùng lõi** `sap_xep_theo_khoa` với shell `sort_by`; ST-56/ST-677: khoá
        // `int`/`float`/`str` (một kiểu trong cả lần gọi) — ca `int` cũ **không đổi**.
        StdId::ListSortBy => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            crate::builtin::sap_xep_theo_khoa(
                host,
                xs,
                &args[1],
                false,
                crate::builtin::KieuKhoa::ChiIntStrFloat,
                name,
                span,
            )
        }
        // **Sóng 149 (VD-547)** — cùng lõi `sap_xep_theo_khoa` nhưng `desc = true`.
        StdId::ListSortByDesc => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            crate::builtin::sap_xep_theo_khoa(
                host,
                xs,
                &args[1],
                true,
                crate::builtin::KieuKhoa::ChiIntStrFloat,
                name,
                span,
            )
        }
        StdId::ListReverse => {
            let mut xs = danh_sach(name, &args[0], 0, span)?.to_vec();
            xs.reverse();
            Ok(Value::list(xs))
        }
        StdId::ListUnique => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            // **Sóng 162 (VD-560)** — trước: quét `out` tuyến tính ⇒ O(n·k). Nay tập "đã thấy"
            // là `VisMap` (chỉ mục băm cho khoá vô hướng; khoá phức tạp vẫn quét tuyến tính bên
            // trong, đúng `eq_value`). `insert` trả `None` ⇔ khoá mới (kể cả `NaN`, không bằng
            // chính nó) ⇒ giữ nguyên thứ tự xuất hiện đầu và ngữ nghĩa cũ.
            let mut da_thay = vis_core::value::VisMap::with_capacity(xs.len().min(1024));
            let mut out: Vec<Value> = Vec::with_capacity(xs.len());
            for x in xs {
                if da_thay.insert(x.clone(), Value::Unit).is_none() {
                    out.push(x.clone());
                }
            }
            Ok(Value::list(out))
        }
        // **ST-774 (VD-808)**: `list.dedup` bỏ phần tử trùng **liền kề**, giữ lần xuất hiện đầu;
        // so bằng `Value::eq_value` (NaN != NaN nên giữ mọi bản, như `list.unique`).
        StdId::ListDedup => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let mut out: Vec<Value> = Vec::with_capacity(xs.len());
            for x in xs {
                let trung = match out.last() {
                    Some(cuoi) => cuoi.eq_value(x),
                    None => false,
                };
                if !trung {
                    out.push(x.clone());
                }
            }
            Ok(Value::list(out))
        }
        StdId::ListConcat => {
            let a = danh_sach(name, &args[0], 0, span)?;
            let b = danh_sach(name, &args[1], 1, span)?;
            let tong = a.len().saturating_add(b.len());
            if tong > MAX_LIST_ELEMS {
                return Err(loi_dich(
                    format!("`{name}`: kết quả quá lớn ({tong} phần tử > 10^7)"),
                    span,
                    vis_diag::MsgId::TooManyElements,
                    [name.to_string(), MAX_LIST_ELEMS.to_string()],
                ));
            }
            let mut out = Vec::with_capacity(tong);
            out.extend_from_slice(a);
            out.extend_from_slice(b);
            Ok(Value::list(out))
        }
        // **VD-270 (flatten)**: nối một cấp, giữ thứ tự; phần tử vốn là list giữ nguyên. Lõi ở `stdlib/flatten.rs`.
        StdId::ListFlatten => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            flatten::goi(name, xs).map_err(|m| loi(m, span))
        }
        StdId::ListChunk => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let n = so(name, &args[1], 1, span)?;
            if n <= 0 {
                return Err(loi(
                    format!("`{name}`: kích thước khối phải ≥ 1, được {n}"),
                    span,
                ));
            }
            let n = usize::try_from(n).unwrap_or(usize::MAX);
            Ok(Value::list(
                xs.chunks(n).map(|c| Value::list(c.to_vec())).collect(),
            ))
        }
        // **VD-270 (chunks-exact)**: nhóm **đúng `n`** phần tử, **bỏ phần dư** cuối (khác
        // `list.chunk` giữ nhóm cuối ngắn). `n <= 0` ⇒ trap `VS0501` kiểm **trước khi chia**
        // (kể cả `xs` rỗng); `n > len`/rỗng ⇒ `[]`. Lõi ở `stdlib/listchunksexact.rs`.
        StdId::ListChunksExact => listchunksexact::goi(name, args, span),
        // **VD-270**: cửa sổ **trượt** độ dài `n`, bước 1 (chồng nhau `n-1` phần tử), theo thứ
        // tự. Khác `list.chunk` (nhóm rời). `n <= 0` ⇒ trap `VS0501` — kiểm **trước** dữ liệu
        // nên `list.windows([], 0)` cũng trap; `n > len(xs)` ⇒ `[]`; `n == len(xs)` ⇒ một cửa
        // sổ; `xs` rỗng (với `n > 0`) ⇒ `[]`.
        StdId::ListWindows => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let n = so(name, &args[1], 1, span)?;
            if n <= 0 {
                return Err(loi(
                    format!("`{name}`: kích thước cửa sổ phải ≥ 1, được {n}"),
                    span,
                ));
            }
            let n = usize::try_from(n).unwrap_or(usize::MAX);
            if n > xs.len() {
                return Ok(Value::list(Vec::new()));
            }
            let so_cua_so = xs.len() - n + 1;
            let tong = so_cua_so.saturating_mul(n);
            if tong > MAX_LIST_ELEMS {
                return Err(loi_dich(
                    format!("`{name}`: kết quả quá lớn ({tong} phần tử > 10^7)"),
                    span,
                    vis_diag::MsgId::TooManyElements,
                    [name.to_string(), MAX_LIST_ELEMS.to_string()],
                ));
            }
            let mut out = Vec::with_capacity(so_cua_so);
            for c in xs.windows(n) {
                out.push(Value::list(c.to_vec()));
            }
            Ok(Value::list(out))
        }
        // **ST-553 (VD-632)**: phần tử đầu/cuối, rỗng ⇒ `None` (không trap).
        StdId::ListFirst | StdId::ListLast => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let v = if name == "list.first" {
                xs.first()
            } else {
                xs.last()
            };
            Ok(Value::opt(v.cloned()))
        }
        // **VD-270 (indexof)**: vị trí **0-based** đầu/cuối theo `eq` cấu trúc (như `==`);
        // không có/`xs` rỗng ⇒ `None`.
        StdId::ListIndexOf | StdId::ListLastIndexOf => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            Ok(indexof::goi(name, xs, &args[1]))
        }
        // **VD-270 (list-contains)**: `true` iff có phần tử `==` `value` — **đúng** phép so
        // cấu trúc của `index_of` (`Value::eq_value`); rỗng/không có ⇒ `false`, không trap.
        // Lõi ở `stdlib/listcontains.rs`.
        StdId::ListContains => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            Ok(listcontains::goi(xs, &args[1]))
        }
        // **VD-270 (binary-search)**: `xs` **đã sắp tăng** theo `cmp_value` (cùng thứ tự
        // `list.sort`/`min`); trả **biên dưới** `Some(vị trí đầu của cụm bằng)` / `None`;
        // không kiểm lại thứ tự, không trap. Lõi ở `stdlib/bisect.rs`.
        StdId::ListBinarySearch => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            Ok(bisect::goi(xs, &args[1]))
        }
        // **ST-518a (VD-611)** — cắt danh sách theo **chỉ số phần tử**, nửa mở `[start, end)`;
        // chỉ số âm tính từ cuối, clamp `0..=len`; `start >= end` ⇒ `[]`. Khác `take/drop`
        // (trap khi âm — VD-582) một cách **có chủ đích**; không đổi danh sách gốc.
        StdId::ListSlice => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let start = chuan_hoa_chi_so(so(name, &args[1], 1, span)?, xs.len());
            let end = chuan_hoa_chi_so(so(name, &args[2], 2, span)?, xs.len());
            let out = if start < end {
                xs[start..end].to_vec()
            } else {
                Vec::new()
            };
            Ok(Value::list(out))
        }
        StdId::ListTake | StdId::ListDrop => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let n = so(name, &args[1], 1, span)?;
            // **Sóng 185 (VD-582)**: `n` âm là lỗi dùng (trap) thay vì kẹp 0 lặng — cùng
            // chính sách biên với `chunk`/`windows` (đồng nhất bảng biên trong SPEC).
            if n < 0 {
                return Err(loi(
                    format!("`{name}`: cần số nguyên không âm, được {n}"),
                    span,
                ));
            }
            let n = usize::try_from(n).unwrap_or(usize::MAX);
            let out: Vec<Value> = if name == "list.take" {
                xs.iter().take(n).cloned().collect()
            } else {
                xs.iter().skip(n).cloned().collect()
            };
            Ok(Value::list(out))
        }
        // **VD-265**: ghép cặp theo vị trí, **dừng ở danh sách ngắn hơn** (zip của Python/
        // Rust); danh sách rỗng ở một bên ⇒ `[]`. Cặp là **list 2 phần tử** (cùng biểu diễn
        // với `enumerate`) để không cần kiểu tuple mới.
        StdId::ListZip => {
            let a = danh_sach(name, &args[0], 0, span)?;
            let b = danh_sach(name, &args[1], 1, span)?;
            Ok(Value::list(
                a.iter()
                    .zip(b.iter())
                    .map(|(x, y)| Value::list(vec![x.clone(), y.clone()]))
                    .collect(),
            ))
        }
        // **VD-265 + ST-1209**: `min`/`max` gộp theo `cmp_value` (cùng thứ tự với `list.sort`);
        // danh sách **rỗng** trả `None` (không trap); phần tử không so được (NaN/kiểu lạ) vẫn
        // là trap như `sort` — không trả kết quả nửa vời.
        StdId::ListMin | StdId::ListMax => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let Some(dau) = xs.first() else {
                return Ok(Value::none());
            };
            if xs.iter().any(|x| x.cmp_value(x).is_none()) {
                return Err(loi(
                    format!("`{name}`: không so được các phần tử (NaN hoặc kiểu chưa có thứ tự)"),
                    span,
                ));
            }
            let mut acc = dau.clone();
            for x in &xs[1..] {
                let Some(ord) = x.cmp_value(&acc) else {
                    return Err(loi(
                        format!(
                            "`{name}`: không so được các phần tử (NaN hoặc kiểu chưa có thứ tự)"
                        ),
                        span,
                    ));
                };
                let chon = if name == "list.min" {
                    ord == std::cmp::Ordering::Less
                } else {
                    ord == std::cmp::Ordering::Greater
                };
                if chon {
                    acc = x.clone();
                }
            }
            Ok(Value::some(acc))
        }
        // **ST-793**: `list.min_max` — cặp `(min, max)` theo cùng `cmp_value`; danh sách **rỗng**
        // trả `None` (khác `min`/`max` trap); phần tử không so được ⇒ `Err` như `min`/`max`.
        StdId::ListMinMax => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let Some(dau) = xs.first() else {
                return Ok(Value::none());
            };
            if xs.iter().any(|x| x.cmp_value(x).is_none()) {
                return Err(loi(
                    format!("`{name}`: không so được các phần tử (NaN hoặc kiểu chưa có thứ tự)"),
                    span,
                ));
            }
            let (mut nho, mut lon) = (dau, dau);
            for x in &xs[1..] {
                match x.cmp_value(nho) {
                    Some(std::cmp::Ordering::Less) => nho = x,
                    Some(_) => {}
                    None => {
                        return Err(loi(
                            format!(
                                "`{name}`: không so được các phần tử (NaN hoặc kiểu chưa có thứ tự)"
                            ),
                            span,
                        ))
                    }
                }
                match x.cmp_value(lon) {
                    Some(std::cmp::Ordering::Greater) => lon = x,
                    Some(_) => {}
                    None => {
                        return Err(loi(
                            format!(
                                "`{name}`: không so được các phần tử (NaN hoặc kiểu chưa có thứ tự)"
                            ),
                            span,
                        ))
                    }
                }
            }
            Ok(Value::some(Value::list(vec![nho.clone(), lon.clone()])))
        }
        // **VD-270 (list-sum-product)**: gộp `list[int]` **trái → phải** bằng `+`/`*` checked;
        // rỗng ⇒ `0`/`1`; tràn ở bất kỳ bước nào ⇒ `VS0507` (không wrap). Lõi ở
        // `stdlib/listmath.rs` — **một** hiện thực cho interp + VM. `xs.sum()` vẫn đi phương
        // thức lõi (đứng trước R5c); với `list[int]` ngữ nghĩa trùng, `list[float]` giữ nguyên.
        StdId::ListSum | StdId::ListProduct => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            listmath::goi(name, xs, span)
        }
        // **VD-270 (list-mean)**: trung bình `list[float]`; rỗng ⇒ `None`; gộp trái→phải
        // `f64` (IEEE: NaN/inf lan truyền, không trap). Lõi `stdlib/listmean.rs`.
        StdId::ListMean => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            listmean::goi(xs, span)
        }
        // **VD-270 (list-median)**: trung vị `list[float]`; rỗng ⇒ `None`; sao chép rồi sắp
        // tăng (`-inf` < hữu hạn < `+inf`), lẻ ⇒ giữa, chẵn ⇒ `(a + b) / 2.0`; có `NaN` ⇒
        // `None` tất định, không trap. Lõi `stdlib/listmedian.rs`.
        StdId::ListMedian => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            listmedian::goi(xs, span)
        }
        // **VD-270 (list-minmax-float)**: nhỏ nhất/lớn nhất `list[float]`; rỗng ⇒ `None`; `NaN`
        // ở bất kỳ vị trí ⇒ `None` tất định (cùng chính sách `median`); `±inf` so bình thường;
        // phần tử bằng nhau (kể cả `±0.0`) giữ **đầu tiên** theo thứ tự danh sách. Lõi
        // `stdlib/listminmaxfloat.rs`; sugar R5c `xs.min_float()`/`xs.max_float()`.
        StdId::ListMinFloat | StdId::ListMaxFloat => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            listminmaxfloat::goi(name, xs, span)
        }
        // **VD-270 (list-sum-float)**: tổng `list[float]`, hạt giống `+0.0` (rỗng ⇒ `0`); cộng
        // trái→phải `f64` (IEEE: NaN/±inf lan truyền, tràn ⇒ ±inf, không trap — kể cả mọi tổng
        // bằng 0 đều `+0.0`). Lõi `stdlib/listsumfloat.rs`; sugar R5c `xs.sum_float()`.
        StdId::ListSumFloat => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            listsumfloat::goi(xs, span)
        }
        // **Sóng 144 (VD-542)** — thống kê nhóm, giữ thứ tự xuất hiện đầu; `NaN` theo hợp đồng
        // `VisMap` (không bằng chính nó nên mỗi lần là entry mới).
        StdId::ListFrequency => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            // **Sóng 162 (VD-560)** — chỉ mục `VisMap` (giá trị = vị trí trong `dem`) thay quét
            // tuyến tính ⇒ O(n) cho khoá vô hướng, vẫn đúng thứ tự xuất hiện đầu và `NaN`.
            let mut chi_muc = vis_core::value::VisMap::new();
            let mut dem: Vec<(Value, i64)> = Vec::new();
            for x in xs {
                if let Some(Value::Int(i)) = chi_muc.get(x) {
                    dem[*i as usize].1 += 1;
                } else {
                    chi_muc.insert(x.clone(), Value::Int(dem.len() as i64));
                    dem.push((x.clone(), 1));
                }
            }
            Ok(Value::map(
                dem.into_iter().map(|(k, n)| (k, Value::Int(n))).collect(),
            ))
        }
        // Khoá nhóm **phải là `str`**; gọi `f` đúng một lần mỗi phần tử; giữ thứ tự khoá xuất
        // hiện đầu (cùng hợp đồng thứ tự chèn của `VisMap`).
        StdId::ListGroupBy => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            // **Sóng 162 (VD-560)** — khoá nhóm là `str`: `HashMap<String, usize>` cho O(1),
            // `nhom` giữ thứ tự xuất hiện đầu như cũ.
            let mut chi_muc: std::collections::HashMap<String, usize> =
                std::collections::HashMap::new();
            let mut nhom: Vec<(String, Vec<Value>)> = Vec::new();
            for x in xs {
                let k = host.call_1(&args[1], x.clone(), span)?;
                let Value::Str(k) = k else {
                    return Err(loi(
                        format!("`{name}`: khoá nhóm phải là `str`, được `{}`", k.show()),
                        span,
                    ));
                };
                match chi_muc.get(&k) {
                    Some(&i) => nhom[i].1.push(x.clone()),
                    None => {
                        chi_muc.insert(k.clone(), nhom.len());
                        nhom.push((k, vec![x.clone()]));
                    }
                }
            }
            Ok(Value::map(
                nhom.into_iter()
                    .map(|(k, v)| (Value::Str(k), Value::list(v)))
                    .collect(),
            ))
        }
        // `f` trả `bool`; kết quả `[đúng, sai]`, giữ thứ tự; gọi `f` đúng một lần mỗi phần tử.
        // **Sóng 154 (VD-552)** — fold **trái**: `f(acc, x)` từng phần tử; rỗng ⇒ `init`;
        // `f` gọi đúng một lần mỗi phần tử, lỗi/trap của `f` lan truyền nguyên vẹn.
        StdId::ListReduce => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let mut acc = args[1].clone();
            for x in xs {
                // **Sóng 157 (VD-555)** — accumulator phải giữ **một** kiểu; lambda chưa chú
                // thích được kiểm ở đây (tyck chỉ kiểm phần đã chú thích).
                let kieu_acc = std::mem::discriminant(&acc);
                let moi = host.call(&args[2], vec![acc, x.clone()], span)?;
                if std::mem::discriminant(&moi) != kieu_acc {
                    return Err(loi(
                        format!(
                            "`{name}`: hàm gộp phải trả cùng kiểu với `init` (`{}`), được `{}`",
                            ten_kieu(&args[1]),
                            ten_kieu(&moi)
                        ),
                        span,
                    ));
                }
                acc = moi;
            }
            Ok(acc)
        }
        // **ST-560 (VD-641)**: `find`/`position`/`any`/`all` — callback `fn(T)->bool`.
        // Gọi **đúng một lần** mỗi phần tử, dừng sớm khi kết quả đã chắc chắn; trap của
        // callback lan truyền nguyên vẹn. `all` rỗng ⇒ `true` (vacuous truth).
        StdId::ListFind | StdId::ListPosition => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            for (i, x) in xs.iter().enumerate() {
                match host.call_1(&args[1], x.clone(), span)? {
                    Value::Bool(true) => {
                        return Ok(if id == StdId::ListFind {
                            Value::some(x.clone())
                        } else {
                            Value::some(Value::Int(i as i64))
                        });
                    }
                    Value::Bool(false) => {}
                    other => {
                        return Err(loi(
                            format!("`{name}`: hàm lọc phải trả `bool`, được `{}`", other.show()),
                            span,
                        ))
                    }
                }
            }
            Ok(Value::none())
        }
        StdId::ListAny | StdId::ListAll => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let dung_moi = id == StdId::ListAll;
            for x in xs.iter() {
                match host.call_1(&args[1], x.clone(), span)? {
                    Value::Bool(b) if b != dung_moi => return Ok(Value::Bool(b)),
                    Value::Bool(_) => {}
                    other => {
                        return Err(loi(
                            format!("`{name}`: hàm lọc phải trả `bool`, được `{}`", other.show()),
                            span,
                        ))
                    }
                }
            }
            Ok(Value::Bool(dung_moi))
        }
        // **ST-564 (VD-642)**: `list.stdev` — độ lệch chuẩn **dân số** (chia `n`), cùng
        // ngũ nghĩa `mean` với IEEE 754; rỗng ⇒ `None`, NaN lan truyền; phần tử lạ ⇒ trap.
        StdId::ListStdev => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            liststdev::goi(xs, span)
        }
        // **ST-567 (VD-646)**: `count`/`take_while`/`drop_while` — callback `fn(T)->bool`;
        // gọi đúng một lần/phần tử; `count` quét hết, hai hàm while dừng ở `false` đầu.
        StdId::ListCount => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let mut n = 0i64;
            for x in xs.iter() {
                match host.call_1(&args[1], x.clone(), span)? {
                    Value::Bool(true) => n += 1,
                    Value::Bool(false) => {}
                    other => {
                        return Err(loi(
                            format!("`{name}`: hàm lọc phải trả `bool`, được `{}`", other.show()),
                            span,
                        ))
                    }
                }
            }
            Ok(Value::Int(n))
        }
        StdId::ListTakeWhile | StdId::ListDropWhile => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let giu_dau = id == StdId::ListDropWhile;
            let mut cat = 0usize;
            while cat < xs.len() {
                match host.call_1(&args[1], xs[cat].clone(), span)? {
                    Value::Bool(true) => cat += 1,
                    Value::Bool(false) => break,
                    other => {
                        return Err(loi(
                            format!("`{name}`: hàm lọc phải trả `bool`, được `{}`", other.show()),
                            span,
                        ))
                    }
                }
            }
            let out = if giu_dau {
                xs[cat..].to_vec()
            } else {
                xs[..cat].to_vec()
            };
            Ok(Value::list(out))
        }
        // **ST-569 (VD-647)**: `min_by`/`max_by` — gọi khoá **một lần**/phần tử, so bằng
        // `cmp_value`; rỗng ⇒ `None`; hoà giữ **phần tử đầu**.
        // **ST-676 (VD-728)**: khoá so sánh được (`int`/`float`/`size`/`duration`/`percent`/
        // `str`/`char`/`bytes`/`path`), cùng chính sách shell `sort_by`; bool/NaN ⇒ `VS0501`.
        StdId::ListMinBy | StdId::ListMaxBy => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let lay_max = id == StdId::ListMaxBy;
            let mut tot: Option<(Value, Value)> = None;
            for x in xs.iter() {
                let k = host.call_1(&args[1], x.clone(), span)?;
                if matches!(k, Value::Bool(_)) || k.cmp_value(&k).is_none() {
                    return Err(loi(
                        format!("`{name}`: khoá không so được: `{}`", k.show()),
                        span,
                    ));
                }
                let thay = match &tot {
                    None => true,
                    Some((_, k_best)) => {
                        // **ST-573 (VD-649)**: khoá khác kiểu (int vs str) không được coi là
                        // hoà — cùng chính sách trap `VS0501` như `list.sort_by`.
                        let Some(ord) = k.cmp_value(k_best) else {
                            return Err(loi(
                                format!("`{name}`: không so được các khoá (khác kiểu hoặc NaN)"),
                                span,
                            ));
                        };
                        if lay_max {
                            ord == std::cmp::Ordering::Greater
                        } else {
                            ord == std::cmp::Ordering::Less
                        }
                    }
                };
                if thay {
                    tot = Some((x.clone(), k));
                }
            }
            Ok(match tot {
                Some((v, _)) => Value::some(v),
                None => Value::none(),
            })
        }
        // **ST-569 (VD-647)**: `remove_at` — trả **danh sách mới** bỏ phần tử tại chỉ số;
        // âm/ngoài biên ⇒ trap `VS0501` (cùng chính sách `take/drop/slice`); gốc không đổi.
        StdId::ListRemoveAt => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let i = so(name, &args[1], 1, span)?;
            let idx = if i >= 0 {
                usize::try_from(i).ok()
            } else {
                None
            };
            let Some(idx) = idx.filter(|&x| x < xs.len()) else {
                return Err(loi_dich(
                    format!("`{name}`: chỉ số {i} ngoài phạm vi (độ dài {})", xs.len()),
                    span,
                    vis_diag::MsgId::IndexOutOfRange,
                    [i.to_string(), xs.len().to_string()],
                ));
            };
            let mut out = xs.to_vec();
            out.remove(idx);
            Ok(Value::list(out))
        }
        StdId::ListPartition => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let mut dung = Vec::new();
            let mut sai = Vec::new();
            for x in xs {
                match host.call_1(&args[1], x.clone(), span)? {
                    Value::Bool(true) => dung.push(x.clone()),
                    Value::Bool(false) => sai.push(x.clone()),
                    other => {
                        return Err(loi(
                            format!("`{name}`: hàm lọc phải trả `bool`, được `{}`", other.show()),
                            span,
                        ))
                    }
                }
            }
            Ok(Value::list(vec![Value::list(dung), Value::list(sai)]))
        }
        // **ST-583 (VD-654)**: `take_last` — `n < 0` trap `VS0501` (như `take`/`drop`),
        // `n == 0` ⇒ `[]`, `n >= len` ⇒ bản sao; trả danh sách mới.
        StdId::ListTakeLast => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let n = so(name, &args[1], 1, span)?;
            if n < 0 {
                return Err(loi(
                    format!("`{name}`: số phần tử `n` phải ≥ 0, được {n}"),
                    span,
                ));
            }
            let Ok(n) = usize::try_from(n) else {
                return Ok(Value::list(xs.to_vec()));
            };
            let bat = xs.len().saturating_sub(n);
            Ok(Value::list(xs[bat..].to_vec()))
        }
        // **ST-585 (VD-656)**: `drop_last` — bỏ `n` phần tử cuối; `n < 0` trap,
        // `n == 0` ⇒ bản sao, `n >= len` ⇒ `[]`.
        StdId::ListDropLast => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let n = so(name, &args[1], 1, span)?;
            if n < 0 {
                return Err(loi(
                    format!("`{name}`: số phần tử `n` phải ≥ 0, được {n}"),
                    span,
                ));
            }
            let Ok(n) = usize::try_from(n) else {
                return Ok(Value::list(Vec::new()));
            };
            let giu = xs.len().saturating_sub(n);
            Ok(Value::list(xs[..giu].to_vec()))
        }
        // **ST-585 (VD-656)**: `split_at` — `0..=len` hợp lệ, âm/vượt trap `VS0501`;
        // trả `[trái, phải]`, cả hai là danh sách mới.
        StdId::ListSplitAt => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let i = so(name, &args[1], 1, span)?;
            let i_raw = i;
            let Ok(i) = usize::try_from(i_raw) else {
                return Err(loi_dich(
                    format!("`{name}`: chỉ số ngoài phạm vi (độ dài {})", xs.len()),
                    span,
                    vis_diag::MsgId::IndexOutOfRange,
                    [i_raw.to_string(), xs.len().to_string()],
                ));
            };
            if i > xs.len() {
                return Err(loi_dich(
                    format!("`{name}`: chỉ số {i} ngoài phạm vi (độ dài {})", xs.len()),
                    span,
                    vis_diag::MsgId::IndexOutOfRange,
                    [(i as i64).to_string(), xs.len().to_string()],
                ));
            }
            Ok(Value::list(vec![
                Value::list(xs[..i].to_vec()),
                Value::list(xs[i..].to_vec()),
            ]))
        }
        // **ST-585 (VD-656)**: `repeat` — `n < 0` trap; cap `len * n ≤ 10^7` phần tử
        // (như `str.repeat`) để không cấp phát khổng lồ.
        StdId::ListRepeat => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let n = so(name, &args[1], 1, span)?;
            if n < 0 {
                return Err(loi(
                    format!("`{name}`: số lần lặp phải ≥ 0, được {n}"),
                    span,
                ));
            }
            // **ST-1245**: rỗng lặp bao nhiêu lần cũng rỗng — tránh vòng `for _ in 0..n`
            // treo với `n` khổng lồ (tong = 0 vẫn lọt trần `len * n`).
            if xs.is_empty() {
                return Ok(Value::list(Vec::new()));
            }
            let Ok(n) = usize::try_from(n) else {
                return Err(loi_dich(
                    format!("`{name}`: kết quả quá lớn"),
                    span,
                    vis_diag::MsgId::TooManyElements,
                    [name.to_string(), "10000000".to_string()],
                ));
            };
            let tong = xs.len().saturating_mul(n);
            if tong > 10_000_000 {
                return Err(loi_dich(
                    format!("`{name}`: kết quả quá lớn ({tong} phần tử > 10^7)"),
                    span,
                    vis_diag::MsgId::TooManyElements,
                    [name.to_string(), "10000000".to_string()],
                ));
            }
            let mut out = Vec::with_capacity(tong);
            for _ in 0..n {
                out.extend_from_slice(xs);
            }
            Ok(Value::list(out))
        }
        // **ST-575 (VD-650)**: `sum_by` — cộng khoá `int` có kiểm tràn (`VS0507`),
        // khoá khác `int` ⇒ trap `VS0501`; rỗng ⇒ `0`.
        StdId::ListSumBy => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let mut acc: i64 = 0;
            for (i, x) in xs.iter().enumerate() {
                let k = host.call_1(&args[1], x.clone(), span)?;
                let Value::Int(n) = k else {
                    return Err(loi_dich(
                        format!("`{name}`: khoá phần tử {i} phải `int`, được `{}`", k.show()),
                        span,
                        vis_diag::MsgId::ArgTypeMismatch,
                        [
                            name.to_string(),
                            (i + 1).to_string(),
                            "int".to_string(),
                            k.show(),
                        ],
                    ));
                };
                acc = acc.checked_add(n).ok_or_else(|| {
                    use crate::codes::OVERFLOW;
                    Abort::Trap(
                        Trap::new(
                            OVERFLOW,
                            format!("`{name}`: tràn i64 khi cộng dồn (VD-650)"),
                            span,
                        )
                        .dich(vis_diag::MsgId::OverflowI64, []),
                    )
                })?;
            }
            Ok(Value::Int(acc))
        }
        // **ST-575 (VD-650)**: `insert` — trả danh sách mới chèn trước `i`;
        // `0..=len` hợp lệ (`i == len` nối cuối), âm/vượt ⇒ trap `VS0501`; gốc không đổi.
        StdId::ListInsert => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let i = so(name, &args[1], 1, span)?;
            // `i64 -> usize` phải kiểm trước khi ép: trên nền 32-bit `as` cắt bit.
            let i_raw = i;
            let Ok(i) = usize::try_from(i_raw) else {
                return Err(loi_dich(
                    format!("`{name}`: chỉ số ngoài phạm vi (độ dài {})", xs.len()),
                    span,
                    vis_diag::MsgId::IndexOutOfRange,
                    [i_raw.to_string(), xs.len().to_string()],
                ));
            };
            if i > xs.len() {
                return Err(loi_dich(
                    format!("`{name}`: chỉ số {i} ngoài phạm vi (độ dài {})", xs.len()),
                    span,
                    vis_diag::MsgId::IndexOutOfRange,
                    [(i as i64).to_string(), xs.len().to_string()],
                ));
            }
            let mut out = xs.to_vec();
            out.insert(i, args[2].clone());
            Ok(Value::list(out))
        }
        _ => unreachable!("dispatch::list::goi chỉ nhận StdId::List*"),
    }
}
