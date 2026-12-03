use rust_flutter::{
    cupertino::{CupertinoApp, CupertinoSlider},
    egui::{self, pos2, vec2},
    element::{ElementTree, FlexItem, FlexStyle, Widget},
    focus::{Focus, FocusNode, FocusScope, FocusScopeNode},
    gestures::GestureBinding,
    layout::{Axis, BoxConstraints, TextDirection},
    material::{MaterialApp, Slider},
};
use std::{cell::RefCell, rc::Rc};

fn frame(
    ctx: &egui::Context,
    binding: &GestureBinding,
    tree: &mut ElementTree,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(400.0, 100.0),
            )),
            events,
            ..Default::default()
        },
        |ctx| {
            let mut gestures = binding.begin_egui_frame(ctx).unwrap();
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show_in_gesture_frame(
                    ui,
                    BoxConstraints::loose(vec2(300.0, 80.0)).unwrap(),
                    &mut gestures,
                )
                .unwrap();
            });
            assert!(gestures.finish().unwrap().failures.is_empty());
        },
    )
}

#[test]
fn cupertino_slider_uses_the_same_directional_pointer_mapping() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let captured = values.clone();
    let slider = CupertinoSlider::new(&binding, 0.5, move |value| {
        captured.borrow_mut().push(value)
    })
    .divisions(Some(4))
    .into_widget()
    .unwrap();
    let mut tree = ElementTree::new(
        &ctx,
        CupertinoApp::new(slider)
            .text_direction(TextDirection::Rtl)
            .into_widget(),
    )
    .unwrap();
    frame(&ctx, &binding, &mut tree, vec![]);
    tap(&ctx, &binding, &mut tree, 20.0);
    tap(&ctx, &binding, &mut tree, 196.0);
    assert_eq!(&*values.borrow(), &[1.0, 0.0]);
}

#[test]
#[cfg(not(target_os = "android"))]
fn accessibility_increment_remains_numeric_in_rtl() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let captured = values.clone();
    let slider = Slider::new(&binding, 0.25, move |value| {
        captured.borrow_mut().push(value)
    })
    .divisions(Some(4))
    .semantics_label("Volume")
    .into_widget()
    .unwrap();
    let mut tree = ElementTree::new(
        &ctx,
        MaterialApp::new(slider)
            .text_direction(TextDirection::Rtl)
            .into_widget(),
    )
    .unwrap();
    let output = frame(&ctx, &binding, &mut tree, vec![]);
    let update = output.platform_output.accesskit_update.unwrap();
    let (id, node) = update
        .nodes
        .iter()
        .find(|(_, node)| node.role() == egui::accesskit::Role::Slider)
        .unwrap();
    assert_eq!(node.label(), Some("Volume"));
    assert!(node.supports_action(egui::accesskit::Action::Increment));
    frame(
        &ctx,
        &binding,
        &mut tree,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Increment,
                target: *id,
                data: None,
            },
        )],
    );
    assert_eq!(&*values.borrow(), &[0.5]);
}

