use rust_flutter::{
    cupertino::CupertinoAlertDialog,
    egui::{self, vec2},
    element::ElementTree,
    layout::BoxConstraints,
    material::AlertDialog,
    text::Text,
};

#[test]
fn alert_dialogs_wrap_short_content_within_available_height() {
    for cupertino in [false, true] {
        let ctx = egui::Context::default();
        let dialog = if cupertino {
            CupertinoAlertDialog::new(Text::new("Title").into_widget())
                .content(Text::new("Short message").into_widget())
                .into_widget()
                .unwrap()
        } else {
            AlertDialog::new(Text::new("Title").into_widget())
                .content(Text::new("Short message").into_widget())
                .into_widget()
                .unwrap()
        };
        let mut tree = ElementTree::new(&ctx, dialog).unwrap();
        let _ = ctx.run(Default::default(), |_| {
            let constraints = BoxConstraints::loose(vec2(400.0, 500.0)).unwrap();
            let size = tree.layout(constraints).unwrap().size;
            assert!(
                size.y > 0.0 && size.y < 200.0,
                "short dialog should wrap content: {size:?}, cupertino={cupertino}"
            );
            assert_eq!(tree.dry_layout(constraints).unwrap(), size);
            let tight = BoxConstraints::tight(vec2(240.0, 100.0)).unwrap();
            assert_eq!(tree.layout(tight).unwrap().size, vec2(240.0, 100.0));
            assert_eq!(tree.dry_layout(tight).unwrap(), vec2(240.0, 100.0));
        });
    }
}

#[test]
fn material_dialog_and_app_bar_use_their_theme_typography_roles() {
    use rust_flutter::{
        material::{AppBar, MaterialApp, ThemeData},
        text::LineHeight,
    };
    for dialog in [true, false] {
        let ctx = egui::Context::default();
        let mut theme = ThemeData::default();
        let role = if dialog {
            &mut theme.text_theme.headline_small
        } else {
            &mut theme.text_theme.title_large
        };
        role.font_size = Some(28.0);
        role.line_height = Some(LineHeight::Points(38.0));
        let widget = if dialog {
            AlertDialog::new(Text::new("Title sample").into_widget())
                .theme(theme.clone())
                .into_widget()
                .unwrap()
        } else {
            AppBar::new("Title sample")
                .theme(theme.clone())
                .into_widget()
        };
        let mut tree =
            ElementTree::new(&ctx, MaterialApp::new(widget).theme(theme).into_widget()).unwrap();
        let output = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show(ui, BoxConstraints::loose(vec2(400.0, 500.0)).unwrap())
                    .unwrap();
            });
        });
        let shape = output
            .shapes
            .iter()
            .find(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == "Title sample"))
            .expect("title painted");
        let egui::Shape::Text(text) = &shape.shape else {
            unreachable!()
        };
        assert_eq!(text.galley.job.sections[0].format.font_id.size, 28.0);
        assert_eq!(text.galley.job.sections[0].format.line_height, Some(38.0));
        let ink = text.galley.mesh_bounds.translate(text.pos.to_vec2());
        assert!(
            shape.clip_rect.top() <= ink.top() && shape.clip_rect.bottom() >= ink.bottom(),
            "title glyphs should fit in their vertical clip: {ink:?} {:?}",
            shape.clip_rect
        );
    }
}

