// SPDX-License-Identifier: MIT OR Apache-2.0
//! Định dạng **VBC1** — bytecode nội bộ của ViScript (ST-19, VD-52).
//!
//! # Bố cục tệp
//!
//! ```text
//! magic      : 4 byte  = "VBC1"
//! version    : u16     = 2 (ST-246/VD-244; trước đó 1 — xem [`VERSION`])
//! hash nguồn : 32 byte = **SHA-256** (ST-30; trước đó là FNV-1a × 4 seed —
//!                        xem cảnh báo dưới)
//! n_const    : u32, rồi từng hằng: tag u8 + độ dài u32 + bytes (xem [`Const`])
//! n_func     : u32, rồi từng hàm: tên (u32 + bytes), arity u16, nparams u16, nlocals u16,
//!                        max_stack u16, n_code u32 + lệnh,
//!                        n_spans u32 + span (start u32, end u32, file_id u16 — ST-367a)
//! entry      : u32 (chỉ số hàm `main`)
//! ```
//!
//! Mọi số **little-endian**, mọi độ dài **tường minh** (u32) — `decode` từ chối dữ liệu hỏng bằng
//! [`crate::decode::DecodeError`], **không** panic.
//!
//! # Hash nguồn = **SHA-256 thật** (từ ST-30)
//!
//! VD-52 đòi "hash nguồn 32 byte" cho khoá cache. ST-19 tạm dùng **FNV-1a 64 bit × 4 seed**; **ST-30**
//! thay bằng **SHA-256 thật** (crate `sha2` — MIT OR Apache-2.0, Agent 0 duyệt allowlist, VD-54 (1)).
//! Hash này dùng cho **cả** khoá cache (`vis run --vm`) **và** trường `hash nguồn` trong `VBC1`.
//! Hàng rào bù vẫn giữ: **mọi** bytecode nạp từ cache **luôn** qua **verifier** (ST-21, VD-52 #3) —
//! xem [`crate::decode::decode`].
//!
//! # Vì sao verifier kiểm lại được
//!
//! Mỗi lệnh có **span** (bảng song song, nén theo `(pc_bắt_đầu, line, col)`); đích nhảy là **tương
//! đối `i32`**; mỗi hàm ghi `arity`/`nparams`/`nlocals`/`max_stack`. ST-21 **kiểm lại độc lập từ
//! byte stream** (không tin `max_stack` ghi trong tệp).

use vis_hir::{BinOp, UnOp};

/// Bốn byte nhận dạng: `VBC1` — **không đổi** ở ST-246/VD-244 (trường `VERSION` đủ để phân biệt).
pub const MAGIC: [u8; 4] = *b"VBC1";
/// Phiên bản định dạng hiện tại.
///
/// **ST-246 (VD-244 §2)**: tăng `1 → 2` để đánh dấu **ngữ nghĩa mới** của ô chỉ số
/// `>= GLOBAL_SLOT_BASE` (xem mục “Ảnh hưởng tương thích” dưới). Không đổi `MAGIC`, bố cục hay
/// opcode. `decode`/`verify` so sánh trường này **trước thực thi**; runtime v1 vì thế từ chối artifact
/// v2 và ngược lại. Khoá cache cũng đưa `VERSION` vào (xem `vis-cli::cache::khoa_multi`).
pub const VERSION: u16 = 2;
/// **VD-257 (stream B)** — phiên bản **định dạng module có instrumentation ngân sách**: `3`.
///
/// `1`→`2` đã dùng (ST-246); `3` **chưa từng** là phiên bản phát hành (kiểm chứng `git log`:
/// `SIZE` chỉ có 1 và 2; `3` từng là *sentinel "version lạ"* trong test, không phải bản thật).
/// Artifact mang trailer bảng phí `VFEE` (**yêu cầu** ngữ nghĩa budget mới) được đóng dấu `3`.
/// Runtime cũ (so `VERSION = 2`) vì thế **từ chối** artifact mới thay vì đọc lõi rồi **lờ trailer**
/// (đây là lỗ hổng mà chỉ đổi khoá cache không vá được — đường *direct load* không đi qua cache).
/// Ngược lại, cửa nạp có budget (`fee::load_verified_with_fee`) **chỉ** nhận `3` + trailer hợp lệ,
/// nên artifact cũ (`VERSION = 2`, không trailer) bị từ chối rõ ràng — **không** bị coi là "đã charge".
///
/// Bốn trục phiên bản (VD-257) — **độc lập, không cần bằng nhau**:
/// 1. **Module format** — [`VERSION`] (2, cơ sở) / [`INSTRUMENTED_VERSION`] (3, có trailer).
/// 2. **Event-table** — `fee::EVENT_TABLE_VERSION` (4; cấu trúc `pc/kind/site` trong `VFEE`).
/// 3. **Weight-table** — `fee::WEIGHT_TABLE_VERSION` (1; bảng trọng số v1, **thử nghiệm**).
/// 4. **Cache key** — `vis-cli::cache::PHIEN_BAN` + cả ba số trên + bảng thẻ + mode + nguồn.
pub const INSTRUMENTED_VERSION: u16 = 3;
/// Số byte hash nguồn.
pub const HASH_LEN: usize = 32;

