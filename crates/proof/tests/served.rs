//! `confined::run` and `confined::start`, from the side of the program that starts it: what it hands over, and each way it ends.

#![expect(clippy::unwrap_used, reason = "a test fails where it unwraps")]

use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use paranoid_sandbox::memfd::{Framebuffer, create_framebuffer, create_sealed};
use paranoid_sandbox::{lockdown, sys};

const DOCUMENT: &[u8] = b"what a stranger wrote";
/// The size of the shared memory: a page of x86-64.
const SHARED: usize = 4096;

/// The programs that have the two ways in.
const RUN: &str = env!("CARGO_BIN_EXE_served");
const START: &str = env!("CARGO_BIN_EXE_started");

struct Served {
    child: Child,
    socket: UnixStream,
    shared: OwnedFd,
}

/// Starts the program as a viewer would, but with `args` after its name and `document` on its stdin.
fn start_with(program: &str, args: &[&str], document: Stdio, leak: Option<i32>) -> Served {
    let (socket, theirs) = UnixStream::pair().unwrap();
    // A program that does not answer fails the test instead of holding it up.
    socket.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    let shared = create_framebuffer(b"shared\0", SHARED).unwrap();
    let mut command = Command::new(program);
    command.args(args).env_clear().stdin(document);
    command.stdout(Stdio::from(OwnedFd::from(theirs))).stderr(Stdio::piped());
    // The descriptor that `confined::run` looks for the shared memory at.
    sys::give_descriptor(&mut command, shared.as_fd(), 3);
    let leaked = create_sealed(b"leaked\0", DOCUMENT).unwrap();
    if let Some(fd) = leak {
        sys::give_descriptor(&mut command, leaked.as_fd(), fd);
    }
    Served { child: command.spawn().unwrap(), socket, shared }
}

fn start(program: &str, more: &[&str], leak: Option<i32>) -> Served {
    let me = std::process::id().to_string();
    let document = create_sealed(b"document\0", DOCUMENT).unwrap();
    let args = [&["--parent", &me, "--arena-mib", "16"], more].concat();
    start_with(program, &args, Stdio::from(document), leak)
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

    /// Hangs up, and returns the signal that ended the program by itself.
    fn killed_by(mut self) -> Option<i32> {
        drop(self.socket);
        // Ten seconds at most, a tenth at a time; then it is this that ends it, by signal 9.
        for _ in 0..100 {
            if self.child.try_wait().unwrap().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        self.child.kill().unwrap();
        self.child.wait().unwrap().signal()
    }
}

#[test]
fn it_reads_its_document_and_writes_what_is_shared() {
    // The second way in leaves the shared memory's descriptor open, for the filter to refuse.
    for (program, open) in [(RUN, 0b111), (START, 0b1111)] {
        let mut served = start(program, &[], None);
        assert_eq!(served.ask(b'n'), 21);
        assert!(lockdown::is_confined(served.child.id()), "it answers only once it is confined");
        assert_eq!(served.ask(b'f'), open, "{program}");
        assert_eq!(served.ask(b'w'), 21);
        let mut shared = Framebuffer::map(served.shared.as_raw_fd()).unwrap();
        assert_eq!(&shared.bytes_mut()[..DOCUMENT.len()], DOCUMENT);
        assert_eq!(served.end(), (Some(0), String::new()), "hung up on, it is done");
    }
}

#[test]
fn a_panic_ends_it_with_its_own_code_and_one_fixed_line() {
    for program in [RUN, START] {
        let mut served = start(program, &[], None);
        served.socket.write_all(b"p").unwrap();
        assert_eq!(served.end(), (Some(70), "confined program: panic\n".to_owned()));
    }
}

#[test]
fn a_breach_of_the_protocol_ends_it() {
    for program in [RUN, START] {
        let mut served = start(program, &[], None);
        served.socket.write_all(b"?").unwrap();
        assert_eq!(served.end().0, Some(4));
    }
}

#[test]
fn an_inherited_descriptor_is_closed_or_it_does_not_start() {
    // Any number will do that is not one of the four.
    let mut served = start(RUN, &[], Some(9));
    assert_eq!(served.ask(b'f'), 0b111);
    assert_eq!(served.end().0, Some(0));
    assert_eq!(start(START, &[], Some(9)).end().0, Some(3));
}

#[test]
fn it_does_not_start_beside_another_thread() {
    assert_eq!(start(env!("CARGO_BIN_EXE_threaded"), &[], None).end().0, Some(3));
}

#[test]
fn the_viewer_says_how_much_processor_time_it_has() {
    /// SIGXCPU's number on x86-64 (`<asm/signal.h>`).
    const SIGXCPU: i32 = 24;
    let mut served = start(RUN, &["--cpu-seconds", "1"], None);
    served.socket.write_all(b"s").unwrap();
    assert_eq!(served.killed_by(), Some(SIGXCPU));
}

#[test]
fn it_takes_no_other_arguments() {
    let me = std::process::id().to_string();
    let good = ["--parent", &me, "--arena-mib", "16"];
    let too_large = ["--parent", &me, "--arena-mib", "65537"];
    let no_time = [&good[..], &["--cpu-seconds", "0"]].concat();
    let too_long = [&good[..], &["--cpu-seconds", "86401"]].concat();
    let more = [&good[..], &["--more", "1"]].concat();
    let none = ["--parent", &me, "--arena-mib", "0"];
    for args in [&[][..], &good[..2], &none, &too_large, &no_time, &too_long, &more] {
        let document = create_sealed(b"document\0", DOCUMENT).unwrap();
        let served = start_with(RUN, args, Stdio::from(document), None);
        assert_eq!(served.end().0, Some(2), "{args:?}");
    }
}

#[test]
fn it_does_not_start_what_it_cannot_confine() {
    let me = std::process::id().to_string();
    for program in [RUN, START] {
        // No document at all, and then a parent that is not its own.
        let args = ["--parent", &me, "--arena-mib", "16"];
        assert_eq!(start_with(program, &args, Stdio::null(), None).end().0, Some(3));
        let document = create_sealed(b"document\0", DOCUMENT).unwrap();
        let args = ["--parent", "1", "--arena-mib", "16"];
        assert_eq!(start_with(program, &args, Stdio::from(document), None).end().0, Some(3));
    }
}
