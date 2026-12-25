// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — helper hoàn tất/thời gian/cap của HTTP async tách cơ cấu từ `async_http.rs`.
use super::*;

pub(super) fn ket_thuc_eof(st: &HttpAsync) -> Value {
    let Some(d) = st.dau.as_ref() else {
        return loi_http("phản hồi HTTP không đủ header (kết nối đóng sớm)");
    };
    if st.la_head() {
        return if st.hinh == HinhDang::DayDu {
            phan_hoi_map(d.status, &d.headers, &[])
        } else if st.hinh == HinhDang::DayDuBytes {
            phan_hoi_bytes_map(d.status, &d.headers, &[])
        } else {
            ket_qua_head(d)
        };
    }
    let h = st.than_bat_dau;
    let status = d.status;
    if d.chunked {
        return match ghep_chunked(&st.du[h..]) {
            Ok(Some((body, _))) => {
                match ket_qua_than(st, status, &d.headers, &body, d.content_encoding.as_deref()) {
                    Ok(v) => v,
                    Err(e) => loi_http(e),
                }
            }
            _ => loi_http("chunked: kết nối đóng khi chưa đủ chunk"),
        };
    }
    if let Some(n) = d.cl {
        if st.du.len() < h + n {
            return loi_http(format!(
                "Content-Length {n} nhưng mới đọc {} byte (kết nối đóng sớm)",
                st.du.len().saturating_sub(h)
            ));
        }
        return match ket_qua_than(
            st,
            status,
            &d.headers,
            &st.du[h..h + n],
            d.content_encoding.as_deref(),
        ) {
            Ok(v) => v,
            Err(e) => loi_http(e),
        };
    }
    match ket_qua_than(
        st,
        status,
        &d.headers,
        &st.du[h..],
        d.content_encoding.as_deref(),
    ) {
        Ok(v) => v,
        Err(e) => loi_http(e),
    }
}

/// **ST-843** — ráp kết quả theo hình: `DayDu` map `{status, headers, body}` cho mọi mã;
/// `ThanStr` chỉ thân. Giải nén chỉ khi 2xx (khớp sync).
pub(super) fn ket_qua_than(
    st: &HttpAsync,
    status: u16,
    headers: &[(String, String)],
    raw: &[u8],
    ce: Option<&str>,
) -> Result<Value, String> {
    let body = if (200..300).contains(&status) {
        crate::header::giai_nen_than(raw, ce)?
    } else {
        raw.to_vec()
    };
    Ok(if st.hinh == HinhDang::DayDu {
        phan_hoi_map(status, headers, &body)
    } else if st.hinh == HinhDang::DayDuBytes {
        phan_hoi_bytes_map(status, headers, &body)
    } else if st.hinh == HinhDang::ThanBytes {
        ok_bytes(&body)
    } else {
        ok_body(&body)
    })
}

pub(super) fn het_gio(st: &HttpAsync) -> Value {
    if let Some(k) = st.dang_noi.as_deref() {
        if let Some(dia_chi) = k.strip_prefix(FRAME_TLS_CONNECT) {
            let dia_chi = dia_chi.split_once('|').map(|(a, _)| a).unwrap_or(dia_chi);
            return loi_http(format!(
                "quá thời gian TLS handshake tới `{dia_chi}` sau {} ms",
                st.timeout_ms
            ));
        }
    }
    let authority = tach_url(&st.url)
        .map(|u| u.authority())
        .unwrap_or_else(|_| st.url.clone());
    loi_http(format!(
        "quá thời gian chờ HTTP từ `{authority}` sau {} ms",
        st.timeout_ms
    ))
}
pub(super) fn kiem_quyen(host: &mut dyn AsyncHttpEnv, dia_chi: &str, span: Span) -> R<()> {
    let r = host.net().map(|n| n.check_net(dia_chi)).unwrap_or(Ok(()));
    match r {
        Ok(()) => Ok(()),
        Err(e) => {
            let msg = e.strip_prefix(DAU_QUYEN).unwrap_or(&e).to_string();
            Err(Abort::Trap(Trap::new(&COMMAND_CODES[3], msg, span)))
        }
    }
}