/// **ST-238 (VD-242, ca 3)** — vùng ô cục bộ dành riêng cho **biến cấp tệp** (`let`/`var`
/// ở thân tệp). Codegen dùng `LoadLocal`/`StoreLocal` với chỉ số `>= GLOBAL_SLOT_BASE`; VM ánh xạ
/// các chỉ số này tới kho chung `Vm::globals`, verifier bỏ qua kiểm `nlocals` cho chúng.
///
/// # Ảnh hưởng tương thích (ST-245 + ST-246/VD-244) — KHÔNG kết luận "không đổi hợp đồng"
///
/// Cách mã hóa này **có ngữ nghĩa mới** nằm ngay trong toán hạng `LoadLocal`/`StoreLocal`/`Assign`/
/// `BindLocal`: ô `>= GLOBAL_SLOT_BASE` không còn là chỉ số ô cục bộ mà là **chỉ số ô global**
/// (`slot - GLOBAL_SLOT_BASE` trong `Vm::globals`). Vì vậy:
///
/// - Bytecode do codegen **trước ST-238** không chứa ô `>= 0x8000` ⇒ dữ liệu vẫn chạy đúng, **nhưng từ
///   ST-246 nó mang `VERSION = 2`**: artifact cũ (`VERSION = 1`) bị `decode`/`verify` từ chối trước
///   thực thi, phải biên dịch lại từ source. Không còn "dùng lại artifact cũ" như ghi nhận ST-245.
/// - Bytecode **mang ô global** chỉ đúng trên VM từ ST-238 trở đi. VM cũ hơn (v1) hiểu nhầm ô
///   `0x8000+k` thành ô cục bộ `32768+k`: đọc trả `()` (`Vec::get(...).unwrap_or(Unit)`), ghi
///   `resize` khung cục bộ tới ~32768 ô ⇒ **kết quả sai, không crash**. Đây chính là lý do ST-246
///   tăng [`VERSION`]: runtime v1 so `VERSION` ⇒ từ chối artifact v2 thay vì chạy sai; runtime v2 so
///   `VERSION` ⇒ từ chối artifact v1. **Không** đổi `MAGIC`/bố cục/opcode để làm việc này.
/// - Khoá cache nay đưa cả [`VERSION`] vào (xem `vis-cli::cache::khoa_multi`, ST-246/VD-244) ⇒ cache
///   v1 tự vô hiệu, source được biên dịch lại. Bytecode v1 **không có source** bị từ chối rõ
///   (`DecodeError::BadVersion(1)` / `VerifyError::BadVersion(1)`), không có đường tương thích đã được
///   VD-244 duyệt.
/// - Verifier vẫn là hàng rào chặn ô global ngoài miền (xem [`crate::verify::verify`], ST-245); số
///   global thực tế không được serialize mà **suy ra** từ tập ô vùng global có lệnh ghi.
/// - `VerifyError` có thêm biến thể `GlobalOverflow` (ST-245) ⇒ chuỗi chẩn đoán của bytecode hỏng
///   đổi; đây là thay đổi bề mặt lỗi, ghi nhận ở đây thay vì gọi là "không đổi".
pub const GLOBAL_SLOT_BASE: u16 = 0x8000;

/// **ST-238 (VD-242, ca 7)** — tên builtin giả để VM trap khi `match` rơi khỏi mọi nhánh.
/// Không phải builtin thật; VM chặn trước khi gọi `vis_interp::builtin::call`.
pub const BI_MATCH_NO_ARM: &str = "$vis_match_no_arm";

/// **VD-260** — hai builtin **nội bộ** cho pattern list có `..` (tên `$` ⇒ người dùng không viết
/// được). `TestList(n)` chỉ kiểm **đúng** `n` phần tử; rest cần `len ≥ n` và bản sao đuôi. Không
/// thêm opcode/tag/MAGIC/VERSION: codegen phát `CallBuiltin` với hai tên này, VM xử lý trực tiếp.
pub const BI_MAU_LIST_GE: &str = "$mau:list-ge";
pub const BI_MAU_LIST_TAIL: &str = "$mau:list-duoi";
/// **ST-1416 (0.15-1A)** — hai builtin nội bộ cho runtime `defer` của VM (tên `$` ⇒ người
/// dùng không viết được): `$defer_push` cất closure vào frame (span của lệnh), `$defer_pop`
/// lấy closure kế tiếp ra khỏi stack theo LIFO (trước `CallValue`, tránh chạy lại khi trap).
pub const BI_DEFER_PUSH: &str = "$defer_push";
pub const BI_DEFER_POP: &str = "$defer_pop";

