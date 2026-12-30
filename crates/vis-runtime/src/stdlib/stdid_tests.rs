// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-313b (VD-289) / ST-317c** — test song ánh 1–1 giữa bảng registry `std.*` (nguồn duy nhất)
//! và `StdId`/dispatcher của `vis-runtime`.

use std::collections::BTreeSet;

use vis_hir::stdlib::{ten_ty, StdId, FUNCS};
use vis_hir::Type;

#[test]
fn std_id_phu_dung_funcs_va_khong_trung() {
    assert_eq!(
        StdId::COUNT,
        FUNCS.len(),
        "StdId::COUNT phải bằng FUNCS.len()"
    );
    let mut da_co = BTreeSet::new();
    for f in FUNCS.iter() {
        let id = StdId::from_name(f.name)
            .unwrap_or_else(|| panic!("FUNCS có `{}` nhưng StdId thiếu", f.name));
        assert_eq!(id.as_str(), f.name, "as_str phải trả đúng tên");
        assert_eq!(id.index(), id as usize);
        assert_eq!(
            f.name.split_once('.').map(|(m, _)| m),
            Some(id.module()),
            "metadata module phải khớp tên đầy đủ"
        );
        assert!(da_co.insert(id), "`{}` trùng id {:?}", f.name, id);
    }
    assert_eq!(
        da_co.len(),
        StdId::COUNT,
        "phải phủ đúng COUNT id, không thừa/thiếu"
    );
}

#[test]
fn std_id_all_dung_thu_tu_khai_va_duy_nhat() {
    assert_eq!(StdId::ALL.len(), StdId::COUNT);
    for (i, id) in StdId::ALL.iter().enumerate() {
        assert_eq!(id.index(), i, "ALL[{i}] phải có index {i}");
        assert_eq!(StdId::from_name(id.as_str()), Some(*id));
    }
    let ten: BTreeSet<&'static str> = StdId::ALL.iter().map(|i| i.as_str()).collect();
    let funcs: BTreeSet<&'static str> = FUNCS.iter().map(|f| f.name).collect();
    assert_eq!(ten, funcs, "tập tên StdId và FUNCS phải trùng khít");
}

/// Quét khối `match id` của `call_by_id` trong mã nguồn: trả `(số nhánh, cờ phủ theo `ten`)`.
///
/// Lỗi khi gặp nhánh bắt-tất-cả `_ =>` ở cấp 1 (cấm — xem [`std_id_dem_that_va_dispatcher_khong_co_nhanh_bat_tat_ca`]).
fn quet_dispatcher(src: &str, ten: &[&str]) -> Result<(usize, Vec<bool>), String> {
    let mut trong_fn = false;
    let mut khop = vec![false; ten.len()];
    let mut so_nhanh = 0usize;
    for line in src.lines() {
        if line.starts_with("fn call_by_id_slice") {
            trong_fn = true;
            continue;
        }
        if !trong_fn {
            continue;
        }
        // Hết hàm: `}` cột 0 (rustfmt; thân hàm thụt ≥ 4).
        if line == "}" {
            break;
        }
        let t = line.trim_start();
        let thut = line.len() - t.len();
        if thut == 8 && t.starts_with('_') && t.contains("=>") {
            return Err("dispatcher có nhánh bắt-tất-cả `_ =>`".to_string());
        }
        // Nhánh `match` cấp 1 thụt đúng 8 spaces; nhánh lồng sâu hơn (16+) không tính.
        // Dạng đã gặp: `StdId::X =>`, `StdId::A | StdId::B =>`, `id @ (StdId::A`, `| StdId::B`.
        if thut == 8 && t.contains("StdId::") {
            if t.contains("=>") {
                so_nhanh += 1;
            }
            let mut rest = t;
            while let Some(pos) = rest.find("StdId::") {
                let after = &rest[pos + "StdId::".len()..];
                let mot: String = after
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if let Some(i) = ten.iter().position(|x| *x == mot) {
                    khop[i] = true;
                }
                rest = &after[mot.len()..];
            }
        }
    }
    Ok((so_nhanh, khop))
}

