use rust_flutter::{
    egui::{self, Color32, Shape, vec2},
    element::{ElementTree, Widget},
    gestures::GestureBinding,
    layout::BoxConstraints,
    material::{FilledButton, MaterialApp, OutlinedButton, TextButton, ThemeData},
};

fn button_fills(widget: Widget, binding: &GestureBinding) -> Vec<Color32> {
    let ctx = egui::Context::default();
    let mut tree = ElementTree::new(&ctx, MaterialApp::new(widget).into_widget()).unwrap();
    let output = ctx.run(Default::default(), |ctx| {
        let mut frame = binding.begin_egui_frame(ctx).unwrap();
        egui::CentralPanel::default().show(ctx, |ui| {
            tree.show_in_gesture_frame(
                ui,
                BoxConstraints::loose(vec2(200.0, 100.0)).unwrap(),
                &mut frame,
            )
            .unwrap();
        });
        assert!(frame.finish().unwrap().failures.is_empty());
    });
    fn collect(shape: &Shape, fills: &mut Vec<Color32>) {
        match shape {
            Shape::Rect(rect)
                if (rect.rect.width() - 120.0).abs() < 0.1
                    && (rect.rect.height() - 40.0).abs() < 0.1 =>
            {
                fills.push(rect.fill)
            }
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, fills)),
            _ => {}
        }
    }
    let mut fills = Vec::new();
    for shape in &output.shapes {
        collect(&shape.shape, &mut fills);
    }
    fills
}

#[test]
fn material_button_variants_paint_their_expected_backgrounds() {
    let binding = GestureBinding::new();
    let scheme = ThemeData::default().color_scheme;
    let filled = button_fills(
        FilledButton::new(&binding, "Save", || {}).into_widget(),
        &binding,
    );
    assert!(
        filled.contains(&scheme.primary),
        "filled button: {filled:?}"
    );
    let binding = GestureBinding::new();
    let outlined = button_fills(
        OutlinedButton::new(&binding, "Save", || {}).into_widget(),
        &binding,
    );
    assert!(
        outlined.contains(&scheme.surface),
        "outlined button: {outlined:?}"
    );
    for enabled in [true, false] {
        let binding = GestureBinding::new();
        let text = button_fills(
            TextButton::new(&binding, "Save", || {})
                .enabled(enabled)
                .into_widget(),
            &binding,
        );
        assert!(
            text.iter().all(|fill| *fill == Color32::TRANSPARENT),
            "text button: {text:?}"
        );
    }
}

#[test]
fn buttons_follow_text_scale_and_remeasure_with_parent_constraints() {
    use rust_flutter::{
        layout::IntrinsicDimension,
        text::{DefaultTextStyle, PlatformTextScale, TextScale},
    };
    for variant in 0..3 {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let root = |local_scale, platform_scale| {
            let button = match variant {
                0 => FilledButton::new(&binding, "A longer button label", || {}).into_widget(),
                1 => OutlinedButton::new(&binding, "A longer button label", || {}).into_widget(),
                _ => TextButton::new(&binding, "A longer button label", || {}).into_widget(),
            };
            MaterialApp::new(
                DefaultTextStyle {
                    scale: local_scale,
                    ..Default::default()
                }
                .provide(Widget::inherited(PlatformTextScale(platform_scale), button)),
            )
            .into_widget()
        };
        let mut tree =
            ElementTree::new(&ctx, root(TextScale::default(), TextScale::default())).unwrap();
        let render = |tree: &mut ElementTree| {
            let mut size = vec2(0.0, 0.0);
            let output = ctx.run(Default::default(), |ctx| {
                let constraints = BoxConstraints::loose(vec2(700.0, 200.0)).unwrap();
                size = tree.layout(constraints).unwrap().size;
                assert_eq!(tree.dry_layout(constraints).unwrap(), size);
                assert_eq!(
                    tree.intrinsic(IntrinsicDimension::MaxWidth, 200.0).unwrap(),
                    size.x
                );
                let mut frame = binding.begin_egui_frame(ctx).unwrap();
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show_in_gesture_frame(ui, constraints, &mut frame)
                        .unwrap();
                });
                assert!(frame.finish().unwrap().failures.is_empty());
            });
            fn label_size(shape: &Shape) -> Option<f32> {
                match shape {
                    Shape::Text(text) if text.galley.job.text == "A longer button label" => {
                        Some(text.galley.job.sections[0].format.font_id.size)
                    }
                    Shape::Vec(shapes) => shapes.iter().find_map(label_size),
                    _ => None,
                }
            }
            (
                size,
                output
                    .shapes
                    .iter()
                    .find_map(|s| label_size(&s.shape))
                    .unwrap(),
            )
        };
        let (normal, font) = render(&mut tree);
        assert_eq!(font, 14.0);
        tree.update(root(
            TextScale::linear(1.5).unwrap(),
            TextScale::nonlinear([(14.0, 28.0), (21.0, 42.0), (28.0, 50.0)]).unwrap(),
        ))
        .unwrap();
        let (scaled, font) = render(&mut tree);
        assert_eq!(font, 42.0);
        assert!(scaled.x > normal.x && scaled.y > normal.y);
        let tight = BoxConstraints::tight(vec2(48.0, 24.0)).unwrap();
        assert_eq!(tree.dry_layout(tight).unwrap(), vec2(48.0, 24.0));
        assert_eq!(tree.layout(tight).unwrap().size, vec2(48.0, 24.0));
    }
}

