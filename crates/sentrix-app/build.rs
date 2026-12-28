use std::{fs, path::Path};
fn resources(root: &Path, dir: &Path, xml: &mut String) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            resources(root, &path, xml);
        } else if matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("qml" | "qsb" | "ttf" | "svg" | "png")
        ) || path.ends_with("qmldir")
        {
            let alias = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            xml.push_str(&format!(
                "<file alias=\"{alias}\">{}</file>\n",
                path.display()
                    .to_string()
                    .replace('\\', "/")
                    .replace('&', "&amp;")
            ));
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::current_dir()?
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR")?);
    let mut xml = String::from("<RCC><qresource prefix=\"/\">\n");
    for dir in ["ui", "assets"] {
        println!("cargo:rerun-if-changed=../../{dir}");
        resources(&root, &root.join(dir), &mut xml);
    }
    xml.push_str("</qresource></RCC>");
    let qrc = out.join("sentrix.qrc");
    fs::write(&qrc, xml)?;
    cxx_qt_build::CxxQtBuilder::new()
        .include_prefix("sentrix")
        .qt_module("Quick")
        .qt_module("QuickControls2")
        .file("src/bridge.rs")
        .cpp_files(["src/desktop.h", "src/desktop.cpp"])
        .qrc(qrc)
        .build();
    if std::env::var("CARGO_CFG_TARGET_OS")? == "windows" {
        winresource::WindowsResource::new()
            .set_icon("../../assets/logo.ico")
            .set("ProductName", "SENTRIX")
            .compile()?;
    }
    Ok(())
}
