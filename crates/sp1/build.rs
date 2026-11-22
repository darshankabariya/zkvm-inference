// Compiles ../guest for riscv64im-succinct-zkvm-elf with the Succinct Rust toolchain and exports
// SP1_ELF_intgpt2-guest, which `include_elf!` reads. `locked`: the guest is built with exactly
// the dependency versions of its tracked Cargo.lock.
fn main() {
    let args = sp1_build::BuildArgs {
        locked: true,
        ..Default::default()
    };
    sp1_build::build_program_with_args("../guest", args);
}
