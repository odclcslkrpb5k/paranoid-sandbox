# Design

## What it is for

A program that parses a document is one mistake away from doing what the document's author wants. So the parsing is done by a
separate program that has already given up everything an attacker could use. The adversary here controls every byte of the document
and is assumed to have taken over the confined program completely. They should gain nothing by it but the power to
give wrong answers.

Two programs are involved: the **confined** one, which reads the document, and the one that **starts** it (a viewer), which is
trusted, never parses the document, and looks after the first.

## The start

`confined::run` does these in this order, and `tools/structure` and the proof fail if the order changes:

1. Close every descriptor above 2, but for the shared memory, which is mapped and then closed too.
2. Reserve the heap in one piece, and map the document, which must be a memory file sealed against any change.
3. No new privileges; die with the parent, which must still be the one that started it; no core dumps; limits on address
   space and processor time; first to go when memory runs out.
4. Check that exactly descriptors 0, 1 and 2 are open, and that they are a file, a socket and a pipe.
5. Not dumpable: other programs of the user cannot trace it.
6. Make panics safe: one is caught now, since the first unwinding makes a `futex` call, and the hook that prints a panic becomes
   one fixed line, since the usual one may open files.
7. Install the filter. Only now is a byte of the document looked at.

## Hazards and controls

| Hazard | Control | Rung |
|---|---|---|
| The parser is taken over and opens files, connects, starts programs | The filter allows `read` and `write` on descriptors 0 to 2, `exit`, `exit_group` and `rt_sigreturn`. The rest does not exist for the program | Eliminate |
| The same through another door: the x32 or i386 calls | Other architectures and numbers are killed; the proof tries them | Eliminate |
| An inherited descriptor is a way out | All are closed first, and what is left is counted and its kind checked | Eliminate |
| A terminal as stderr obeys escape sequences | stderr must be a pipe | Eliminate |
| The document changes while it is read | Sealed against writing, shrinking and growing, or it is not mapped | Eliminate |
| Shared memory shrinks under whoever reads it, who then crashes | Sealed at its size | Eliminate |
| The confinement silently fails | The one that starts it reads in `/proc/PID/status` that the program has exactly one filter more than itself | Engineer |
| A panic ends the program with half an answer | Caught; the program ends with code 70 | Protect |
| Endless work or memory | Limits on processor time and address space, and a heap that cannot grow. A finer allowance is the program's own business, and deadlines its parent's | Protect |
| The one that started it dies | The program is killed with it | Eliminate |
| A mistake in `unsafe` code here | Two modules and one function have it, counted; every block says why it is sound | Engineer |

## Why it is so

- **A filter, not strict mode.** `SECCOMP_MODE_STRICT` was the plan, but the kernel refuses it to a process that has a filter
  already, as everything in a container, a snap or a browser does. The filter stacks on what is there, and allows less than strict
  mode: strict mode does not look at descriptors.
- **Kill, not refuse.** A forbidden call ends the program with SIGSYS. An error returned to it would let an attacker go on trying, and hide our
  own mistakes.
- **Its own heap.** The usual allocator asks the kernel for memory, which the filter does not allow. The arena takes one region before the
  lockdown. Blocks are powers of two and are never joined again: simple enough to be sure of, at the cost of memory that a long-lived
  program cannot win back. `Arena::take_refused` tells that something had no room, so that the parent can start a fresh one.
- **No `libc` crate, no `rustix`.** Some fifteen calls are made with the instruction itself. A dependency would be linked into every program that
  must not go wrong, for a few lines each.
- **Static musl for what ships.** Ready in 0.88 ms against 1.24 ms with glibc (medians, Mainsheet's workstation, 2026-12-18). Both are proved.
- **`unsafe fn run`.** Closing descriptors that something else owns is unsound, and only `main` can promise that nothing does.
- **`start`, a second way in, without `unsafe`** (2026-12-28, for programs of the family that forbid it). What makes `run` unsafe is that it closes
  descriptors. `start` closes none: the shared memory's stays open, where the filter lets nobody use it, and any other is a reason not to start.
  It can be called at any time, so it looks for other threads: the filter is laid on the thread that asks for it and those it starts later, and
  an older one would stay free.
- **Linux on x86-64 only.** The filter and the calls are written for it, and nothing else is refused politely: it does not compile.

## What it does not do

- **No Landlock.** For a program under this filter it would add nothing: no file can be opened. A program that needs files needs another design.
- **One filter.** There is no way yet to allow another call. A program that must, for one, map memory that it is sent while it runs cannot
  use this. When one is needed it will be a second fixed filter, reviewed as this one was, not a list that each program fills in.
- **No clock.** `Instant::now` mostly works, for the kernel lets it be read without a call; where it does not, the call kills. `clock_gettime` was asked for
  (2026-12-28) and is not allowed: its clock can be that of another process, whose waking and sleeping it would tell. Whoever asks a confined program for something can
  tell it the time, and work can be cut by amount.
- **It does not hide time or the processor.** A confined program can measure and can use a fault of the processor; what it
  learns it can only tell its parent.
- **The kernel remains.** Two calls, `uretprobe` and `uprobe`, pass every filter by the kernel's design. From an ordinary place they do nothing: the first is ended, the second
  gets an error before anything else is done (`arch/x86/kernel/uprobes.c`, read 2026-12-28). The proof pins exactly that.
- **It does not make the answers true.** Whoever starts a confined program must check all it says.

## The proof

`tools/prove` runs 14 cases on glibc and on static musl, in release builds: what must survive (a caught panic, an overflow, a refused allocation, a
leaked descriptor) and what must be killed (opening a file, a socket, writing to descriptor 3, `HashMap`, a failed allocation). Then the
matrix: 465 calls attempted from a confined program, which is every x86-64 number from 0 to 460 but the five allowed, the x32 forms of
those five, and four of i386, each with arguments that no call can use. The filter is also run by an interpreter in its unit tests.
`crates/proof/tests/served.rs` covers `confined::run` from outside: what is handed over and each way it ends.
