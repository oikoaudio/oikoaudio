fn main() {
    cc::Build::new()
        .cpp(true)
        .std("c++20")
        .include("../../vendor/tuning-library/include")
        .file("native/tuning.cpp")
        // The library's path for an unmapped reference note, which the wrapper never takes.
        .flag_if_supported("-Wno-maybe-uninitialized")
        .compile("oiko_tuning");
    println!("cargo:rerun-if-changed=native/tuning.cpp");
    println!("cargo:rerun-if-changed=../../vendor/tuning-library/include");
}
