fn main() {
    println!("cargo:rerun-if-changed=assets/icons/kissa.ico");

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/kissa.ico");
        if let Err(err) = res.compile() {
            panic!("Failed to embed Windows application icon: {err}");
        }
    }
}