/// **ST-317c** — đếm **số thật** và chốt dispatcher **không** có nhánh bắt-tất-cả (`_ =>`) che
/// thiếu case. Enum `StdId` sinh từ bảng registry nên `match id` vét cạn là **compile-time**;
/// test này bắt việc thêm `_ =>` (khi đó một biến thể mới sẽ lọt mà rustc không báo) và bắt
/// việc xoá nhánh dispatch của một id.
#[test]
fn std_id_dem_that_va_dispatcher_khong_co_nhanh_bat_tat_ca() {
    // Số thật: **494** (ST-1373/ST-1375/ST-1376/ST-1379/ST-1382: text 4, compress 4, coll 5, testing 6, time 6, net UDP/DNS 6, blake3 2; module 33; trước đó 461 sau ST-1214 xoá `path.is_abs`; trước đó 462 tại ST-950b thêm `proc.spawn_with`; trước đó 461 từ ST-975 thêm `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes`; trước đó 457 (ST-878/VD-904 thêm `time.monotonic_ns`; ST-877/VD-901 thêm `fs.temp_dir`/`temp_file`, `proc.spawn`, 4 `term.*`, module 29; ST-876/VD-900 thêm `sqlite.transaction`/`as_bool`/`row_map`; ST-875/VD-899 thêm 7 phép `std/bit` + 12 `bytes.*_u16/32/64_le/be`, module 28; ST-874/VD-898 thêm `fs.read_lines_stream`, `csv.stream`, `json.decode_lines_stream`; ST-873/VD-896 thêm `fs.read_raw`, `fs.write_raw`, `proc.run_out`,
    // `proc.run_with_out`; ST-842/VD-875 thêm `http.resp_bytes`; ST-793/VD-827 thêm `list.min_max` + `map.values_sorted`;
    // ST-774a/VD-808 thêm `list.dedup` lên 417; ST-762a/VD-796 lên 416 với
    // `fs.replace`; trước đó ST-759a/VD-793 lên 415 với
    // `str.escape_html`, ST-745a/VD-779 lên 414 với `http.json`, ST-734a/VD-768 lên 413 với
    // `time.parse_with`, ST-732a/VD-766 lên 412 với `http.serve/serve_once/resp`). Đổi số này là
    // **đổi API std** (`VD-129`) — phải có VD nêu đích danh tên thêm/xoá và regen
    // `agent/API-STD.txt`; không sửa lặng lẽ.
    // ST-1373/ST-1375/ST-1376/ST-1379/ST-1380/ST-1382 (VD-1007/ADR-039): 461→500 (+text 4, +compress 4, +coll 5, +testing 6, +time 6, +net 6, +shell 6, +blake3 2; module 29→34).
    // ST-1393 (0.14-1/VD-1010): 502→565 (+63 hàm kiểu thời gian hạng nhất + IANA/DST; vẫn 34 module).
    // ST-1418 (0.15-2B/VD-1017): 565→579 (+14 hàm std/sync: 12 atomic + mutex_new/mutex_with; module 34→35).
    // ST-1420 (0.15-2B/VD-1018): 579→584 (+5 hàm std/sync: rwlock_new/read/write + once_new/once_with; vẫn 35 module).
    // ST-1421 (0.15-2B/VD-1019): 584→588 (+4 hàm std/sync: waitgroup_new/add/done/wait; vẫn 35 module).
    // ST-1424 (0.15-2B/VD-1021): 588→591 (+3 hàm std/sync: semaphore_available/new/with; vẫn 35 module).
    // ST-1429 (0.15-3C/VD-1026): 591→593 (+2 hàm crypto: blake3_keyed/blake3_keyed_bytes; vẫn 35 module).
    // ST-1433 (0.15-3A/VD-1029): 593→594 (+1 hàm http.sse; vẫn 35 module).
    // ST-1449 (0.16-2/VD-1043): 594→595 (+1 hàm http.parse_multipart; vẫn 35 module).
    // ST-1452 (0.16-2/VD-1045): 595→597 (+2 hàm http.get_bytes/get_bytes_timeout; vẫn 35 module).
    // ST-1482 (0.17-1/VD-1058): 597→599 (+2 hàm http.request_bytes/request_bytes_timeout; vẫn 35 module).
    // ST-1485 (0.18-1/VD-1060): 599→601 (+2 hàm http.get_resp_bytes/get_resp_bytes_timeout; vẫn 35 module).
    // ST-1489 (0.19-1/VD-1062): 601→603 (+2 hàm base64.encode_url_bytes/decode_url_bytes; vẫn 35 module).
    // ST-1493 (0.20-1/VD-1064): 603→605 (+2 hàm compress.deflate_encode/deflate_decode; vẫn 35 module).
    // ST-1496 (0.21-1/VD-1066): 605→608 (+3 hàm compress.{gzip,zlib,deflate}_encode_level; vẫn 35 module).
    // ST-1499 (0.22-1/VD-1068): 608→610 (+2 hàm base64.encode_url_str/decode_url_str; vẫn 35 module).
    // ST-1502 (0.23-1/VD-1070): 610→612 (+2 hàm bytes.split/bytes.replace; vẫn 35 module).
    // ST-1505 (0.24-1/VD-1072): 612→615 (+3 hàm bytes.join/split_once/rsplit_once; vẫn 35 module).
    // ST-1508 (0.25-1/VD-1074): 615→618 (+3 hàm bytes.rsplit/replace_first/replace_last; vẫn 35 module).
    // ST-1511 (0.26-1/VD-1076): 618→621 (+3 hàm bytes.trim/trim_start/trim_end; vẫn 35 module).
    // ST-1514 (0.27-1/VD-1078): 621→624 (+3 hàm bytes.last_index_of/contains/count; vẫn 35 module).
    // ST-1517 (0.28-1/VD-1080): 624→627 (+3 hàm bytes.trim_matches/trim_start_matches/trim_end_matches; vẫn 35 module).
    // ST-1520 (0.29-1/VD-1082): 627→630 (+3 hàm bytes.trim_ascii/trim_ascii_start/trim_ascii_end; vẫn 35 module).
    // ST-1523 (0.30-1/VD-1084): 630→632 (+2 hàm bytes.splitn/bytes.replace_n; vẫn 35 module).
    // ST-1526 (0.31-1/VD-1086): 632→635 (+3 hàm bytes.eq_ignore_ascii_case/to_ascii_lowercase/to_ascii_uppercase; vẫn 35 module).
    // ST-1529 (0.32-1/VD-1088): 635→637 (+2 hàm bytes.starts_with_ignore_ascii_case/ends_with_ignore_ascii_case; vẫn 35 module).
    // ST-1532 (0.33-1/VD-1090): 637→639 (+2 hàm bytes.find_ignore_ascii_case/contains_ignore_ascii_case; vẫn 35 module).
    // ST-1535 (0.34-1/VD-1092): 639→640 (+1 hàm bytes.count_ignore_ascii_case; vẫn 35 module).
    // ST-1538 (0.35-1/VD-1094): 640→641 (+1 hàm bytes.rsplitn; vẫn 35 module).
    // ST-1541 (0.36-1/VD-1096): 641→642 (+1 hàm bytes.split_inclusive; vẫn 35 module).
    // ST-1544 (0.37-1/VD-1098): 642→643 (+1 hàm bytes.split_terminator; vẫn 35 module).
    // ST-1547 (0.38-1/VD-1100): 643→648 (+5 hàm bytes.is_ascii*; vẫn 35 module).
    // ST-1550 (0.39-1/VD-1102): 648→654 (+6 hàm bytes.is_ascii_* lớp phân loại; vẫn 35 module).
    // ST-1553 (0.40-1/VD-1104): 654→657 (+3 hàm bytes.is_empty/repeat/reverse; vẫn 35 module).
    // ST-1556 (0.41-1/VD-1106): 657→661 (+4 hàm bytes.remove_*/strip_*; vẫn 35 module).
    // ST-1559 (0.42-1/VD-1108): 661→663 (+2 hàm bytes.chunks/windows; vẫn 35 module).
    // ST-1562 (0.43-1/VD-1110): 663→665 (+2 hàm bytes.chunks_exact/rchunks; vẫn 35 module).
    // ST-1706/ST-1707/ST-1708 (v0.91.0/VD-1207/VD-1208): 665→685 (+16 decimal, +2 multipart bytes,
    // +2 get_resp_bytes_redirect*; module 35→36 thêm `decimal`).
    assert_eq!(
        StdId::COUNT,
        685,
        "StdId::COUNT (số hàm std.*: 685 sau ST-1708; ST-1562: 665; ST-1559: 663; ST-1556: 661; ST-1553: 657; ST-1550: 654; ST-1547: 648; ST-1544: 643; ST-1541: 642; ST-1538: 641; ST-1535: 640; ST-1532: 639; ST-1529: 637; ST-1526: 635; ST-1523: 632; ST-1520: 630; ST-1517: 627; ST-1514: 624; ST-1511: 621; ST-1508: 618; ST-1505: 615; ST-1502: 612; ST-1499: 610; ST-1496: 608; ST-1493: 605; ST-1489: 603; ST-1485: 601; ST-1482: 599; ST-1452: 597; ST-1449: 595; ST-1433: 594; ST-1429: 593; ST-1424: 591; ST-1421: 588; ST-1420: 584; ST-1418: 579; ST-1393: 565; ST-1385: 502; ST-1214: 461)"
    );
    assert_eq!(FUNCS.len(), 685, "FUNCS.len()");
    assert_eq!(StdId::ALL.len(), 685, "StdId::ALL.len()");

    let ten: Vec<String> = StdId::ALL.iter().map(|id| format!("{id:?}")).collect();
    let ten_ref: Vec<&str> = ten.iter().map(String::as_str).collect();
    let (so_nhanh, khop) = quet_dispatcher(include_str!("../stdlib.rs"), &ten_ref)
        .expect("dispatcher không được có `_ =>`");
    assert!(
        so_nhanh > 0,
        "không thấy nhánh dispatch nào trong call_by_id_slice"
    );
    let thieu: Vec<&str> = StdId::ALL
        .iter()
        .zip(&khop)
        .filter(|(_, ok)| !**ok)
        .map(|(id, _)| id.as_str())
        .collect();
    assert!(
        thieu.is_empty(),
        "dispatcher thiếu nhánh cho: {thieu:?} (thêm hàm std.* = 1 hàng registry + 1 nhánh)"
    );
}