/// Hằng trong **const pool** — giữ **nguyên văn** literal HIR (cùng `LitKind`) để không mất mát.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Const {
    /// `LitKind` của `vis-types` dưới dạng số: 0 Int, 1 Float, 2 Size, 3 Duration, 4 Percent,
    /// 5 Str, 6 Bytes, 7 Path, 8 Char, 9 Bool.
    pub kind: u8,
    /// Nguyên văn (đã NFC) — `1`, `5mb`, `"a"`, `true`, `50pct`, …
    pub text: String,
}

/// Một hàm (hoặc `main`, hoặc closure) trong module.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Func {
    pub name: String,
    /// Số tham số **vị trí** (bắt buộc).
    pub arity: u16,
    /// Tổng số tham số (kể cả `--tên` có default).
    pub nparams: u16,
    /// Số ô cục bộ (gồm tham số + biến khai trong thân).
    pub nlocals: u16,
    /// Độ sâu ngăn xếp tối đa — codegen tính; **ST-21 kiểm lại độc lập**.
    pub max_stack: u16,
    pub code: Vec<Instr>,
    /// Span của **từng** lệnh (cùng độ dài với `code`).
    pub spans: Vec<Span>,
}

/// Vị trí nguồn của một lệnh: **khoảng byte** `[start, end)` trong văn bản đã NFC
/// của tệp `file_id`.
///
/// Vì sao byte chứ không `(dòng, cột)`: VM/verifier nhận **cùng** văn bản nguồn (đã lưu ở cache),
/// nên tính `dòng:cột` lúc **báo lỗi** là đủ và không phải mã hoá lại bảng dòng.
///
/// **ST-367a (VD-396, nợ #99)**: `file_id` khớp `vis_syntax::Span.file` do loader cấp theo thứ tự
/// nạp (tệp chính `0`, module theo `use`). VM dựng lại `vis_syntax::Span::new_file(file_id, …)`
/// nên báo đúng tệp ngay cả khi hai module trùng byte-span. Trường này **đổi bố cục artifact**
/// (mỗi span +2 byte) ⇒ nhãn `PHIEN_BAN` cache đổi; `MAGIC`/`VERSION`/bảng thẻ không đổi (không
/// thêm opcode, không đụng ngữ nghĩa lệnh).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub start: u32,
    pub end: u32,
    pub file_id: u16,
}

