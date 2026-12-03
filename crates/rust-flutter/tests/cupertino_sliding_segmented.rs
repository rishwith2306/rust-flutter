use rust_flutter::{
    cupertino::{
        CupertinoApp, CupertinoSegment, CupertinoSegmentedControl, CupertinoSlidingSegment,
        CupertinoSlidingSegmentedControl,
    },
    egui::{self, pos2, vec2},
    element::{ElementTree, Widget},
    focus::{Focus, FocusNode, FocusScope, FocusScopeNode},
    gestures::GestureBinding,
    layout::{BoxConstraints, IntrinsicDimension, TextDirection},
    notifier::Listenable,
    text::{DefaultTextStyle, PlatformTextScale, TextScale},
};
use std::{cell::RefCell, rc::Rc};

fn root(
    binding: &GestureBinding,
    selected: usize,
    hidden: bool,
    values: &Rc<RefCell<Vec<usize>>>,
) -> Widget {
    let values = values.clone();
    let control = CupertinoSlidingSegmentedControl::new(
        binding,
        vec![
            CupertinoSlidingSegment::new(0, "One"),
            CupertinoSlidingSegment::new(1, "Two"),
            CupertinoSlidingSegment::new(2, "Three"),
        ],
        selected,
        move |value| values.borrow_mut().push(value),
    )
    .unwrap()
    .into_widget()
    .unwrap();
    CupertinoApp::new(Widget::offstage(hidden, control)).into_widget()
}

fn frame(
    ctx: &egui::Context,
    binding: &GestureBinding,
    tree: &mut ElementTree,
    origin: f32,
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
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut child = ui.new_child(egui::UiBuilder::new().id_salt("segmented").max_rect(
                    egui::Rect::from_min_size(pos2(origin, 8.0), vec2(280.0, 80.0)),
                ));
                tree.show_with_gestures(
                    &mut child,
                    BoxConstraints::loose(vec2(280.0, 80.0)).unwrap(),
                    binding,
                )
                .unwrap();
            });
        },
    )
}

fn pointer(x: f32, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: pos2(x, 26.0),
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

#[test]
fn first_frame_moved_and_rebuilt_control_use_current_hit_geometry() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let mut tree = ElementTree::new(&ctx, root(&binding, 0, false, &values)).unwrap();
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![
            egui::Event::PointerMoved(pos2(130.0, 26.0)),
            pointer(130.0, true),
            pointer(130.0, false),
        ],
    );
    frame(
        &ctx,
        &binding,
        &mut tree,
        80.0,
        vec![
            egui::Event::PointerMoved(pos2(280.0, 26.0)),
            pointer(280.0, true),
            pointer(280.0, false),
        ],
    );
    frame(
        &ctx,
        &binding,
        &mut tree,
        80.0,
        vec![
            egui::Event::PointerMoved(pos2(120.0, 26.0)),
            pointer(120.0, true),
        ],
    );
    tree.update(root(&binding, 1, false, &values)).unwrap();
    frame(&ctx, &binding, &mut tree, 80.0, vec![pointer(120.0, false)]);
    assert_eq!(&*values.borrow(), &[1, 2, 0]);
}

#[test]
fn drag_selects_the_first_crossed_segment_and_does_not_repeat_after_rebuild() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let mut tree = ElementTree::new(&ctx, root(&binding, 0, false, &values)).unwrap();
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![
            egui::Event::PointerMoved(pos2(50.0, 26.0)),
            pointer(50.0, true),
        ],
    );
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![egui::Event::PointerMoved(pos2(110.0, 26.0))],
    );
    assert_eq!(&*values.borrow(), &[1]);
    tree.update(root(&binding, 1, false, &values)).unwrap();
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![egui::Event::PointerMoved(pos2(125.0, 26.0))],
    );
    assert_eq!(&*values.borrow(), &[1]);
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![egui::Event::PointerMoved(pos2(210.0, 26.0))],
    );
    frame(&ctx, &binding, &mut tree, 10.0, vec![pointer(210.0, false)]);
    assert_eq!(&*values.borrow(), &[1, 2]);
}

