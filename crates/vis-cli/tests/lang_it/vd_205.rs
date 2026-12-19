// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-205 / R4a (VD-187, VD-222 uỷ quyền A0-proxy 18/11/2026)** — `Error` bản ghi dựng sẵn +
//! `Json` enum dựng sẵn + trait `Error: Show` (ba phương thức) + `json.decode → Result[Json, Error]`.
//!
//! Mọi ca chạy **cả hai đường** (interp + VM) — byte stdout/stderr và exit code khớp nhau.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

/// **VD-241 §7 (2026-11-19)** — tên tệp phải hợp lệ trên **mọi** nền: thay mọi ký tự không
/// phải `[-a-z0-9_]` thành `_` (tag như `mx_int??` có `?` — Windows `os error 123`).
fn tag_sach(t: &str) -> String {
    t.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn tam(tag: &str) -> PathBuf {
    let tag = tag_sach(tag);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-vd205-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay_ca_hai(tag: &str, src: &str) -> [(u32, String, String); 2] {
    let d = tam(tag);
    let p = d.join(format!("{}.vis", tag_sach(tag)));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp tạm");
    let mo = |extra: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.arg("run").arg("--no-strict-caps").arg("--no-cache");
        c.args(extra);
        c.arg(&p);
        let o = c.output().expect("chạy vis run");
        (
            o.status.code().unwrap_or(-1) as u32,
            String::from_utf8_lossy(&o.stdout).to_string(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    let a = mo(&["--interp"]);
    let b = mo(&[]);
    let _ = std::fs::remove_dir_all(&d);
    [a, b]
}

/// (1) `json.decode` trả `Result[Json, Error]`; `match` trên `Arr` in đúng.
#[test]
fn decode_ok_match_json_arr() {
    let [a, b] = chay_ca_hai(
        "arr",
        "use std/json\nfn main() -> ():\n    match json.decode(\"[1, \\\"x\\\"]\"):\n        Ok(j):\n            match j:\n                Arr(_): print(\"arr\")\n                _: print(\"other\")\n        Err(_):\n            print(\"E\")\n",
    );
    assert_eq!(a.0, 0, "interp: {}", a.2);
    assert_eq!(a.1, "arr\n");
    assert_eq!(b.0, 0, "vm: {}", b.2);
    assert_eq!(b.1, "arr\n");
    assert_eq!(a.1, b.1, "hai đường phải cùng byte");
}

/// (2) `Null`/`Bool`/`Num` phân biệt trên `match`, cả hai đường.
#[test]
fn decode_null_bool_num() {
    for (json, mong) in [("null", "null"), ("true", "bool"), ("1.5", "num")] {
        let src = format!(
            "use std/json\nfn main() -> ():\n    match json.decode(\"{json}\"):\n        Ok(j):\n            match j:\n                Null: print(\"null\")\n                Bool(_): print(\"bool\")\n                Num(_): print(\"num\")\n                Str(_): print(\"str\")\n                Arr(_): print(\"arr\")\n                Obj(_): print(\"obj\")\n        Err(e):\n            print(e.message)\n"
        );
        let [a, b] = chay_ca_hai("scalar", &src);
        assert_eq!(a.1, format!("{mong}\n"), "interp json={json}: {a:?}");
        assert_eq!(b.1, a.1, "vm khác byte: {b:?}");
    }
}

/// (3) `json.decode` lỗi: `e.message` chứa byte offset; `print(e)` chỉ in `{message}`;
/// `e.source`/`e.span` là `None`.
#[test]
fn decode_err_ban_ghi_error() {
    let [a, b] = chay_ca_hai(
        "err",
        "use std/json\nfn main() -> ():\n    match json.decode(\"nul\"):\n        Ok(_):\n            print(\"o\")\n        Err(e):\n            print(e)\n            print(e.message)\n            match e.source:\n                Some(_): print(\"s\")\n                None: print(\"none-source\")\n            match e.span:\n                Some(_): print(\"sp\")\n                None: print(\"none-span\")\n",
    );
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "{r:?}");
        assert!(r.1.contains("JSON không hợp lệ ở byte 0"), "{r:?}");
        assert!(r.1.contains("none-source"), "{r:?}");
        assert!(r.1.contains("none-span"), "{r:?}");
        // `print(e)` in **thanh gọn** = chỉ message — không bọc `Error(...)` ở dòng đó.
        assert!(!r.1.contains("Error("), "bản ghi in gọn: {r:?}");
    }
    assert_eq!(a.1, b.1, "hai đường phải cùng byte");
}

/// (4) Bản ghi `Error` dựng sẵn có **đủ 3 trường** (`message`, `source: Error?`, `span: Span?`).
/// **ST-410b**: `span` đổi từ `str?` sang `Span?`.
#[test]
fn error_record_co_du_truong() {
    let [a, b] = chay_ca_hai(
        "fields",
        "use std/json\nfn main() -> ():\n    match json.decode(\"nul\"):\n        Ok(_): print(\"o\")\n        Err(e):\n            let m: str = e.message\n            let _s: Error? = e.source\n            let _p: Span? = e.span\n            print(\"fields-ok\")\n",
    );
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "{r:?}");
        assert_eq!(r.1, "fields-ok\n");
    }
}

/// (ST-410b/5a) Tạo `Span` & `Error` có `span: Some(Span(...))`, đọc field và `to_str()`.
#[test]
fn error_span_co_cau_truc_va_to_str() {
    let [a, b] = chay_ca_hai(
        "span_ok",
        "fn main() -> ():\n    let sp = Span(file: \"app.vis\", line: 10, col: 4, end_line: 10, end_col: 9)\n    let e = Error(message: \"boom\", source: None, span: Some(sp))\n    let f: str = e.span?.file ?? \"\"\n    let l: int = e.span?.line ?? 0\n    let s: str = e.span?.to_str() ?? \"\"\n    print(f)\n    print(l)\n    print(s)\n",
    );
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "{r:?}");
        assert_eq!(r.1, "app.vis\n10\napp.vis:10:4\n");
    }
    assert_eq!(a.1, b.1);
}

/// (ST-410b/5b) `Error` với `span: None` => `e.span?.to_str()` == None.
#[test]
fn error_span_none_to_str() {
    let [a, b] = chay_ca_hai(
        "span_none",
        "fn main() -> ():\n    let e = Error(message: \"x\", source: None, span: None)\n    match e.span?.to_str():\n        Some(_): print(\"some\")\n        None: print(\"none\")\n",
    );
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "{r:?}");
        assert_eq!(r.1, "none\n");
    }
    assert_eq!(a.1, b.1);
}