/// Tập lệnh **VBC1** — máy ngăn xếp; chú thích ghi `vào→ra` (số giá trị pop → push).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instr {
    /// Hằng `consts[i]` — 0→1.
    Const(u32),
    /// Đọc ô cục bộ `i` — 0→1.
    LoadLocal(u16),
    /// Ghi ô cục bộ `i` (khai báo `let`/`var`) — 1→0.
    StoreLocal(u16),
    /// Gán lại ô `i` — 1→0.
    Assign(u16),
    /// Đọc biến tự do `i` của closure (snapshot theo VD-51) — 0→1.
    LoadCaptured(u16),
    /// Bỏ giá trị đỉnh — 1→0.
    Pop,
    /// Toán tử nhị phân (`vis_hir::BinOp`) — 2→1.
    Bin(BinOp),
    /// Toán tử một ngôi (`vis_hir::UnOp`) — 1→1.
    Un(UnOp),
    /// Gọi hàm `f` với `n` đối số — n→1.
    Call(u32, u16),
    /// Gọi builtin theo **tên** (const idx) — n→1.
    CallBuiltin(u32, u16),
    /// Gọi phương thức theo **tên** (const idx), receiver là đối số 1 — n+1→1.
    CallMethod(u32, u16),
    /// Nhảy tương đối — 0→0.
    Jump(i32),
    /// Nhảy nếu đỉnh **sai** (pop) — 1→0.
    JumpIfFalse(i32),
    /// Nhảy nếu đỉnh **không truthy** nhưng **giữ** giá trị — 1→1 (cho `and`/`or`).
    JumpIfNotTrue(i32),
    /// Nhảy nếu đỉnh là `None` (pop) — 1→0 (cho `??`).
    JumpIfNone(i32),
    /// Nhảy nếu đỉnh là `some` (pop) — 1→0.
    JumpIfSome(i32),
    /// Trả giá trị đỉnh — 1→0.
    Return,
    /// Kết thúc chương trình — 0→0.
    Halt,
    /// Dựng `list` từ `n` phần tử — n→1.
    MakeList(u16),
    /// Dựng `set` — n→1.
    MakeSet(u16),
    /// Dựng tuple (biểu diễn nội bộ như list) — n→1.
    MakeTuple(u16),
    /// Dựng `map` từ `n` cặp khoá/giá trị — 2n→1.
    MakeMap(u16),
    /// Dựng bản ghi: tên kiểu (const idx) + `n` cặp tên/giá trị — 2n→1.
    MakeRecord(u32, u16),
    /// Dựng biến thể enum: tên biến thể (const idx) + `n` đối số — n→1.
    MakeEnum(u32, u16),
    /// `some(v)` — 1→1.
    MakeSome,
    /// `None` — 0→1.
    MakeNone,
    /// `ok(v)` — 1→1.
    MakeOk,
    /// `err(v)` — 1→1.
    MakeErr,
    /// Tạo closure: hàm `f` + `n` biến tự do (snapshot) — n→1.
    MakeClosure(u32, u16),
    /// Truy cập trường theo tên (const idx) — 1→1.
    Field(u32),
    /// Chỉ số `base[i]` — 2→1.
    Index,
    /// **R8 (VD-178)**: `xs[i]?` — chỉ số **có kiểm tra**, trả `T?` (2→1).
    IndexOpt,
    /// Cập nhật `base[i] = v` (list/map) — 3→1.
    Set,
    /// `base with ten: v …` — base + `n` cặp tên/giá trị — 2n+1→1.
    With(u16),
    /// Nội suy chuỗi từ `n` mảnh (mảnh chữ là `Const`) — n→1.
    Interp(u16),
    /// **R6c (VD-178)**: định dạng đỉnh ngăn xếp theo spec `consts[i]` (`.N`) — 1→1.
    Format(u32),
    /// Khởi tạo vòng lặp trên đỉnh — 1→1.
    IterInit,
    /// Lấy phần tử kế: nhảy tới đích khi hết — 1→2 (giá trị + iterator mới).
    IterNext(i32),
    /// So khớp literal `consts[i]` với đỉnh — 1→1 (bool).
    TestLit(u32),
    /// So khớp biến thể `consts[i]` với `n` đối số — 1→1.
    TestCtor(u32, u16),
    /// So khớp tuple `n` thành phần — 1→1.
    TestTuple(u16),
    /// So khớp list `n` phần tử (không `..`) — 1→1.
    TestList(u16),
    /// So khớp bản ghi: kiểu (const) + `n` tên + `open` — 1→1.
    TestRecord(u32, u16, u8),
    /// So khớp khoảng `[lo, hi)` từ hai hằng — 1→1.
    TestRange(u32, u32, u8),
    /// Gán đỉnh vào ô `i` (**không** pop) — 1→1.
    BindLocal(u16),
    /// `expr?` — lan truyền `Err`/`None` — 1→1.
    Try,
    /// Nhân đôi giá trị đỉnh — 1→2 (dùng cho match/destructuring).
    Dup,
    /// Lấy **đối số thứ `i`** của enum/option/result/tuple trên đỉnh — 1→1 (gán biến pattern).
    Unwrap(u16),
    /// Gọi **giá trị hàm** trên đỉnh (closure/biến) với `n` đối số — n+1→1.
    CallValue(u16),
    /// Bóc `some(x)` → `x`; giá trị khác giữ nguyên — 1→1 (cho `?.`/`??`).
    UnwrapOpt,
    /// `true` nếu đỉnh là `()` — 1→1 (prologue tham số có default).
    IsUnit,
    /// Hoặc logic **không đoản mạch** trên hai `bool` — 2→1 (gộp pattern `|`).
    BoolOr,
    /// Và logic **không đoản mạch** trên hai `bool` — 2→1 (gộp test pattern lồng).
    BoolAnd,
    /// Đổi chỗ hai giá trị đỉnh — 2→2 (gộp pattern `|`).
    Swap,
    /// Đẩy `()` — 0→1 (chỗ trống cho tham số có default khi gọi bằng `--tên`).
    PushUnit,
}

