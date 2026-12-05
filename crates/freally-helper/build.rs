// Phase 17g — binary hardening flags for the `freally-helper`
// elevated worker binary.
//
// Mirrors `crates/freally-cli/build.rs` and
// `apps/freally-ui/src-tauri/build.rs`. The helper runs with
// elevated privileges on Linux (via `sudo` / `polkit`); the same
// memory-corruption mitigations the main CLI gets are doubly
// important here, because a compromised helper holds root.
//
// Linux: full RELRO + BIND_NOW + noexecstack. Tells the dynamic
// linker to (1) resolve every PLT entry at load time (BIND_NOW) and
// (2) write-protect both the relocation table and the GOT after
// relocation (RELRO). The combination closes the GOT-overwrite class
// of memory-corruption exploit. NX is on by default since
// gcc 4.5 / binutils 2.20 but we declare it explicitly so a
// downgraded toolchain still produces a hardened binary.
//
// Windows: the MSVC linker's defaults give ASLR (high entropy) and DEP.
// Control Flow Guard is not on: rustc emits it only with
// `-C control-flow-guard`, which no build sets yet (docs/SECURITY.md).
//
// macOS: Apple's linker defaults give a PIE and a non-executable stack.
// No pointer authentication: aarch64-apple-darwin is arm64, not arm64e.
//
// All other targets fall through to the default linker flags.

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "linux" {
        // -Wl prefixes pass these straight through to the linker. The
        // ordering matters: relro before now, matching what e.g. the
        // Debian hardening defaults emit. The flags are no-ops on
        // statically-linked targets but harmless.
        println!("cargo:rustc-link-arg=-Wl,-z,relro");
        println!("cargo:rustc-link-arg=-Wl,-z,now");
        println!("cargo:rustc-link-arg=-Wl,-z,noexecstack");
    }
}
