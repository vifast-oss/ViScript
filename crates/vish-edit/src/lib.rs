// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-304 (VD-283/VD-284)** — `vish-edit`: ViShell MVP phần A.
//!
//! API tối thiểu cho `vis`/ViShell:
//! - [`Editor`]: buffer đa dòng/thụt lề, cursor, history, tìm mờ (`Ctrl-R`), `Ctrl-C` trả
//!   [`Action::Cancel`]; render màu bằng token **CST** của `vis-syntax`.
//! - [`History`]: append-only, tìm mờ subsequence.
//! - [`read_line`]: raw mode (`rustix::termios` Unix/macOS, `crossterm` Windows — nay ở
//!   `vish-term`) + đọc phím; [`read_line_from`] cho reader/writer bất kỳ (PTY giả).
//!
//! **ST-310b**: `vish-term` là tầng Terminal/Render duy nhất; crate này không tự phát SGR/CSI.
//!
//! 0 `unsafe`; raw-mode guard khôi phục termios khi `Drop` (kể cả panic).

#![forbid(unsafe_code)]

pub mod completion;
pub mod editor;
pub mod history;
pub mod job;
pub mod key;
pub mod render;
pub mod run;
pub mod term;

pub use completion::{complete, prefix_range, Candidate, CandidateKind, CompletionContext};
pub use editor::{Action, Editor};
pub use history::History;
pub use job::{parse_command, JobCommand, JobControl, JobInfo, JobState};
pub use key::{parse_keys, read_key, Key};
pub use run::{doc_dong_ong, read_line, read_line_from, read_line_from_with, LineOng, Outcome};
