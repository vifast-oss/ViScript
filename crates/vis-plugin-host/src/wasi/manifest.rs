// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1384 (ADR-040, 0.13.0)** — manifest plugin ABI v3: hàm/cap + giới hạn tài nguyên tuỳ chọn.
//!
//! Manifest là văn bản dòng `khoá=giá trị` do plugin in ở chế độ `manifest`:
//! `module=`, `abi=`, `func=`, `cap=`, cùng các khoá v3 tuỳ chọn `fuel=`, `memory_max=`,
//! `timeout_ms=`, kết thúc bằng `ok`. Mọi lỗi cấu trúc là `VS0501`, không panic.
//!
//! - `fuel`: `1..=MAX_FUEL` (đơn vị fuel runtime). Được cưỡng chế động ở wasmtime CLI/Python
//!   wasmtime; runtime không hỗ trợ (Node) bị **fail-closed** `VS0501` khi nạp plugin (`ST-1401`).
//! - `memory_max`: `1..=MAX_MEMORY_MAX_BYTES` (byte). Được kiểm **tĩnh** với `memory_min`/max
//!   khai trong section 5 của wasm (`wasm::kiem_bo_nho_wasm`) và cưỡng chế động theo runtime
//!   (wasmtime `-W max-memory-size`, Python `Store.set_limits`, Node `--wasm-max-mem-pages`).
//! - `timeout_ms`: `1..=MAX_TIMEOUT_MS` (ms). **Có hiệu lực thật** ở `runner` cho mỗi lượt
//!   `call` (thay mặc định `HAN_MAC_DINH_MS`).
//!
//! Khoá v3 chỉ hợp lệ khi `abi=3`; manifest v1/v2 dùng khoá v3 ⇒ lỗi cấu trúc `VS0501`.
//! Capability manifest chỉ nhận các kind trong [`CAP_KINDS`], cấm kind lạ hoặc khai trùng.

use vis_plugin_abi::{
    abi_duoc_ho_tro, cap_kind_hop_le, Error, Result, CAP_KINDS, VIS_PLUGIN_ABI_V3,
};

/// Trần `timeout_ms` trong manifest ABI v3 (120 giây).
pub const MAX_TIMEOUT_MS: u64 = 120_000;
/// Trần `memory_max` trong manifest ABI v3 (4 GiB — tối đa bộ nhớ tuyến tính wasm32).
pub const MAX_MEMORY_MAX_BYTES: u64 = 4 * 1024 * 1024 * 1024;
/// Trần `fuel` trong manifest ABI v3.
pub const MAX_FUEL: u64 = 1_000_000_000_000;

/// Một hàm plugin do manifest khai.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HamPlugin {
    pub name: String,
    pub params: Vec<String>,
    pub ret: String,
}

/// Manifest plugin đọc từ chế độ `manifest`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub module: String,
    pub abi: u32,
    pub funcs: Vec<HamPlugin>,
    pub caps: Vec<(String, bool)>,
    /// **ABI v3**: trần fuel tuỳ chọn (cưỡng chế động ở wasmtime/Python; Node fail-closed).
    pub fuel: Option<u64>,
    /// **ABI v3**: trần bộ nhớ tuyến tính (byte); kiểm tĩnh với wasm + cưỡng chế động theo runtime.
    pub memory_max: Option<u64>,
    /// **ABI v3**: hạn chờ mỗi lượt `call` (ms); có hiệu lực thật trong `runner`.
    pub timeout_ms: Option<u64>,
}

impl Manifest {
    /// Tìm hàm theo tên.
    pub fn tim(&self, ten: &str) -> Option<&HamPlugin> {
        self.funcs.iter().find(|f| f.name == ten)
    }
}

fn dat_mot<T>(khe: &mut Option<T>, gia: T, ten: &str) -> Result<()> {
    if khe.is_some() {
        return Err(Error::new(
            "VS0501",
            format!("manifest plugin: khoá `{ten}` khai trùng"),
        ));
    }
    *khe = Some(gia);
    Ok(())
}

fn doc_so_duong(gia: &str, ten: &str, tran: u64) -> Result<u64> {
    let gia = gia.trim();
    let n = gia.parse::<i128>().map_err(|_| {
        Error::new(
            "VS0501",
            format!("manifest plugin: `{ten}` không phải số nguyên `{gia}`"),
        )
    })?;
    if n <= 0 {
        return Err(Error::new(
            "VS0501",
            format!("manifest plugin: `{ten}`={gia} phải là số nguyên dương"),
        ));
    }
    if n > tran as i128 {
        return Err(Error::new(
            "VS0501",
            format!("manifest plugin: `{ten}`={gia} vượt trần {tran}"),
        ));
    }
    Ok(n as u64)
}