#[test]
fn segmented_controls_reverse_visual_order_and_hit_mapping_when_direction_changes() {
    fn label_x(shape: &egui::Shape, label: &str) -> Option<f32> {
        match shape {
            egui::Shape::Text(text) if text.galley.job.text == label => Some(text.pos.x),
            egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| label_x(shape, label)),
            _ => None,
        }
    }
    for sliding in [false, true] {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let values = Rc::new(RefCell::new(Vec::new()));
        let root = |direction| {
            let captured = values.clone();
            let control = if sliding {
                CupertinoSlidingSegmentedControl::new(
                    &binding,
                    vec![
                        CupertinoSlidingSegment::new(0, "First"),
                        CupertinoSlidingSegment::new(1, "Middle"),
                        CupertinoSlidingSegment::new(2, "Last"),
                    ],
                    1,
                    move |value| captured.borrow_mut().push(value),
                )
                .unwrap()
                .into_widget()
                .unwrap()
            } else {
                CupertinoSegmentedControl::new(
                    &binding,
                    vec![
                        CupertinoSegment::new(0, "First"),
                        CupertinoSegment::new(1, "Middle"),
                        CupertinoSegment::new(2, "Last"),
                    ],
                    1,
                    move |value| captured.borrow_mut().push(value),
                )
                .unwrap()
                .segment_width(80.0)
                .into_widget()
                .unwrap()
            };
            CupertinoApp::new(control)
                .text_direction(direction)
                .into_widget()
        };
        let mut tree = ElementTree::new(&ctx, root(TextDirection::Ltr)).unwrap();
        let render = |tree: &mut ElementTree, events| {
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
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let mut child = ui.new_child(
                            egui::UiBuilder::new().id_salt("direction-test").max_rect(
                                egui::Rect::from_min_size(pos2(10.0, 8.0), vec2(240.0, 80.0)),
                            ),
                        );
                        tree.show_with_gestures(
                            &mut child,
                            BoxConstraints::loose(vec2(240.0, 80.0)).unwrap(),
                            &binding,
                        )
                        .unwrap();
                    });
                },
            )
        };
        for direction in [TextDirection::Ltr, TextDirection::Rtl] {
            if direction == TextDirection::Rtl {
                tree.update(root(direction)).unwrap();
            }
            let output = render(&mut tree, vec![]);
            let locate = |label| {
                output
                    .shapes
                    .iter()
                    .find_map(|shape| label_x(&shape.shape, label))
                    .unwrap()
            };
            if direction == TextDirection::Ltr {
                assert!(locate("First") < locate("Last"));
            } else {
                assert!(locate("First") > locate("Last"));
            }
            for x in [50.0, 210.0] {
                let pos = pos2(x, 26.0);
                render(
                    &mut tree,
                    vec![
                        egui::Event::PointerMoved(pos),
                        pointer(x, true),
                        pointer(x, false),
                    ],
                );
            }
            assert_eq!(
                &*values.borrow(),
                if direction == TextDirection::Ltr {
                    &[0, 2]
                } else {
                    &[2, 0]
                }
            );
            values.borrow_mut().clear();
        }
    }
}

#[test]
fn rtl_drag_skips_disabled_segment_and_selects_enabled_value() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let captured = values.clone();
    let control = CupertinoSlidingSegmentedControl::new(
        &binding,
        vec![
            CupertinoSlidingSegment::new(0, "First"),
            CupertinoSlidingSegment::new(1, "Disabled").enabled(false),
            CupertinoSlidingSegment::new(2, "Last"),
        ],
        0,
        move |value| captured.borrow_mut().push(value),
    )
    .unwrap()
    .into_widget()
    .unwrap();
    let mut tree = ElementTree::new(
        &ctx,
        CupertinoApp::new(control)
            .text_direction(TextDirection::Rtl)
            .into_widget(),
    )
    .unwrap();
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![
            egui::Event::PointerMoved(pos2(210.0, 26.0)),
            pointer(210.0, true),
        ],
    );
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![egui::Event::PointerMoved(pos2(130.0, 26.0))],
    );
    assert!(values.borrow().is_empty());
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![egui::Event::PointerMoved(pos2(50.0, 26.0))],
    );
    frame(&ctx, &binding, &mut tree, 10.0, vec![pointer(50.0, false)]);
    assert_eq!(&*values.borrow(), &[2]);
}

#[test]
fn sliding_segments_support_pointer_focus_and_directional_keyboard_navigation() {
    for direction in [TextDirection::Ltr, TextDirection::Rtl] {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let values = Rc::new(RefCell::new(Vec::new()));
        let root = |selected| {
            let captured = values.clone();
            let control = CupertinoSlidingSegmentedControl::new(
                &binding,
                vec![
                    CupertinoSlidingSegment::new(0, "First"),
                    CupertinoSlidingSegment::new(1, "Disabled").enabled(false),
                    CupertinoSlidingSegment::new(2, "Last"),
                ],
                selected,
                move |value| captured.borrow_mut().push(value),
            )
            .unwrap()
            .into_widget()
            .unwrap();
            CupertinoApp::new(control)
                .text_direction(direction)
                .into_widget()
        };
        let mut tree = ElementTree::new(&ctx, root(0)).unwrap();
        let x = if direction == TextDirection::Ltr {
            50.0
        } else {
            210.0
        };
        frame(
            &ctx,
            &binding,
            &mut tree,
            10.0,
            vec![
                egui::Event::PointerMoved(pos2(x, 26.0)),
                pointer(x, true),
                pointer(x, false),
            ],
        );
        let element = tree
            .elements()
            .into_iter()
            .find(|element| element.widget_type.contains("SegmentBounds"))
            .unwrap();
        let base = egui::Id::new(("cupertino_sliding_segments", element.id.value()));
        assert!(
            ctx.memory(|memory| memory.has_focus(base.with(0))),
            "focus={:?} expected={:?}",
            ctx.memory(|m| m.focused()),
            base.with(0)
        );
        let forward = if direction == TextDirection::Ltr {
            egui::Key::ArrowRight
        } else {
            egui::Key::ArrowLeft
        };
        let event = |key, pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        };
        frame(&ctx, &binding, &mut tree, 10.0, vec![event(forward, true)]);
        assert_eq!(&*values.borrow(), &[2]);
        assert!(ctx.memory(|memory| memory.has_focus(base.with(2))));
        tree.update(root(2)).unwrap();
        frame(&ctx, &binding, &mut tree, 10.0, vec![event(forward, false)]);
        frame(&ctx, &binding, &mut tree, 10.0, vec![event(forward, true)]);
        assert_eq!(&*values.borrow(), &[2, 0]);
        assert!(ctx.memory(|memory| memory.has_focus(base.with(0))));
    }
}

