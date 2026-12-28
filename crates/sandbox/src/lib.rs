#![deny(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::string_slice,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented
)]
//! The confinement of a program that reads what strangers wrote (docs/design.md): raw syscalls, the heap that works without
//! them, sealed document memfds, and the lockdown under a seccomp filter that allows only reads
//! and writes on descriptors 0-2 and exiting.
//!
//! `unsafe` code is in `sys.rs` (the syscall instruction and slices over mapped memory), in `arena.rs`
//! (the allocator) and in `confined::run`, whose caller vouches for one thing. tools/structure counts the
//! exceptions and refuses `unsafe` anywhere else. Linux on x86-64 only, like every release.

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
compile_error!("paranoid-sandbox supports Linux on x86-64 only");

pub mod arena;
pub mod confined;
pub mod filter;
pub mod lockdown;
pub mod memfd;
pub mod sys;

pub use arena::Arena;
pub use sys::{Errno, exit};
