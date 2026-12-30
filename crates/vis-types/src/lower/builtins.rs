// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-868 (VD-894)** — tách phần khai báo dựng sẵn (`Show`/`Error`, `Json`, `Error`,
//! `SqlValue`, `RowSet`, `Span`) khỏi `co_so.rs` để giữ R1-mềm ≤ 1000 dòng.

use super::*;

impl<'a> Lowerer<'a> {
    /// **ST-1417** — giá trị mặc định HIR cho trường bản ghi dựng sẵn (hiện chỉ `Error.kind`
    /// = `"error"` và `Error.code` = `""`). `None` nếu trường không có mặc định dựng sẵn.
    pub(crate) fn mac_dinh_truong_dung_san(
        &self,
        ten: &str,
        truong: &str,
        span: Span,
    ) -> Option<HExpr> {
        let text = match (ten, truong) {
            ("Error", "kind") => "\"error\"",
            ("Error", "code") => "\"\"",
            _ => return None,
        };
        Some(HExpr::Lit {
            lit: vis_hir::hir::Lit {
                kind: LitKind::Str,
                text: text.to_string(),
            },
            ty: Type::Str,
            span,
        })
    }

    /// **VD-258** — trait `Show`/`Error` dựng sẵn, có ở **mọi** tệp (kể cả đơn vị đa tệp đã
    /// dựng bảng kiểu ở tệp trước). Chỉ thêm một lần cho mỗi `Lowerer`.
    pub(crate) fn declare_builtin_traits(&mut self) {
        let error_id = self
            .rec_names
            .iter()
            .find(|(n, _)| n == "Error")
            .map(|(_, id)| *id)
            .unwrap_or(RecId(0));
        let span_id = self
            .rec_names
            .iter()
            .find(|(n, _)| n == "Span")
            .map(|(_, id)| *id)
            .unwrap_or(RecId(2));
        if !self.traits.iter().any(|t| t.name == "Show") {
            self.traits.push(TraitSig {
                name: "Show".into(),
                supertraits: Vec::new(),
                methods: vec![("show".into(), 1, Type::Str, vec![Type::Error], false, false)],
                bodies: Vec::new(),
                vis: Visibility::Public,
                cung_goi: true,
            });
        }
        // **ST-1388 (0.13-2a, ADR-038)**: trait chuẩn cho `derives Default/Ord/Hash` + `impl` tay.
        if !self.traits.iter().any(|t| t.name == "Default") {
            self.traits.push(TraitSig {
                name: "Default".into(),
                supertraits: Vec::new(),
                methods: vec![("default".into(), 0, Type::Error, Vec::new(), false, false)],
                bodies: Vec::new(),
                vis: Visibility::Public,
                cung_goi: true,
            });
        }
        if !self.traits.iter().any(|t| t.name == "Ord") {
            self.traits.push(TraitSig {
                name: "Ord".into(),
                supertraits: Vec::new(),
                methods: vec![(
                    "cmp".into(),
                    2,
                    Type::Int,
                    vec![Type::Error, Type::Error],
                    false,
                    false,
                )],
                bodies: Vec::new(),
                vis: Visibility::Public,
                cung_goi: true,
            });
        }
        if !self.traits.iter().any(|t| t.name == "Hash") {
            self.traits.push(TraitSig {
                name: "Hash".into(),
                supertraits: Vec::new(),
                methods: vec![("hash".into(), 1, Type::Int, vec![Type::Error], false, false)],
                bodies: Vec::new(),
                vis: Visibility::Public,
                cung_goi: true,
            });
        }
        if !self.traits.iter().any(|t| t.name == "Error") {
            self.traits.push(TraitSig {
                name: "Error".into(),
                supertraits: vec!["Show".into()],
                methods: vec![
                    (
                        "message".into(),
                        1,
                        Type::Str,
                        vec![Type::Error],
                        false,
                        false,
                    ),
                    (
                        "source".into(),
                        1,
                        Type::Opt(Box::new(Type::Record(error_id))),
                        vec![Type::Error],
                        false,
                        false,
                    ),
                    (
                        "span".into(),
                        1,
                        Type::Opt(Box::new(Type::Record(span_id))),
                        vec![Type::Error],
                        false,
                        false,
                    ),
                ],
                bodies: Vec::new(),
                vis: Visibility::Public,
                cung_goi: true,
            });
        } else {
            // ST-410d: cập nhật id khi Error/Span đã được dựng (trường hợp .vish/prelude).
            for t in &mut self.traits {
                if t.name == "Error" {
                    for (name, _, ty, _, _, _) in &mut t.methods {
                        if name == "source" {
                            *ty = Type::Opt(Box::new(Type::Record(error_id)));
                        } else if name == "span" {
                            *ty = Type::Opt(Box::new(Type::Record(span_id)));
                        }
                    }
                }
            }
        }
    }

