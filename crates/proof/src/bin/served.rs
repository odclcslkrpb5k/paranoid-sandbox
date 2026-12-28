//! The smallest program that starts by `confined::run`, for the tests beside it: it answers questions about its
//! document. It is an example as well: this is all that a program needs to be confined.
//!
//! A question is one byte, an answer eight: `n` the document's length, `f` the descriptors open when it locked down,
//! `w` writes the document into the shared memory and answers with how much. `p` panics; anything else is a
//! breach of the protocol.

use paranoid_sandbox::Arena;
use paranoid_sandbox::confined::{self, Breach, Confined};

#[global_allocator]
static ARENA: Arena = Arena::new();

#[expect(unsafe_code, reason = "confined::run asks to be the first thing main does")]
fn main() {
    // SAFETY: it is the first thing main does, and nothing here owns a descriptor.
    unsafe { confined::run(&ARENA, serve) }
}

#[expect(clippy::panic, clippy::panic_in_result_fn, reason = "one question asks for a panic")]
fn serve(confined: &mut Confined) -> Result<(), Breach> {
    while let Some([question]) = confined::read_frame::<1>() {
        let answer = match question {
            b'n' => u64::try_from(confined.document.bytes().len()).map_err(|_e| Breach)?,
            b'f' => u64::from(confined.fds),
            b'w' => {
                let from = confined.document.bytes();
                let copied = from.iter().zip(confined.shared.bytes_mut()).map(|(a, b)| *b = *a);
                u64::try_from(copied.count()).map_err(|_e| Breach)?
            }
            b'p' => panic!("asked to"),
            _ => return Err(Breach),
        };
        confined::send_frame(&answer.to_le_bytes())?;
    }
    Ok(())
}