fn tap(ctx: &egui::Context, binding: &GestureBinding, tree: &mut ElementTree, x: f32) {
    let pos = pos2(x, 28.0);
    for pressed in [true, false] {
        frame(
            ctx,
            binding,
            tree,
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
}

#[test]
fn slider_reverses_track_and_horizontal_keys_when_direction_changes() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let root = |direction| {
        let values = values.clone();
        let slider = Slider::new(&binding, 0.25, move |value| values.borrow_mut().push(value))
            .divisions(Some(4))
            .into_widget()
            .unwrap();
        MaterialApp::new(slider)
            .text_direction(direction)
            .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(TextDirection::Ltr)).unwrap();
    for direction in [TextDirection::Ltr, TextDirection::Rtl] {
        if direction == TextDirection::Rtl {
            tree.update(root(direction)).unwrap();
        }
        let output = frame(&ctx, &binding, &mut tree, vec![]);
        fn thumb(shape: &egui::Shape) -> Option<f32> {
            match shape {
                egui::Shape::Circle(circle)
                    if circle.radius == 10.0 && circle.fill != egui::Color32::TRANSPARENT =>
                {
                    Some(circle.center.x)
                }
                egui::Shape::Vec(shapes) => shapes.iter().find_map(thumb),
                _ => None,
            }
        }
        let thumb_x = output
            .shapes
            .iter()
            .find_map(|shape| thumb(&shape.shape))
            .unwrap();
        if direction == TextDirection::Ltr {
            assert!((thumb_x - 64.0).abs() < 0.1);
        } else {
            assert!((thumb_x - 152.0).abs() < 0.1);
        }
        tap(&ctx, &binding, &mut tree, 20.0);
        tap(&ctx, &binding, &mut tree, 196.0);
        assert_eq!(
            &*values.borrow(),
            if direction == TextDirection::Ltr {
                &[0.0, 1.0]
            } else {
                &[1.0, 0.0]
            }
        );
        values.borrow_mut().clear();

        let track = tree
            .elements()
            .into_iter()
            .find(|element| element.widget_type.contains("SliderTrack"))
            .unwrap();
        let id = egui::Id::new(("rust_flutter_slider", track.id.value()));
        ctx.memory_mut(|memory| memory.request_focus(id));
        frame(
            &ctx,
            &binding,
            &mut tree,
            vec![egui::Event::Key {
                key: egui::Key::ArrowRight,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        assert_eq!(
            &*values.borrow(),
            if direction == TextDirection::Ltr {
                &[0.5]
            } else {
                &[0.0]
            }
        );
        values.borrow_mut().clear();
        frame(
            &ctx,
            &binding,
            &mut tree,
            vec![egui::Event::Key {
                key: egui::Key::ArrowRight,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
    }
}

#[test]
fn finite_extreme_ranges_produce_finite_paint_and_pointer_values() {
    for (min, max, value, divisions) in [
        (-f32::MAX, f32::MAX, 0.0, Some(4)),
        (0.0, f32::from_bits(1), 0.0, Some(u32::MAX)),
    ] {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let values = Rc::new(RefCell::new(Vec::new()));
        let captured = values.clone();
        let slider = Slider::new(&binding, value, move |value| {
            captured.borrow_mut().push(value)
        })
        .range(min, max)
        .divisions(divisions)
        .into_widget()
        .unwrap();
        let mut tree = ElementTree::new(&ctx, MaterialApp::new(slider).into_widget()).unwrap();
        let output = frame(&ctx, &binding, &mut tree, vec![]);
        fn finite_shapes(shape: &egui::Shape) -> bool {
            match shape {
                egui::Shape::Circle(circle) => {
                    circle.center.is_finite() && circle.radius.is_finite()
                }
                egui::Shape::LineSegment { points, .. } => {
                    points.iter().all(|point| point.is_finite())
                }
                egui::Shape::Vec(shapes) => shapes.iter().all(finite_shapes),
                _ => true,
            }
        }
        assert!(
            output
                .shapes
                .iter()
                .all(|shape| finite_shapes(&shape.shape))
        );
        tap(&ctx, &binding, &mut tree, 20.0);
        tap(&ctx, &binding, &mut tree, 108.0);
        tap(&ctx, &binding, &mut tree, 196.0);
        let values = values.borrow();
        assert_eq!(values[0], min);
        assert_eq!(values[2], max);
        assert!(
            values
                .iter()
                .all(|value| value.is_finite() && *value >= min && *value <= max)
        );
    }
}

#[test]
#[cfg(not(target_os = "android"))]
fn extreme_range_accessibility_step_and_set_value_are_finite_and_clamped() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let captured = values.clone();
    let slider = Slider::new(&binding, 0.0, move |value| {
        captured.borrow_mut().push(value)
    })
    .range(-f32::MAX, f32::MAX)
    .divisions(Some(2))
    .into_widget()
    .unwrap();
    let mut tree = ElementTree::new(&ctx, MaterialApp::new(slider).into_widget()).unwrap();
    let output = frame(&ctx, &binding, &mut tree, vec![]);
    let update = output.platform_output.accesskit_update.unwrap();
    let (id, node) = update
        .nodes
        .iter()
        .find(|(_, node)| node.role() == egui::accesskit::Role::Slider)
        .unwrap();
    assert_eq!(node.numeric_value_step(), Some(f64::from(f32::MAX)));
    for (action, data) in [
        (egui::accesskit::Action::Increment, None),
        (
            egui::accesskit::Action::SetValue,
            Some(egui::accesskit::ActionData::NumericValue(1.0e300)),
        ),
    ] {
        frame(
            &ctx,
            &binding,
            &mut tree,
            vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action,
                    target: *id,
                    data,
                },
            )],
        );
    }
    assert_eq!(&*values.borrow(), &[f32::MAX, f32::MAX]);
}

#[test]
fn slider_keyboard_action_fires_once_when_frame_is_replayed() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let captured = values.clone();
    let slider = Slider::new(&binding, 0.5, move |value| {
        captured.borrow_mut().push(value)
    })
    .divisions(Some(4))
    .into_widget()
    .unwrap();
    let mut tree = ElementTree::new(&ctx, MaterialApp::new(slider).into_widget()).unwrap();
    frame(&ctx, &binding, &mut tree, vec![]);
    let track = tree
        .elements()
        .into_iter()
        .find(|element| element.widget_type.contains("SliderTrack"))
        .unwrap();
    ctx.memory_mut(|memory| {
        memory.request_focus(egui::Id::new(("rust_flutter_slider", track.id.value())))
    });
    let _ = ctx.run(
        egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::ArrowRight,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            let mut gestures = binding.begin_egui_frame(ctx).unwrap();
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show_in_gesture_frame(
                    ui,
                    BoxConstraints::loose(vec2(300.0, 80.0)).unwrap(),
                    &mut gestures,
                )
                .unwrap();
            });
            assert!(gestures.finish().unwrap().failures.is_empty());
            if ctx.current_pass_index() == 0 {
                ctx.request_discard("exercise input replay");
            }
        },
    );
    assert_eq!(&*values.borrow(), &[0.75]);
}

