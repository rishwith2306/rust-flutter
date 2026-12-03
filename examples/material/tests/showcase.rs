use rust_flutter::{
    egui::{self, pos2, vec2},
    element::ElementTree,
    layout::BoxConstraints,
};

#[test]
fn compact_showcase_scrolls_to_its_lower_actions() {
    let ctx = egui::Context::default();
    let (root, binding, _) =
        rust_flutter_material_example::showcase_with_binding_and_back_handler();
    let mut tree = ElementTree::new(&ctx, root).unwrap();
    let mut frame = |events| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    pos2(0.0, 0.0),
                    vec2(480.0, 500.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut frame = binding.begin_egui_frame(ctx).unwrap();
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        tree.show_in_gesture_frame(
                            ui,
                            BoxConstraints::tight(vec2(480.0, 500.0)).unwrap(),
                            &mut frame,
                        )
                        .unwrap();
                    });
                assert!(frame.finish().unwrap().failures.is_empty());
            },
        )
    };
    let visible_snackbar = |output: &egui::FullOutput| {
        output.shapes.iter().any(|s| match &s.shape {
            egui::Shape::Text(text) if text.galley.job.text == "Show snackbar" => {
                s.clip_rect.contains(text.pos)
            }
            _ => false,
        })
    };
    assert!(!visible_snackbar(&frame(vec![])));
    let _ = frame(vec![
        egui::Event::PointerMoved(pos2(200.0, 250.0)),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -800.0),
            modifiers: Default::default(),
        },
    ]);
    assert!(visible_snackbar(&frame(vec![])));
}
