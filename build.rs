// fn main() {
//     let icon_path = "assets/icon.ico";
//     if !std::path::Path::new(icon_path).exists() {
//         println!("cargo:warning=No icon found at {icon_path}");
//     }
// }

fn main() {
    if std::path::Path::new("assets/icon.ico").exists() {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico"); // Embed your icon
        res.compile().expect("Failed to embed icon");
    } else {
        println!("cargo:warning=No icon found at assets/icon.ico");
    }
}
