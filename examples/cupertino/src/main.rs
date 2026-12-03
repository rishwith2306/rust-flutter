#[cfg(not(target_os = "android"))]
fn main() -> Result<(), rust_flutter::Error> {
    let (root, binding, on_back) =
        rust_flutter_cupertino_example::showcase_with_binding_and_back_handler();
    rust_flutter::run_with_options(
        "Rust Flutter Cupertino Showcase",
        rust_flutter::native_options(rust_flutter::GraphicsBackend::Auto),
        rust_flutter::WidgetApplication::with_binding(root, binding).with_back_handler(on_back),
    )
}

#[cfg(target_os = "android")]
fn main() {}