#[test]
fn sliding_segments_activate_with_space_and_reject_disabled_focus() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let captured = values.clone();
    let control = CupertinoSlidingSegmentedControl::new(
        &binding,
        vec![
            CupertinoSlidingSegment::new(0, "First"),
            CupertinoSlidingSegment::new(1, "Disabled").enabled(false),
            CupertinoSlidingSegment::new(2, "Last"),
        ],
        0,
        move |value| captured.borrow_mut().push(value),
    )
    .unwrap()
    .into_widget()
    .unwrap();
    let mut tree = ElementTree::new(&ctx, CupertinoApp::new(control).into_widget()).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    let element = tree
        .elements()
        .into_iter()
        .find(|element| element.widget_type.contains("SegmentBounds"))
        .unwrap();
    let base = egui::Id::new(("cupertino_sliding_segments", element.id.value()));
    let event = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    ctx.memory_mut(|memory| memory.request_focus(base.with(2)));
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![event(egui::Key::Space)],
    );
    assert_eq!(&*values.borrow(), &[2]);
    values.borrow_mut().clear();
    ctx.memory_mut(|memory| memory.request_focus(base.with(1)));
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![event(egui::Key::Enter)],
    );
    assert!(values.borrow().is_empty());
    assert!(!ctx.memory(|memory| memory.has_focus(base.with(1))));
}

#[test]
fn sliding_segments_are_reachable_with_tab() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let mut tree = ElementTree::new(&ctx, root(&binding, 0, false, &values)).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    let element = tree
        .elements()
        .into_iter()
        .find(|element| element.widget_type.contains("SegmentBounds"))
        .unwrap();
    let base = egui::Id::new(("cupertino_sliding_segments", element.id.value()));
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert!(ctx.memory(|memory| memory.has_focus(base.with(0))));
}

#[test]
fn sliding_segments_scale_text_and_layout_together_on_inherited_changes() {
    fn font_size(shape: &egui::Shape) -> Option<f32> {
        match shape {
            egui::Shape::Text(text) if text.galley.job.text == "Accessibility label" => {
                Some(text.galley.job.sections[0].format.font_id.size)
            }
            egui::Shape::Vec(shapes) => shapes.iter().find_map(font_size),
            _ => None,
        }
    }
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let focus = FocusNode::new();
    let selections = Rc::new(RefCell::new(Vec::new()));
    let root = |local, platform| {
        let selections = selections.clone();
        let control = CupertinoSlidingSegmentedControl::new(
            &binding,
            vec![
                CupertinoSlidingSegment::new(0, "Accessibility label"),
                CupertinoSlidingSegment::new(1, "Other"),
            ],
            0,
            move |value| selections.borrow_mut().push(value),
        )
        .unwrap()
        .into_widget()
        .unwrap();
        let defaults = DefaultTextStyle {
            scale: local,
            ..DefaultTextStyle::default()
        };
        CupertinoApp::new(defaults.provide(Widget::inherited(
            PlatformTextScale(platform),
            Focus::new(focus.clone(), control).into_widget(),
        )))
        .into_widget()
    };
    let mut tree =
        ElementTree::new(&ctx, root(TextScale::default(), TextScale::default())).unwrap();
    assert!(focus.request_focus());
    let render = |tree: &mut ElementTree| {
        let mut size = vec2(0.0, 0.0);
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(2000.0, 300.0),
                )),
                ..Default::default()
            },
            |ctx| {
                let constraints = BoxConstraints::loose(vec2(1800.0, 200.0)).unwrap();
                size = tree.layout(constraints).unwrap().size;
                assert_eq!(tree.dry_layout(constraints).unwrap(), size);
                assert_eq!(
                    tree.intrinsic(IntrinsicDimension::MaxWidth, 200.0).unwrap(),
                    size.x
                );
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show_with_gestures(ui, constraints, &binding).unwrap();
                });
            },
        );
        let font = output
            .shapes
            .iter()
            .find_map(|shape| font_size(&shape.shape))
            .unwrap();
        (size, font)
    };
    let (normal, font) = render(&mut tree);
    assert_eq!(font, 13.0);
    assert!(focus.has_focus());
    tree.update(root(
        TextScale::linear(1.5).unwrap(),
        TextScale::nonlinear([(13.0, 26.0), (19.5, 39.0), (26.0, 48.0)]).unwrap(),
    ))
    .unwrap();
    let (scaled, font) = render(&mut tree);
    assert_eq!(font, 39.0);
    assert!(
        scaled.x > normal.x && scaled.y > normal.y,
        "{normal:?} -> {scaled:?}"
    );
    assert!(focus.has_focus());
    let position = pos2(8.0 + scaled.x * 0.75, 8.0 + scaled.y * 0.5);
    let pointer = |pressed| egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(2000.0, 300.0),
            )),
            events: vec![
                egui::Event::PointerMoved(position),
                pointer(true),
                pointer(false),
            ],
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show_with_gestures(
                    ui,
                    BoxConstraints::loose(vec2(1800.0, 200.0)).unwrap(),
                    &binding,
                )
                .unwrap();
            });
        },
    );
    assert_eq!(&*selections.borrow(), &[1]);
    let _ = ctx.run(Default::default(), |_| {
        let tight = BoxConstraints::tight(vec2(120.0, 20.0)).unwrap();
        assert_eq!(tree.layout(tight).unwrap().size, vec2(120.0, 20.0));
        assert_eq!(tree.dry_layout(tight).unwrap(), vec2(120.0, 20.0));
    });
}