impl Instr {
    /// Tag ổn định trên đĩa (thêm lệnh ⇒ **thêm tag mới**, không đổi số cũ).
    pub fn tag(self) -> u8 {
        match self {
            Instr::Const(_) => 0,
            Instr::LoadLocal(_) => 1,
            Instr::StoreLocal(_) => 2,
            Instr::Assign(_) => 3,
            Instr::LoadCaptured(_) => 4,
            Instr::Pop => 5,
            Instr::Bin(_) => 6,
            Instr::Un(_) => 7,
            Instr::Call(..) => 8,
            Instr::CallBuiltin(..) => 9,
            Instr::CallMethod(..) => 10,
            Instr::Jump(_) => 11,
            Instr::JumpIfFalse(_) => 12,
            Instr::JumpIfNotTrue(_) => 13,
            Instr::JumpIfNone(_) => 14,
            Instr::JumpIfSome(_) => 15,
            Instr::Return => 16,
            Instr::Halt => 17,
            Instr::MakeList(_) => 18,
            Instr::MakeSet(_) => 19,
            Instr::MakeTuple(_) => 20,
            Instr::MakeMap(_) => 21,
            Instr::MakeRecord(..) => 22,
            Instr::MakeEnum(..) => 23,
            Instr::MakeSome => 24,
            Instr::MakeNone => 25,
            Instr::MakeOk => 26,
            Instr::MakeErr => 27,
            Instr::MakeClosure(..) => 28,
            Instr::Field(_) => 29,
            Instr::Index => 30,
            Instr::IndexOpt => 54,
            Instr::Set => 31,
            Instr::With(_) => 32,
            Instr::Interp(_) => 33,
            Instr::Format(_) => 53,
            Instr::IterInit => 34,
            Instr::IterNext(_) => 35,
            Instr::TestLit(_) => 36,
            Instr::TestCtor(..) => 37,
            Instr::TestTuple(_) => 38,
            Instr::TestList(_) => 39,
            Instr::TestRecord(..) => 40,
            Instr::TestRange(..) => 41,
            Instr::BindLocal(_) => 42,
            Instr::Try => 43,
            Instr::Dup => 44,
            Instr::Unwrap(_) => 45,
            Instr::CallValue(_) => 46,
            Instr::UnwrapOpt => 47,
            Instr::IsUnit => 48,
            Instr::BoolOr => 49,
            Instr::BoolAnd => 50,
            Instr::Swap => 51,
            Instr::PushUnit => 52,
        }
    }

