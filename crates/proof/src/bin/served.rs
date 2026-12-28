//! The smallest program that starts by `confined::run`, for the tests beside it: it answers questions about its
//! document. It is an example as well: this is all that a program needs to be confined.
//! What it does is in the crate's `serve`.

use paranoid_sandbox::Arena;
use paranoid_sandbox::confined;
use paranoid_sandbox_proof::serve;

#[global_allocator]
static ARENA: Arena = Arena::new();

#[expect(unsafe_code, reason = "confined::run asks to be the first thing main does")]
fn main() {
    // SAFETY: it is the first thing main does, and nothing here owns a descriptor.
    unsafe { confined::run(&ARENA, serve) }
}
