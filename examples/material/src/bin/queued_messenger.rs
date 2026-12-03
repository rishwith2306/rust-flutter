#[cfg(not(target_os = "android"))]
fn main() -> Result<(), rust_flutter::Error> {
    let (root, binding) = rust_flutter_material_example::queued_messenger_showcase_with_binding();
    rust_flutter::run(
        "Rust Flutter Snackbar Queue",
        rust_flutter::WidgetApplication::with_binding(root, binding),
    )
}

#[cfg(target_os = "android")]
fn main() {}
