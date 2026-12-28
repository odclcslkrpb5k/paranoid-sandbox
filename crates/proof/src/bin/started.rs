//! As `served`, but by the way in that needs no `unsafe`.

#![forbid(unsafe_code)]

use paranoid_sandbox::{Arena, confined};

#[global_allocator]
static ARENA: Arena = Arena::new();

fn main() {
    confined::start(&ARENA, paranoid_sandbox_proof::serve)
}