#[test]
fn pointer_activation_focuses_slider_for_following_keyboard_input() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let captured = values.clone();
    let slider = Slider::new(&binding, 0.5, move |value| {
        captured.borrow_mut().push(value)
    })
    .divisions(Some(4))
    .into_widget()
    .unwrap();
    let mut tree = ElementTree::new(&ctx, MaterialApp::new(slider).into_widget()).unwrap();
    frame(&ctx, &binding, &mut tree, vec![]);
    tap(&ctx, &binding, &mut tree, 108.0);
    values.borrow_mut().clear();
    frame(
        &ctx,
        &binding,
        &mut tree,
        vec![egui::Event::Key {
            key: egui::Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert_eq!(&*values.borrow(), &[0.75]);
}

#[test]
fn sliders_join_focus_scopes_and_disabled_targets_are_skipped() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let scope = FocusScopeNode::new();
    let first = FocusNode::new();
    let second = FocusNode::new();
    let root = |first_enabled| {
        let slider = |node: &FocusNode, enabled| {
            let child = Slider::new(&binding, 0.5, |_| {})
                .width(80.0)
                .enabled(enabled)
                .into_widget()
                .unwrap();
            Focus::new(node.clone(), child).into_widget()
        };
        let mut style = FlexStyle::new(Axis::Horizontal);
        style.main_size = rust_flutter::layout::MainAxisSize::Min;
        let row = Widget::flex(
            style,
            vec![
                FlexItem::fixed(slider(&first, first_enabled)),
                FlexItem::fixed(slider(&second, true)),
            ],
        );
        MaterialApp::new(FocusScope::new(scope.clone(), row).into_widget()).into_widget()
    };
    assert!(first.request_focus());
    let mut tree = ElementTree::new(&ctx, root(true)).unwrap();
    frame(&ctx, &binding, &mut tree, vec![]);
    assert!(first.has_focus());
    assert!(scope.next_focus());
    frame(&ctx, &binding, &mut tree, vec![]);
    assert!(second.has_focus());
    assert!(!first.has_focus());
    tree.update(root(false)).unwrap();
    frame(&ctx, &binding, &mut tree, vec![]);
    assert!(scope.next_focus());
    frame(&ctx, &binding, &mut tree, vec![]);
    assert!(second.has_focus());
    assert!(!first.has_focus());
    tree.unmount();
    assert!(!second.has_focus());
}

#[test]
fn slider_respects_focus_node_policy_and_releases_focus_when_disabled() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let focus = FocusNode::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let root = |enabled| {
        let values = values.clone();
        let slider = Slider::new(&binding, 0.5, move |value| values.borrow_mut().push(value))
            .enabled(enabled)
            .into_widget()
            .unwrap();
        MaterialApp::new(Focus::new(focus.clone(), slider).into_widget()).into_widget()
    };
    focus.set_can_request_focus(false);
    let mut tree = ElementTree::new(&ctx, root(true)).unwrap();
    frame(&ctx, &binding, &mut tree, vec![]);
    tap(&ctx, &binding, &mut tree, 108.0);
    frame(&ctx, &binding, &mut tree, vec![]);
    assert!(!focus.has_focus());
    assert_eq!(
        values.borrow().len(),
        1,
        "focus policy does not disable pointer input"
    );
    focus.set_can_request_focus(true);
    assert!(focus.request_focus());
    frame(&ctx, &binding, &mut tree, vec![]);
    assert!(focus.has_focus());
    tree.update(root(false)).unwrap();
    frame(&ctx, &binding, &mut tree, vec![]);
    assert!(!focus.has_focus());
    values.borrow_mut().clear();
    tap(&ctx, &binding, &mut tree, 108.0);
    assert!(values.borrow().is_empty());
    assert!(!focus.has_focus());
}