#[test]
fn narrow_material_dialog_wraps_and_keeps_all_actions_clickable() {
    use rust_flutter::{gestures::GestureBinding, material::TextButton};
    use std::{cell::Cell, rc::Rc};
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let calls = Rc::new(Cell::new(0));
    let actions = ["First", "Second", "Third"]
        .into_iter()
        .map(|label| {
            let calls = calls.clone();
            TextButton::new(&binding, label, move || calls.set(calls.get() + 1)).into_widget()
        })
        .collect();
    let dialog = AlertDialog::new(Text::new("Title").into_widget())
        .actions(actions)
        .into_widget()
        .unwrap();
    let mut tree = ElementTree::new(&ctx, dialog).unwrap();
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
                        BoxConstraints::loose(vec2(220.0, 500.0)).unwrap(),
                        &mut frame,
                    )
                    .unwrap();
                });
                assert!(frame.finish().unwrap().failures.is_empty());
            },
        )
    };
    let output = frame(vec![]);
    let positions: Vec<_> = ["First", "Second", "Third"]
        .into_iter()
        .map(|label| {
            let shape = output
                .shapes
                .iter()
                .find(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label))
                .unwrap();
            let egui::Shape::Text(text) = &shape.shape else {
                unreachable!()
            };
            let pos = text.pos + text.galley.rect.center().to_vec2();
            assert!(
                shape.clip_rect.contains(pos),
                "{label} must be visible inside its clip"
            );
            pos
        })
        .collect();
    assert!(
        positions[0].y < positions[1].y && positions[1].y < positions[2].y,
        "actions should wrap onto separate rows: {positions:?}"
    );
    for pos in positions {
        for pressed in [true, false] {
            let _ = frame(vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
    }
    assert_eq!(calls.get(), 3);
}

#[test]
fn wide_material_dialog_keeps_actions_in_a_trailing_row() {
    use rust_flutter::{gestures::GestureBinding, material::TextButton};
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let actions = ["Cancel", "Confirm"]
        .into_iter()
        .map(|label| TextButton::new(&binding, label, || {}).into_widget())
        .collect();
    let dialog = AlertDialog::new(Text::new("Title").into_widget())
        .actions(actions)
        .into_widget()
        .unwrap();
    let mut tree = ElementTree::new(&ctx, dialog).unwrap();
    let output = ctx.run(Default::default(), |ctx| {
        let mut frame = binding.begin_egui_frame(ctx).unwrap();
        egui::CentralPanel::default().show(ctx, |ui| {
            tree.show_in_gesture_frame(
                ui,
                BoxConstraints::loose(vec2(500.0, 500.0)).unwrap(),
                &mut frame,
            )
            .unwrap();
        });
        assert!(frame.finish().unwrap().failures.is_empty());
    });
    let position = |label| {
        output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(text.pos),
                _ => None,
            })
            .unwrap()
    };
    let cancel = position("Cancel");
    let confirm = position("Confirm");
    assert_eq!(cancel.y, confirm.y);
    assert!(
        cancel.x < confirm.x && confirm.x > 350.0,
        "actions should end at the trailing side: {cancel:?}, {confirm:?}"
    );
}

#[test]
fn material_dialog_actions_follow_direction_updates() {
    use rust_flutter::{
        element::Directionality, gestures::GestureBinding, layout::TextDirection,
        material::TextButton,
    };
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let root = |direction| {
        let actions = ["First", "Second"]
            .into_iter()
            .map(|label| TextButton::new(&binding, label, || {}).into_widget())
            .collect();
        Directionality::provide(
            direction,
            AlertDialog::new(Text::new("Title").into_widget())
                .actions(actions)
                .into_widget()
                .unwrap(),
        )
    };
    let mut tree = ElementTree::new(&ctx, root(TextDirection::Ltr)).unwrap();
    let frame = |tree: &mut ElementTree| {
        ctx.run(Default::default(), |ctx| {
            let mut frame = binding.begin_egui_frame(ctx).unwrap();
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show_in_gesture_frame(
                    ui,
                    BoxConstraints::loose(vec2(500.0, 400.0)).unwrap(),
                    &mut frame,
                )
                .unwrap();
            });
            assert!(frame.finish().unwrap().failures.is_empty());
        })
    };
    let find = |output: egui::FullOutput, label: &str| {
        output
            .shapes
            .into_iter()
            .find_map(|shape| match shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(text.pos.x),
                _ => None,
            })
            .unwrap()
    };
    let ltr = frame(&mut tree);
    assert!(find(ltr.clone(), "First") < find(ltr, "Second"));
    let action_ids: Vec<_> = tree
        .elements()
        .into_iter()
        .filter(|element| element.widget_type.contains("GestureButton"))
        .map(|element| element.id)
        .collect();
    assert_eq!(action_ids.len(), 2);
    tree.update(root(TextDirection::Rtl)).unwrap();
    let rtl = frame(&mut tree);
    assert!(find(rtl.clone(), "First") > find(rtl.clone(), "Second"));
    assert!(
        find(rtl, "Second") < 100.0,
        "RTL actions should align to the left trailing edge"
    );
    let updated_ids: Vec<_> = tree
        .elements()
        .into_iter()
        .filter(|element| element.widget_type.contains("GestureButton"))
        .map(|element| element.id)
        .collect();
    assert_eq!(action_ids, updated_ids);
    let mut initially_rtl = ElementTree::new(&ctx, root(TextDirection::Rtl)).unwrap();
    let rtl = frame(&mut initially_rtl);
    assert!(find(rtl.clone(), "First") > find(rtl, "Second"));
}
