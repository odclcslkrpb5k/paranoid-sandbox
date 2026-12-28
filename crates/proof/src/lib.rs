//! What the small programs of this crate do, which are started and questioned by the tests beside them: they answer about
//! their document.
//!
//! A question is one byte, an answer eight: `n` the document's length, `f` the descriptors open when it locked down,
//! `w` writes the document into the shared memory and answers with how much. `p` panics, `s` never answers; anything
//! else is a breach of the protocol.

use paranoid_sandbox::confined::{self, Breach, Confined};

#[expect(clippy::panic, clippy::panic_in_result_fn, reason = "one question asks for a panic")]
/// Answers questions until the other side hangs up.
///
/// # Errors
/// [`Breach`] for a question that there is none of.
///
/// # Panics
/// If it is asked to.
pub fn serve(confined: &mut Confined) -> Result<(), Breach> {
    while let Some([question]) = confined::read_frame::<1>() {
        let answer = match question {
            b'n' => u64::try_from(confined.document.bytes().len()).map_err(|_e| Breach)?,
            b'f' => u64::from(confined.fds),
            b'w' => {
                let from = confined.document.bytes();
                let copied = from.iter().zip(confined.shared.bytes_mut()).map(|(a, b)| *b = *a);
                u64::try_from(copied.count()).map_err(|_e| Breach)?
            }
            b's' => loop {
                std::hint::spin_loop();
            },
            b'p' => panic!("asked to"),
            _ => return Err(Breach),
        };
        confined::send_frame(&answer.to_le_bytes())?;
    }
    Ok(())
}