/// (ST-410b/5c) Gán `span: Some("chuỗi cũ")` vào `Error` => tyck từ chối VS0412.
#[test]
fn error_span_chuoi_cu_bi_tu_choi() {
    let [a, b] = chay_ca_hai(
        "span_bad",
        "fn main() -> ():\n    let e = Error(message: \"x\", source: None, span: Some(\"a:1:1\"))\n    print(e.message)\n",
    );
    for r in [&a, &b] {
        assert_ne!(r.0, 0, "phải từ chối span chuỗi: {r:?}");
        assert!(r.2.contains("VS0412"), "phải báo VS0412: {r:?}");
    }
}

/// (ST-410b/5d) `json.encode(err)` xuất object span cấu trúc (hoặc null).
#[test]
fn json_encode_error_span_co_cau_truc() {
    let [a, b] = chay_ca_hai(
        "span_json",
        "use std/json\nfn main() -> ():\n    let sp = Span(file: \"f.vis\", line: 1, col: 2, end_line: 1, end_col: 3)\n    let e = Error(message: \"m\", source: None, span: Some(sp))\n    let s = json.encode(e) else err:\n        print(\"E\")\n        return\n    print(s.contains(\"\\\"file\\\":\\\"f.vis\\\"\"))\n    print(s.contains(\"\\\"line\\\":1\"))\n    let e2 = Error(message: \"m2\", source: None, span: None)\n    let s2 = json.encode(e2) else err:\n        print(\"E\")\n        return\n    print(s2.contains(\"\\\"span\\\":null\"))\n",
    );
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "{r:?}");
        assert_eq!(r.1, "true\ntrue\ntrue\n");
    }
    assert_eq!(a.1, b.1);
}

/// (ST-410b/5e) `impl Error` cho kiểu người dùng với `fn span(self) -> Span?`.
#[test]
fn impl_error_span_tra_span() {
    let [a, b] = chay_ca_hai(
        "impl_span",
        "type MyE:\n    msg: str\n\nimpl Show for MyE:\n    fn show(self) -> str:\n        self.msg\n\nimpl Error for MyE:\n    fn message(self) -> str:\n        self.msg\n    fn source(self) -> Error?:\n        None\n    fn span(self) -> Span?:\n        Some(Span(file: \"m.vis\", line: 3, col: 1, end_line: 3, end_col: 2))\n\nfn lay(e: MyE) -> str:\n    match e.span():\n        Some(sp): sp.to_str()\n        None: \"none\"\n\nfn main() -> ():\n    let e = MyE(msg: \"x\")\n    print(lay(e))\n",
    );
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "{r:?}");
        assert_eq!(r.1, "m.vis:3:1\n");
    }
    assert_eq!(a.1, b.1);
}