    /// Tên thẻ (khớp `TEN_THE[tag()]`) — match **toàn diện, không wildcard** (ST-409b/#113, ADR-014).
    /// Thêm biến thể `Instr` mà quên cập nhật sẽ lỗi biên dịch ngay tại đây.
    pub fn ten_the(self) -> &'static str {
        match self {
            Instr::Const(_) => "Const",
            Instr::LoadLocal(_) => "LoadLocal",
            Instr::StoreLocal(_) => "StoreLocal",
            Instr::Assign(_) => "Assign",
            Instr::LoadCaptured(_) => "LoadCaptured",
            Instr::Pop => "Pop",
            Instr::Bin(_) => "Bin",
            Instr::Un(_) => "Un",
            Instr::Call(..) => "Call",
            Instr::CallBuiltin(..) => "CallBuiltin",
            Instr::CallMethod(..) => "CallMethod",
            Instr::Jump(_) => "Jump",
            Instr::JumpIfFalse(_) => "JumpIfFalse",
            Instr::JumpIfNotTrue(_) => "JumpIfNotTrue",
            Instr::JumpIfNone(_) => "JumpIfNone",
            Instr::JumpIfSome(_) => "JumpIfSome",
            Instr::Return => "Return",
            Instr::Halt => "Halt",
            Instr::MakeList(_) => "MakeList",
            Instr::MakeSet(_) => "MakeSet",
            Instr::MakeTuple(_) => "MakeTuple",
            Instr::MakeMap(_) => "MakeMap",
            Instr::MakeRecord(..) => "MakeRecord",
            Instr::MakeEnum(..) => "MakeEnum",
            Instr::MakeSome => "MakeSome",
            Instr::MakeNone => "MakeNone",
            Instr::MakeOk => "MakeOk",
            Instr::MakeErr => "MakeErr",
            Instr::MakeClosure(..) => "MakeClosure",
            Instr::Field(_) => "Field",
            Instr::Index => "Index",
            Instr::IndexOpt => "IndexOpt",
            Instr::Set => "Set",
            Instr::With(_) => "With",
            Instr::Interp(_) => "Interp",
            Instr::Format(_) => "Format",
            Instr::IterInit => "IterInit",
            Instr::IterNext(_) => "IterNext",
            Instr::TestLit(_) => "TestLit",
            Instr::TestCtor(..) => "TestCtor",
            Instr::TestTuple(_) => "TestTuple",
            Instr::TestList(_) => "TestList",
            Instr::TestRecord(..) => "TestRecord",
            Instr::TestRange(..) => "TestRange",
            Instr::BindLocal(_) => "BindLocal",
            Instr::Try => "Try",
            Instr::Dup => "Dup",
            Instr::Unwrap(_) => "Unwrap",
            Instr::CallValue(_) => "CallValue",
            Instr::UnwrapOpt => "UnwrapOpt",
            Instr::IsUnit => "IsUnit",
            Instr::BoolOr => "BoolOr",
            Instr::BoolAnd => "BoolAnd",
            Instr::Swap => "Swap",
            Instr::PushUnit => "PushUnit",
        }
    }

    /// Số byte toán hạng (không kể tag) — dùng để `decode` kiểm độ dài tường minh.
    pub fn operand_len(self) -> usize {
        match self {
            Instr::Const(_) | Instr::CallBuiltin(..) | Instr::Field(_) | Instr::TestLit(_) => 4,
            Instr::CallMethod(..) => 6,
            Instr::Call(..) => 6,
            Instr::Jump(_)
            | Instr::JumpIfFalse(_)
            | Instr::JumpIfNotTrue(_)
            | Instr::JumpIfNone(_)
            | Instr::JumpIfSome(_)
            | Instr::IterNext(_) => 4,
            Instr::LoadLocal(_)
            | Instr::StoreLocal(_)
            | Instr::Assign(_)
            | Instr::LoadCaptured(_)
            | Instr::MakeList(_)
            | Instr::MakeSet(_)
            | Instr::MakeTuple(_)
            | Instr::MakeMap(_)
            | Instr::With(_)
            | Instr::Interp(_)
            | Instr::Format(_)
            | Instr::TestTuple(_)
            | Instr::TestList(_)
            | Instr::BindLocal(_) => 2,
            Instr::MakeRecord(..) => 6,
            Instr::MakeEnum(..) => 6,
            Instr::MakeClosure(..) => 6,
            Instr::TestCtor(..) => 6,
            Instr::TestRecord(..) => 7,
            Instr::TestRange(..) => 9,
            Instr::Bin(_) => 1,
            Instr::Un(_) => 1,
            Instr::Pop
            | Instr::Return
            | Instr::Halt
            | Instr::MakeSome
            | Instr::MakeNone
            | Instr::MakeOk
            | Instr::MakeErr
            | Instr::Index
            | Instr::IndexOpt
            | Instr::Set
            | Instr::IterInit
            | Instr::Try
            | Instr::Dup => 0,
            Instr::Unwrap(_) => 2,
            Instr::CallValue(_) => 2,
            Instr::UnwrapOpt => 0,
            Instr::IsUnit | Instr::BoolOr | Instr::BoolAnd | Instr::Swap | Instr::PushUnit => 0,
        }
    }
}

/// **ST-126 (VD-129)** — tên của **từng** thẻ `VBC1`, theo đúng **số thẻ** (`TEN_THE[n]` = lệnh có
/// `tag() == n`). Đây là **nguồn chuẩn** cho tệp đóng băng `viscript/agent/API-VBC1.txt` **và** cho
/// khoá cache bytecode (xem [`bang_the_hash`]): khoá cache **phải** đổi khi bảng thẻ đổi (VD-129).
///
/// Luật: **thêm** lệnh ⇒ thêm tên vào **cuối**; **không** đổi số, **không** đổi tên, **không** đổi
/// nghĩa thẻ đã có. Đổi nghĩa ⇒ định dạng mới `VBC2` (VD-129).
pub const TEN_THE: [&str; 55] = [
    "Const",
    "LoadLocal",
    "StoreLocal",
    "Assign",
    "LoadCaptured",
    "Pop",
    "Bin",
    "Un",
    "Call",
    "CallBuiltin",
    "CallMethod",
    "Jump",
    "JumpIfFalse",
    "JumpIfNotTrue",
    "JumpIfNone",
    "JumpIfSome",
    "Return",
    "Halt",
    "MakeList",
    "MakeSet",
    "MakeTuple",
    "MakeMap",
    "MakeRecord",
    "MakeEnum",
    "MakeSome",
    "MakeNone",
    "MakeOk",
    "MakeErr",
    "MakeClosure",
    "Field",
    "Index",
    "Set",
    "With",
    "Interp",
    "IterInit",
    "IterNext",
    "TestLit",
    "TestCtor",
    "TestTuple",
    "TestList",
    "TestRecord",
    "TestRange",
    "BindLocal",
    "Try",
    "Dup",
    "Unwrap",
    "CallValue",
    "UnwrapOpt",
    "IsUnit",
    "BoolOr",
    "BoolAnd",
    "Swap",
    "PushUnit",
    "Format",
    "IndexOpt",
];