/// Phân tích manifest dạng dòng `module=/abi=/func=/cap=/ok` (ABI v3 thêm `fuel=`,
/// `memory_max=`, `timeout_ms=`).
pub(crate) fn doc_manifest(ra: &str) -> Result<Manifest> {
    let mut module = None;
    let mut abi = None;
    let mut fuel = None;
    let mut memory_max = None;
    let mut timeout_ms = None;
    let mut funcs = Vec::new();
    let mut caps = Vec::new();
    let mut co_khoa_v3: Vec<&'static str> = Vec::new();
    let mut ok = false;
    for dong in ra.lines().map(str::trim) {
        if dong.is_empty() {
            continue;
        }
        if dong == "ok" {
            ok = true;
            continue;
        }
        let (khoa, gia) = dong.split_once('=').ok_or_else(|| {
            Error::new(
                "VS0501",
                format!("manifest plugin sai: dòng `{dong}` không có `=`"),
            )
        })?;
        match khoa.trim() {
            "module" => {
                let ten = gia.trim();
                if ten.is_empty() {
                    return Err(Error::new("VS0501", "manifest plugin: `module=` rỗng"));
                }
                dat_mot(&mut module, ten.to_string(), "module")?;
            }
            "abi" => {
                let v = gia.trim().parse::<u32>().map_err(|_| {
                    Error::new("VS0501", format!("manifest plugin sai abi `{gia}`"))
                })?;
                if !abi_duoc_ho_tro(v) {
                    return Err(Error::new(
                        "VS0501",
                        format!(
                            "manifest plugin: abi={v} không hỗ trợ (hỗ trợ VIS_PLUGIN_ABI_V1/V2/V3, mới nhất VIS_PLUGIN_ABI_V3={VIS_PLUGIN_ABI_V3})"
                        ),
                    ));
                }
                dat_mot(&mut abi, v, "abi")?;
            }
            "fuel" => {
                let v = doc_so_duong(gia, "fuel", MAX_FUEL)?;
                dat_mot(&mut fuel, v, "fuel")?;
                co_khoa_v3.push("fuel");
            }
            "memory_max" => {
                let v = doc_so_duong(gia, "memory_max", MAX_MEMORY_MAX_BYTES)?;
                dat_mot(&mut memory_max, v, "memory_max")?;
                co_khoa_v3.push("memory_max");
            }
            "timeout_ms" => {
                let v = doc_so_duong(gia, "timeout_ms", MAX_TIMEOUT_MS)?;
                dat_mot(&mut timeout_ms, v, "timeout_ms")?;
                co_khoa_v3.push("timeout_ms");
            }
            "func" => {
                let mut phan = gia.split(';');
                let ten = phan.next().unwrap_or("").trim();
                let params = phan.next().unwrap_or("");
                let ret = phan.next().unwrap_or("unit").trim();
                if ten.is_empty() {
                    return Err(Error::new("VS0501", "manifest plugin: hàm không tên"));
                }
                funcs.push(HamPlugin {
                    name: ten.to_string(),
                    params: if params.trim().is_empty() {
                        Vec::new()
                    } else {
                        params.split(',').map(|s| s.trim().to_string()).collect()
                    },
                    ret: ret.to_string(),
                });
            }
            "cap" => {
                let (kind, quyen) = gia.split_once(';').unwrap_or((gia, "ro"));
                let kind = kind.trim();
                if !cap_kind_hop_le(kind) {
                    return Err(Error::new(
                        "VS0501",
                        format!(
                            "manifest plugin: kind cap lạ `{kind}` (chấp nhận: {})",
                            CAP_KINDS.join(", ")
                        ),
                    ));
                }
                if caps.iter().any(|(k, _)| k == kind) {
                    return Err(Error::new(
                        "VS0501",
                        format!("manifest plugin: cap `{kind}` khai trùng"),
                    ));
                }
                let write = match quyen.trim() {
                    "rw" | "write" => true,
                    "ro" | "read" => false,
                    khac => {
                        return Err(Error::new(
                            "VS0501",
                            format!("manifest plugin: quyền cap lạ `{khac}`"),
                        ))
                    }
                };
                caps.push((kind.to_string(), write));
            }
            khac => {
                return Err(Error::new(
                    "VS0501",
                    format!("manifest plugin: khoá lạ `{khac}`"),
                ))
            }
        }
    }
    if !ok {
        return Err(Error::new("VS0501", "manifest plugin thiếu dòng kết `ok`"));
    }
    let module = module.ok_or_else(|| Error::new("VS0501", "manifest plugin thiếu `module=`"))?;
    let abi = abi.ok_or_else(|| Error::new("VS0501", "manifest plugin thiếu `abi=`"))?;
    if abi < VIS_PLUGIN_ABI_V3 && !co_khoa_v3.is_empty() {
        return Err(Error::new(
            "VS0501",
            format!(
                "manifest plugin: khoá ABI v3 `{}` cần `abi=3` (đang abi={abi})",
                co_khoa_v3.join("`, `")
            ),
        ));
    }
    Ok(Manifest {
        module,
        abi,
        funcs,
        caps,
        fuel,
        memory_max,
        timeout_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_hop_le_va_thieu_ok() {
        let m = doc_manifest("module=mau\nabi=1\nfunc=cong;int,int;int\ncap=Dir;ro\nok\n")
            .expect("manifest");
        assert_eq!(m.module, "mau");
        assert_eq!(m.abi, 1);
        assert_eq!(m.funcs[0].params, vec!["int", "int"]);
        assert_eq!(m.caps, vec![("Dir".to_string(), false)]);
        assert_eq!(m.fuel, None);
        assert_eq!(m.memory_max, None);
        assert_eq!(m.timeout_ms, None);
        assert!(doc_manifest("module=mau\nabi=1\n").is_err());
    }

    #[test]
    fn manifest_v3_gioi_han_hop_le_va_bien() {
        let m = doc_manifest(
            "module=mau\nabi=3\nfunc=cong;int;int\ncap=Dir;ro\ncap=Env;ro\n\
             timeout_ms=120000\nmemory_max=4294967296\nfuel=1000000000000\nok\n",
        )
        .expect("manifest v3 biên");
        assert_eq!(m.abi, 3);
        assert_eq!(m.timeout_ms, Some(MAX_TIMEOUT_MS));
        assert_eq!(m.memory_max, Some(MAX_MEMORY_MAX_BYTES));
        assert_eq!(m.fuel, Some(MAX_FUEL));
        assert_eq!(
            m.caps,
            vec![("Dir".to_string(), false), ("Env".to_string(), false)]
        );
    }

    #[test]
    fn manifest_gioi_han_am_khong_nguyen_qua_tran_loi_vs0501() {
        let xau = [
            "timeout_ms=0",
            "timeout_ms=-1",
            "timeout_ms=120001",
            "timeout_ms=abc",
            "timeout_ms=1.5",
            "memory_max=0",
            "memory_max=-5",
            "memory_max=4294967297",
            "memory_max=12abc",
            "fuel=0",
            "fuel=-3",
            "fuel=1000000000001",
            "fuel=1e6",
        ];
        for dong in xau {
            let ra = format!("module=mau\nabi=3\n{dong}\nok\n");
            let e = doc_manifest(&ra).expect_err(dong);
            assert_eq!(e.code, "VS0501", "{dong}: {e}");
            assert!(e.message.contains("manifest plugin"), "{dong}: {e}");
        }
    }

    #[test]
    fn manifest_khoa_v3_can_abi_3() {
        for (abi, khoa) in [
            (1, "timeout_ms=500"),
            (1, "memory_max=1048576"),
            (2, "fuel=100"),
        ] {
            let ra = format!("module=mau\nabi={abi}\n{khoa}\nok\n");
            let e = doc_manifest(&ra).expect_err("abi cũ không nhận khoá v3");
            assert_eq!(e.code, "VS0501", "{e}");
            assert!(e.message.contains("cần `abi=3`"), "{e}");
        }
    }

    #[test]
    fn manifest_abi_la_hoac_trung_khoa_loi() {
        for abi in [0, 4, 99] {
            let ra = format!("module=mau\nabi={abi}\nok\n");
            let e = doc_manifest(&ra).expect_err("abi lạ");
            assert_eq!(e.code, "VS0501", "{e}");
            assert!(e.message.contains("VIS_PLUGIN_ABI_V3"), "{e}");
        }
        let e = doc_manifest("module=mau\nmodule=khac\nabi=3\nok\n").expect_err("trùng module");
        assert!(e.message.contains("trùng"), "{e}");
        let e = doc_manifest("module=mau\nabi=3\nabi=3\nok\n").expect_err("trùng abi");
        assert!(e.message.contains("trùng"), "{e}");
        let e = doc_manifest("module=\nabi=3\nok\n").expect_err("module rỗng");
        assert!(e.message.contains("rỗng"), "{e}");
    }

    #[test]
    fn manifest_cap_kind_hop_le_va_cam_la_trung() {
        let mut ra = String::from("module=mau\nabi=3\n");
        for k in CAP_KINDS {
            ra.push_str(&format!("cap={k};ro\n"));
        }
        ra.push_str("ok\n");
        let m = doc_manifest(&ra).expect("đủ 6 kind cap hợp lệ");
        assert_eq!(m.caps.len(), CAP_KINDS.len());

        for cap in ["cap=Sqlite;ro", "cap=;ro", "cap=dir;ro"] {
            let ra = format!("module=mau\nabi=3\n{cap}\nok\n");
            let e = doc_manifest(&ra).expect_err(cap);
            assert_eq!(e.code, "VS0501", "{cap}: {e}");
            assert!(e.message.contains("kind cap lạ"), "{cap}: {e}");
        }
        let e =
            doc_manifest("module=mau\nabi=3\ncap=Dir;ro\ncap=Dir;rw\nok\n").expect_err("cap trùng");
        assert_eq!(e.code, "VS0501", "{e}");
        assert!(e.message.contains("khai trùng"), "{e}");
        let e = doc_manifest("module=mau\nabi=3\ncap=Dir;xyz\nok\n").expect_err("quyền lạ");
        assert_eq!(e.code, "VS0501", "{e}");
        assert!(e.message.contains("quyền cap lạ"), "{e}");
    }
}
