//! `confined::run`, from the side of the program that starts it: what it hands over, and each way it ends.

#![expect(clippy::unwrap_used, reason = "a test fails where it unwraps")]

use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use paranoid_sandbox::memfd::{Framebuffer, create_framebuffer, create_sealed};
use paranoid_sandbox::{lockdown, sys};

const DOCUMENT: &[u8] = b"what a stranger wrote";
/// The size of the shared memory: a page of x86-64.
const SHARED: usize = 4096;

struct Served {
    child: Child,
    socket: UnixStream,
    shared: OwnedFd,
}

/// Starts the program as a viewer would, but with `args` after its name and `document` on its stdin.
fn start_with(args: &[&str], document: Stdio) -> Served {
    let (socket, theirs) = UnixStream::pair().unwrap();
    // A program that does not answer fails the test instead of holding it up.
    socket.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    let shared = create_framebuffer(b"shared\0", SHARED).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_served"));
    command.args(args).env_clear().stdin(document);
    command.stdout(Stdio::from(OwnedFd::from(theirs))).stderr(Stdio::piped());
    // The descriptor that `confined::run` looks for the shared memory at.
    sys::give_descriptor(&mut command, shared.as_fd(), 3);
    Served { child: command.spawn().unwrap(), socket, shared }
}

fn start() -> Served {
    let me = std::process::id().to_string();
    let document = create_sealed(b"document\0", DOCUMENT).unwrap();
    start_with(&["--parent", &me, "--arena-mib", "16"], Stdio::from(document))
}

impl Served {
    fn ask(&mut self, question: u8) -> u64 {
        self.socket.write_all(&[question]).unwrap();
        let mut answer = [0u8; 8];
        self.socket.read_exact(&mut answer).unwrap();
        u64::from_le_bytes(answer)
    }

    /// Hangs up, and returns how the program ended and what it wrote to stderr.
    fn end(self) -> (Option<i32>, String) {
        drop(self.socket);
        let ended = self.child.wait_with_output().unwrap();
        (ended.status.code(), String::from_utf8(ended.stderr).unwrap())
    }
}

#[test]
fn it_reads_its_document_and_writes_what_is_shared() {
    let mut served = start();
    assert_eq!(served.ask(b'n'), 21);
    assert!(lockdown::is_confined(served.child.id()), "it answers only once it is confined");
    assert_eq!(served.ask(b'f'), 0b111, "the standard three and no other");
    assert_eq!(served.ask(b'w'), 21);
    let mut shared = Framebuffer::map(served.shared.as_raw_fd()).unwrap();
    assert_eq!(&shared.bytes_mut()[..DOCUMENT.len()], DOCUMENT);
    assert_eq!(served.end(), (Some(0), String::new()), "hung up on, it is done");
}

#[test]
fn a_panic_ends_it_with_its_own_code_and_one_fixed_line() {
    let mut served = start();
    served.socket.write_all(b"p").unwrap();
    assert_eq!(served.end(), (Some(70), "confined program: panic\n".to_owned()));
}

#[test]
fn a_breach_of_the_protocol_ends_it() {
    let mut served = start();
    served.socket.write_all(b"?").unwrap();
    assert_eq!(served.end().0, Some(4));
}

#[test]
fn it_takes_no_other_arguments() {
    let me = std::process::id().to_string();
    let too_large = ["--parent", &me, "--arena-mib", "65537"];
    for args in [&[][..], &["--parent", &me], &["--parent", &me, "--arena-mib", "0"], &too_large] {
        let document = create_sealed(b"document\0", DOCUMENT).unwrap();
        assert_eq!(start_with(args, Stdio::from(document)).end().0, Some(2), "{args:?}");
    }
}

#[test]
fn it_does_not_start_what_it_cannot_confine() {
    let me = std::process::id().to_string();
    // No document at all, and then a parent that is not its own.
    let args = ["--parent", &me, "--arena-mib", "16"];
    assert_eq!(start_with(&args, Stdio::null()).end().0, Some(3));
    let document = create_sealed(b"document\0", DOCUMENT).unwrap();
    let args = ["--parent", "1", "--arena-mib", "16"];
    assert_eq!(start_with(&args, Stdio::from(document)).end().0, Some(3));
}
