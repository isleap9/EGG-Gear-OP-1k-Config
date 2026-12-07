// Embeds the Akari icon and version info into the Windows executable.
fn main() {
    println!("cargo:rerun-if-changed=assets/AkariLogo.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/AkariLogo.ico")
            .set("ProductName", "Akari Tune")
            .set("FileDescription", "Akari Tune - configuration for the Endgame Gear OP1 8K");
        res.compile().expect("embed Windows resources");
    }
}