/// **ST-1248 (VD-930)** — khoá phân loại mô hình lỗi stdlib đã đóng băng ở `v0.9.0`
/// (`API-STD = 685 = 286 Result[_, Error] + 70 Option/T? + 329 không kênh lỗi` sau ST-1708).
/// Đây là kiểm cấu trúc trên nguồn sống `FUNCS`; muốn đổi số phải có `VD` + regen
/// `agent/API-STD.txt` (cùng luật với `std_id_dem_that_va_dispatcher_khong_co_nhanh_bat_tat_ca`).
#[test]
fn std_id_error_model_dong_bang() {
    let (mut result, mut option, mut plain) = (0usize, 0usize, 0usize);
    for f in FUNCS.iter() {
        match f.ret.sang_type() {
            Type::Result(..) => {
                result += 1;
                assert!(
                    ten_ty(&f.ret).ends_with(", Error]"),
                    "{}: Result chuẩn phải trả Error, gặp {}",
                    f.name,
                    ten_ty(&f.ret)
                );
            }
            Type::Opt(..) => option += 1,
            _ => plain += 1,
        }
    }
    assert_eq!(
        (FUNCS.len(), result, option, plain),
        (685, 286, 70, 329),
        "mô hình lỗi stdlib sau ST-1562 (ST-1559: 663/273/70/320; ST-1556: 661/273/70/318; ST-1553: 657/273/68/316; ST-1550: 654/273/68/313; ST-1547: 648/273/68/307; ST-1544: 643/273/68/302; ST-1541: 642/273/68/301; ST-1538: 641/273/68/300; ST-1535: 640/273/68/299; ST-1532: 639/273/68/298; ST-1529: 637/273/67/297; ST-1526: 635/273/67/295; ST-1523: 632/273/67/292; ST-1520: 630/273/67/290; ST-1517: 627/273/67/287; ST-1514: 624/273/67/284; ST-1511: 621/273/66/282; ST-1508: 618/273/66/279; ST-1505: 615/273/66/276; ST-1502: 612/273/64/275; ST-1499: 610/273/64/273; ST-1496: 608/272/64/272; ST-1493: 605/269/64/272; ST-1489: 603/267/64/272; ST-1485: 601/266/64/271; ST-1482: 599/264/64/271; ST-1452: 597/262/64/271; ST-1449: 595/260/64/271; ST-1433: 594/259/64/271; ST-1429: 593/259/64/270; ST-1424: 591/257/64/270; ST-1421: 588/255/64/269; ST-1420: 584/252/64/268; ST-1418: 579/249/64/266; ST-1393: 565/248/64/253; v0.9.0: 461/181/64/216): Result/Option/không kênh"
    );
}

/// Ca âm của [`quet_dispatcher`]: `_ =>` bị từ chối; thiếu nhánh bị phát hiện qua cờ phủ.
#[test]
fn quet_dispatcher_ca_am() {
    let co_bat_tat_ca = "fn call_by_id_slice(h: &mut dyn Host, id: StdId, a: &[Value]) -> R<Value> {\n    match id {\n        StdId::A => {}\n        _ => {}\n    }\n}\n";
    let e = quet_dispatcher(co_bat_tat_ca, &["A"]).expect_err("phải từ chối `_ =>`");
    assert!(e.contains("_ =>"), "thông điệp: {e}");

    let thieu = "fn call_by_id_slice(h: &mut dyn Host, id: StdId, a: &[Value]) -> R<Value> {\n    match id {\n        StdId::B => {}\n    }\n}\n";
    let (n, khop) = quet_dispatcher(thieu, &["A", "B"]).expect("không có `_ =>`");
    assert_eq!(n, 1);
    assert_eq!(khop, vec![false, true], "A thiếu, B có");
}
