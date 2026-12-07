// Builds ffi/host.cpp, the host's code of include/zk/, for the tests of tests/agree.rs.
fn main() {
    println!("cargo:rerun-if-changed=ffi/host.cpp");
    println!("cargo:rerun-if-changed=include/zk");
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .file("ffi/host.cpp")
        .include("include")
        .opt_level(2)
        .warnings(true)
        .extra_warnings(true)
        .compile("zkhost");
}
