#![cfg(not(target_os = "android"))]

use rust_flutter::{
    egui::{self, accesskit, vec2},
    element::ElementTree,
    gestures::GestureBinding,
    layout::BoxConstraints,
    material::IconButton,
    text::Text,
};
use std::{cell::Cell, rc::Rc};

#[test]
fn icon_button_semantics_distinguish_actions_from_toggles_and_name_tooltips() {
    for (selected, explicit_label, enabled) in [
        (None, false, true),
        (Some(false), false, true),
        (Some(true), true, true),
        (None, false, false),
    ] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let binding = GestureBinding::new();
        let calls = Rc::new(Cell::new(0));
        let callback_calls = calls.clone();
        let mut button = IconButton::new(&binding, Text::new("★").into_widget(), move || {
            callback_calls.set(callback_calls.get() + 1);
        })
        .enabled(enabled)
        .tooltip("Favorite");
        if let Some(value) = selected {
            button = button.selected(value);
        }
        if explicit_label {
            button = button.semantics_label("Save favorite");
        }
        let mut tree = ElementTree::new(&ctx, button.into_widget().unwrap()).unwrap();
        let mut render = |events| {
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
                            BoxConstraints::loose(vec2(200.0, 100.0)).unwrap(),
                            &mut frame,
                        )
                        .unwrap();
                    });
                    assert!(frame.finish().unwrap().failures.is_empty());
                },
            )
        };
        let output = render(vec![]);
        let update = output.platform_output.accesskit_update.unwrap();
        let label = if explicit_label {
            "Save favorite"
        } else {
            "Favorite"
        };
        let (id, node) = update
            .nodes
            .iter()
            .find(|(_, node)| node.role() == accesskit::Role::Button && node.label() == Some(label))
            .expect("icon button has an accessible name");
        assert_eq!(
            node.toggled(),
            selected.map(|value| if value {
                accesskit::Toggled::True
            } else {
                accesskit::Toggled::False
            })
        );
        assert_eq!(node.is_disabled(), !enabled);
        assert_eq!(
            node.description(),
            if explicit_label {
                Some("Favorite")
            } else {
                None
            }
        );
        assert_eq!(node.supports_action(accesskit::Action::Click), enabled);
        let id = *id;
        render(vec![egui::Event::AccessKitActionRequest(
            accesskit::ActionRequest {
                action: accesskit::Action::Click,
                target: id,
                data: None,
            },
        )]);
        assert_eq!(calls.get(), u32::from(enabled));
    }
}

#[test]
fn icon_button_updates_toggle_state_without_replacing_its_semantic_identity() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let button = |selected: Option<bool>| {
        let mut button =
            IconButton::new(&binding, Text::new("★").into_widget(), || {}).tooltip("Favorite");
        if let Some(selected) = selected {
            button = button.selected(selected);
        }
        button.into_widget().unwrap()
    };
    let mut tree = ElementTree::new(&ctx, button(Some(true))).unwrap();
    let mut id = None;
    for selected in [Some(true), Some(false), None] {
        tree.update(button(selected)).unwrap();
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
        let (node_id, node) = update
            .nodes
            .iter()
            .find(|(_, node)| {
                node.role() == accesskit::Role::Button && node.label() == Some("Favorite")
            })
            .unwrap();
        if let Some(previous) = id {
            assert_eq!(*node_id, previous);
        }
        id = Some(*node_id);
        assert_eq!(
            node.toggled(),
            selected.map(|value| if value {
                accesskit::Toggled::True
            } else {
                accesskit::Toggled::False
            })
        );
    }
}

#[test]
fn icon_button_supports_focus_keyboard_pointer_and_retained_child() {
    use rust_flutter::focus::{Focus, FocusNode, FocusScope, FocusScopeNode};
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let focus = FocusNode::new();
    let scope = FocusScopeNode::new();
    let calls = Rc::new(Cell::new(0));
    let root = |enabled| {
        let calls = calls.clone();
        let button = IconButton::new(&binding, Text::new("Icon child").into_widget(), move || {
            calls.set(calls.get() + 1)
        })
        .enabled(enabled)
        .tooltip("Favorite")
        .into_widget()
        .unwrap();
        FocusScope::new(
            scope.clone(),
            Focus::new(focus.clone(), button).into_widget(),
        )
        .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(true)).unwrap();
    let frame = |tree: &mut ElementTree, events| {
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
                        BoxConstraints::loose(vec2(200.0, 100.0)).unwrap(),
                        &mut frame,
                    )
                    .unwrap();
                });
                assert!(frame.finish().unwrap().failures.is_empty());
            },
        )
    };
    let first = frame(&mut tree, vec![]);
    assert!(
        first
            .shapes
            .iter()
            .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.job.text == "Icon child"))
    );
    assert!(scope.request_focus());
    let _ = frame(&mut tree, vec![]);
    assert!(focus.has_focus());
    let key = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    let _ = frame(&mut tree, vec![key(egui::Key::Enter)]);
    let _ = frame(&mut tree, vec![key(egui::Key::Space)]);
    assert_eq!(calls.get(), 2);
    let pos = egui::pos2(25.0, 25.0);
    for pressed in [true, false] {
        let _ = frame(
            &mut tree,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
    assert_eq!(calls.get(), 3);
    tree.update(root(false)).unwrap();
    let _ = frame(&mut tree, vec![key(egui::Key::Enter)]);
    assert_eq!(calls.get(), 3);
    assert!(!focus.has_focus());
    tree.unmount();
    assert!(!scope.has_focus());
}
