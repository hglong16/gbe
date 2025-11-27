fn main() {
    // Add homebrew lib path for macOS
    if cfg!(target_os = "macos") {
        println!("cargo:rustc-link-search=/opt/homebrew/lib");
    }

    // For Linux, pkg-config will handle it
    // For Windows, manual SDL2_ttf setup required
}
