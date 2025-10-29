fn main() {
    cc::Build::new()
        .file("src/hello.c")
        .compiler("/home/murisi/.risc0/toolchains/v2024.1.5-cpp-x86_64-unknown-linux-gnu/riscv32im-linux-x86_64/bin/riscv32-unknown-elf-gcc")
        .compile("hello");
    cc::Build::new()
        .file("src/fact.c")
        .compiler("/home/murisi/.risc0/toolchains/v2024.1.5-cpp-x86_64-unknown-linux-gnu/riscv32im-linux-x86_64/bin/riscv32-unknown-elf-gcc")
        .compile("fact");
    println!("cargo::rerun-if-changed=src/hello.c");
    println!("cargo::rerun-if-changed=src/fact.c");
    println!("cargo::rustc-link-search=native={}", "/home/murisi/.local/lib/");
    println!("cargo::rustc-link-search=native={}", "/home/murisi/.risc0/toolchains/v2024.1.5-cpp-x86_64-unknown-linux-gnu/riscv32im-linux-x86_64/riscv32-unknown-elf/lib/");
    println!("cargo:rustc-link-lib=static=chicken-static");
    println!("cargo:rustc-link-lib=static=c");
    println!("cargo::rustc-link-arg-bins=--unresolved-symbols=ignore-in-object-files");
    println!("cargo::rustc-link-arg-bins=--allow-multiple-definition");
    println!("cargo::rustc-link-arg-bins=--error-limit=0");
}