#[test]
fn sliding_segment_scale_overflow_returns_a_recoverable_layout_error() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let root = |factor| {
        let defaults = DefaultTextStyle {
            scale: TextScale::linear(factor).unwrap(),
            ..DefaultTextStyle::default()
        };
        let control = CupertinoSlidingSegmentedControl::new(
            &binding,
            vec![CupertinoSlidingSegment::new(0, "Option")],
            0,
            |_| {},
        )
        .unwrap()
        .into_widget()
        .unwrap();
        CupertinoApp::new(defaults.provide(control)).into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(f32::MAX)).unwrap();
    let _ = ctx.run(Default::default(), |_| {
        let constraints = BoxConstraints::loose(vec2(400.0, 100.0)).unwrap();
        assert!(matches!(
            tree.layout(constraints),
            Err(rust_flutter::element::ElementError::Layout(
                rust_flutter::layout::LayoutError::InvalidSize
            ))
        ));
        tree.update(root(1.0)).unwrap();
        assert!(tree.layout(constraints).is_ok());
    });
}

#[test]
fn regular_segments_scale_equal_width_labels_and_remain_interactive() {
    fn font_size(shape: &egui::Shape) -> Option<f32> {
        match shape {
            egui::Shape::Text(text) if text.galley.job.text == "Accessibility label" => {
                Some(text.galley.job.sections[0].format.font_id.size)
            }
            egui::Shape::Vec(shapes) => shapes.iter().find_map(font_size),
            _ => None,
        }
    }
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let selections = Rc::new(RefCell::new(Vec::new()));
    let root = |local, platform| {
        let selections = selections.clone();
        let control = CupertinoSegmentedControl::new(
            &binding,
            vec![
                CupertinoSegment::new(0, "Accessibility label"),
                CupertinoSegment::new(1, "Other"),
            ],
            0,
            move |value| selections.borrow_mut().push(value),
        )
        .unwrap()
        .into_widget()
        .unwrap();
        let defaults = DefaultTextStyle {
            scale: local,
            ..DefaultTextStyle::default()
        };
        CupertinoApp::new(defaults.provide(Widget::inherited(PlatformTextScale(platform), control)))
            .into_widget()
    };
    let mut tree =
        ElementTree::new(&ctx, root(TextScale::default(), TextScale::default())).unwrap();
    let render = |tree: &mut ElementTree| {
        let mut size = vec2(0.0, 0.0);
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(2000.0, 300.0),
                )),
                ..Default::default()
            },
            |ctx| {
                let constraints = BoxConstraints::loose(vec2(1800.0, 200.0)).unwrap();
                size = tree.layout(constraints).unwrap().size;
                assert_eq!(tree.dry_layout(constraints).unwrap(), size);
                assert_eq!(
                    tree.intrinsic(IntrinsicDimension::MaxWidth, 200.0).unwrap(),
                    size.x
                );
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show_with_gestures(ui, constraints, &binding).unwrap();
                });
            },
        );
        (
            size,
            output
                .shapes
                .iter()
                .find_map(|shape| font_size(&shape.shape))
                .unwrap(),
        )
    };
    let (normal, font) = render(&mut tree);
    assert_eq!(font, 13.0);
    tree.update(root(
        TextScale::linear(1.5).unwrap(),
        TextScale::nonlinear([(13.0, 26.0), (19.5, 39.0), (26.0, 48.0)]).unwrap(),
    ))
    .unwrap();
    let (scaled, font) = render(&mut tree);
    assert_eq!(font, 39.0);
    assert!(scaled.x > normal.x && scaled.y > normal.y);
    let position = pos2(8.0 + scaled.x * 0.75, 8.0 + scaled.y * 0.5);
    let pointer = |pressed| egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(2000.0, 300.0),
            )),
            events: vec![
                egui::Event::PointerMoved(position),
                pointer(true),
                pointer(false),
            ],
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show_with_gestures(
                    ui,
                    BoxConstraints::loose(vec2(1800.0, 200.0)).unwrap(),
                    &binding,
                )
                .unwrap();
            });
        },
    );
    assert_eq!(&*selections.borrow(), &[1]);
    let _ = ctx.run(Default::default(), |_| {
        let tight = BoxConstraints::tight(vec2(120.0, 20.0)).unwrap();
        assert_eq!(tree.layout(tight).unwrap().size, vec2(120.0, 20.0));
        assert_eq!(tree.dry_layout(tight).unwrap(), vec2(120.0, 20.0));
    });
}

