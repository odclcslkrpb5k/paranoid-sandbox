# shellcheck shell=bash
# shellcheck disable=SC2329 # prove-checks calls each function by its name
# The planted bugs: one function each, run at the top of a copy of the tree. tools/plants.txt says
# which gate step must catch each, and why.

plant_unreviewed_tool_revision() {
  sed -i -E 's/^(ARG PARANOID_TOOLS_REV=).*/\10123456789abcdef0123456789abcdef01234567/' Dockerfile
}
plant_member_profile() {
  printf '\n[profile.release]\noverflow-checks = false\n' >> crates/sandbox/Cargo.toml
}
# Necessary unsafe, not an empty block: an empty `unsafe {}` fails through unused_unsafe whether
# or not the policy holds, so it proves nothing (Rust appendix).
plant_unsafe_call() {
  printf '\n/// # Safety\n/// None.\npub unsafe fn raw() {}\npub fn planted() {\n    // SAFETY: none needed.\n    unsafe { raw() }\n}\n' \
    >> crates/sandbox/src/memfd.rs
}
plant_unsafe_exception() {
  printf '\n#[expect(unsafe_code, reason = "planted")]\npub fn planted() {}\n' >> crates/sandbox/src/lockdown.rs
}
plant_a_dependency() {
  printf '\n[dependencies]\nlibc = "=0.2.180"\n' >> crates/sandbox/Cargo.toml
  printf '\n[[package]]\nname = "libc"\nversion = "0.2.180"\n' >> Cargo.lock
}
plant_lockdown_reordered() {
  sed -i '/^    lockdown::prepare_panics(2);$/d' crates/proof/src/main.rs
  sed -i 's/^    lockdown::confine().map_err(|e| e.to_string())?;$/&\n    lockdown::prepare_panics(2);/' crates/proof/src/main.rs
}
plant_helper_lockdown_reordered() {
  sed -i '/^    lockdown::prepare_panics(2);$/d' crates/sandbox/src/confined.rs
  sed -i 's/^    lockdown::confine().map_err(|_e| ())?;$/&\n    lockdown::prepare_panics(2);/' crates/sandbox/src/confined.rs
}
plant_constant_unexplained() {
  printf '\npub const PLANTED_SEED: u64 = 0x9e37_79b9_7f4a_7c15;\n' >> crates/sandbox/src/lib.rs
}
plant_script_not_executable() {
  printf '#!/usr/bin/env bash\necho planted\n' > tools/planted
  git add tools/planted
}
plant_unwrap_in_sandbox() {
  printf '\n#[must_use]\npub fn planted(v: Option<u32>) -> u32 {\n    v.unwrap()\n}\n' >> crates/sandbox/src/confined.rs
}
plant_println_in_sandbox() {
  printf '\npub fn planted() {\n    println!("planted");\n}\n' >> crates/sandbox/src/confined.rs
}
plant_hashmap_in_sandbox() {
  printf '\n#[must_use]\npub fn planted() -> std::collections::HashMap<u8, u8> {\n    std::collections::HashMap::default()\n}\n' \
    >> crates/sandbox/src/confined.rs
}
plant_new_way_to_panic() {
  # In a release build only: a copy whose size the document chooses.
  sed -i 's/^        sys::sealed_bytes(&self\.mapping)$/        let bytes = sys::sealed_bytes(\&self.mapping);\n        if cfg!(not(debug_assertions)) {\n            std::hint::black_box(bytes.to_vec());\n        }\n        bytes/' \
    crates/sandbox/src/memfd.rs
}
plant_filter_allows_fd3() {
  sed -i 's/^pub const HIGHEST_FD: u32 = 2;$/pub const HIGHEST_FD: u32 = 3;/' crates/sandbox/src/filter.rs
}
plant_arena_reuses_across_classes() {
  sed -i 's/^        let Some(class) = class_of(layout) else { return ptr::null_mut() };$/        let Some(class) = class_of(layout).map(|_| 0) else { return ptr::null_mut() };/' \
    crates/sandbox/src/arena.rs
}
plant_arena_says_nothing_of_no_room() {
  sed -i 's/^            self\.refused = true;$/            self.refused = false;/' crates/sandbox/src/arena.rs
}
plant_framebuffer_unsealed() {
  sed -i '/^    sys::add_seals(fd.as_raw_fd(), FRAMEBUFFER_SEALS)?;$/d' crates/sandbox/src/memfd.rs
}
plant_arena_of_any_size() {
  sed -i 's/within(mib, MAX_ARENA_MIB)?/within(mib, MAX_ARENA_MIB * 2)?/' crates/sandbox/src/confined.rs
}
plant_breach_is_a_good_end() {
  sed -i 's/^        Ok(Err(Breach)) => sys::exit(EXIT_PROTOCOL),$/        Ok(Err(Breach)) => sys::exit(if cfg!(debug_assertions) { 0 } else { EXIT_PROTOCOL }),/' crates/sandbox/src/confined.rs
}
plant_another_parent_is_taken() {
  sed -i 's/^    if found != parent {$/    if found != parent \&\& !cfg!(debug_assertions) {/' crates/sandbox/src/lockdown.rs
}
plant_deleted_test() {
  perl -0pi -e 's/\n    #\[test\]\n    fn the_high_water_mark_counts.*?\n    \}\n//s' crates/sandbox/src/arena.rs
}
plant_unwinder_not_warmed() {
  # The proof's program never prepares for panics. (In the sandbox crate it would first show in the
  # panic sites; the call stays in its place, or it would show in the order of the steps.)
  sed -i 's/^    lockdown::prepare_panics(2);$/    if std::env::args().len() > 99 {\n        lockdown::prepare_panics(2);\n    }/' crates/proof/src/main.rs
}
plant_filter_never_installed() {
  # In the glibc release build only: the served program's tests would find it in their debug build.
  sed -i 's/^    sys::install_seccomp_filter(&crate::filter::PROGRAM).map_err(Error::Seccomp)$/    if cfg!(all(target_env = "gnu", not(debug_assertions))) {\n        return Ok(());\n    }\n&/' \
    crates/sandbox/src/lockdown.rs
}
plant_descriptors_not_closed() {
  # In the glibc release build only, as above.
  sed -i 's/^    match highest_kept\.checked_add(1) {$/    if cfg!(all(target_env = "gnu", not(debug_assertions))) {\n        return Ok(());\n    }\n&/' \
    crates/sandbox/src/sys.rs
}
plant_descriptor_kinds_ignored() {
  sed -i 's/^    if found == wanted { Ok(()) }/    if found.len() == wanted.len() { Ok(()) }/' crates/sandbox/src/lockdown.rs
}
plant_panic_aborts_on_musl() {
  # Only what ships loses its unwinding: the tests and the panic list are built for glibc.
  mkdir -p .cargo
  printf '[target.x86_64-unknown-linux-musl]\nrustflags = ["-Cpanic=abort"]\n' > .cargo/config.toml
}
plant_start_beside_a_thread() {
  sed -i 's/^    if !lockdown::is_single_threaded() {$/    if !lockdown::is_single_threaded() \&\& !cfg!(debug_assertions) {/' crates/sandbox/src/confined.rs
}
plant_start_with_a_leak() {
  # What is open beyond what should be is passed over.
  sed -i 's/^    if found == wanted { Ok(()) }/    if found.starts_with(\&wanted) { Ok(()) }/' crates/sandbox/src/lockdown.rs
}
plant_processor_time_not_as_said() {
  sed -i 's/^        Some(seconds) => within(seconds, MAX_CPU_SECONDS)?,$/        Some(seconds) => within(seconds, MAX_CPU_SECONDS)?.max(60),/' crates/sandbox/src/confined.rs
}
plant_zeros_not_cleared() {
  sed -i 's/^            return Some((NonNull::new(block)?, false));$/            return Some((NonNull::new(block)?, true));/' crates/sandbox/src/arena.rs
}
plant_zeros_always_written() {
  sed -i 's/^        Some((NonNull::new(self\.pointer(start))?, true))$/        Some((NonNull::new(self.pointer(start))?, false))/' crates/sandbox/src/arena.rs
}
