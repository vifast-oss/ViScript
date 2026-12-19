// SPDX-License-Identifier: MIT OR Apache-2.0
//! Plugin WASI mẫu ABI v3 có `timeout_ms=150` trong manifest — dùng kiểm hiệu lực thật của hạn
//! chờ manifest: `abi`/`manifest` trả ngay, còn `call quay` lặp vô hạn để host phải kill đúng
//! 150 ms với `VS0501` (`ST-1384`, ADR-040).

use std::io::Write;

#[no_mangle]
pub extern "C" fn vis_plugin_abi_v3() -> u32 {
    3
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("");
    match mode {
        "abi" => println!("VIS_PLUGIN_ABI_V3=3"),
        "manifest" => {
            println!("module=mau_v3_cham");
            println!("abi=3");
            println!("func=quay;;unit");
            println!("cap=Dir;ro");
            println!("timeout_ms=150");
            println!("memory_max=33554432");
            println!("ok");
        }
        "call" => loop {
            std::hint::spin_loop();
        },
        _ => {
            let _ = std::io::stderr().write_all(b"usage: mau_v3_cham abi|manifest|call quay\n");
            std::process::exit(2);
        }
    }
}