/// Số thẻ hiện có (`TEN_THE.len()`).
pub const SO_THE: u8 = TEN_THE.len() as u8;
const _: () = assert!(TEN_THE.len() == 55);

/// Tên thẻ `t`; ngoài phạm vi ⇒ `None` (không panic).
pub fn ten_the(t: u8) -> Option<&'static str> {
    TEN_THE.get(t as usize).copied()
}

/// Văn bản **chuẩn** của bảng thẻ cho một danh sách tên bất kỳ: mỗi dòng `số\tTên`, tăng dần.
///
/// Tách thành hàm nhận tham số để **test** đo được "đổi bảng thẻ ⇒ hash đổi" mà không sửa code
/// thật (ST-126).
pub fn bang_the_van_ban_voi(the: &[&str]) -> String {
    let mut s = String::with_capacity(16 * the.len());
    for (i, ten) in the.iter().enumerate() {
        s.push_str(&i.to_string());
        s.push('\t');
        s.push_str(ten);
        s.push('\n');
    }
    s
}

/// [`bang_the_van_ban_voi`] cho bảng thẻ **thật**.
pub fn bang_the_van_ban() -> String {
    bang_the_van_ban_voi(&TEN_THE)
}

/// SHA-256 của bảng thẻ (`bang_the_van_ban_voi`) — thành phần **bắt buộc** của khoá cache bytecode
/// (VD-129: "khoá cache bytecode phải đổi khi bảng thẻ đổi").
pub fn bang_the_hash_voi(the: &[&str]) -> [u8; HASH_LEN] {
    source_hash(&bang_the_van_ban_voi(the))
}

