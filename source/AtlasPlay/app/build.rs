fn main() {
    // The app bundles the built UI (`ui/dist`, tauri.conf.json's resources), which `tauri build` makes first
    // (`npm run build:release`) and which isn't in the repository. Without it, `cargo check` or `cargo test`
    // on a fresh clone would fail here: an empty folder stands in until the UI is built.
    let dist = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/dist");
    if !dist.exists() {
        std::fs::create_dir_all(&dist).expect("creating ui/dist");
    }
    println!("cargo:rerun-if-changed=native/window.c");
    cc::Build::new().file("native/window.c").compile("atlas_window");
    for lib in ["user32", "gdi32", "gdiplus", "msimg32"] {
        println!("cargo:rustc-link-lib={lib}");
    }
    tauri_build::build()
}
