// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

/// **ST-153 (VD-152)**: đường dẫn Windows dùng `\` ⇒ tên gốc **không** còn dấu phân cách
/// (trước ST-153 hàm này trả nguyên cả đường dẫn).
#[test]
fn ten_goc_windows() {
    assert_eq!(super::ten_goc(r"C:\x\a.vis"), "a.vis");
}

/// **ST-153 (VD-152)**: đường dẫn Unix giữ **nguyên** hành vi cũ (`rsplit('/')`).
#[test]
fn ten_goc_unix() {
    assert_eq!(super::ten_goc("d/a.vis"), "a.vis");
}

/// **ST-153 (VD-152)**: tên **không** có dấu phân cách ⇒ nguyên vẹn.
#[test]
fn ten_goc_khong_co_dau() {
    assert_eq!(super::ten_goc("a.vis"), "a.vis");
}

/// **ST-211 (VD-184)**: bộ ca khoá đầy đủ cho tên gốc đường dẫn — tương đối, tuyệt đối `/…`,
/// dấu Windows `C:\` + `C:/…`, tên chứa khoảng trắng, và Unix với dấu chết `\` (thái Long
/// lưu ý: tách theo **cả** `\` và `/` — ST-153).
#[test]
fn ten_goc_du() {
    assert_eq!(super::ten_goc("./a.vis"), "a.vis"); // tương đối
    assert_eq!(super::ten_goc("/etc/vis/a.vis"), "a.vis"); // tuyệt đối Unix
    assert_eq!(super::ten_goc(r"C:\dir\a.vis"), "a.vis"); // Windows C:\
    assert_eq!(super::ten_goc("C:/dir/a.vis"), "a.vis"); // Windows C:/
    assert_eq!(super::ten_goc(r"C:/dir\a.vis"), "a.vis"); // hỗn hợp
    assert_eq!(super::ten_goc("my dir/a.vis"), "a.vis"); // khoảng trắng
    assert_eq!(super::ten_goc(""), ""); // rỗng (không panic)
    assert_eq!(super::ten_goc("dir/"), ""); // đuôi cắt
    assert_eq!(super::ten_goc("d\\a.vis"), "a.vis"); // \ trên cả Windows & Unix (ST-153)
}

/// **ST-1039** — --fix chỉ áp gợi ý khi tệp đĩa còn khớp ảnh chụp đã chẩn đoán.
#[test]
fn st1039_sua_mot_tep_chot_ham_va_bien_ky_tu() {
    let d = std::env::temp_dir().join(format!("vis-check-1039-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("a.vis");
    let abs = p.to_string_lossy().to_string();
    let ban1 = "let x = 1\n";
    let g = GoiYSua {
        title: "doi".into(),
        replacement: "2".into(),
        line: 1,
        col: 9,
        end_line: 1,
        end_col: 10,
        start: 8,
        end: 9,
    };
    let bam1 = vis_loader::lock_meta::bam(ban1);
    // Happy path: khớp hash thì sửa đúng.
    std::fs::write(&p, ban1).unwrap();
    assert_eq!(
        sua_mot_tep(
            "a.vis",
            &abs,
            vec![(&g, 8, 9)],
            &bam1,
            false,
            vis_diag::Lang::Vi
        )
        .unwrap(),
        1
    );
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "let x = 2\n");
    // Tệp đổi sau chẩn đoán: từ chối, giữ nguyên bản mới.
    std::fs::write(&p, "let x = 3\n").unwrap();
    let e = sua_mot_tep(
        "a.vis",
        &abs,
        vec![(&g, 8, 9)],
        &bam1,
        false,
        vis_diag::Lang::Vi,
    )
    .unwrap_err();
    assert!(e.contains("đã thay đổi"), "{e}");
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "let x = 3\n");
    // Offset giữa ký tự đa byte (nếu lọt) bị loại, không panic.
    let multi = "let x = \"é\"\n";
    let bam_m = vis_loader::lock_meta::bam(multi);
    std::fs::write(&p, multi).unwrap();
    let mid = multi.find('é').unwrap() + 1;
    assert_eq!(
        sua_mot_tep(
            "a.vis",
            &abs,
            vec![(&g, mid, mid)],
            &bam_m,
            false,
            vis_diag::Lang::Vi
        )
        .unwrap(),
        0
    );
    let _ = std::fs::remove_dir_all(&d);
}