#[test]
fn scaled_button_accepts_pointer_input_across_its_expanded_width() {
    use rust_flutter::text::{DefaultTextStyle, TextScale};
    use std::{cell::Cell, rc::Rc};
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let button = FilledButton::new(&binding, "An expanded action", move || {
        count.set(count.get() + 1)
    })
    .into_widget();
    let root = DefaultTextStyle {
        scale: TextScale::linear(2.0).unwrap(),
        ..Default::default()
    }
    .provide(button);
    let mut tree = ElementTree::new(&ctx, MaterialApp::new(root).into_widget()).unwrap();
    let mut render = |events| {
        let _ = ctx.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                let mut frame = binding.begin_egui_frame(ctx).unwrap();
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show_in_gesture_frame(
                        ui,
                        BoxConstraints::loose(vec2(500.0, 150.0)).unwrap(),
                        &mut frame,
                    )
                    .unwrap();
                });
                assert!(frame.finish().unwrap().failures.is_empty());
            },
        );
    };
    render(vec![]);
    let pos = egui::pos2(150.0, 28.0);
    for pressed in [true, false] {
        render(vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]);
    }
    assert_eq!(calls.get(), 1);
}

#[test]
fn constrained_button_text_is_clipped_to_the_button_bounds() {
    use rust_flutter::text::{DefaultTextStyle, TextScale};
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let button = FilledButton::new(&binding, "Text that cannot fit", || {}).into_widget();
    let root = DefaultTextStyle {
        scale: TextScale::linear(3.0).unwrap(),
        ..Default::default()
    }
    .provide(button);
    let mut tree = ElementTree::new(&ctx, MaterialApp::new(root).into_widget()).unwrap();
    let output = ctx.run(Default::default(), |ctx| {
        let mut frame = binding.begin_egui_frame(ctx).unwrap();
        egui::CentralPanel::default().show(ctx, |ui| {
            tree.show_in_gesture_frame(
                ui,
                BoxConstraints::tight(vec2(48.0, 24.0)).unwrap(),
                &mut frame,
            )
            .unwrap();
        });
        assert!(frame.finish().unwrap().failures.is_empty());
    });
    let label = output.shapes.iter().find(|shape| matches!(&shape.shape, Shape::Text(t) if t.galley.job.text.contains("Text that cannot fit"))).expect("label painted");
    let expected = egui::Rect::from_min_size(egui::pos2(8.0, 8.0), vec2(48.0, 24.0));
    assert!(
        label.clip_rect.min.x >= expected.min.x
            && label.clip_rect.min.y >= expected.min.y
            && label.clip_rect.max.x <= expected.max.x
            && label.clip_rect.max.y <= expected.max.y,
        "label clip {:?} exceeds button {:?}",
        label.clip_rect,
        expected
    );
}

#[test]
fn disabled_button_releases_focus_and_cannot_refocus_until_enabled() {
    use rust_flutter::focus::{Focus, FocusNode};
    use std::{cell::Cell, rc::Rc};
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let focus = FocusNode::new();
    let calls = Rc::new(Cell::new(0));
    let root = |enabled| {
        let calls = calls.clone();
        let button = FilledButton::new(&binding, "Save", move || calls.set(calls.get() + 1))
            .enabled(enabled)
            .into_widget();
        MaterialApp::new(Focus::new(focus.clone(), button).into_widget()).into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(true)).unwrap();
    let frame = |tree: &mut ElementTree| {
        let _ = ctx.run(Default::default(), |ctx| {
            let mut frame = binding.begin_egui_frame(ctx).unwrap();
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show_in_gesture_frame(
                    ui,
                    BoxConstraints::loose(vec2(300.0, 100.0)).unwrap(),
                    &mut frame,
                )
                .unwrap();
            });
            assert!(frame.finish().unwrap().failures.is_empty());
        });
    };
    frame(&mut tree);
    focus.request_focus();
    frame(&mut tree);
    assert!(focus.has_focus());
    tree.update(root(false)).unwrap();
    frame(&mut tree);
    assert!(!focus.has_focus(), "disabled button should release focus");
    focus.request_focus();
    frame(&mut tree);
    assert!(
        !focus.has_focus(),
        "disabled button should not accept focus"
    );
    tree.update(root(true)).unwrap();
    focus.request_focus();
    frame(&mut tree);
    assert!(focus.has_focus());
}

