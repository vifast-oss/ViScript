// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-886** — `didOpen` tài liệu lồng sâu vẫn trả `publishDiagnostics` VS0201, server không sập.

use super::lsp::{chay, did_open, init, khung, URI};

#[test]
fn did_open_long_sau_song_va_tra_vs0201() {
    let deep = format!("print({}1{})\n", "(".repeat(1000), ")".repeat(1000));
    let vao = format!("{}{}", khung(&init()), khung(&did_open(URI, &deep)));
    let (code, out, err) = chay(&vao);
    assert_eq!(code, 0, "server phải thoát sạch; stderr={err}");
    assert!(
        out.contains("textDocument/publishDiagnostics") && out.contains("VS0201"),
        "phải publish chẩn đoán VS0201: {out}"
    );
}