#[test]
fn regular_segment_overflow_returns_a_recoverable_layout_error() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let root = |factor| {
        let defaults = DefaultTextStyle {
            scale: TextScale::linear(factor).unwrap(),
            ..DefaultTextStyle::default()
        };
        let control = CupertinoSegmentedControl::new(
            &binding,
            vec![CupertinoSegment::new(0, "Option")],
            0,
            |_| {},
        )
        .unwrap()
        .into_widget()
        .unwrap();
        CupertinoApp::new(defaults.provide(control)).into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(f32::MAX)).unwrap();
    let _ = ctx.run(Default::default(), |_| {
        let constraints = BoxConstraints::loose(vec2(400.0, 100.0)).unwrap();
        assert!(matches!(
            tree.layout(constraints),
            Err(rust_flutter::element::ElementError::Layout(
                rust_flutter::layout::LayoutError::InvalidSize
            ))
        ));
        tree.update(root(1.0)).unwrap();
        assert!(tree.layout(constraints).is_ok());
    });
}

#[test]
fn constrained_segment_labels_are_clipped_to_their_own_options() {
    fn contains_label(shape: &egui::Shape, label: &str) -> bool {
        match shape {
            egui::Shape::Text(text) => text.galley.job.text == label,
            egui::Shape::Vec(shapes) => shapes.iter().any(|shape| contains_label(shape, label)),
            _ => false,
        }
    }
    for sliding in [false, true] {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let values = Rc::new(RefCell::new(Vec::new()));
        let captured = values.clone();
        let control = if sliding {
            CupertinoSlidingSegmentedControl::new(
                &binding,
                vec![
                    CupertinoSlidingSegment::new(0, "First long label"),
                    CupertinoSlidingSegment::new(1, "Second long label"),
                ],
                0,
                move |value| captured.borrow_mut().push(value),
            )
            .unwrap()
            .into_widget()
            .unwrap()
        } else {
            CupertinoSegmentedControl::new(
                &binding,
                vec![
                    CupertinoSegment::new(0, "First long label"),
                    CupertinoSegment::new(1, "Second long label"),
                ],
                0,
                move |value| captured.borrow_mut().push(value),
            )
            .unwrap()
            .into_widget()
            .unwrap()
        };
        let defaults = DefaultTextStyle {
            scale: TextScale::linear(2.0).unwrap(),
            ..DefaultTextStyle::default()
        };
        let mut tree = ElementTree::new(
            &ctx,
            CupertinoApp::new(defaults.provide(control)).into_widget(),
        )
        .unwrap();
        let render = |tree: &mut ElementTree, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(400.0, 120.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        tree.show_with_gestures(
                            ui,
                            BoxConstraints::tight(vec2(120.0, 32.0)).unwrap(),
                            &binding,
                        )
                        .unwrap();
                    });
                },
            )
        };
        let output = render(&mut tree, vec![]);
        let first = output
            .shapes
            .iter()
            .find(|shape| contains_label(&shape.shape, "First long label"))
            .expect("first label is painted");
        let second = output
            .shapes
            .iter()
            .find(|shape| contains_label(&shape.shape, "Second long label"))
            .expect("second label is painted");
        assert!(
            first.clip_rect.min.x >= 8.0 && first.clip_rect.max.x <= 68.0,
            "first clip: {:?}",
            first.clip_rect
        );
        assert!(
            second.clip_rect.min.x >= 68.0 && second.clip_rect.max.x <= 128.0,
            "second clip: {:?}",
            second.clip_rect
        );
        let pos = pos2(98.0, 24.0);
        let event = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        render(
            &mut tree,
            vec![egui::Event::PointerMoved(pos), event(true), event(false)],
        );
        assert_eq!(&*values.borrow(), &[1]);
    }
}

#[test]
fn sliding_segments_handle_tiny_constraints_without_inverted_rectangles() {
    fn valid(shape: &egui::Shape) -> bool {
        match shape {
            egui::Shape::Rect(rect) => {
                rect.rect.min.x <= rect.rect.max.x && rect.rect.min.y <= rect.rect.max.y
            }
            egui::Shape::Vec(shapes) => shapes.iter().all(valid),
            _ => true,
        }
    }
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let control = CupertinoSlidingSegmentedControl::new(
        &binding,
        vec![
            CupertinoSlidingSegment::new(0, "First"),
            CupertinoSlidingSegment::new(1, "Second"),
        ],
        0,
        |_| {},
    )
    .unwrap()
    .into_widget()
    .unwrap();
    let mut tree = ElementTree::new(&ctx, CupertinoApp::new(control).into_widget()).unwrap();
    let output = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            tree.show_with_gestures(ui, BoxConstraints::tight(vec2(1.0, 1.0)).unwrap(), &binding)
                .unwrap();
        });
    });
    assert!(output.shapes.iter().all(|shape| valid(&shape.shape)));
}

