fn main() {
    println!("cargo:rerun-if-changed=assets/wbs-builder.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/wbs-builder.ico")
            .compile()
            .expect("failed to embed the Windows application icon");
    }
}
