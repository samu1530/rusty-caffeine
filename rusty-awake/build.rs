fn main() {
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico")
        .set_manifest_file("app.manifest")
        .set("ProductName", "Rusty Caffeine")
        .set("FileDescription", "Rusty Caffeine");
    res.compile().expect("could not embed the icon and manifest");
}
