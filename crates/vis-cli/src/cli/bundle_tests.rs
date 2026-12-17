// SPDX-License-Identifier: MIT OR Apache-2.0
//! Chuyển từ `bundle.rs` (ST-1217): test nội bộ `vis bundle`.

use super::*;

fn goi_mau() -> GoiNguon {
    GoiNguon::moi(
        "app.vis",
        vec![
            (
                "app.vis".to_string(),
                "use ./m\nfn main():\n    print(m.x)\n".to_string(),
            ),
            ("m.vis".to_string(), "pub let x = 1\n".to_string()),
        ],
    )
    .unwrap()
}

#[test]
fn ghi_tep_atomic_bundle_khong_sot_tmp_va_khong_dung_symlink_cu() {
    let d = std::env::temp_dir().join(format!("vis-bundle-tmp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let ten = "app.visb";
    let dest = d.join(ten);
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let victim = d.join("victim.txt");
        std::fs::write(&victim, b"VICTIM").unwrap();
        let old = d.join(format!("{ten}.tmp{}", std::process::id()));
        symlink(&victim, &old).unwrap();
        vis_core::host::fsio::ghi_tep_atomic(&dest, b"PAYLOAD", true).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"PAYLOAD");
        assert_eq!(std::fs::read(&victim).unwrap(), b"VICTIM");
        assert!(std::fs::symlink_metadata(&old)
            .unwrap()
            .file_type()
            .is_symlink());
    }
    #[cfg(not(unix))]
    vis_core::host::fsio::ghi_tep_atomic(&dest, b"PAYLOAD", true).unwrap();
    let m = std::fs::symlink_metadata(&dest).unwrap();
    assert!(m.file_type().is_file() && !m.file_type().is_symlink());
    assert_eq!(std::fs::read(&dest).unwrap(), b"PAYLOAD");
    let sot: Vec<_> = std::fs::read_dir(&d)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
        .collect();
    assert!(sot.is_empty(), "sót tmp: {sot:?}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dong_roi_mo_lai_nguyen_ven_va_tat_dinh() {
    let g = goi_mau();
    let a = g.ma_hoa();
    let b = g.ma_hoa();
    assert_eq!(a, b, "đóng hai lần phải ra cùng byte");
    let m = GoiNguon::giai_ma(&a).unwrap();
    assert_eq!(m, g);
    assert_eq!(m.main_rel, "app.vis");
    assert_eq!(m.files.len(), 2);
}

#[test]
fn thu_tu_tep_khong_anh_huong_byte() {
    let a = GoiNguon::moi(
        "a.vis",
        vec![
            ("a.vis".to_string(), "fn main():\n    ()\n".to_string()),
            ("z.vis".to_string(), "pub let z = 2\n".to_string()),
        ],
    )
    .unwrap();
    let b = GoiNguon::moi(
        "a.vis",
        vec![
            ("z.vis".to_string(), "pub let z = 2\n".to_string()),
            ("a.vis".to_string(), "fn main():\n    ()\n".to_string()),
        ],
    )
    .unwrap();
    assert_eq!(a.ma_hoa(), b.ma_hoa());
}

#[test]
fn sai_magic_phien_ban_kind_va_sha() {
    let g = goi_mau();
    let good = g.ma_hoa();

    let mut x = good.clone();
    x[0] = b'X';
    assert!(GoiNguon::giai_ma(&x).unwrap_err().contains("magic"));

    let mut x = good.clone();
    x[4] = 9;
    assert!(GoiNguon::giai_ma(&x).unwrap_err().contains("phiên bản"));

    let mut x = good.clone();
    x[6] = 2;
    assert!(GoiNguon::giai_ma(&x).unwrap_err().contains("kind"));

    let mut x = good.clone();
    let n = x.len();
    x[n - 1] ^= 0xFF;
    assert!(GoiNguon::giai_ma(&x).unwrap_err().contains("sha256"));

    assert!(GoiNguon::giai_ma(&[0u8; 10])
        .unwrap_err()
        .contains("quá ngắn"));
}

#[test]
fn tu_choi_dan_dan_nguy_hiem() {
    for rel in [
        "/etc/passwd",
        "../x.vis",
        "a/../../b.vis",
        "./a.vis",
        "C:/x.vis",
        "a\\b.vis",
    ] {
        assert!(
            GoiNguon::moi(rel, vec![(rel.to_string(), String::new())]).is_err(),
            "phải từ chối `{rel}`"
        );
    }
    // Trùng không phân biệt hoa/thường (Windows).
    let e = GoiNguon::moi(
        "A.vis",
        vec![
            ("A.vis".to_string(), String::new()),
            ("a.vis".to_string(), String::new()),
        ],
    )
    .unwrap_err();
    assert!(e.contains("trùng"), "{e}");
    // main_rel vắng mặt.
    assert!(GoiNguon::moi("khong-co.vis", vec![("a.vis".into(), String::new())]).is_err());
}

/// **ST-713 (VD-764)** — đột biến ngẫu nhiên trên gói hợp lệ: mọi ca chỉ `Err`/`Ok`, **không
/// panic**, kể cả khi trailer được tính lại để đi sâu vào nhánh giải mã trường.
#[test]
fn dot_bien_ngau_nhien_khong_panic() {
    let goc = goi_mau().ma_hoa();
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    for _ in 0..2000 {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let mut b = goc.clone();
        let n = (x as usize % 3) + 1;
        for k in 0..n {
            let i = ((x >> (k * 8)) as usize) % b.len();
            b[i] ^= 0xA5;
        }
        let cut = (x as usize) % (b.len() + 1);
        b.truncate(cut);
        let _ = GoiNguon::giai_ma(&b);
    }
    // Đột biến **phần thân** rồi tính lại sha: ép decoder đi vào các nhánh độ dài.
    for _ in 0..2000 {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let mut b = goc.clone();
        let n = b.len();
        let i = (x as usize) % (n - 32);
        b[i] ^= 0x5A;
        let (than, _) = b.split_at(n - 32);
        let h = vis_bytecode::format::bytes_hash(than);
        b[n - 32..].copy_from_slice(&h);
        let _ = GoiNguon::giai_ma(&b);
    }
}

/// Header khai số tệp/độ dài khổng lồ nhưng sha hợp lệ: phải bị chặn bởi trần **trước** khi
/// cấp phát (không treo/OOM).
#[test]
fn header_bom_bi_chan_truoc_cap_phat() {
    let mut than = Vec::new();
    than.extend_from_slice(&MAGIC);
    than.extend_from_slice(&PHIEN_BAN.to_le_bytes());
    than.push(KIND_NGUON);
    than.push(0);
    than.extend_from_slice(&1u32.to_le_bytes());
    than.push(b'a');
    than.extend_from_slice(&u32::MAX.to_le_bytes()); // n_files
    let mut b = than.clone();
    b.extend_from_slice(&vis_bytecode::format::bytes_hash(&than));
    let e = GoiNguon::giai_ma(&b).unwrap_err();
    assert!(e.contains("số tệp"), "{e}");

    // n = 1 nhưng độ dài tệp = u64::MAX (vượt trần trước khi đọc byte).
    let mut than = Vec::new();
    than.extend_from_slice(&MAGIC);
    than.extend_from_slice(&PHIEN_BAN.to_le_bytes());
    than.push(KIND_NGUON);
    than.push(0);
    than.extend_from_slice(&1u32.to_le_bytes());
    than.push(b'a');
    than.extend_from_slice(&1u32.to_le_bytes());
    than.extend_from_slice(&1u32.to_le_bytes());
    than.push(b'a');
    than.extend_from_slice(&u64::MAX.to_le_bytes());
    let mut b = than.clone();
    b.extend_from_slice(&vis_bytecode::format::bytes_hash(&than));
    let e = GoiNguon::giai_ma(&b).unwrap_err();
    assert!(e.contains("vượt trần"), "{e}");
}

#[test]
fn goi_cut_giua_truong_khong_panic() {
    let good = goi_mau().ma_hoa();
    for cut in (0..good.len() - 33).step_by(7) {
        let _ = GoiNguon::giai_ma(&good[..cut]);
    }
    // Cắt đúng sau magic+header nhưng còn trailer sai kích thước.
    assert!(GoiNguon::giai_ma(&good[..20]).is_err());
}
#[test]
fn st1032_doc_goi_bytes_chan_qua_tran() {
    let d = std::env::temp_dir().join(format!("vis-bundle-1032-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let lon = d.join("lon.visb");
    let f = std::fs::File::create(&lon).unwrap();
    f.set_len(MAX_GOI_BYTES + 1).unwrap();
    drop(f);
    let e = doc_goi_bytes(&lon).unwrap_err();
    assert!(e.contains("vượt trần"), "{e}");
    let nho = d.join("nho.visb");
    std::fs::write(&nho, b"abc").unwrap();
    assert_eq!(doc_goi_bytes(&nho).unwrap(), b"abc");
    let _ = std::fs::remove_dir_all(&d);
}
