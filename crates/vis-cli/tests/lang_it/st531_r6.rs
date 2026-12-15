// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-531 (#245 R6)** — subject `{error}` + pattern tuple/list không sinh
//! chẩn đoán `VS0412` kép ở điểm dùng có annot. Trước lát này, `match khong_co():
//! (a, b): let w: int = a` in **ba** chẩn đoán (VS0301 + VS0412 + VS0402);
//! `for`/`if let`/`let` tuple in hai (VS0301 + VS0412). Sau lát này, chẩn đoán
//! `VS0412` ở điểm dùng biến mất; `VS0402` của `match` giữ nguyên (luật xét-hết
//! trên kiểu chưa xác định, ST-514 #222), còn subject `Unknown` (lambda chưa
//! chú thích) và tuple lồng trong ctor vẫn phải `VS0412` như cũ.
//!
//! Mỗi ca chạy **cả hai engine** (interp và `--vm`) và so stderr theo mã.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st531-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, vm: bool) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(["run", "--no-cache"]);
    if !vm {
        c.arg("--interp");
    }
    let o = c.arg(&f).output().expect("chạy vis run");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

/// Ca subject `{error}`: phải exit 2, có lỗi gốc `VS0301`, và **không** còn
/// `VS0412` ở điểm dùng có annot.
fn mot_loi_goc(tag: &str, src: &str) {
    for (ten, vm) in [("interp", false), ("vm", true)] {
        let (ma, _, err) = chay(tag, src, vm);
        assert_eq!(ma, 2, "{tag} [{ten}]: phải exit 2, stderr: {err}");
        assert!(err.contains("VS0301"), "{tag} [{ten}]: thiếu VS0301: {err}");
        assert!(
            !err.contains("VS0412"),
            "{tag} [{ten}]: còn VS0412 kép: {err}"
        );
    }
}

/// Ca đối chứng: vẫn phải `VS0412` (Unknown chưa có lỗi gốc hoặc lồng trong ctor).
fn giu_vs0412(tag: &str, src: &str) {
    for (ten, vm) in [("interp", false), ("vm", true)] {
        let (ma, _, err) = chay(tag, src, vm);
        assert_eq!(ma, 2, "{tag} [{ten}]: phải exit 2, stderr: {err}");
        assert!(
            err.contains("VS0412"),
            "{tag} [{ten}]: mất VS0412 cần giữ: {err}"
        );
    }
}

fn chay_duoc(tag: &str, src: &str, mong: &str) {
    let (ma_i, out_i, err_i) = chay(tag, src, false);
    let (ma_v, out_v, err_v) = chay(tag, src, true);
    assert_eq!(ma_i, 0, "{tag} [interp]: exit {ma_i}, stderr: {err_i}");
    assert_eq!(ma_v, 0, "{tag} [vm]: exit {ma_v}, stderr: {err_v}");
    assert_eq!(out_i, mong, "{tag} [interp]: stdout khác kỳ vọng");
    assert_eq!(out_i, out_v, "{tag}: VM khác byte stdout");
}

#[test]
fn match_tuple_subject_error_khong_kip_0412() {
    mot_loi_goc(
        "match-tuple",
        r#"fn main():
    match khong_co():
        (a, b):
            let w: int = a
            print(w)
"#,
    );
}

#[test]
fn match_list_subject_error_khong_kip_0412() {
    mot_loi_goc(
        "match-list",
        r#"fn main():
    match khong_co():
        [a, ..]:
            let w: int = a
            print(w)
"#,
    );
}

#[test]
fn for_tuple_subject_error_khong_kip_0412() {
    mot_loi_goc(
        "for-tuple",
        r#"fn main():
    for (a, b) in khong_co():
        let w: int = a
        print(w)
"#,
    );
}

#[test]
fn iflet_tuple_subject_error_khong_kip_0412() {
    mot_loi_goc(
        "iflet-tuple",
        r#"fn main():
    if let (a, b) = khong_co():
        let w: int = a
        print(w)
"#,
    );
}

#[test]
fn let_tuple_co_else_subject_error_khong_kip_0412() {
    mot_loi_goc(
        "let-else",
        r#"fn main():
    let (a, b) = khong_co() else e:
        print(e)
        return
    let w: int = a
    print(w)
"#,
    );
}

#[test]
fn let_tuple_khong_else_subject_error_khong_kip_0412() {
    mot_loi_goc(
        "let-tuple",
        r#"fn main():
    let (a, b) = khong_co()
    let w: int = a
    print(w)
"#,
    );
}

/// **Đối chứng 1**: subject `Unknown` (lambda chưa chú thích) chưa có lỗi gốc —
/// tuple vẫn phải sinh `VS0412` tại điểm dùng.
#[test]
fn unknown_tuple_van_giu_0412() {
    giu_vs0412(
        "unknown-tuple",
        r#"fn main():
    let h = fn(x): Ok(x)
    let u = h("s")
    match u:
        Ok((a, b)):
            let w: int = a
            print(w)
        _:
            print(0)
"#,
    );
}

/// **Đối chứng 2**: tuple lồng trong ctor (let-else) trên `Unknown` vẫn `VS0412`.
#[test]
fn ctor_long_tuple_unknown_van_giu_0412() {
    giu_vs0412(
        "ctor-nested",
        r#"fn main():
    let h = fn(x): Ok(x)
    let Ok((a, b)) = h("s") else e:
        print(e)
        return
    let w: int = a
    print(w)
"#,
    );
}

/// **Đối chứng 3 (R2, #245)**: alias qua container vẫn bị chặn tại biên annot —
/// `let ys = [x]` rồi `let w: int = ys[0]` phải `VS0412` (free-use không biên
/// là hợp đồng #242, có test `destr242free` riêng).
#[test]
fn alias_container_co_bien_van_giu_0412() {
    giu_vs0412(
        "alias-boundary",
        r#"fn main():
    let h = fn(x): Ok(x)
    let Ok(x) = h("s") else e:
        print(e)
        return
    let ys = [x]
    let w: int = ys[0]
    print(w)
"#,
    );
}

/// **R3 (#245)**: annot trên `let … else` so với **kiểu payload đã bóc** —
/// `: str` chạy đúng.
#[test]
fn r3_annot_let_else_so_voi_payload() {
    chay_duoc(
        "r3-payload",
        r#"fn h(x: str) -> Result[str, str]:
    Ok(x)
fn main():
    let Ok(v): str = h("s") else e:
        print(e)
        return
    print(v)
"#,
        "s\n",
    );
}

/// **R3 (#245)**: annot `Result[...]` trên `let … else` bị chối vì biến nhận
/// payload, không phải cả `Result` (ngữ nghĩa hiện hành, khoá bằng test).
#[test]
fn r3_annot_let_else_khong_phai_result() {
    giu_vs0412(
        "r3-result",
        r#"fn h(x: str) -> Result[str, str]:
    Ok(x)
fn main():
    let Ok(v): Result[str, str] = h("s") else e:
        print(e)
        return
    print(v)
"#,
    );
}

/// **Không hồi quy**: destructure tuple/list thường chạy đúng cả hai engine.
#[test]
fn destructure_thuong_chay_dung() {
    chay_duoc(
        "tuple-ok",
        r#"fn main():
    let (a, b) = (1, "hai")
    if let [x, y] = [3, 4]:
        print(a)
        print(b)
        print(x + y)
"#,
        "1\nhai\n7\n",
    );
}
