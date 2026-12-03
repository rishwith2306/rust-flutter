use rust_flutter::{egui, element::ElementTree, layout::BoxConstraints};

#[test]
fn showcase_lays_out_in_a_normal_window() {
    let ctx = egui::Context::default();
    let mut tree = ElementTree::new(&ctx, rust_flutter_cupertino_example::showcase()).unwrap();
    let _ = ctx.run(Default::default(), |_| {
        let constraints = BoxConstraints::tight(egui::vec2(800.0, 600.0)).unwrap();
        assert_eq!(
            tree.layout(constraints).unwrap().size,
            egui::vec2(800.0, 600.0)
        );
    });
}
