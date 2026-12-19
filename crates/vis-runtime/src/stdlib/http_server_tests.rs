// SPDX-License-Identifier: MIT OR Apache-2.0
//! Test đơn vị `http_server` (tách khỏi tệp chính để giữ R1).

use super::*;

fn dap(status: i64, headers: Vec<(&str, &str)>, body: &str) -> Value {
    Value::map(vec![
        (Value::Str("status".to_string()), Value::Int(status)),
        (
            Value::Str("headers".to_string()),
            Value::map(
                headers
                    .into_iter()
                    .map(|(k, v)| (Value::Str(k.to_string()), Value::Str(v.to_string())))
                    .collect(),
            ),
        ),
        (Value::Str("body".to_string()), Value::Str(body.to_string())),
    ])
}

fn dap_bytes(status: i64, headers: Vec<(&str, &str)>, body: &[u8]) -> Value {
    Value::map(vec![
        (Value::Str("status".to_string()), Value::Int(status)),
        (
            Value::Str("headers".to_string()),
            Value::map(
                headers
                    .into_iter()
                    .map(|(k, v)| (Value::Str(k.to_string()), Value::Str(v.to_string())))
                    .collect(),
            ),
        ),
        (Value::Str("body".to_string()), Value::Bytes(body.to_vec())),
    ])
}

#[test]
fn st972_giu_hieu_luc_va_sau_ghi() {
    assert!(giu_hieu_luc(true, false, 0));
    assert!(!giu_hieu_luc(true, true, 0));
    assert!(!giu_hieu_luc(false, false, 0));
    assert!(!giu_hieu_luc(true, false, MAX_REQ_CONN - 1));
    assert!(sau_ghi(false, vec![1], 0).is_none());
    assert!(sau_ghi(true, Vec::new(), MAX_REQ_CONN).is_none());
    match sau_ghi(true, Vec::new(), 0) {
        Some(TrangThai::DocDau { buf, dem, .. }) => {
            assert!(buf.is_empty());
            assert_eq!(dem, 0);
        }
        _ => panic!("phải DocDau"),
    }
    match sau_ghi(true, b"GET".to_vec(), 3) {
        Some(TrangThai::DocDau { buf, dem, .. }) => {
            assert_eq!(buf, b"GET");
            assert_eq!(dem, 3);
        }
        _ => panic!("phải DocDau"),
    }
}

#[test]
fn dap_base64_giai_ma_thanh_byte_va_bo_header() {
    let v = dap(
        200,
        vec![
            ("Content-Type", "image/png"),
            ("X-Vis-Body-Encoding", "base64"),
        ],
        "iVBORw==",
    );
    let (status, headers, body) = doc_dap(&v);
    assert_eq!(status, 200);
    assert!(
        !headers
            .iter()
            .any(|(k, _)| k.eq_ignore_ascii_case("x-vis-body-encoding")),
        "{headers:?}"
    );
    match body {
        ThanDap::NhiPhan(b) => assert_eq!(b, b"\x89PNG"),
        ThanDap::Chuoi(_) => panic!("phải là byte thô"),
        ThanDap::Sse(_) => panic!("không phải SSE"),
    }
}

#[test]
fn dap_base64_hong_thanh_500() {
    let v = dap(
        200,
        vec![("X-Vis-Body-Encoding", "base64")],
        "không-phải-base64!",
    );
    let (status, _, body) = doc_dap(&v);
    assert_eq!(status, 500);
    assert!(matches!(body, ThanDap::Chuoi(_)));
}

#[test]
fn dap_bytes_dung_truc_tiep_va_bo_header_legacy() {
    let v = dap_bytes(
        200,
        vec![
            ("Content-Type", "image/png"),
            ("X-Vis-Body-Encoding", "base64"),
        ],
        b"\x89PNG\x00\xff",
    );
    let (status, headers, body) = doc_dap(&v);
    assert_eq!(status, 200);
    assert!(
        !headers
            .iter()
            .any(|(k, _)| k.eq_ignore_ascii_case("x-vis-body-encoding")),
        "{headers:?}"
    );
    match body {
        ThanDap::NhiPhan(b) => assert_eq!(b, b"\x89PNG\x00\xff"),
        ThanDap::Chuoi(_) => panic!("phải là byte thô"),
        ThanDap::Sse(_) => panic!("không phải SSE"),
    }
}
