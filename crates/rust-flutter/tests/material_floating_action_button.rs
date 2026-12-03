use rust_flutter::{
    egui::{self, pos2, vec2},
    element::ElementTree,
    focus::{Focus, FocusNode},
    gestures::GestureBinding,
    layout::{BoxConstraints, IntrinsicDimension},
    material::FloatingActionButton,
    text::Text,
};
use std::{cell::Cell, rc::Rc};

#[test]
fn floating_action_buttons_keep_expected_sizes_and_extended_width_tracks_content() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let make = |kind, label| {
        let button = FloatingActionButton::new(&binding, Text::new(label).into_widget(), || {});
        match kind {
            1 => button.mini(true),
            2 => button.large(true),
            3 => button.extended(),
            _ => button,
        }
        .into_widget()
    };
    let mut trees: Vec<_> = [
        (0, "+"),
        (1, "+"),
        (2, "+"),
        (3, "Short"),
        (3, "A much longer action"),
    ]
    .into_iter()
    .map(|(kind, label)| ElementTree::new(&ctx, make(kind, label)).unwrap())
    .collect();
    let _ = ctx.run(Default::default(), |_| {
        let constraints = BoxConstraints::loose(vec2(500.0, 150.0)).unwrap();
        let mut sizes = vec![];
        for tree in &mut trees {
            let dry = tree.dry_layout(constraints).unwrap();
            assert_eq!(tree.layout(constraints).unwrap().size, dry);
            sizes.push(dry);
        }
        assert_eq!(sizes[0], vec2(56.0, 56.0));
        assert_eq!(sizes[1], vec2(40.0, 40.0));
        assert_eq!(sizes[2], vec2(96.0, 96.0));
        assert_eq!(sizes[3].y, 56.0);
        assert!(sizes[4].x > sizes[3].x);
        assert_eq!(
            trees[3]
                .intrinsic(IntrinsicDimension::MaxWidth, 56.0)
                .unwrap(),
            sizes[3].x
        );
        let tight = BoxConstraints::tight(vec2(60.0, 30.0)).unwrap();
        assert_eq!(trees[4].dry_layout(tight).unwrap(), vec2(60.0, 30.0));
        assert_eq!(trees[4].layout(tight).unwrap().size, vec2(60.0, 30.0));
    });
}

#[test]
fn floating_action_button_handles_focus_keyboard_pointer_and_tooltip() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let focus = FocusNode::new();
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let button = FloatingActionButton::new(&binding, Text::new("+").into_widget(), move || {
        count.set(count.get() + 1)
    })
    .tooltip("Create")
    .into_widget();
    let mut tree = ElementTree::new(&ctx, Focus::new(focus.clone(), button).into_widget()).unwrap();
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
                        BoxConstraints::loose(vec2(300.0, 150.0)).unwrap(),
                        &mut frame,
                    )
                    .unwrap();
                });
                assert!(frame.finish().unwrap().failures.is_empty());
            },
        )
    };
    let _ = frame(vec![]);
    focus.request_focus();
    let _ = frame(vec![]);
    assert!(focus.has_focus());
    let key = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    let _ = frame(vec![key(egui::Key::Enter)]);
    let _ = frame(vec![key(egui::Key::Space)]);
    let pos = pos2(30.0, 30.0);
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
    assert_eq!(calls.get(), 3);
}

#[test]
#[cfg(not(target_os = "android"))]
fn tooltip_names_an_unlabelled_floating_action_button() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let button = FloatingActionButton::new(&binding, Text::new("+").into_widget(), || {})
        .tooltip("Create item")
        .into_widget();
    let mut tree = ElementTree::new(&ctx, button).unwrap();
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
    let update = output.platform_output.accesskit_update.unwrap();
    assert!(
        update
            .nodes
            .iter()
            .any(|(_, node)| node.role() == egui::accesskit::Role::Button
                && node.label() == Some("Create item")
                && node.supports_action(egui::accesskit::Action::Click))
    );
}

#[test]
#[cfg(not(target_os = "android"))]
fn distinct_tooltip_is_accessible_description() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let button = FloatingActionButton::new(&binding, Text::new("+").into_widget(), || {})
        .semantics_label("Create")
        .tooltip("Create a new item")
        .into_widget();
    let mut tree = ElementTree::new(&ctx, button).unwrap();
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
    let update = output.platform_output.accesskit_update.unwrap();
    let node = &update
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("Create"))
        .unwrap()
        .1;
    assert_eq!(node.description(), Some("Create a new item"));
}
