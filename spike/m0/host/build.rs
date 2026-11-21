// Compiles ../guest for riscv64im-succinct-zkvm-elf with the Succinct Rust toolchain and exports
// one SP1_ELF_<bin name> variable per guest binary, which `include_elf!` reads.
fn main() {
    sp1_build::build_program("../guest");
}