#[test]
#[cfg(not(target_os = "android"))]
fn offstage_slider_ignores_accessibility_actions_but_keeps_keyboard_focus() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let root = |hidden| {
        let values = values.clone();
        let slider = Slider::new(&binding, 0.5, move |value| values.borrow_mut().push(value))
            .divisions(Some(4))
            .into_widget()
            .unwrap();
        MaterialApp::new(Widget::offstage(hidden, slider)).into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(false)).unwrap();
    let output = frame(&ctx, &binding, &mut tree, vec![]);
    let update = output.platform_output.accesskit_update.unwrap();
    let id = update
        .nodes
        .iter()
        .find(|(_, node)| node.role() == egui::accesskit::Role::Slider)
        .unwrap()
        .0;
    let event = || {
        egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Increment,
            target: id,
            data: None,
        })
    };
    let track = tree
        .elements()
        .into_iter()
        .find(|element| element.widget_type.contains("SliderTrack"))
        .unwrap();
    ctx.memory_mut(|memory| {
        memory.request_focus(egui::Id::new(("rust_flutter_slider", track.id.value())))
    });
    tree.update(root(true)).unwrap();
    frame(&ctx, &binding, &mut tree, vec![event()]);
    assert!(values.borrow().is_empty());
    frame(
        &ctx,
        &binding,
        &mut tree,
        vec![egui::Event::Key {
            key: egui::Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert_eq!(&*values.borrow(), &[0.75]);
    values.borrow_mut().clear();
    tree.update(root(false)).unwrap();
    frame(&ctx, &binding, &mut tree, vec![event()]);
    assert_eq!(&*values.borrow(), &[0.75]);
}

#[test]
fn single_root_slider_keeps_pointer_geometry_across_owner_rebuild() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let root = |value| {
        let values = values.clone();
        let slider = Slider::new(&binding, value, move |value| {
            values.borrow_mut().push(value)
        })
        .into_widget()
        .unwrap();
        MaterialApp::new(slider).into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(0.25)).unwrap();
    let render = |tree: &mut ElementTree, events| {
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(400.0, 100.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show_with_gestures(
                        ui,
                        BoxConstraints::loose(vec2(300.0, 80.0)).unwrap(),
                        &binding,
                    )
                    .unwrap();
                });
            },
        );
    };
    render(&mut tree, vec![]);
    let pos = pos2(108.0, 28.0);
    let event = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    render(&mut tree, vec![egui::Event::PointerMoved(pos), event(true)]);
    tree.update(root(0.5)).unwrap();
    render(&mut tree, vec![event(false)]);
    assert_eq!(&*values.borrow(), &[0.5]);
}

#[test]
fn single_root_slider_uses_current_geometry_on_first_and_moved_frames() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let captured = values.clone();
    let slider = Slider::new(&binding, 0.5, move |value| {
        captured.borrow_mut().push(value)
    })
    .into_widget()
    .unwrap();
    let mut tree = ElementTree::new(&ctx, MaterialApp::new(slider).into_widget()).unwrap();
    for (origin, x) in [(10.0, 22.0), (80.0, 268.0)] {
        let pos = pos2(x, 28.0);
        let pointer = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(400.0, 100.0),
                )),
                events: vec![
                    egui::Event::PointerMoved(pos),
                    pointer(true),
                    pointer(false),
                ],
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut child =
                        ui.new_child(egui::UiBuilder::new().id_salt("moving slider").max_rect(
                            egui::Rect::from_min_size(pos2(origin, 8.0), vec2(250.0, 80.0)),
                        ));
                    tree.show_with_gestures(
                        &mut child,
                        BoxConstraints::loose(vec2(250.0, 80.0)).unwrap(),
                        &binding,
                    )
                    .unwrap();
                });
            },
        );
    }
    assert_eq!(&*values.borrow(), &[0.0, 1.0]);
}

#[test]
#[cfg(not(target_os = "android"))]
fn pointer_blocking_suppresses_slider_accessibility_actions() {
    use rust_flutter::egui::accesskit;
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let root = |blocked| {
        let values = values.clone();
        let slider = Slider::new(&binding, 0.5, move |value| values.borrow_mut().push(value))
            .semantics_label("Volume")
            .into_widget()
            .unwrap();
        Widget::ignore_pointer(blocked, slider)
    };
    let mut tree = ElementTree::new(&ctx, root(false)).unwrap();
    let first = frame(&ctx, &binding, &mut tree, vec![])
        .platform_output
        .accesskit_update
        .unwrap();
    let id = first
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some("Volume"))
        .unwrap()
        .0;
    tree.update(root(true)).unwrap();
    let request = egui::Event::AccessKitActionRequest(accesskit::ActionRequest {
        action: accesskit::Action::Increment,
        target: id,
        data: None,
    });
    let output = frame(&ctx, &binding, &mut tree, vec![request])
        .platform_output
        .accesskit_update
        .unwrap();
    let node = &output
        .nodes
        .iter()
        .find(|(node_id, _)| *node_id == id)
        .unwrap()
        .1;
    for action in [
        accesskit::Action::Increment,
        accesskit::Action::Decrement,
        accesskit::Action::SetValue,
    ] {
        assert!(!node.supports_action(action));
    }
    assert!(values.borrow().is_empty());
}
