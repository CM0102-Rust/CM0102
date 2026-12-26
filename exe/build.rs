// The exe's own image covers the original image's range (0x400000..0xde7000): in a 32-bit process Windows puts its
// mapped files, stacks and heaps there before any code of ours runs, and only the exe's image comes first.
// - /BASE:0x400000, without ASLR or relocations: the image starts where cm0102.exe started;
// - /ALIGN:0x1000000: the linker's first section goes to 0x1400000, past the original range, which stays a reserved
//   gap of our image;
// - engenharia-reversa/montar_exe.py then adds the section `.orig` over that gap (uninitialized, read-write-execute),
//   without moving anything, and writes cm0102-rust.exe; src/main.rs fills it at start-up.
fn main() {
    println!("cargo:rustc-link-arg-bins=/BASE:0x400000");
    println!("cargo:rustc-link-arg-bins=/FIXED");
    println!("cargo:rustc-link-arg-bins=/DYNAMICBASE:NO");
    println!("cargo:rustc-link-arg-bins=/ALIGN:0x1000000");
    // the 64-bit build: without high entropy Windows fills the process from its lowest addresses, so what the game sees
    // stays below 4 GB, where its 4-byte addresses reach, until those are full (win32_x64.rs refuses what comes above)
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64") {
        println!("cargo:rustc-link-arg-bins=/HIGHENTROPYVA:NO");
    }
    // the linker's map (target/.../cm0102.map): the Rust function at an address of a stop ("called from")
    println!("cargo:rustc-link-arg-bins=/MAP");
}
