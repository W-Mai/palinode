fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        for dir in ["/opt/homebrew/lib", "/usr/local/lib"] {
            if std::path::Path::new(dir).join("libSDL2.dylib").is_file() {
                println!("cargo:rustc-link-search=native={dir}");
                break;
            }
        }
    }
}