/// (5) `Json`, `Error`, `AnyError` là **tên dự trữ** — người dùng không khai lại được (`VS0302`).
#[test]
fn ten_dun_san_du_bi_vs0302() {
    for src in [
        "type Json:\n    x: int\nfn main() -> ():\n    print(1)\n",
        "type Error:\n    x: int\nfn main() -> ():\n    print(1)\n",
        "enum Json:\n    A\nfn main() -> ():\n    print(1)\n",
        "type AnyError:\n    x: int\nfn main() -> ():\n    print(1)\n",
    ] {
        let d = tam("reserved");
        let p = d.join("reserved.vis");
        std::fs::write(
            &p,
            format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
        )
        .expect("ghi");
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("check")
            .arg(&p)
            .output()
            .expect("vis check");
        let tho = String::from_utf8_lossy(&o.stdout).to_string();
        assert_eq!(o.status.code().unwrap_or(-1), 1);
        assert!(tho.contains("VS0302"), "không có VS0302: {tho}");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// (6) `AnyError` đã là **alias của bản ghi `Error` (RecId(0))** (VD-231, A0 2026-11-19) —
/// `fn f() -> Result[int, AnyError]` compile sạch. Chấm dứt `{error}` poison.
#[test]
fn anyerror_la_alias_error() {
    let [a, b] = chay_ca_hai(
        "anyerr",
        "fn f() -> Result[int, AnyError]:\n    Ok(7)\nfn main() -> ():\n    match f():\n        Ok(n): print(n)\n        Err(_): print(\"e\")\n",
    );
    assert_eq!(a.0, 0, "interp: {}\n{}", a.1, a.2);
    assert_eq!(b.0, 0, "vm: {}\n{}", b.1, b.2);
    assert_eq!(a.1, "7\n");
}

/// (9) **VD-231** — gán sai kiểu vào biến `AnyError` phải ra lỗi kiểu (`VS0412`); không bị
/// poison nuốt nữa. Trước VD-231: `let x: AnyError = 42` → "kiểu không tồn tại"/nuốt tĩnh.
#[test]
fn anyerror_bao_sai_kieu() {
    for src in [
        "fn main() -> ():\n    let x: AnyError = 42\n    print(x)\n",
        "fn main() -> ():\n    let x: AnyError = Some(1)\n    print(x)\n",
        "fn main() -> ():\n    let x: AnyError = true\n    print(x)\n",
    ] {
        let d = tam("anyerrbad");
        let p = d.join("anyerrbad.vis");
        std::fs::write(
            &p,
            format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
        )
        .expect("ghi");
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("check")
            .arg(&p)
            .output()
            .expect("vis check");
        let tho = String::from_utf8_lossy(&o.stdout).to_string();
        assert_ne!(
            o.status.code().unwrap_or(-1),
            0,
            "check phải đỏ cho: {src}\n{tho}"
        );
        assert!(tho.contains("VS0412"), "phải VS0412; {tho}");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// (7) `impl Error` thiếu phương thức ⇒ `VS0403`; đủ ba + `impl Show` ⇒ chạy được.
#[test]
fn impl_error_thieu_phuong_thuc_bao_vs0403() {
    let src = "type Hop:\n    x: int\n\nimpl Show for Hop:\n    fn show(self) -> str:\n        \"hop\"\n\nimpl Error for Hop:\n    fn message(self) -> str:\n        \"m\"\n\nfn main() -> ():\n    print(1)\n";
    let d = tam("thieu");
    let p = d.join("thieu.vis");
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("vis check");
    let tho = String::from_utf8_lossy(&o.stdout).to_string();
    assert_eq!(o.status.code().unwrap_or(-1), 1);
    assert!(tho.contains("VS0403"), "{tho}");
    assert!(tho.contains("source") || tho.contains("span"), "{tho}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (8) `impl Show` người dùng + `impl Error` đủ ba ⇒ dispatch **tĩnh** cả hai đường.
#[test]
fn impl_error_du_ba_phuong_thuc_chay() {
    let [a, b] = chay_ca_hai(
        "du",
        "type Hop:\n    x: int\n\nimpl Show for Hop:\n    fn show(self) -> str:\n        \"hop\"\n\nimpl Error for Hop:\n    fn message(self) -> str:\n        \"m\"\n    fn source(self) -> Error?:\n        None\n    fn span(self) -> Span?:\n        None\n\nfn main() -> ():\n    let h: Hop = {x: 9}\n    print(h.show())\n    print(h.message())\n",
    );
    assert_eq!(a.0, 0, "interp: {}", a.2);
    assert_eq!(a.1, "hop\nm\n");
    assert_eq!(b.0, 0, "vm: {}", b.2);
    assert_eq!(b.1, "hop\nm\n");
}

/// (9) `match` thiếu nhánh ⇒ VS0402 `NOT_EXHAUSTIVE` — enum `Json` bắt buột như enum thường.
#[test]
fn match_json_khong_du_nhanh_bao_vs0402() {
    let src = "use std/json\nfn main() -> ():\n    match json.decode(\"1\"):\n        Ok(j):\n            match j:\n                Num(_): print(\"n\")\n        Err(_): print(\"E\")\n";
    let d = tam("khongdu");
    let p = d.join("khongdu.vis");
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("vis check");
    let tho = String::from_utf8_lossy(&o.stdout).to_string();
    assert_eq!(o.status.code().unwrap_or(-1), 1);
    assert!(tho.contains("VS0402"), "{tho}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (10) `json.encode` round-trip trên cây `Json` mới — byte-đối-byte.
#[test]
fn encode_decode_round_trip() {
    let src = "use std/json\nfn main() -> ():\n    let s = \"[1, true, null, 3.5]\"\n    match json.decode(s):\n        Ok(j):\n            print(json.encode(j))\n        Err(_):\n            print(\"E\")\n";
    let [a, b] = chay_ca_hai("roundtrip", src);
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "{r:?}");
        assert_eq!(r.1, "Ok([1,true,null,3.5])\n");
    }
}

/// (10a) **VD-238 D1 — ca check**: nguồn cũ `let x: AnyError = None` giờ đỏ lúc **check**
/// với `VS0412` (thông điệp VD-238); KHÔNG còn tới được runtime. (Trùng intent với
/// `none_tran_chi_gan_duoc_cho_option::err_anyerror` — giữ làm ca (a) tường minh cho VD-238/VD-241 D1.)
#[test]
fn anyerror_none_annot_check_vs0412() {
    use std::process::Command;
    let d = tam("anyerror_check");
    let p = d.join("err_anyerror.vis");
    std::fs::write(
        &p,
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nfn main() -> ():\n    let x: AnyError = None\n    print(x.message)\n",
    )
    .expect("ghi tệp tạm");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("vis check");
    let tho = String::from_utf8_lossy(&o.stdout).to_string();
    assert_ne!(o.status.code().unwrap_or(-1), 0, "check phải đỏ\n{tho}");
    assert!(tho.contains("VS0412"), "phải chứa VS0412; {tho}");
    assert!(
        tho.contains("None` chỉ gán được cho `T?`"),
        "phải chứa thông điệp VD-238; {tho}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// (10b) **VD-238 D1 — ca (b) runtime parity** (cập nhật **VD-258**): trước VD-258, `let x = None`
/// không annot cho `x` kiểu `{error}` nên `print(x.message)` lọt checker rồi trap runtime; nay
/// `None` có kiểu `Option[?]` ⇒ **từ chối tĩnh** (`VS0412`, đòi `?.`) ở **cả hai** engine.
/// Test giữ mục tiêu parity: chạy `vis run` (interp) và `vis run --vm` phải cùng exit 2 + cùng stderr.
#[test]
fn anyerror_none_field_engine_parity() {
    let [a, b] = chay_ca_hai(
        "nonemsg",
        "fn main() -> ():\n    let x = None\n    print(x.message)\n",
    );
    assert_eq!(a.0, 2, "interp phải từ chối tĩnh; stderr={}", a.2);
    assert_eq!(a.1, "");
    assert_eq!(a.0, b.0);
    assert_eq!(a.2, b.2);
    assert!(a.2.contains("VS0412"), "stderr: {}", a.2);
}

/// (11) **VD-238** ca khoá: `None` trần chỉ gán được cho lớp **ngoài cùng** là `Option`; mọi annot non-Option
/// (kể cả Option lồng bên trong container non-Option) đều đỏ (`VS0412`).
/// **VD-241 §7 (A0, 2026-11-19)**: trước đây pin "`T?` một lớp" (`int??`/`int???` đỏ); A0 chốt `None`
/// hợp lệ khi lớp **ngoài cùng** là `Option` ⇒ `int?? = None` chuyển sang ca xanh
/// (`none_dich_ngoai_cung_option_la_ok`). Các ca non-Option dưới đây **giữ nguyên**.
#[test]
fn none_tran_chi_gan_duoc_cho_option() {
    use std::process::Command;
    for (tag, src) in [
        (
            "err_anyerror",
            "fn main() -> ():\n    let x: AnyError = None\n    print(x)\n",
        ),
        (
            "err_int",
            "fn main() -> ():\n    let n: int = None\n    print(n)\n",
        ),
        (
            "err_fn_ret",
            "fn f() -> int:\n    None\n\nfn main() -> ():\n    print(f())\n",
        ),
        (
            "err_fn_ret_bang_return",
            "fn f() -> int:\n    return None\n\nfn main() -> ():\n    print(f())\n",
        ),
        (
            "err_arg_call",
            "fn f(n: int) -> int:\n    n\n\nfn main() -> ():\n    print(f(None))\n",
        ),
        // **VD-241 §7 (A0, 2026-11-19)** — Option chỉ ở lớp **trong** hộc chứa non-Option ⇒ vẫn đỏ.
        (
            "err_list_opt",
            "fn main() -> ():\n    let a: list[int?] = None\n    print(a)\n",
        ),
        (
            "err_map_opt",
            "fn main() -> ():\n    let b: map[str, int?] = None\n    print(b)\n",
        ),
        (
            "err_result_opt",
            "fn main() -> ():\n    let c: Result[int?, str] = None\n    print(c)\n",
        ),
    ] {
        let d = tam(tag);
        let p = d.join(format!("{tag}.vis"));
        std::fs::write(
            &p,
            format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
        )
        .expect("ghi tệp tạm");
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("check")
            .arg(&p)
            .output()
            .expect("vis check");
        let tho = String::from_utf8_lossy(&o.stdout).to_string();
        assert_ne!(
            o.status.code().unwrap_or(-1),
            0,
            "check phải đỏ cho {tag}\n{tho}"
        );
        assert!(tho.contains("VS0412"), "{tag}: phải chứa VS0412; {tho}");
        // **VD-241 D2**: thông điệp VD-238 phải xuất hiện — đột biến tắt rule tại chỗ tương ứng
        // sẽ đẩy chẩn đoán về nhánh generic `coerce` (thông điệp khác) và làm ca này đỏ.
        let marker = if tag == "err_fn_ret" || tag == "err_fn_ret_bang_return" {
            "`return`: `None` chỉ hợp lệ ở `T?`"
        } else {
            "`None` chỉ gán được cho `T?`"
        };
        assert!(
            tho.contains(marker),
            "{tag}: phải chứa thông điệp VD-238 ({marker}); {tho}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// (11c-error) **VD-241 đợt coercion Option (A0, 2026-11-19)** — `42 ⇒ int??` (và spelled-out /
/// alias của cùng kiểu) là **lỗi, không nâng hai lớp**: `VS0412` cho cả ba cách viết.
#[test]
fn vd241_forty_two_opt2_la_loi() {
    use std::process::Command;
    for (tag, src) in [
        (
            "err_42_int2q",
            "fn main() -> ():\n    let d: int?? = 42\n    print(d)\n",
        ),
        (
            "err_42_spelled",
            "fn main() -> ():\n    let d: Option[Option[int]] = 42\n    print(d)\n",
        ),
        (
            "err_42_alias",
            "type Y = Option[Option[int]]\nfn main() -> ():\n    let d: Y = 42\n    print(d)\n",
        ),
    ] {
        let d = tam(tag);
        let p = d.join(format!("{tag}.vis"));
        std::fs::write(
            &p,
            format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
        )
        .expect("ghi tệp tạm");
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("check")
            .arg(&p)
            .output()
            .expect("vis check");
        let tho = String::from_utf8_lossy(&o.stdout).to_string();
        assert_ne!(
            o.status.code().unwrap_or(-1),
            0,
            "check phải đỏ cho {tag}\n{tho}"
        );
        assert!(tho.contains("VS0412"), "{tag}: phải chứa VS0412; {tho}");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// (11b) **VD-241 §7 (A0, 2026-11-19)** — ca xanh: `None` trần hợp lệ khi lớp **ngoài cùng** là `Option`
/// (`T?`, `T??`, `T???`, alias phân giải về `Option`, thân-hàm cuối là `None`, `return None`); hai
/// engine **byte-identical**. **VD-241 đợt coercion Option (A0, 2026-11-19)**: `None` trần ở mọi biên
/// (let/var/gán lại/tham số/thân hàm/return) **giữ nguyên `None` lớp ngoài** (bước 1 bảng giá trị A0);
/// `Some(x)` nâng đúng **một lớp**; spelled-out `Option[Option[int]]` và alias phân giải thành
/// `Type::Opt` ngay ở lowering nên ba cách viết tương đương. Đặt exact stdout cho từng ca.
#[test]
fn none_dich_ngoai_cung_option_la_ok() {
    // Mỗi ca chạy cả hai engine; stdout phải trùng từng byte + exit 0.
    let ca = [
        (
            "ok_opt2",
            "fn main() -> ():\n    let x: int?? = None\n    print(x)\n",
            "None\n",
        ),
        (
            "ok_opt3",
            "fn main() -> ():\n    let z: int??? = None\n    print(z)\n",
            "None\n",
        ),
        (
            "ok_alias_opt2",
            "type Y = Option[Option[int]]\nfn main() -> ():\n    let y: Y = None\n    print(y)\n",
            "None\n",
        ),
        (
            "ok_fn_ret_than_cuoi",
            "fn h() -> int??:\n    None\n\nfn main() -> ():\n    print(h())\n",
            "None\n",
        ),
        (
            "ok_fn_ret_bang_return",
            "fn h() -> int??:\n    return None\n\nfn main() -> ():\n    print(h())\n",
            "None\n",
        ),
        (
            "ok_spelled_opt2",
            "fn main() -> ():\n    let z: Option[Option[int]] = None\n    print(z)\n",
            "None\n",
        ),
        (
            "ok_spelled_opt3",
            "fn main() -> ():\n    let z: Option[Option[Option[int]]] = None\n    print(z)\n",
            "None\n",
        ),
    ];
    for (tag, src, ky_vong) in ca {
        let [a, b] = chay_ca_hai(tag, src);
        assert_eq!(a.0, 0, "interp phải exit 0 cho {tag}; stderr={}", a.2);
        assert_eq!(a.1, *ky_vong, "{tag}: interp phải in kỳ vọng");
        assert_eq!(b.0, 0, "vm phải exit 0 cho {tag}; stderr={}", b.2);
        assert_eq!(
            b.1, a.1,
            "{tag}: interp và VM phải byte-identical; vm={}",
            b.1
        );
    }
}

/// (11c) **VD-241 đợt coercion Option (A0, 2026-11-19)** — **ma trận nghiệm thu**:
/// 3 cách viết (sugar `int??` · spelled-out `Option[Option[int]]` · alias `type Y = …`)
/// × biên (let · khai `var` · gán lại `var` · đối số · thân hàm cuối · return)
/// × bảng giá trị: `None`⇒`None` · `Some(None)`⇒`Some(None)` · `Some(Some(42))`⇒giữ nguyên ·
/// `Some(42)`⇒**nâng một lớp** · `42`⇒lỗi (xem (11) + `long-reject-d.vis`).
/// Độ sâu ba lớp (`int???`) để không vá riêng `int?`. Hai engine phải **độc lập** cho output kỳ vọng.
#[test]
fn option_coercion_matrix() {
    let type_3 = [
        ("int??", ""),
        ("Option[Option[int]]", ""),
        ("Y", "type Y = Option[Option[int]]\n"),
    ];
    for (ann, tien_to) in type_3 {
        let src = format!(
            "{tien_to}fn main() -> ():\n    \
             let a: {ann} = None\n    print(a)\n    \
             let b: {ann} = Some(None)\n    print(b)\n    \
             let c: {ann} = Some(Some(42))\n    print(c)\n    \
             let d: {ann} = Some(42)\n    print(d)\n    \
             var x: {ann} = Some(42)\n    print(x)\n    \
             x = Some(7)\n    print(x)\n    \
             x = None\n    print(x)\n    \
             x = Some(None)\n    print(x)\n    \
             x = Some(Some(9))\n    print(x)\n"
        );
        let ky_vong = "None\nSome(None)\nSome(Some(42))\nSome(Some(42))\nSome(Some(42))\nSome(Some(7))\nNone\nSome(None)\nSome(Some(9))\n";
        let tag = format!("mx_{ann}")
            .replace(['[', ']', ' '], "_")
            .replace(['(', ')'], "");
        let [a, b] = chay_ca_hai(&tag, &src);
        assert_eq!(a.0, 0, "{tag}: interp; stderr={}", a.2);
        assert_eq!(a.1, ky_vong, "{tag}: interp phải in bảng giá trị");
        assert_eq!(b.1, ky_vong, "{tag}: VM phải in bảng giá trị (độc lập)");
    }
    // Biên đối số cho cả ba spell (một lớp nâng; `None` giữ nguyên).
    for (ann, tien_to) in [
        ("int??", ""),
        ("Option[Option[int]]", ""),
        ("Y", "type Y = Option[Option[int]]\n"),
    ] {
        let src = format!(
            "{tien_to}fn g(x: {ann}) -> int:\n    \
             match x:\n        \
             Some(Some(v)): v\n        \
             Some(None): 2000\n        \
             Some(v): 1000\n        \
             None: 9999\n\n\
             fn main() -> ():\n    \
             print(g(None))\n    \
             print(g(Some(None)))\n    \
             print(g(Some(42)))\n    \
             print(g(Some(Some(42))))\n"
        );
        let ky_vong = "9999\n2000\n42\n42\n";
        let tag = format!("arg_{ann}")
            .replace(['[', ']', ' '], "_")
            .replace(['(', ')'], "");
        let [a, b] = chay_ca_hai(&tag, &src);
        assert_eq!(a.0, 0, "{tag}: interp; stderr={}", a.2);
        assert_eq!(a.1, ky_vong, "{tag}: interp phải in bảng giá trị");
        assert_eq!(b.1, ky_vong, "{tag}: VM phải in bảng giá trị (độc lập)");
    }
    // Biên thân hàm cuối và `return` tường minh cho cả ba spell.
    for (ann, tien_to) in [
        ("int??", ""),
        ("Option[Option[int]]", ""),
        ("Y", "type Y = Option[Option[int]]\n"),
    ] {
        let src = format!(
            "{tien_to}fn h() -> {ann}:\n    None\n\n\
             fn k() -> {ann}:\n    return None\n\n\
             fn u() -> {ann}:\n    Some(42)\n\n\
             fn main() -> ():\n    \
             print(h())\n    \
             print(k())\n    \
             print(u())\n"
        );
        let ky_vong = "None\nNone\nSome(Some(42))\n";
        let tag = format!("ret_{ann}")
            .replace(['[', ']', ' '], "_")
            .replace(['(', ')'], "");
        let [a, b] = chay_ca_hai(&tag, &src);
        assert_eq!(a.0, 0, "{tag}: interp; stderr={}", a.2);
        assert_eq!(a.1, ky_vong, "{tag}: interp phải in bảng giá trị");
        assert_eq!(b.1, ky_vong, "{tag}: VM phải in bảng giá trị (độc lập)");
    }
    // Độ sâu ba lớp — không vá riêng `int?`/`int??`.
    let src = "fn main() -> ():\n    \
        let a: int??? = None\n    print(a)\n    \
        let b: int??? = Some(None)\n    print(b)\n    \
        let c: int??? = Some(Some(None))\n    print(c)\n    \
        let d: int??? = Some(Some(Some(42)))\n    print(d)\n    \
        let e: Option[Option[Option[int]]] = None\n    print(e)\n    \
        let f: Option[Option[Option[int]]] = Some(None)\n    print(f)\n";
    let ky_vong =
        "None\nSome(Some(None))\nSome(Some(None))\nSome(Some(Some(42)))\nNone\nSome(Some(None))\n";
    let [a, b] = chay_ca_hai("mx_depth3", src);
    assert_eq!(a.0, 0, "mx_depth3: interp; stderr={}", a.2);
    assert_eq!(a.1, ky_vong, "mx_depth3: interp phải in bảng giá trị");
    assert_eq!(b.1, ky_vong, "mx_depth3: VM phải in bảng giá trị (độc lập)");
}

/// (12) **VD-238** ca khoá xanh: `let x: int? = None` giữ nguyên.
#[test]
fn none_tran_cho_option_la_ok() {
    let [a, b] = chay_ca_hai(
        "ok_opt",
        "fn main() -> ():\n    let x: int? = None\n    match x:\n        Some(v): print(v)\n        None: print(\"khong\")\n",
    );
    assert_eq!(a.1, "khong\n");
    assert_eq!(a.1, b.1);
}

/// **VD-241 §3/T3 (A0, 2026-11-19)** — giá trị `Json` dựng từ code phải encode **giống** decode-rồi-encode,
/// **cả interp lẫn VM**. Trước fix (lowering ctor enum trần sai — `Arr.Arr` thay vì `Json.Arr`), VM
/// in `{"variant":"Arr","value":[]}` — lệch byte với interp.
#[test]
fn json_encode_owned_value_engine_parity() {
    let [a, b] = chay_ca_hai(
        "json_owned",
        "use std/json\nfn main() -> ():\n    print(json.encode(Arr([])))\n    print(json.encode(Str(\"x\")))\n    print(json.encode(Num(1)))\n    print(json.encode(Obj({\"k\": Num(1)})))\n",
    );
    let ky_vong = "Ok([])\nOk(\"x\")\nOk(1)\nOk({\"k\":1})\n";
    assert_eq!(a.1, ky_vong, "interp phải in kỳ vọng; stderr={}", a.2);
    assert_eq!(b.1, a.1, "vm lệch byte interp; vm={b:?}");
}

/// **VD-241 §3/T4 (A0, 2026-11-19)** — escape `\u{…}` trong literal chuỗi phải decode đúng Unicode scalar
/// và **không** bị nội suy tách `{`. Trước fix, `giai_escape` bỏ qua `\u{…}` ⇒ `u41` (`\u{4e00}` ⇒ `u4`).
#[test]
fn escape_unicode_valid_and_validation() {
    // hợp lệ
    let [a, b] = chay_ca_hai(
        "escape_ok",
        "fn main() -> ():\n    print(\"\\u{41}\")\n    print(\"\\u{4e00}\")\n    print(\"e\\u{0301}\")\n    print(\"\\u{0000}\")\n",
    );
    assert_eq!(a.1, "A\n一\ne\u{0301}\n\0\n", "interp: {a:?}");
    assert_eq!(b.1, a.1, "vm lệch byte; vm={b:?}");
    let [a2, b2] = chay_ca_hai("escape_short", "fn main() -> ():\n    print(\"\\u{4}\")\n");
    assert_eq!(
        a2.1, "\u{4}\n",
        "interp \u{4} gi (một chữ số hex hợp lệ); {a2:?}"
    );
    assert_eq!(b2.1, a2.1, "vm lệch byte; vm={b2:?}");

    // không hợp lệ — cả hai engine đều VS0102, exit 2 (lỗi biên dịch)
    for (tag, src) in [
        ("esc_xy", "fn main() -> ():\n    print(\"\\u{XY}\")\n"),
        ("esc_rng", "fn main() -> ():\n    print(\"\\u{110000}\")\n"),
    ] {
        let d = tam(tag);
        let p = d.join(format!("{tag}.vis"));
        std::fs::write(
            &p,
            format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
        )
        .expect("ghi tệp tạm");
        for (i, extra) in [&[][..], &["--interp"][..]].iter().enumerate() {
            let o = std::process::Command::new(env!("CARGO_BIN_EXE_vis"))
                .arg("run")
                .arg("--no-strict-caps")
                .arg("--no-cache")
                .args(*extra)
                .arg(&p)
                .output()
                .expect("vis run");
            let err = String::from_utf8_lossy(&o.stderr);
            assert_eq!(
                o.status.code().unwrap_or(-1),
                2,
                "{tag} engine={i} rc={o:?}"
            );
            assert!(
                err.contains("VS0102"),
                "{tag} engine={i}: phải chứa VS0102; {err}"
            );
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// **VD-241 §3/T5 (A0, 2026-11-19)** — `fn main() -> Result[..]: Err(…)` phải thoát **1**;
/// `Ok(…)` thoát **0**; cả hai engine. **VD-259**: `main -> int` **không** dùng giá trị `int`
/// làm mã thoát (quyết định A0 2026-11-19, mục 7: không suy rộng) ⇒ thoát **0**.
#[test]
fn main_result_err_exits_1_engine_parity() {
    for (tag, src, mong) in [
        (
            "main_err",
            "use std/json\nfn main() -> Result[int, str]:\n    Err(\"that bai\")\n",
            1u32,
        ),
        (
            "main_ok",
            "use std/json\nfn main() -> Result[int, str]:\n    Ok(0)\n",
            0u32,
        ),
        ("main_unit", "fn main() -> ():\n    print(\"h\")\n", 0u32),
        ("main_int", "fn main() -> int:\n    5\n", 0u32),
    ] {
        let d = tam(tag);
        let p = d.join(format!("{tag}.vis"));
        std::fs::write(
            &p,
            format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
        )
        .expect("ghi tệp tạm");
        for (i, extra) in [&[][..], &["--interp"][..]].iter().enumerate() {
            let o = std::process::Command::new(env!("CARGO_BIN_EXE_vis"))
                .arg("run")
                .arg("--no-strict-caps")
                .arg("--no-cache")
                .args(*extra)
                .arg(&p)
                .output()
                .expect("vis run");
            let code = o.status.code().unwrap_or(-1);
            assert_eq!(
                code as u32,
                mong,
                "{tag} engine={i}; stderr={}",
                String::from_utf8_lossy(&o.stderr)
            );
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// **VD-241 §3/T4 escape-case trong sem test** — escape trong span nhiều-dòng (`\u{4E00}`) không đổi.
#[test]
fn escape_multibyte_order_preserved() {
    let [a, b] = chay_ca_hai(
        "esc_mb",
        "fn main() -> ():\n    print(\"\\u{4e2d}\\u{56fd}\")\n",
    );
    assert_eq!(a.1, "中国\n", "interp: {a:?}");
    assert_eq!(b.1, a.1, "vm lệch byte; vm={b:?}");
}

/// `Error.show()` chạy được như `print(e)` (message thuần), qua cả annot trực tiếp
/// lẫn bind pattern từ `Err(e)`; sai arity bị chối VS0401.
#[test]
fn error_show_chay_duoc() {
    let [a, b] = chay_ca_hai(
        "error_show",
        "fn lay(r: Result[int, Error]) -> str:\n    match r:\n        Ok(v): \"ok {v}\"\n        Err(e): e.show()\nfn main() -> ():\n    let e: Error = Error(message: \"boom\", source: None, span: None)\n    print(e.show())\n    print(e)\n    print(lay(Err(e)))\n",
    );
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "{r:?}");
        assert_eq!(r.1, "boom\nboom\nboom\n");
    }
    assert_eq!(a.1, b.1);

    let [c, d] = chay_ca_hai(
        "error_show_arity",
        "fn main() -> ():\n    let e: Error = Error(message: \"boom\", source: None, span: None)\n    print(e.show(1))\n",
    );
    for r in [&c, &d] {
        assert_ne!(r.0, 0, "show(1) phải bị chối: {r:?}");
        assert!(r.2.contains("VS0401"), "cần VS0401: {r:?}");
    }
}

/// `Span.to_str()` trên biến có annot kiểu `Span` chạy được (dispatch động về
/// `span_method` của runtime, không kết luận thiếu impl ở tầng hạ).
#[test]
fn span_annot_to_str_chay_duoc() {
    let [a, b] = chay_ca_hai(
        "span_annot",
        "fn main() -> ():\n    let sp: Span = Span(file: \"m.vis\", line: 3, col: 1, end_line: 3, end_col: 2)\n    print(sp.to_str())\n",
    );
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "{r:?}");
        assert_eq!(r.1, "m.vis:3:1\n");
    }
    assert_eq!(a.1, b.1);
}

/// **ST-516 S2-3a**: khoá nguyên văn chẩn đoán method lõi **trước** refactor
/// tra bảng (S2-3b). Mỗi ca assert đúng mã + đúng câu chữ đang chạy; đổi chữ
/// trong cùng mã phải là commit/VD riêng.
#[test]
fn loi_method_loi_nguyen_van_s2_3a() {
    // (tag, src, mã, đoạn câu chữ khoá)
    let loi: &[(&str, &str, &str, &str)] = &[
        (
            "s23a-arity-list",
            "fn main():\n    let xs = [1, 2]\n    print(xs.len(1))\n",
            "VS0401",
            "`len` cần 0 đối số, được 1",
        ),
        (
            "s23a-arity-set",
            "fn main():\n    let s = set{1}\n    print(s.len(1))\n",
            "VS0401",
            "`len` cần 0 đối số, được 1",
        ),
        (
            "s23a-arity-chan",
            "fn main():\n    let c = chan[int](1)\n    print(c.send_timeout(1))\n",
            "VS0401",
            "`send_timeout` cần 2 đối số, được 1",
        ),
        (
            "s23a-push-sai",
            "fn main():\n    var xs = [1, 2]\n    print(xs.push(\"a\"))\n",
            "VS0412",
            "đối số `push`: cần `int`, được `str`",
        ),
        (
            "s23a-mapget-sai",
            "fn main():\n    let m = {\"a\": 1}\n    print(m.get(1))\n",
            "VS0412",
            "đối số `get`: cần `str`, được `int`",
        ),
        (
            "s23a-filter-2tham",
            "fn main():\n    let xs = [1, 2]\n    print(xs.filter((a, b) => a > b))\n",
            "VS0412",
            "`filter` cần hàm **1 tham số**",
        ),
        (
            "s23a-filter-int",
            "fn main():\n    let xs = [1, 2]\n    print(xs.filter((a) => a + 1))\n",
            "VS0412",
            "`filter` cần hàm trả `bool`",
        ),
        (
            "s23a-filter-khongham",
            "fn main():\n    let xs = [1, 2]\n    print(xs.filter(1))\n",
            "VS0412",
            "`filter` cần **hàm**, được `int`",
        ),
        (
            "s23a-any-sai",
            "fn main():\n    let xs = [1, 2]\n    print(xs.any((a, b) => a > b))\n",
            "VS0412",
            "`any` cần hàm **1 tham số**",
        ),
        (
            "s23a-each-2tham",
            "fn main():\n    let xs = [1, 2]\n    xs.each((a, b) => print(a))\n",
            "VS0412",
            "`each` cần hàm **1 tham số**, được 2",
        ),
        (
            "s23a-map-1",
            "fn main():\n    let xs = [1, 2]\n    print(xs.map(1))\n",
            "VS0412",
            "`map` cần hàm, được `int`",
        ),
        (
            "s23a-sum-str",
            "fn main():\n    let xs = [\"a\"]\n    print(xs.sum())\n",
            "VS0412",
            "`sum` chỉ dùng cho list số, phần tử là `str`",
        ),
        (
            "s23a-set-foo",
            "fn main():\n    let s = set{1}\n    print(s.foo())\n",
            "VS0412",
            "`set` không có phương thức `foo`",
        ),
        (
            "s23a-stream-foo",
            "fn main():\n    let xs = [1, 2]\n    print(xs.stream().foo())\n",
            "VS0412",
            "`stream` không có phương thức `foo`",
        ),
        (
            "s23a-list-foo",
            "fn main():\n    let xs = [1, 2]\n    print(xs.foo())\n",
            "VS0403",
            "`list[int]` không có trường `foo`",
        ),
        (
            "s23a-opt-set-foo",
            "fn main():\n    let s: set[int]? = set{1}\n    print(s?.foo())\n",
            "VS0412",
            "`set` không có phương thức `foo`",
        ),
    ];
    for (tag, src, ma, doan) in loi {
        let [a, b] = chay_ca_hai(tag, src);
        assert_eq!(a, b, "{tag}: interp ≠ vm\n{a:?}\n{b:?}");
        assert_eq!(a.0, 2, "{tag}: phải exit 2, stderr: {}", a.2);
        assert!(a.2.contains(ma), "{tag}: thiếu mã {ma}: {}", a.2);
        assert!(
            a.2.contains(doan),
            "{tag}: thiếu câu khoá `{doan}`: {}",
            a.2
        );
    }
    // **ST-815b**: `any(1)` giờ đỏ **tĩnh** như `filter`/`map` — trước đây là quirk
    // `HamLocLong` (check xanh, trap runtime `VS0501`).
    let [a, b] = chay_ca_hai(
        "s23a-any-1",
        "fn main():\n    let xs = [1, 2]\n    print(xs.any(1))\n",
    );
    assert_eq!(a, b, "any(1): interp ≠ vm\n{a:?}\n{b:?}");
    assert_eq!(a.0, 2, "any(1) phải đỏ tĩnh: {a:?}");
    assert!(a.2.contains("VS0412"), "any(1): {}", a.2);
    assert!(
        a.2.contains("`any` cần **hàm**, được `int`"),
        "any(1): {}",
        a.2
    );
    // Đường `?.` trên method lõi vẫn chạy (opt_get) và sugar sort vẫn sống.
    let [a, b] = chay_ca_hai(
        "s23a-opt-get",
        "fn main():\n    let xs: list[int]? = [1]\n    print(xs?.get(0))\n",
    );
    assert_eq!(a, b, "opt_get: interp ≠ vm");
    assert_eq!(a.1, "Some(1)\n", "opt_get stdout: {a:?}");
    let [a, b] = chay_ca_hai(
        "s23a-sort",
        "fn main():\n    let xs = [2, 1]\n    print(xs.sort())\n",
    );
    assert_eq!(a, b, "sort: interp ≠ vm");
    assert_eq!(a.0, 0, "sort sugar phải chạy: {a:?}");
}

/// **ST-1411** — `Result.context` giữ nguyên nhân `Error` trong `.source` (không chỉ gộp vào
/// `message`): chuỗi lồng nhau truy được `source.source.message`; `source=None` khi lỗi là `str`.
#[test]
fn st1411_context_giu_chuoi_source_error() {
    let src = r#"fn main() -> ():
    let goc: Error = Error(message: "goc", source: None, span: None)
    let r: Result[int, Error] = Err(goc)
    match r.context("tang1"):
        Ok(_): print("ok")
        Err(e1):
            print(e1.message)
            match e1.source:
                Some(s): print("src=" + s.message)
                None: print("src=none")
            let r2: Result[int, Error] = Err(e1)
            match r2.context("tang2"):
                Ok(_): print("ok2")
                Err(e2):
                    print(e2.message)
                    match e2.source:
                        Some(s1):
                            match s1.source:
                                Some(s2): print("goc=" + s2.message)
                                None: print("goc=none")
                        None: print("src2=none")
    let rs: Result[int, str] = Err("hong")
    match rs.context("ctx"):
        Ok(_): print("ok3")
        Err(es):
            print(es.message)
            match es.source:
                Some(_): print("src=some")
                None: print("src-none")
"#;
    let [a, b] = chay_ca_hai("st1411-context", src);
    let muon = "tang1: goc\nsrc=goc\ntang2: tang1: goc\ngoc=goc\nctx: hong\nsrc-none\n";
    assert_eq!(a.0, 0, "interp: {}", a.2);
    assert_eq!(a.1, muon, "interp stdout");
    assert_eq!(b.0, 0, "vm: {}", b.2);
    assert_eq!(b.1, muon, "vm stdout");
    assert_eq!(a.1, b.1, "parity");
}

/// **ST-1417 (0.15-1C)** — `Error` có `kind`/`code` máy đọc được (mặc định `"error"`/`""` khi
/// viết dạng 3 trường cũ hoặc literal có annot); explicit/`with` cập nhật; `Result.context`
/// kế thừa `kind`/`code` của `Error` gốc (nguồn `str` dùng `kind="context"`); JSON encode có
/// hai trường; `show` vẫn chỉ in `message`; sai kiểu trường ⇒ `VS0412`; parity interp≡VM.
#[test]
fn st1417_error_kind_code_va_context() {
    let src = r#"use std/json
fn main():
    let e = Error(message: "m", source: None, span: None)
    print(e.kind + "|" + e.code)
    let lit: Error = {message: "m2", source: None, span: None}
    print(lit.kind + "|" + lit.code)
    let e3 = Error(message: "m3", source: None, span: None, kind: "parse", code: "json.decode")
    print(e3.kind + "|" + e3.code)
    let e4 = e3 with kind: "io", code: "fs.read"
    print(e4.kind + "|" + e4.code)
    let r: Result[int, Error] = Err(e3)
    match r.context("ctx"):
        Ok(_): print("ok")
        Err(ec): print(ec.kind + "|" + ec.code + "|" + ec.message)
    let rs: Result[int, str] = Err("hong")
    match rs.context("ctx"):
        Ok(_): print("ok")
        Err(es): print(es.kind + "|" + es.code + "|" + es.message)
    let s = json.encode(e3) else err:
        print("enc-err")
        return
    print(s.contains("\"kind\":\"parse\""))
    print(s.contains("\"code\":\"json.decode\""))
    print(e3.show())
"#;
    let [a, b] = chay_ca_hai("st1417-kind", src);
    let muon = "error|\nerror|\nparse|json.decode\nio|fs.read\nparse|json.decode|ctx: m3\ncontext||ctx: hong\ntrue\ntrue\nm3\n";
    assert_eq!(a.0, 0, "interp: {}", a.2);
    assert_eq!(a.1, muon, "interp stdout");
    assert_eq!(b.0, 0, "vm: {}", b.2);
    assert_eq!(b.1, muon, "vm stdout");
    assert_eq!((a.0, &a.1, &a.2), (b.0, &b.1, &b.2), "parity");

    let [a, b] = chay_ca_hai(
        "st1417-kind-bad",
        "fn main():\n    let e = Error(message: \"x\", source: None, span: None, kind: 1)\n    print(e)\n",
    );
    for r in [&a, &b] {
        assert_ne!(r.0, 0, "phải từ chối kind sai kiểu: {r:?}");
        assert!(r.2.contains("VS0412"), "phải báo VS0412: {r:?}");
    }
}

/// **ST-1419 (0.15-1C)** — lỗi host fs/net/http/io/env/sqlite dùng `hop_nhat_fs_ten` gắn
/// `kind`/`code` theo module; kiểm mẫu `fs.read` (io) và `json.decode` (parse), parity interp≡VM.
#[test]
fn st1419_error_kind_code_fs_net_json() {
    let src = r#"use std/fs
use std/json
fn main():
    match fs.read("khong-ton-tai-st1419.txt"):
        Ok(_): print("bad-ok")
        Err(e): print(e.kind + "|" + e.code)
    match json.decode("x"):
        Ok(_): print("bad-json")
        Err(e): print(e.kind + "|" + e.code)
"#;
    let [a, b] = chay_ca_hai("st1419-kind-fs", src);
    assert_eq!(a.0, 0, "interp: {}", a.2);
    assert_eq!(b.0, 0, "vm: {}", b.2);
    assert_eq!(a.1, "io|fs.read\nparse|json.decode\n");
    assert_eq!((a.0, &a.1, &a.2), (b.0, &b.1, &b.2), "parity");
}

/// **ST-1427 (0.15-1C)** — hoàn tất phân loại `Error.kind`/`code` các helper còn lại
/// (`crypto`, `coll`, `time`, `fs_net/dispatch`, `testing`); parity interp≡VM.
#[test]
fn st1427_error_kind_code_helper_remaining() {
    let src = r#"use std/fs
use std/crypto
use std/coll
use std/time
use std/testing
fn main():
    match crypto.hex_decode("zz"):
        Ok(_): print("bad1")
        Err(e): print(e.kind + "|" + e.code)
    match coll.sorted_insert([2, 1], 0):
        Ok(_): print("bad2")
        Err(e): print(e.kind + "|" + e.code)
    match time.parse_utc("x"):
        Ok(_): print("bad3")
        Err(e): print(e.kind + "|" + e.code)
    match fs.write_lines("/tmp/vis-st1427-khong-ghi.txt", ["a\nb"]):
        Ok(_): print("bad4")
        Err(e): print(e.kind + "|" + e.code)
    match fs.read_json("/khong-ton-tai-st1427.json"):
        Ok(_): print("bad5")
        Err(e): print(e.kind + "|" + e.code)
    match testing.assert_eq(1, 2):
        Ok(_): print("bad6")
        Err(e): print(e.kind + "|" + e.code)
"#;
    let [a, b] = chay_ca_hai("st1427-kind-helper", src);
    assert_eq!(a.0, 0, "interp: {}", a.2);
    assert_eq!(b.0, 0, "vm: {}", b.2);
    assert_eq!(
        a.1,
        "crypto|crypto.hex_decode\ndata|coll.sorted_insert\ntime|time.parse_utc\nio|fs.write_lines\nio|fs.read_json\nassertion|testing.assert_eq\n"
    );
    assert_eq!((a.0, &a.1, &a.2), (b.0, &b.1, &b.2), "parity");
}