#[test]
fn sliding_control_focus_node_tracks_group_focus_and_releases_on_unmount() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let focus = FocusNode::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let captured = values.clone();
    let control = CupertinoSlidingSegmentedControl::new(
        &binding,
        vec![
            CupertinoSlidingSegment::new(0, "First"),
            CupertinoSlidingSegment::new(1, "Middle"),
            CupertinoSlidingSegment::new(2, "Last"),
        ],
        1,
        move |value| captured.borrow_mut().push(value),
    )
    .unwrap()
    .into_widget()
    .unwrap();
    assert!(focus.request_focus());
    let mut tree = ElementTree::new(
        &ctx,
        CupertinoApp::new(Focus::new(focus.clone(), control).into_widget()).into_widget(),
    )
    .unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    let element = tree
        .elements()
        .into_iter()
        .find(|element| element.widget_type.contains("SegmentBounds"))
        .unwrap();
    let base = egui::Id::new(("cupertino_sliding_segments", element.id.value()));
    assert!(focus.has_focus());
    assert!(ctx.memory(|memory| memory.has_focus(base.with(1))));
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![egui::Event::Key {
            key: egui::Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert_eq!(&*values.borrow(), &[2]);
    assert!(ctx.memory(|memory| memory.has_focus(base.with(2))));
    assert!(focus.has_focus());
    focus.set_can_request_focus(false);
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(!focus.has_focus());
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![
            egui::Event::PointerMoved(pos2(50.0, 26.0)),
            pointer(50.0, true),
            pointer(50.0, false),
        ],
    );
    assert!(!focus.has_focus());
    assert_eq!(
        &*values.borrow(),
        &[2, 0],
        "focus policy must not disable selection"
    );
    focus.set_can_request_focus(true);
    assert!(focus.request_focus());
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(focus.has_focus());
    tree.unmount();
    assert!(!focus.has_focus());
}

#[test]
fn sliding_segments_participate_in_focus_scope_and_skip_disabled_options() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let scope = FocusScopeNode::new();
    let focus = FocusNode::new();
    let control = CupertinoSlidingSegmentedControl::new(
        &binding,
        vec![
            CupertinoSlidingSegment::new(0, "First"),
            CupertinoSlidingSegment::new(1, "Disabled").enabled(false),
            CupertinoSlidingSegment::new(2, "Last"),
        ],
        0,
        |_| {},
    )
    .unwrap()
    .into_widget()
    .unwrap();
    let group = Focus::new(focus.clone(), control).into_widget();
    let mut tree = ElementTree::new(
        &ctx,
        CupertinoApp::new(FocusScope::new(scope.clone(), group).into_widget()).into_widget(),
    )
    .unwrap();
    assert!(scope.request_focus());
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    let element = tree
        .elements()
        .into_iter()
        .find(|element| element.widget_type.contains("SegmentBounds"))
        .unwrap();
    let base = egui::Id::new(("cupertino_sliding_segments", element.id.value()));
    assert!(ctx.memory(|memory| memory.has_focus(base.with(0))));
    assert!(focus.has_focus());
    assert!(scope.next_focus());
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(ctx.memory(|memory| memory.has_focus(base.with(2))));
    assert!(focus.has_focus());
    assert!(scope.next_focus());
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(ctx.memory(|memory| memory.has_focus(base.with(0))));
    tree.unmount();
    assert!(!scope.has_focus());
    assert!(!focus.has_focus());
}

#[test]
fn rtl_scope_tabs_in_visual_order_and_removes_stale_targets() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let scope = FocusScopeNode::new();
    let focus = FocusNode::new();
    let root = |short: bool| {
        let segments = if short {
            vec![CupertinoSlidingSegment::new(0, "Only")]
        } else {
            vec![
                CupertinoSlidingSegment::new(0, "First"),
                CupertinoSlidingSegment::new(1, "Disabled").enabled(false),
                CupertinoSlidingSegment::new(2, "Last"),
            ]
        };
        let control = CupertinoSlidingSegmentedControl::new(&binding, segments, 0, |_| {})
            .unwrap()
            .into_widget()
            .unwrap();
        CupertinoApp::new(
            FocusScope::new(
                scope.clone(),
                Focus::new(focus.clone(), control).into_widget(),
            )
            .into_widget(),
        )
        .text_direction(TextDirection::Rtl)
        .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(false)).unwrap();
    assert!(scope.request_focus());
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    let element = tree
        .elements()
        .into_iter()
        .find(|element| element.widget_type.contains("SegmentBounds"))
        .unwrap();
    let base = egui::Id::new(("cupertino_sliding_segments", element.id.value()));
    assert!(ctx.memory(|memory| memory.has_focus(base.with(2))));
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert!(ctx.memory(|memory| memory.has_focus(base.with(0))));
    assert!(focus.has_focus());
    tree.update(root(true)).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(scope.next_focus());
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(ctx.memory(|memory| memory.has_focus(base.with(0))));
    assert!(scope.has_focus());
    assert!(focus.has_focus());
}

