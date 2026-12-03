#[cfg(not(target_os = "android"))]
fn main() -> Result<(), rust_flutter::Error> {
    rust_flutter::run_widget(
        "Rust Flutter System Theme",
        rust_flutter_material_example::platform_theme_showcase(),
    )
}

#[cfg(target_os = "android")]
fn main() {}
