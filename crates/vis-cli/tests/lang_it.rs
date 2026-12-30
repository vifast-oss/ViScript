// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-296a** — binary gộp miền: Ngôn ngữ: HIR/lower/tyck/parser/CLI trait/generic.
//!
//! Các tệp ca gốc nằm trong thư mục cùng tên; `#[path]` giữ nguyên nội dung, không copy test.
//! Tổng số ca/assertion không đổi — chỉ đổi crate test binary.

#[path = "lang_it/ban_ghi_an_danh_ten.rs"]
mod ban_ghi_an_danh_ten;
#[path = "lang_it/generic_cli.rs"]
mod generic_cli;
#[path = "lang_it/ma_truong.rs"]
mod ma_truong;
#[path = "lang_it/main_sig.rs"]
mod main_sig;
#[path = "lang_it/ngoai_vm.rs"]
mod ngoai_vm;
#[path = "lang_it/p0_newtype.rs"]
mod p0_newtype;
#[path = "lang_it/prelude.rs"]
mod prelude;
#[path = "lang_it/ref_identity.rs"]
mod ref_identity;
#[path = "lang_it/ref_weak.rs"]
mod ref_weak;
#[path = "lang_it/sap_xep.rs"]
mod sap_xep;
#[path = "lang_it/self_amp_hop_long.rs"]
mod self_amp_hop_long;
#[path = "lang_it/sem.rs"]
mod sem;
#[path = "lang_it/st1292_path.rs"]
mod st1292_path;
#[path = "lang_it/st1297_pathlike.rs"]
mod st1297_pathlike;
#[path = "lang_it/st1300_path_methods.rs"]
mod st1300_path_methods;
#[path = "lang_it/st316b.rs"]
mod st316b;
#[path = "lang_it/st325d.rs"]
mod st325d;
#[path = "lang_it/st380b_pattern_prefix.rs"]
mod st380b_pattern_prefix;
#[path = "lang_it/st871_generic.rs"]
mod st871_generic;
#[path = "lang_it/stage_dau.rs"]
mod stage_dau;
#[path = "lang_it/trait_cli.rs"]
mod trait_cli;
#[path = "lang_it/vd258_checker.rs"]
mod vd258_checker;
#[path = "lang_it/vd260_parity3.rs"]
mod vd260_parity3;
#[path = "lang_it/vd260_rest_pattern.rs"]
mod vd260_rest_pattern;
#[path = "lang_it/vd260_semantics3.rs"]
mod vd260_semantics3;
#[path = "lang_it/vd262_globals.rs"]
mod vd262_globals;
#[path = "lang_it/vd262_method.rs"]
mod vd262_method;
#[path = "lang_it/vd263_ctrl.rs"]
mod vd263_ctrl;
#[path = "lang_it/vd263_generic.rs"]
mod vd263_generic;
#[path = "lang_it/vd263_letelse.rs"]
mod vd263_letelse;
#[path = "lang_it/vd263_withunit.rs"]
mod vd263_withunit;
#[path = "lang_it/vd264_infer.rs"]
mod vd264_infer;
#[path = "lang_it/vd264_range.rs"]
mod vd264_range;
#[path = "lang_it/vd265_genericres.rs"]
mod vd265_genericres;
#[path = "lang_it/vd265_methodret.rs"]
mod vd265_methodret;
#[path = "lang_it/vd265_stdlib.rs"]
mod vd265_stdlib;
#[path = "lang_it/vd266_intlit.rs"]
mod vd266_intlit;
#[path = "lang_it/vd266_pexpr.rs"]
mod vd266_pexpr;
#[path = "lang_it/vd267_enumalloc.rs"]
mod vd267_enumalloc;
#[path = "lang_it/vd267_fmt_size.rs"]
mod vd267_fmt_size;
#[path = "lang_it/vd267_fmtstdin.rs"]
mod vd267_fmtstdin;
#[path = "lang_it/vd267_panic.rs"]
mod vd267_panic;
#[path = "lang_it/vd268_nestassign.rs"]
mod vd268_nestassign;
#[path = "lang_it/vd269_fmtmode.rs"]
mod vd269_fmtmode;
#[path = "lang_it/vd269_optmethod.rs"]
mod vd269_optmethod;
#[path = "lang_it/vd269_strpad.rs"]
mod vd269_strpad;
#[path = "lang_it/vd270_eq_record.rs"]
mod vd270_eq_record;
#[path = "lang_it/vd270_impl_generic.rs"]
mod vd270_impl_generic;
#[path = "lang_it/vd270_impl_module.rs"]
mod vd270_impl_module;
#[path = "lang_it/vd270_matches.rs"]
mod vd270_matches;
#[path = "lang_it/vd270_r5c_sugar.rs"]
mod vd270_r5c_sugar;
#[path = "lang_it/vd270_sugar_arity.rs"]
mod vd270_sugar_arity;
#[path = "lang_it/vd_204.rs"]
mod vd_204;
#[path = "lang_it/vd_205.rs"]
mod vd_205;

#[path = "lang_it/dyn_ret_bprime.rs"]
mod dyn_ret_bprime;
#[path = "lang_it/dyn_v20.rs"]
mod dyn_v20;
#[path = "lang_it/set_v20.rs"]
mod set_v20;
#[path = "lang_it/st530_lambda_ctx.rs"]
mod st530_lambda_ctx;
#[path = "lang_it/st531_r6.rs"]
mod st531_r6;
#[path = "lang_it/st532_set_cow.rs"]
mod st532_set_cow;
#[path = "lang_it/st534_dyn_neg250.rs"]
mod st534_dyn_neg250;
#[path = "lang_it/st546_generic_sound.rs"]
mod st546_generic_sound;
#[path = "lang_it/st616_for_chan_doan.rs"]
mod st616_for_chan_doan;

#[path = "lang_it/st613_str_append.rs"]
mod st613_str_append;

#[path = "lang_it/st611_derive_json.rs"]
mod st611_derive_json;

#[path = "lang_it/st599_method_typeref.rs"]
mod st599_method_typeref;

#[path = "lang_it/st596_249b.rs"]
mod st596_249b;

#[path = "lang_it/st592_chan_doan.rs"]
mod st592_chan_doan;

#[path = "lang_it/st590_kieu_hop.rs"]
mod st590_kieu_hop;

#[path = "lang_it/defer_it.rs"]
mod defer_it;
#[path = "lang_it/st549_ctor_infer.rs"]
mod st549_ctor_infer;
#[path = "lang_it/st821_toantu_in.rs"]
mod st821_toantu_in;
#[path = "lang_it/st822_slice.rs"]
mod st822_slice;
#[path = "lang_it/st823_ctor_enum.rs"]
mod st823_ctor_enum;
#[path = "lang_it/stream_v20.rs"]
mod stream_v20;
#[path = "lang_it/vd_208.rs"]
mod vd_208;
#[path = "lang_it/vd_212.rs"]
mod vd_212;
#[path = "lang_it/vd_215.rs"]
mod vd_215;
#[path = "lang_it/vd_218.rs"]
mod vd_218;
#[path = "lang_it/vd_223.rs"]
mod vd_223;
#[path = "lang_it/vd_226.rs"]
mod vd_226;
#[path = "lang_it/vd_227.rs"]
mod vd_227;
#[path = "lang_it/vd_228.rs"]
mod vd_228;

#[path = "lang_it/st1388_derive.rs"]
mod st1388_derive;

#[path = "lang_it/st1709_nhan_vong.rs"]
mod st1709_nhan_vong;