#[test]
fn focus_follows_values_across_reordering_and_removed_values_get_new_identity() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let scope = FocusScopeNode::new();
    let focus = FocusNode::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let root = |order: &[usize], selected: usize| {
        let values = values.clone();
        let segments = order
            .iter()
            .map(|value| CupertinoSlidingSegment::new(*value, format!("Option {value}")))
            .collect();
        let control =
            CupertinoSlidingSegmentedControl::new(&binding, segments, selected, move |value| {
                values.borrow_mut().push(value)
            })
            .unwrap()
            .into_widget()
            .unwrap();
        CupertinoApp::new(
            FocusScope::new(
                scope.clone(),
                Focus::new(focus.clone(), control).into_widget(),
            )
            .into_widget(),
        )
        .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(&[0, 1, 2], 0)).unwrap();
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![
            egui::Event::PointerMoved(pos2(130.0, 26.0)),
            pointer(130.0, true),
            pointer(130.0, false),
        ],
    );
    let element = tree
        .elements()
        .into_iter()
        .find(|element| element.widget_type.contains("SegmentBounds"))
        .unwrap();
    let base = egui::Id::new(("cupertino_sliding_segments", element.id.value()));
    let option_one = base.with(1_u64);
    assert!(ctx.memory(|memory| memory.has_focus(option_one)));
    assert!(focus.has_focus());
    assert_eq!(&*values.borrow(), &[1]);
    values.borrow_mut().clear();
    tree.update(root(&[2, 0, 1], 1)).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(ctx.memory(|memory| memory.has_focus(option_one)));
    assert!(focus.has_focus());
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![egui::Event::Key {
            key: egui::Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert_eq!(&*values.borrow(), &[2], "navigation follows the new order");
    assert!(ctx.memory(|memory| memory.has_focus(base.with(2_u64))));
    tree.update(root(&[0, 1], 0)).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(!ctx.memory(|memory| memory.has_focus(base.with(2_u64))));
    tree.update(root(&[0, 1, 2], 0)).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(scope.request_focus());
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(scope.next_focus());
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(scope.next_focus());
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(ctx.memory(|memory| memory.has_focus(base.with(3_u64))));
    assert!(!ctx.memory(|memory| memory.has_focus(base.with(2_u64))));
}

#[test]
fn reordering_focused_segments_does_not_emit_false_scope_focus_changes() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let scope = FocusScopeNode::new();
    let focus = FocusNode::new();
    let root = |order: &[usize], direction| {
        let segments = order
            .iter()
            .map(|value| CupertinoSlidingSegment::new(*value, format!("Option {value}")))
            .collect();
        let control = CupertinoSlidingSegmentedControl::new(&binding, segments, 1, |_| {})
            .unwrap()
            .into_widget()
            .unwrap();
        CupertinoApp::new(
            FocusScope::new(
                scope.clone(),
                Focus::new(focus.clone(), control).into_widget(),
            )
            .into_widget(),
        )
        .text_direction(direction)
        .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(&[0, 1, 2], TextDirection::Ltr)).unwrap();
    assert!(focus.request_focus());
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(scope.has_focus());
    let observed = Rc::new(RefCell::new(Vec::new()));
    let captured = observed.clone();
    let observed_scope = scope.clone();
    let _subscription = scope
        .subscribe(Rc::new(move || {
            captured.borrow_mut().push(observed_scope.has_focus())
        }))
        .unwrap();
    tree.update(root(&[2, 0, 1], TextDirection::Ltr)).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(scope.has_focus());
    assert!(focus.has_focus());
    assert!(
        observed.borrow().is_empty(),
        "focus did not actually leave the scope"
    );
    tree.update(root(&[2, 0, 1], TextDirection::Rtl)).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    assert!(
        observed.borrow().is_empty(),
        "direction changes retain focus"
    );
    assert!(scope.next_focus());
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    let element = tree
        .elements()
        .into_iter()
        .find(|element| element.widget_type.contains("SegmentBounds"))
        .unwrap();
    let base = egui::Id::new(("cupertino_sliding_segments", element.id.value()));
    assert!(
        ctx.memory(|memory| memory.has_focus(base.with(0_u64))),
        "scope order follows the reordered right-to-left options"
    );
}

#[test]
fn deferred_pointer_focus_follows_value_if_owner_reorders_before_next_frame() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let root = |order: &[usize], selected| {
        let values = values.clone();
        let segments = order
            .iter()
            .map(|value| CupertinoSlidingSegment::new(*value, format!("Option {value}")))
            .collect();
        let control =
            CupertinoSlidingSegmentedControl::new(&binding, segments, selected, move |value| {
                values.borrow_mut().push(value)
            })
            .unwrap()
            .into_widget()
            .unwrap();
        CupertinoApp::new(control).into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(&[0, 1, 2], 0)).unwrap();
    let position = pos2(130.0, 26.0);
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(400.0, 100.0),
            )),
            events: vec![
                egui::Event::PointerMoved(position),
                pointer(130.0, true),
                pointer(130.0, false),
            ],
            ..Default::default()
        },
        |ctx| {
            let mut gestures = binding.begin_egui_frame(ctx).unwrap();
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut child = ui.new_child(egui::UiBuilder::new().id_salt("segmented").max_rect(
                    egui::Rect::from_min_size(pos2(10.0, 8.0), vec2(280.0, 80.0)),
                ));
                tree.show_in_gesture_frame(
                    &mut child,
                    BoxConstraints::loose(vec2(280.0, 80.0)).unwrap(),
                    &mut gestures,
                )
                .unwrap();
            });
            assert!(gestures.finish().unwrap().failures.is_empty());
        },
    );
    assert_eq!(&*values.borrow(), &[1]);
    tree.update(root(&[2, 0, 1], 1)).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    let element = tree
        .elements()
        .into_iter()
        .find(|element| element.widget_type.contains("SegmentBounds"))
        .unwrap();
    let base = egui::Id::new(("cupertino_sliding_segments", element.id.value()));
    assert!(ctx.memory(|memory| memory.has_focus(base.with(1_u64))));
}