/// [`bang_the_hash_voi`] cho bảng thẻ **thật**.
pub fn bang_the_hash() -> [u8; HASH_LEN] {
    bang_the_hash_voi(&TEN_THE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ST-409b (VD-475, ADR-014, #113): `Instr::ten_the()` khớp 1-1 với `TEN_THE[tag()]`,
    /// và match là toàn diện (compile-time) + assert độ dài khoá cứng.
    #[test]
    fn ten_the_khop_1_1_voi_tag() {
        let mau: Vec<Instr> = vec![
            Instr::Const(0),
            Instr::LoadLocal(0),
            Instr::StoreLocal(0),
            Instr::Assign(0),
            Instr::LoadCaptured(0),
            Instr::Pop,
            Instr::Bin(vis_hir::BinOp::Add),
            Instr::Un(vis_hir::UnOp::Neg),
            Instr::Call(0, 0),
            Instr::CallBuiltin(0, 0),
            Instr::CallMethod(0, 0),
            Instr::Jump(0),
            Instr::JumpIfFalse(0),
            Instr::JumpIfNotTrue(0),
            Instr::JumpIfNone(0),
            Instr::JumpIfSome(0),
            Instr::Return,
            Instr::Halt,
            Instr::MakeList(0),
            Instr::MakeSet(0),
            Instr::MakeTuple(0),
            Instr::MakeMap(0),
            Instr::MakeRecord(0, 0),
            Instr::MakeEnum(0, 0),
            Instr::MakeSome,
            Instr::MakeNone,
            Instr::MakeOk,
            Instr::MakeErr,
            Instr::MakeClosure(0, 0),
            Instr::Field(0),
            Instr::Index,
            Instr::IndexOpt,
            Instr::Set,
            Instr::With(0),
            Instr::Interp(0),
            Instr::Format(0),
            Instr::IterInit,
            Instr::IterNext(0),
            Instr::TestLit(0),
            Instr::TestCtor(0, 0),
            Instr::TestTuple(0),
            Instr::TestList(0),
            Instr::TestRecord(0, 0, 0),
            Instr::TestRange(0, 0, 0),
            Instr::BindLocal(0),
            Instr::Try,
            Instr::Dup,
            Instr::Unwrap(0),
            Instr::CallValue(0),
            Instr::UnwrapOpt,
            Instr::IsUnit,
            Instr::BoolOr,
            Instr::BoolAnd,
            Instr::Swap,
            Instr::PushUnit,
        ];
        assert_eq!(mau.len(), TEN_THE.len());
        for ins in &mau {
            let tag = ins.tag() as usize;
            assert_eq!(ins.ten_the(), TEN_THE[tag], "tag {tag}");
        }
        // mỗi tag có đúng 1 tên (không trùng)
        let mut thay = vec![false; TEN_THE.len()];
        for ins in &mau {
            thay[ins.tag() as usize] = true;
        }
        assert!(thay.iter().all(|&x| x), "mọi tag phải có mẫu");
    }
}

/// Tag **ổn định** cho `BinOp` (một nguồn ngữ nghĩa: enum của `vis-types`) — **hàm tự do** vì
/// `impl` ngoài crate là lỗi.
pub fn binop_tag(op: BinOp) -> u8 {
    match op {
        BinOp::Add => 0,
        BinOp::Sub => 1,
        BinOp::Mul => 2,
        BinOp::Div => 3,
        BinOp::Rem => 4,
        BinOp::Pow => 5,
        BinOp::Range => 6,
        BinOp::RangeIncl => 7,
        BinOp::Coalesce => 8,
        BinOp::Eq => 9,
        BinOp::Ne => 10,
        BinOp::Lt => 11,
        BinOp::Le => 12,
        BinOp::Gt => 13,
        BinOp::Ge => 14,
        BinOp::And => 15,
        BinOp::Or => 16,
        BinOp::Pipe => 17,
        BinOp::FloorDiv => 18,
    }
}

/// Nghịch đảo của [`binop_tag`] — `None` nếu tag lạ (dữ liệu hỏng).
pub fn binop_from_tag(t: u8) -> Option<BinOp> {
    Some(match t {
        0 => BinOp::Add,
        1 => BinOp::Sub,
        2 => BinOp::Mul,
        3 => BinOp::Div,
        4 => BinOp::Rem,
        5 => BinOp::Pow,
        6 => BinOp::Range,
        7 => BinOp::RangeIncl,
        8 => BinOp::Coalesce,
        9 => BinOp::Eq,
        10 => BinOp::Ne,
        11 => BinOp::Lt,
        12 => BinOp::Le,
        13 => BinOp::Gt,
        14 => BinOp::Ge,
        15 => BinOp::And,
        16 => BinOp::Or,
        17 => BinOp::Pipe,
        18 => BinOp::FloorDiv,
        _ => return None,
    })
}

/// Tag ổn định cho `UnOp`.
pub fn unop_tag(op: UnOp) -> u8 {
    match op {
        UnOp::Neg => 0,
        UnOp::Not => 1,
    }
}

/// Nghịch đảo của [`unop_tag`].
pub fn unop_from_tag(t: u8) -> Option<UnOp> {
    Some(match t {
        0 => UnOp::Neg,
        1 => UnOp::Not,
        _ => return None,
    })
}

/// Module bytecode đã hạ từ HIR.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Module {
    pub version: u16,
    pub source_hash: [u8; HASH_LEN],
    pub consts: Vec<Const>,
    pub funcs: Vec<Func>,
    /// Chỉ số hàm vào (`main`).
    pub entry: u32,
}

impl Module {
    /// Tổng số lệnh của mọi hàm — dùng cho test "chống xanh-giả".
    pub fn total_code(&self) -> usize {
        self.funcs.iter().map(|f| f.code.len()).sum()
    }

    /// Kiểm **cấu trúc tối thiểu** (ST-19; verifier đầy đủ là ST-21): chỉ số hợp lệ + độ dài bảng.
    pub fn is_well_formed(&self) -> bool {
        if self.version != VERSION || self.entry as usize >= self.funcs.len() {
            return false;
        }
        self.funcs.iter().all(|f| {
            f.code.len() == f.spans.len()
                && !f.code.is_empty()
                && f.code.iter().all(|ins| match ins {
                    Instr::Const(i) | Instr::TestLit(i) => (*i as usize) < self.consts.len(),
                    Instr::Call(fi, _) | Instr::MakeClosure(fi, _) => {
                        (*fi as usize) < self.funcs.len()
                    }
                    _ => true,
                })
        })
    }
}

/// Hash nguồn 32 byte = **SHA-256 thật** (ST-30, VD-54 (1)) — dùng cho `VBC1` **và** khoá cache.
///
/// Trước ST-30 là FNV-1a × 4 seed ("chỉ là khoá cache"); nay là hàm băm mật mã: đổi một byte nguồn
/// ⇒ hash đổi, và có **kháng đụng độ** ở mức dùng cho consent/quyền (§11.3).
pub fn source_hash(src: &str) -> [u8; HASH_LEN] {
    bytes_hash(src.as_bytes())
}

/// **VS3-5a (VD-271)** — SHA-256 trên **byte thô**; dùng cho dữ liệu nhị phân (tarball gói HTTP).
///
/// Cùng một hàm băm với [`source_hash`] (`source_hash(s) == bytes_hash(s.as_bytes())`), chỉ khác
/// kiểu đầu vào. Không thêm crate: `sha2` đã là dependency được duyệt (VD-54 (1)).
pub fn bytes_hash(bytes: &[u8]) -> [u8; HASH_LEN] {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    let out = h.finalize();
    let mut buf = [0u8; HASH_LEN];
    buf.copy_from_slice(&out);
    buf
}
