# paranoid-sandbox

Confines the program that reads what strangers wrote. Once it is locked down, the program can read and write three
descriptors and exit, and nothing else: it cannot open a file, reach the network, start a program or ask for memory. A
fault in its parser is then worth nothing to the person who wrote the document. No dependencies, not even `libc`.
Linux on x86-64.

It follows the [Paranoid standard](https://github.com/odclcslkrpb5k/paranoid-typescript) and its Rust appendix. It began as a part of
[Mainsheet](https://github.com/odclcslkrpb5k/mainsheet), a document viewer, whose three confined programs start with it.

## Use

The confined program, whole:

```rust,ignore
use paranoid_sandbox::Arena;
use paranoid_sandbox::confined::{self, Breach, Confined};

#[global_allocator]
static ARENA: Arena = Arena::new();

#[expect(unsafe_code, reason = "confined::run asks to be the first thing main does")]
fn main() {
    // SAFETY: it is the first thing main does, and nothing here owns a descriptor.
    unsafe { confined::run(&ARENA, serve) }
}

fn serve(confined: &mut Confined) -> Result<(), Breach> {
    while let Some(question) = confined::read_frame::<16>() {
        // confined.document.bytes() is the document, confined.shared.bytes_mut() the memory both can see.
        confined::send_frame(&answer(&question, confined))?;
    }
    Ok(())
}
```

A program that forbids `unsafe` starts by `confined::start(&ARENA, serve)`, which needs none. It closes no descriptor, so its parent
must leave none open but these four, and it must not have started a thread; else it exits with 3.

`crates/proof/src/bin/served.rs` is such a program, and `crates/proof/tests/served.rs` starts it as a viewer does: the document as
a sealed memory file on stdin, a socket on stdout, a pipe on stderr, the shared memory as descriptor 3. The program that
starts it must do three things:

1. Ask `lockdown::is_confined(pid)` once the program has said that it is ready, before it relies on the confinement.
2. Believe nothing the program says. A confined program can still lie: check every length and every number.
3. Give each question a deadline, and kill the program when it passes. (The hour of processor time that it has in all, or
   what `--cpu-seconds` says, is a last line only. SIGXCPU, 24, is its sign.)

A program that uses this needs, in its own workspace:

- `panic = "unwind"` in the root manifest's release profile, or a panic takes the whole program with it.
- No `HashMap` with its usual state, no `Instant`, no `std::process::abort`: each may make a system call that kills the
  program. `clippy.toml` here has the list, to copy.

## What is in it

| Module | |
|---|---|
| `confined` | The start of a confined program, from its first line to the filter, in two ways, and its frames |
| `lockdown` | The steps, one by one, for a program that needs another start; and `is_confined`, for the other side |
| `filter` | The seccomp filter: five calls, two of them on descriptors 0 to 2 only |
| `arena` | A heap that makes no system call once it is reserved. Zeros that nobody touched cost nothing |
| `memfd` | Sealed memory files: a document that cannot change, and shared memory whose size cannot |
| `sys` | The system calls themselves, by the instruction |

[docs/design.md](docs/design.md) says what can go wrong, what is done about each, why it was built so, and what it does
**not** do.

## Depending on it

By commit, as the family does:

```toml
paranoid-sandbox = { git = "https://github.com/odclcslkrpb5k/paranoid-sandbox", rev = "<full commit>" }
```

## Working on it

Only Docker is needed.

    ./check                   the gate: every check, and the proof on glibc and on musl
    ./dev prove-checks        plants each bug of tools/plants.txt and sees the gate catch it
    ./dev tools/prove timing 200

MIT.