#[test]
#[cfg(not(target_os = "android"))]
fn accessibility_option_identity_survives_reordering() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let root = |order: &[usize]| {
        let segments = order
            .iter()
            .map(|value| CupertinoSlidingSegment::new(*value, format!("Option {value}")))
            .collect();
        CupertinoApp::new(
            CupertinoSlidingSegmentedControl::new(&binding, segments, 0, |_| {})
                .unwrap()
                .into_widget()
                .unwrap(),
        )
        .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(&[0, 1, 2])).unwrap();
    let initial = frame(&ctx, &binding, &mut tree, 10.0, vec![])
        .platform_output
        .accesskit_update
        .unwrap();
    let old_id = initial
        .nodes
        .iter()
        .find(|(_, node)| {
            node.label() == Some("Option 1") && node.role() == egui::accesskit::Role::RadioButton
        })
        .unwrap()
        .0;
    tree.update(root(&[2, 0, 1])).unwrap();
    let updated = frame(&ctx, &binding, &mut tree, 10.0, vec![])
        .platform_output
        .accesskit_update
        .unwrap();
    let new_id = updated
        .nodes
        .iter()
        .find(|(_, node)| {
            node.label() == Some("Option 1") && node.role() == egui::accesskit::Role::RadioButton
        })
        .unwrap()
        .0;
    assert_eq!(old_id, new_id);
}

#[test]
#[cfg(not(target_os = "android"))]
fn regular_segments_expose_selected_and_disabled_radio_semantics() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let captured = values.clone();
    let control = CupertinoSegmentedControl::new(
        &binding,
        vec![
            CupertinoSegment::new(0, "First"),
            CupertinoSegment::new(1, "Second"),
            CupertinoSegment::new(2, "Disabled").enabled(false),
        ],
        1,
        move |value| captured.borrow_mut().push(value),
    )
    .unwrap()
    .segment_width(80.0)
    .into_widget()
    .unwrap();
    let mut tree = ElementTree::new(
        &ctx,
        CupertinoApp::new(control)
            .text_direction(TextDirection::Rtl)
            .into_widget(),
    )
    .unwrap();
    let output = frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    let update = output.platform_output.accesskit_update.unwrap();
    let radio = |name| {
        update
            .nodes
            .iter()
            .find(|(_, node)| {
                node.role() == egui::accesskit::Role::RadioButton && node.label() == Some(name)
            })
            .unwrap()
    };
    assert_eq!(radio("Second").1.is_selected(), Some(true));
    assert_eq!(radio("First").1.is_selected(), Some(false));
    assert!(radio("Disabled").1.is_disabled());
    assert!(
        !radio("Disabled")
            .1
            .supports_action(egui::accesskit::Action::Click)
    );
    let id = radio("First").0;
    frame(
        &ctx,
        &binding,
        &mut tree,
        10.0,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target: id,
                data: None,
            },
        )],
    );
    assert_eq!(&*values.borrow(), &[0]);
}

#[test]
#[cfg(not(target_os = "android"))]
fn offstage_segments_ignore_accessibility_clicks_until_shown() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let mut tree = ElementTree::new(&ctx, root(&binding, 0, false, &values)).unwrap();
    let output = frame(&ctx, &binding, &mut tree, 10.0, vec![]);
    let update = output.platform_output.accesskit_update.unwrap();
    let id = update
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::RadioButton && node.label() == Some("Two")
        })
        .unwrap()
        .0;
    let click = || {
        egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target: id,
            data: None,
        })
    };
    tree.update(root(&binding, 0, true, &values)).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![click()]);
    assert!(values.borrow().is_empty());
    tree.update(root(&binding, 0, false, &values)).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![click()]);
    assert_eq!(&*values.borrow(), &[1]);
}

#[test]
#[cfg(not(target_os = "android"))]
fn pointer_blocking_suppresses_sliding_segment_accessibility_clicks() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let values = Rc::new(RefCell::new(Vec::new()));
    let wrapped = |blocked| Widget::ignore_pointer(blocked, root(&binding, 0, false, &values));
    let mut tree = ElementTree::new(&ctx, wrapped(false)).unwrap();
    let first = frame(&ctx, &binding, &mut tree, 10.0, vec![])
        .platform_output
        .accesskit_update
        .unwrap();
    let id = first
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::RadioButton && node.label() == Some("Two")
        })
        .unwrap()
        .0;
    tree.update(wrapped(true)).unwrap();
    let click = || {
        egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target: id,
            data: None,
        })
    };
    let output = frame(&ctx, &binding, &mut tree, 10.0, vec![click()])
        .platform_output
        .accesskit_update
        .unwrap();
    let node = &output
        .nodes
        .iter()
        .find(|(node_id, _)| *node_id == id)
        .unwrap()
        .1;
    assert!(!node.supports_action(egui::accesskit::Action::Click));
    assert!(values.borrow().is_empty());
    tree.update(wrapped(false)).unwrap();
    frame(&ctx, &binding, &mut tree, 10.0, vec![click()]);
    assert_eq!(&*values.borrow(), &[1]);
}