    /// **VD-222 (điểm 1–4; uỷ quyền A0-proxy)** — dựng sẵn kiểu dựng trước item người dùng:
    /// trait `Show`/`Error`, enum `Json`, bản ghi `Error`. Id ổn định: `EnumId(0) = Json`,
    /// `RecId(0) = Error` (bảng được dựng mới ở mỗi đơn vị biên dịch & được chèn trong cùng lượt).
    /// Người dùng khai trùng tên ⇒ `VS0302` (khai báo trước — VD-204 mở rộng).
    pub(crate) fn declare_kieu_dung_san(&mut self) {
        // **VD-258**: trait dựng sẵn phải có ở **mọi** tệp, kể cả tệp thứ 2+ (bảng kiểu dùng
        // chung đã có `Json`). Trước đây nhánh early-return bỏ qua `Show`/`Error` ⇒ `impl Show`
        // trong module thứ hai báo `VS0403` oan.
        self.declare_builtin_traits();
        if self.tbl.enums().iter().any(|e| e.name == "Json") {
            // **Đơn vị đa tệp** (ST-25): bảng kiểu **dùng chung** — tệp đầu đã dựng Json/SqlValue/
            // Error/RowSet ⇒ id ổn định. Tệp này phải **dựng lại bảng tên** của chính nó (mỗi tệp
            // một `Lowerer`), nếu không tên dựng sẵn chỉ tra được trong tệp đầu.
            const BUILTIN_ENUMS: [&str; 2] = ["Json", "SqlValue"];
            const BUILTIN_RECS: [&str; 6] = [
                "Error",
                "RowSet",
                "Span",
                "ProcOut",
                "Decimal",
                "MultipartPart",
            ];
            for (i, e) in self.tbl.enums().iter().enumerate() {
                if !BUILTIN_ENUMS.contains(&e.name.as_str()) {
                    continue;
                }
                if self.enum_names.iter().any(|(n, _)| *n == e.name) {
                    continue;
                }
                let id = EnumId(i as u32);
                self.enum_names.push((e.name.clone(), id));
                for (j, v) in e.variants.iter().enumerate() {
                    self.variant_index.push((v.name.clone(), id, j));
                }
            }
            for (i, r) in self.tbl.recs().iter().enumerate() {
                if let Some(n) = r.name.as_deref() {
                    if BUILTIN_RECS.contains(&n) && !self.rec_names.iter().any(|(rn, _)| rn == n) {
                        self.rec_names.push((n.to_string(), RecId(i as u32)));
                    }
                }
            }
            // ST-410d: đồng bộ lại id Error/Span cho trait Error trên đường đa-tệp.
            self.declare_builtin_traits();
            return;
        }
        let span0 = Span::new(0, 0);
        // --- enum `Json` (VD-222 điểm 4): Null/Bool/Num/Str/Arr/Obj ---
        let json_id = EnumId(self.tbl.enums().len() as u32);
        self.tbl.push_enum(EnumDef {
            name: "Json".into(),
            variants: vec![
                VariantDef {
                    name: "Null".into(),
                    fields: vec![],
                    span: span0,
                },
                VariantDef {
                    name: "Bool".into(),
                    fields: vec![FieldDef {
                        name: "v".into(),
                        ty: Type::Bool,
                        span: span0,
                        has_default: false,
                    }],
                    span: span0,
                },
                // **`{error}`** — `Num` giữ cả `int` và `float` (VD-204: "Num payload {error}";
                // dữ liệu thô ở runtime là `Value::Int`/`Value::Float` bóc bởi `stdlib`).
                VariantDef {
                    name: "Num".into(),
                    fields: vec![FieldDef {
                        name: "v".into(),
                        ty: Type::Error,
                        span: span0,
                        has_default: false,
                    }],
                    span: span0,
                },
                VariantDef {
                    name: "Str".into(),
                    fields: vec![FieldDef {
                        name: "v".into(),
                        ty: Type::Str,
                        span: span0,
                        has_default: false,
                    }],
                    span: span0,
                },
                VariantDef {
                    name: "Arr".into(),
                    fields: vec![FieldDef {
                        name: "v".into(),
                        ty: Type::List(Box::new(Type::Enum(json_id))),
                        span: span0,
                        has_default: false,
                    }],
                    span: span0,
                },
                VariantDef {
                    name: "Obj".into(),
                    fields: vec![FieldDef {
                        name: "v".into(),
                        ty: Type::Map(Box::new(Type::Str), Box::new(Type::Enum(json_id))),
                        span: span0,
                        has_default: false,
                    }],
                    span: span0,
                },
            ],
            span: span0,
        });
        self.enum_names.push(("Json".into(), json_id));
        // ctor trần `Null`/`Num`… (như `Some`/`Ok`)
        for (i, n) in ["Null", "Bool", "Num", "Str", "Arr", "Obj"]
            .iter()
            .enumerate()
        {
            self.variant_index.push(((*n).to_string(), json_id, i));
        }
        // --- bản ghi `Error` (VD-222/410b): `source: Error?` đệ quy; `span: Span?` ---
        // ST-410d: trên .vish có thể có prelude record trước, nên Span không cố định = 2.
        let error_id = RecId(self.tbl.recs().len() as u32);
        let span_id = RecId(error_id.0 + 2);
        self.tbl.push_rec(RecDef {
            name: Some("Error".into()),
            fields: vec![
                FieldDef {
                    name: "message".into(),
                    ty: Type::Str,
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "source".into(),
                    ty: Type::Opt(Box::new(Type::Record(error_id))),
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "span".into(),
                    ty: Type::Opt(Box::new(Type::Record(span_id))),
                    span: span0,
                    has_default: false,
                },
                // **ST-1417 (0.15-1C)**: `kind`/`code` máy đọc được, có mặc định để giữ
                // tương thích cú pháp `Error(message:, source:, span:)` cũ.
                FieldDef {
                    name: "kind".into(),
                    ty: Type::Str,
                    span: span0,
                    has_default: true,
                },
                FieldDef {
                    name: "code".into(),
                    ty: Type::Str,
                    span: span0,
                    has_default: true,
                },
            ],
            span: span0,
            anonymous: false,
        });
        self.rec_names.push(("Error".into(), error_id));
        // **VD-241 (Gate 1, 2026-11-19)** — `std.sqlite` MVP: enum `SqlValue` (`EnumId(1)`) và
        // bản ghi `RowSet` (`RecId(1)`). **Không** vào prelude toàn cục theo nghĩa API: tên chỉ
        // **hiện ra** khi tệp `use std/sqlite` (hạ gate ở `named_type`/`ctor`; pattern **không**
        // gate — xem §2 hợp đồng VD-241, pattern là theo scrutinee). `Value::Enum`/`Value::Record`
        // sẵn có — **không** thêm variant ABI, không thêm opcode.
        let sqlvalue_id = EnumId(self.tbl.enums().len() as u32);
        self.tbl.push_enum(EnumDef {
            name: "SqlValue".into(),
            variants: vec![
                VariantDef {
                    name: "Null".into(),
                    fields: vec![],
                    span: span0,
                },
                VariantDef {
                    name: "Integer".into(),
                    fields: vec![FieldDef {
                        name: "v".into(),
                        ty: Type::Int,
                        span: span0,
                        has_default: false,
                    }],
                    span: span0,
                },
                VariantDef {
                    name: "Real".into(),
                    fields: vec![FieldDef {
                        name: "v".into(),
                        ty: Type::Float,
                        span: span0,
                        has_default: false,
                    }],
                    span: span0,
                },
                VariantDef {
                    name: "Text".into(),
                    fields: vec![FieldDef {
                        name: "v".into(),
                        ty: Type::Str,
                        span: span0,
                        has_default: false,
                    }],
                    span: span0,
                },
                VariantDef {
                    name: "Blob".into(),
                    fields: vec![FieldDef {
                        name: "v".into(),
                        ty: Type::Bytes,
                        span: span0,
                        has_default: false,
                    }],
                    span: span0,
                },
            ],
            span: span0,
        });
        self.enum_names.push(("SqlValue".into(), sqlvalue_id));
        // **`Null` lặp với `Json.Null`**: `find` trả về khớp **đầu** (Json) ở mọi chỗ tìm theo
        // tên trần ⇒ constructor trần `Null` giữ nghĩa `Json.Null`; dựng `SqlValue.Null` qua
        // đường ctor **có tiền tố enum** (`SqlValue.Null`, `SqlValue.Integer(1)`…).
        for (i, n) in ["Null", "Integer", "Real", "Text", "Blob"]
            .iter()
            .enumerate()
        {
            self.variant_index.push(((*n).to_string(), sqlvalue_id, i));
        }
        // --- bản ghi `RowSet`: `columns` theo thứ tự chọn (trùng tên giữ nguyên), `rows` theo cùng thứ tự cột ---
        let rowset_id = RecId(self.tbl.recs().len() as u32);
        self.tbl.push_rec(RecDef {
            name: Some("RowSet".into()),
            fields: vec![
                FieldDef {
                    name: "columns".into(),
                    ty: Type::List(Box::new(Type::Str)),
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "rows".into(),
                    ty: Type::List(Box::new(Type::List(Box::new(Type::Enum(sqlvalue_id))))),
                    span: span0,
                    has_default: false,
                },
            ],
            span: span0,
            anonymous: false,
        });
        self.rec_names.push(("RowSet".into(), rowset_id));
        // --- bản ghi `Span` (ST-410b, ADR-014 Pha 2A): SAU RowSet => RecId(error_id+2) ổn định ---
        let span_rec_id = RecId(self.tbl.recs().len() as u32);
        debug_assert_eq!(span_rec_id, span_id, "Span phải ngay sau RowSet");
        self.tbl.push_rec(RecDef {
            name: Some("Span".into()),
            fields: vec![
                FieldDef {
                    name: "file".into(),
                    ty: Type::Str,
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "line".into(),
                    ty: Type::Int,
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "col".into(),
                    ty: Type::Int,
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "end_line".into(),
                    ty: Type::Int,
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "end_col".into(),
                    ty: Type::Int,
                    span: span0,
                    has_default: false,
                },
            ],
            span: span0,
            anonymous: false,
        });
        self.rec_names.push(("Span".into(), span_rec_id));
        // --- **ST-873 (VD-896)** — bản ghi dựng sẵn `ProcOut`: `code: int, stdout: str, stderr: str`.
        // Đặt SAU `Span` để giữ nguyên `RecId(0..=2)` đã đóng băng; `Ty::ProcOut` = `RecId(3)`.
        let procout_id = RecId(self.tbl.recs().len() as u32);
        // Trên `.vis` (không prelude): RecId(3) ổn định sau Error/RowSet/Span. Trên `.vish`,
        // `declare_kieu_dung_san` được gọi trước `dang_ky_prelude` nên cũng giữ RecId(3).
        debug_assert_eq!(procout_id, RecId(3), "ProcOut phải có RecId 3 ổn định");
        self.tbl.push_rec(RecDef {
            name: Some("ProcOut".into()),
            fields: vec![
                FieldDef {
                    name: "code".into(),
                    ty: Type::Int,
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "stdout".into(),
                    ty: Type::Str,
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "stderr".into(),
                    ty: Type::Str,
                    span: span0,
                    has_default: false,
                },
            ],
            span: span0,
            anonymous: false,
        });
        self.rec_names.push(("ProcOut".into(), procout_id));
        // --- **ST-1706 (v0.91.0, VD-1207)** — bản ghi dựng sẵn `Decimal`: `mantissa: int,
        // scale: int` (giá trị `mantissa / 10^scale`, scale `0..=18`). Đặt sau `ProcOut` để giữ
        // `RecId(0..=3)` đóng băng; `Ty::Decimal` = `RecId(4)`.
        let decimal_id = RecId(self.tbl.recs().len() as u32);
        debug_assert_eq!(decimal_id, RecId(4), "Decimal phải có RecId 4 ổn định");
        self.tbl.push_rec(RecDef {
            name: Some("Decimal".into()),
            fields: vec![
                FieldDef {
                    name: "mantissa".into(),
                    ty: Type::Int,
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "scale".into(),
                    ty: Type::Int,
                    span: span0,
                    has_default: false,
                },
            ],
            span: span0,
            anonymous: false,
        });
        self.rec_names.push(("Decimal".into(), decimal_id));
        // --- **ST-1707 (v0.91.0, VD-1208)** — bản ghi dựng sẵn `MultipartPart`:
        // `name: str, filename: str, content_type: str, body: bytes`; `Ty::MultipartPart` =
        // `RecId(5)`.
        let multipart_id = RecId(self.tbl.recs().len() as u32);
        debug_assert_eq!(
            multipart_id,
            RecId(5),
            "MultipartPart phải có RecId 5 ổn định"
        );
        self.tbl.push_rec(RecDef {
            name: Some("MultipartPart".into()),
            fields: vec![
                FieldDef {
                    name: "name".into(),
                    ty: Type::Str,
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "filename".into(),
                    ty: Type::Str,
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "content_type".into(),
                    ty: Type::Str,
                    span: span0,
                    has_default: false,
                },
                FieldDef {
                    name: "body".into(),
                    ty: Type::Bytes,
                    span: span0,
                    has_default: false,
                },
            ],
            span: span0,
            anonymous: false,
        });
        self.rec_names.push(("MultipartPart".into(), multipart_id));
        // ST-410d: trait Error đã được dựng trước khi biết id thật (trường hợp .vish).
        self.declare_builtin_traits();
    }
}
