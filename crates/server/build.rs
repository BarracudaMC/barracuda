// Compiles the C core (inventory) into the Rust crate.
// The C sources live in `native/core` (monorepo layout).
fn main() {
    let native = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../native/core");
    cc::Build::new()
        .file(native.join("src/inventory.c"))
        .include(native.join("include"))
        .flag_if_supported("-O3")
        .compile("barracuda_inventory_c");
    println!(
        "cargo:rerun-if-changed={}",
        native.join("src/inventory.c").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        native.join("include/barracuda/core.h").display()
    );
}
