fn main() -> Result<(), Box<dyn std::error::Error>> {
    slint_build::compile("../../ui/app.slint")?;
    if std::env::var("CARGO_CFG_TARGET_OS")? == "windows" {
        winresource::WindowsResource::new()
            .set_icon("../../assets/logo.ico")
            .set("ProductName", "SENTRIX")
            .compile()?;
    }
    Ok(())
}