#[test]
fn button_pointer_activation_respects_focus_node_policy() {
    use rust_flutter::focus::{Focus, FocusNode};
    use std::{cell::Cell, rc::Rc};
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let focus = FocusNode::new();
    focus.set_can_request_focus(false);
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let button =
        FilledButton::new(&binding, "Save", move || count.set(count.get() + 1)).into_widget();
    let root = MaterialApp::new(Focus::new(focus.clone(), button).into_widget()).into_widget();
    let mut tree = ElementTree::new(&ctx, root).unwrap();
    let mut frame = |events| {
        let _ = ctx.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                let mut frame = binding.begin_egui_frame(ctx).unwrap();
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show_in_gesture_frame(
                        ui,
                        BoxConstraints::loose(vec2(300.0, 100.0)).unwrap(),
                        &mut frame,
                    )
                    .unwrap();
                });
                assert!(frame.finish().unwrap().failures.is_empty());
            },
        );
    };
    frame(vec![]);
    let pos = egui::pos2(30.0, 25.0);
    for pressed in [true, false] {
        frame(vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]);
    }
    frame(vec![]);
    assert_eq!(calls.get(), 1);
    assert!(
        !focus.has_focus(),
        "pointer activation must respect can_request_focus"
    );
    focus.set_can_request_focus(true);
    for pressed in [true, false] {
        frame(vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]);
    }
    frame(vec![]);
    assert_eq!(calls.get(), 2);
    assert!(focus.has_focus(), "reenabling focus allows pointer focus");
}

#[test]
#[cfg(not(target_os = "android"))]
fn accessible_button_activation_respects_focus_node_policy() {
    use rust_flutter::focus::{Focus, FocusNode};
    use std::{cell::Cell, rc::Rc};
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let focus = FocusNode::new();
    focus.set_can_request_focus(false);
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let button =
        FilledButton::new(&binding, "Save", move || count.set(count.get() + 1)).into_widget();
    let root = MaterialApp::new(Focus::new(focus.clone(), button).into_widget()).into_widget();
    let mut tree = ElementTree::new(&ctx, root).unwrap();
    let mut frame = |events| {
        ctx.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                let mut frame = binding.begin_egui_frame(ctx).unwrap();
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show_in_gesture_frame(
                        ui,
                        BoxConstraints::loose(vec2(300.0, 100.0)).unwrap(),
                        &mut frame,
                    )
                    .unwrap();
                });
                assert!(frame.finish().unwrap().failures.is_empty());
            },
        )
    };
    let first = frame(vec![]);
    let id = first
        .platform_output
        .accesskit_update
        .unwrap()
        .nodes
        .into_iter()
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::Button && node.label() == Some("Save")
        })
        .unwrap()
        .0;
    let _ = frame(vec![egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target: id,
            data: None,
        },
    )]);
    let _ = frame(vec![]);
    assert_eq!(calls.get(), 1);
    assert!(!focus.has_focus());
}

#[test]
fn focused_buttons_show_a_visible_focus_indicator_and_disabled_buttons_do_not() {
    use rust_flutter::focus::{Focus, FocusNode};
    let ctx = egui::Context::default();
    ctx.style_mut(|style| {
        style.visuals.selection.stroke = egui::Stroke::new(2.0_f32, Color32::MAGENTA)
    });
    let binding = GestureBinding::new();
    let focus = FocusNode::new();
    let root = |enabled| {
        MaterialApp::new(
            Focus::new(
                focus.clone(),
                FilledButton::new(&binding, "Save", || {})
                    .enabled(enabled)
                    .into_widget(),
            )
            .into_widget(),
        )
        .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(true)).unwrap();
    let frame = |tree: &mut ElementTree| {
        ctx.run(Default::default(), |ctx| {
            let mut frame = binding.begin_egui_frame(ctx).unwrap();
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show_in_gesture_frame(
                    ui,
                    BoxConstraints::loose(vec2(300.0, 100.0)).unwrap(),
                    &mut frame,
                )
                .unwrap();
            });
            assert!(frame.finish().unwrap().failures.is_empty());
        })
    };
    let has_indicator = |output: &egui::FullOutput| {
        output.shapes.iter().any(|shape| matches!(&shape.shape, Shape::Rect(rect) if rect.stroke.color == Color32::MAGENTA && rect.stroke.width == 2.0))
    };
    assert!(!has_indicator(&frame(&mut tree)));
    focus.request_focus();
    assert!(
        has_indicator(&frame(&mut tree)),
        "focused button needs a visible outline"
    );
    tree.update(root(false)).unwrap();
    assert!(
        !has_indicator(&frame(&mut tree)),
        "disabled button must not retain focus feedback"
    );
}
