//! As `started`, but with another thread there already, which the filter would not cover: it must not start.

#![forbid(unsafe_code)]

use paranoid_sandbox::{Arena, confined};

#[global_allocator]
static ARENA: Arena = Arena::new();

fn main() {
    let _other = std::thread::spawn(std::thread::park);
    confined::start(&ARENA, paranoid_sandbox_proof::serve)
}
