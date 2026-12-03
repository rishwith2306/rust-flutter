use rust_flutter::{
    egui::{self, vec2},
    element::{ElementTree, Widget},
    gestures::GestureBinding,
    layout::{BoxConstraints, IntrinsicDimension, TextDirection},
    material::{ActionChip, Chip, ChoiceChip, FilterChip, InputChip, MaterialApp},
    text::{DefaultTextStyle, PlatformTextScale, TextScale},
};
use std::{cell::Cell, rc::Rc};

#[test]
fn chips_mount_before_fonts_are_initialized_and_measure_during_layout() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let chips = vec![
        Chip::new("A chip").into_widget(),
        ActionChip::new(&binding, "An action", || {})
            .icon("+")
            .into_widget(),
        ChoiceChip::new(&binding, "A choice", true, |_| {}).into_widget(),
        FilterChip::new(&binding, "A filter", true, |_| {}).into_widget(),
        InputChip::new(&binding, "An input", true)
            .on_pressed(|| {})
            .into_widget(),
        Chip::new("Delete")
            .on_deleted(&binding, || {})
            .into_widget(),
        InputChip::new(&binding, "Delete", false)
            .on_deleted(|| {})
            .into_widget(),
    ];
    // Mount before the first egui pass, as Android lifecycle events can do.
    let mut trees: Vec<_> = chips
        .into_iter()
        .map(|chip| ElementTree::new(&ctx, MaterialApp::new(chip).into_widget()).unwrap())
        .collect();
    let constraints = BoxConstraints::loose(vec2(400.0, 100.0)).unwrap();
    let _ = ctx.run(Default::default(), |_| {
        for tree in &mut trees {
            let dry = tree.dry_layout(constraints).unwrap();
            let wet = tree.layout(constraints).unwrap().size;
            assert_eq!(dry, wet);
            assert!(wet.x > 0.0 && wet.y == 32.0);
        }
        let width = trees[1]
            .intrinsic(IntrinsicDimension::MaxWidth, 100.0)
            .unwrap();
        assert_eq!(width, trees[1].dry_layout(constraints).unwrap().x);
    });
}

#[test]
fn leading_glyph_contributes_to_chip_width() {
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |_| {});
    let binding = GestureBinding::new();
    let width = |icon: bool| {
        let chip = ActionChip::new(&binding, "A longer action label", || {});
        let chip = if icon { chip.icon("+") } else { chip };
        let mut tree =
            ElementTree::new(&ctx, MaterialApp::new(chip.into_widget()).into_widget()).unwrap();
        tree.layout(BoxConstraints::loose(vec2(400.0, 100.0)).unwrap())
            .unwrap()
            .size
            .x
    };
    assert!(width(true) > width(false));
}

#[test]
fn updating_a_chip_remeasures_and_obeys_parent_constraints() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let chip = |label| {
        MaterialApp::new(ActionChip::new(&binding, label, || {}).into_widget()).into_widget()
    };
    let mut tree = ElementTree::new(&ctx, chip("Short")).unwrap();
    let _ = ctx.run(Default::default(), |_| {
        let loose = BoxConstraints::loose(vec2(400.0, 100.0)).unwrap();
        let old_width = tree.layout(loose).unwrap().size.x;
        tree.update(chip("A much longer action label")).unwrap();
        let new_width = tree.layout(loose).unwrap().size.x;
        assert!(new_width > old_width);
        let tight = BoxConstraints::tight(vec2(48.0, 20.0)).unwrap();
        assert_eq!(tree.dry_layout(tight).unwrap(), vec2(48.0, 20.0));
        assert_eq!(tree.layout(tight).unwrap().size, vec2(48.0, 20.0));
    });
}

#[test]
fn chip_text_scales_in_paint_and_layout_after_inherited_updates() {
    fn find_label(shape: &egui::Shape) -> Option<f32> {
        match shape {
            egui::Shape::Text(text) if text.galley.job.text.contains("Scale target") => {
                Some(text.galley.job.sections[0].format.font_id.size)
            }
            egui::Shape::Vec(shapes) => shapes.iter().find_map(find_label),
            _ => None,
        }
    }
    for variant in 0..7 {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let root = |local_scale, platform_scale| {
            let label = "Scale target";
            let chip = match variant {
                0 => Chip::new(label).into_widget(),
                1 => ActionChip::new(&binding, label, || {})
                    .icon("+")
                    .into_widget(),
                2 => ChoiceChip::new(&binding, label, true, |_| {}).into_widget(),
                3 => FilterChip::new(&binding, label, true, |_| {}).into_widget(),
                4 => InputChip::new(&binding, label, false)
                    .on_selected(|_| {})
                    .into_widget(),
                5 => Chip::new(label).on_deleted(&binding, || {}).into_widget(),
                _ => InputChip::new(&binding, label, false)
                    .on_deleted(|| {})
                    .into_widget(),
            };
            let defaults = DefaultTextStyle {
                scale: local_scale,
                ..DefaultTextStyle::default()
            };
            MaterialApp::new(
                defaults.provide(Widget::inherited(PlatformTextScale(platform_scale), chip)),
            )
            .into_widget()
        };
        let mut tree =
            ElementTree::new(&ctx, root(TextScale::default(), TextScale::default())).unwrap();
        let render = |tree: &mut ElementTree| {
            let mut size = vec2(0.0, 0.0);
            let output = ctx.run(Default::default(), |ctx| {
                let constraints = BoxConstraints::loose(vec2(600.0, 200.0)).unwrap();
                size = tree.layout(constraints).unwrap().size;
                assert_eq!(tree.dry_layout(constraints).unwrap(), size);
                let mut frame = binding.begin_egui_frame(ctx).unwrap();
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show_in_gesture_frame(ui, constraints, &mut frame)
                        .unwrap();
                });
                assert!(frame.finish().unwrap().failures.is_empty());
            });
            let font_size = output
                .shapes
                .iter()
                .find_map(|shape| find_label(&shape.shape))
                .expect("chip label is painted");
            (size, font_size)
        };
        let (normal, font) = render(&mut tree);
        assert_eq!(font, 14.0);
        tree.update(root(
            TextScale::linear(1.5).unwrap(),
            TextScale::nonlinear([(14.0, 28.0), (21.0, 42.0), (28.0, 50.0)]).unwrap(),
        ))
        .unwrap();
        let (scaled, font) = render(&mut tree);
        assert_eq!(font, 42.0, "variant {variant}");
        assert!(
            scaled.x > normal.x && scaled.y > normal.y,
            "variant {variant}: {normal:?} -> {scaled:?}"
        );
    }
}

#[test]
fn chip_scale_overflow_reports_layout_error_and_can_recover() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let root = |factor| {
        let defaults = DefaultTextStyle {
            scale: TextScale::linear(factor).unwrap(),
            ..DefaultTextStyle::default()
        };
        MaterialApp::new(defaults.provide(ActionChip::new(&binding, "Action", || {}).into_widget()))
            .into_widget()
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
fn removable_chips_wrap_content_and_follow_direction_changes() {
    for input_chip in [false, true] {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let deletes = Rc::new(Cell::new(0));
        let selections = Rc::new(Cell::new(0));
        let make_root = |direction| -> Widget {
            let deleted = deletes.clone();
            let chip = if input_chip {
                let selected = selections.clone();
                InputChip::new(&binding, "Item", false)
                    .on_selected(move |_| selected.set(selected.get() + 1))
                    .on_deleted(move || deleted.set(deleted.get() + 1))
                    .into_widget()
            } else {
                Chip::new("Item")
                    .on_deleted(&binding, move || deleted.set(deleted.get() + 1))
                    .into_widget()
            };
            MaterialApp::new(chip)
                .text_direction(direction)
                .into_widget()
        };
        let mut tree = ElementTree::new(&ctx, make_root(TextDirection::Ltr)).unwrap();
        let render = |tree: &mut ElementTree, events: Vec<egui::Event>| {
            let mut width = 0.0;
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
                    let constraints = BoxConstraints::loose(vec2(380.0, 80.0)).unwrap();
                    width = tree.layout(constraints).unwrap().size.x;
                    let mut frame = binding.begin_egui_frame(ctx).unwrap();
                    egui::CentralPanel::default().show(ctx, |ui| {
                        tree.show_in_gesture_frame(ui, constraints, &mut frame)
                            .unwrap();
                    });
                    assert!(frame.finish().unwrap().failures.is_empty());
                },
            );
            width
        };
        for (index, direction) in [TextDirection::Ltr, TextDirection::Rtl]
            .into_iter()
            .enumerate()
        {
            if index != 0 {
                tree.update(make_root(direction)).unwrap();
            }
            let width = render(&mut tree, vec![]);
            assert!(
                width < 200.0,
                "removable chip must not fill its parent: {width}"
            );
            // CentralPanel starts at x=8. The delete button is 28 points wide.
            let x = if direction == TextDirection::Ltr {
                8.0 + width - 14.0
            } else {
                22.0
            };
            let position = egui::pos2(x, 20.0);
            for pressed in [true, false] {
                render(
                    &mut tree,
                    vec![
                        egui::Event::PointerMoved(position),
                        egui::Event::PointerButton {
                            pos: position,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
            assert_eq!(deletes.get(), index + 1);
            assert_eq!(
                selections.get(),
                if input_chip { index } else { 0 },
                "delete must not select the input chip"
            );
            if input_chip {
                let x = if direction == TextDirection::Ltr {
                    22.0
                } else {
                    8.0 + width - 14.0
                };
                let position = egui::pos2(x, 20.0);
                for pressed in [true, false] {
                    render(
                        &mut tree,
                        vec![
                            egui::Event::PointerMoved(position),
                            egui::Event::PointerButton {
                                pos: position,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: Default::default(),
                            },
                        ],
                    );
                }
                assert_eq!(selections.get(), index + 1);
                assert_eq!(deletes.get(), index + 1);
            }
        }
    }
}

#[test]
#[cfg(not(target_os = "android"))]
fn plain_chip_exposes_its_label_and_independent_delete_action() {
    for removable in [false, true] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let binding = GestureBinding::new();
        let deletes = Rc::new(Cell::new(0));
        let count = deletes.clone();
        let chip = Chip::new("Draft");
        let chip = if removable {
            chip.on_deleted(&binding, move || count.set(count.get() + 1))
        } else {
            chip
        };
        let mut tree =
            ElementTree::new(&ctx, MaterialApp::new(chip.into_widget()).into_widget()).unwrap();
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
                            BoxConstraints::loose(vec2(400.0, 100.0)).unwrap(),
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
        let labels: Vec<_> = update
            .nodes
            .iter()
            .filter(|(_, node)| {
                node.role() == egui::accesskit::Role::Label && node.label() == Some("Draft")
            })
            .collect();
        assert_eq!(
            labels.len(),
            1,
            "the visible chip text must be exposed once"
        );
        assert!(!labels[0].1.supports_action(egui::accesskit::Action::Click));
        let delete = update.nodes.iter().find(|(_, node)| {
            node.role() == egui::accesskit::Role::Button && node.label() == Some("Remove Draft")
        });
        assert_eq!(delete.is_some(), removable);
        if let Some((id, node)) = delete {
            assert!(node.supports_action(egui::accesskit::Action::Click));
            render(vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Click,
                    target: *id,
                    data: None,
                },
            )]);
            assert_eq!(deletes.get(), 1);
        }
    }
}

#[test]
#[cfg(not(target_os = "android"))]
fn removable_chips_allow_localized_delete_names_and_fallback_for_blank_names() {
    for input_chip in [false, true] {
        for (configured, expected) in [
            ("Supprimer le brouillon", "Supprimer le brouillon"),
            ("  ", "Remove Draft"),
        ] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let binding = GestureBinding::new();
            let chip = if input_chip {
                InputChip::new(&binding, "Draft", false)
                    .on_deleted(|| {})
                    .delete_semantics_label(configured)
                    .into_widget()
            } else {
                Chip::new("Draft")
                    .on_deleted(&binding, || {})
                    .delete_semantics_label(configured)
                    .into_widget()
            };
            let mut tree = ElementTree::new(&ctx, MaterialApp::new(chip).into_widget()).unwrap();
            let output = ctx.run(Default::default(), |ctx| {
                let mut frame = binding.begin_egui_frame(ctx).unwrap();
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show_in_gesture_frame(
                        ui,
                        BoxConstraints::loose(vec2(400.0, 100.0)).unwrap(),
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
                        && node.label() == Some(expected)
                        && node.supports_action(egui::accesskit::Action::Click))
            );
        }
    }
}

#[test]
#[cfg(not(target_os = "android"))]
fn leading_glyph_keeps_the_label_accessible_and_action_usable() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let calls = Rc::new(Cell::new(0));
    let callback_calls = calls.clone();
    let chip = ActionChip::new(&binding, "Add item", move || {
        callback_calls.set(callback_calls.get() + 1);
    })
    .icon("+")
    .into_widget();
    let mut tree = ElementTree::new(&ctx, MaterialApp::new(chip).into_widget()).unwrap();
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
                        BoxConstraints::loose(vec2(400.0, 100.0)).unwrap(),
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
    let (id, node) = update
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::Button && node.label() == Some("Add item")
        })
        .expect("chip exposes its label without the decorative glyph");
    assert!(node.supports_action(egui::accesskit::Action::Click));
    let id = *id;
    render(vec![egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target: id,
            data: None,
        },
    )]);
    assert_eq!(calls.get(), 1);
    let position = egui::pos2(20.0, 20.0);
    for pressed in [true, false] {
        render(vec![
            egui::Event::PointerMoved(position),
            egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]);
    }
    assert_eq!(calls.get(), 2, "the sizing wrapper preserves pointer hits");
}

#[test]
fn constrained_chip_label_is_clipped_and_unclipped_when_space_returns() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let root =
        MaterialApp::new(ActionChip::new(&binding, "A long chip label", || {}).into_widget())
            .into_widget();
    let mut tree = ElementTree::new(&ctx, root).unwrap();
    let render = |width| {
        let output = ctx.run(Default::default(), |ctx| {
            let mut frame = binding.begin_egui_frame(ctx).unwrap();
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show_in_gesture_frame(
                    ui,
                    BoxConstraints::tight(vec2(width, 32.0)).unwrap(),
                    &mut frame,
                )
                .unwrap();
            });
            assert!(frame.finish().unwrap().failures.is_empty());
        });
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == "A long chip label" => {
                    Some(shape.clip_rect)
                }
                _ => None,
            })
            .expect("chip label painted")
    };
    let mut render = render;
    let constrained = render(40.0);
    assert!(
        constrained.max.x <= 48.0,
        "constrained clip: {constrained:?}"
    );
    let expanded = render(300.0);
    assert!(
        expanded.max.x > 308.0,
        "clip must clear when the parent expands: {expanded:?}"
    );
}

#[test]
#[cfg(not(target_os = "android"))]
fn action_chip_exposes_distinct_tooltip_as_description() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let chip = ActionChip::new(&binding, "Archive", || {})
        .tooltip("Move this item to archive")
        .into_widget();
    let mut tree = ElementTree::new(&ctx, MaterialApp::new(chip).into_widget()).unwrap();
    let output = ctx.run(Default::default(), |ctx| {
        let mut frame = binding.begin_egui_frame(ctx).unwrap();
        egui::CentralPanel::default().show(ctx, |ui| {
            tree.show_in_gesture_frame(
                ui,
                BoxConstraints::loose(vec2(400.0, 100.0)).unwrap(),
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
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::Button && node.label() == Some("Archive")
        })
        .unwrap()
        .1;
    assert_eq!(node.description(), Some("Move this item to archive"));
}

#[test]
#[cfg(not(target_os = "android"))]
fn chip_tooltip_updates_preserve_delete_button_identity() {
    for input in [false, true] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let binding = GestureBinding::new();
        let calls = Rc::new(Cell::new(0));
        let root = |with_tooltip| {
            let calls = calls.clone();
            let chip = if input {
                let chip = InputChip::new(&binding, "Draft", false)
                    .on_deleted(move || calls.set(calls.get() + 1));
                if with_tooltip {
                    chip.tooltip("Details").delete_tooltip("Remove")
                } else {
                    chip
                }
                .into_widget()
            } else {
                let chip =
                    Chip::new("Draft").on_deleted(&binding, move || calls.set(calls.get() + 1));
                if with_tooltip {
                    chip.tooltip("Details").delete_tooltip("Remove")
                } else {
                    chip
                }
                .into_widget()
            };
            MaterialApp::new(chip).into_widget()
        };
        let mut tree = ElementTree::new(&ctx, root(false)).unwrap();
        let render = |tree: &mut ElementTree, events| {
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
                            BoxConstraints::loose(vec2(400.0, 100.0)).unwrap(),
                            &mut frame,
                        )
                        .unwrap();
                    });
                    assert!(frame.finish().unwrap().failures.is_empty());
                },
            )
        };
        let first = render(&mut tree, vec![])
            .platform_output
            .accesskit_update
            .unwrap();
        let id = first
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Remove Draft"))
            .unwrap()
            .0;
        tree.update(root(true)).unwrap();
        let second = render(&mut tree, vec![])
            .platform_output
            .accesskit_update
            .unwrap();
        if let Some((new_id, node)) = second
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Remove Draft"))
        {
            assert_eq!(*new_id, id);
            assert_eq!(node.description(), Some("Remove"));
        } else {
            panic!("delete description update was not emitted");
        }
        render(
            &mut tree,
            vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Click,
                    target: id,
                    data: None,
                },
            )],
        );
        assert_eq!(calls.get(), 1);
    }
}

#[test]
#[cfg(not(target_os = "android"))]
fn input_chip_tooltip_describes_its_main_action() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let chip = InputChip::new(&binding, "Draft", false)
        .on_pressed(|| {})
        .tooltip("Open draft")
        .into_widget();
    let mut tree = ElementTree::new(&ctx, MaterialApp::new(chip).into_widget()).unwrap();
    let output = ctx.run(Default::default(), |ctx| {
        let mut frame = binding.begin_egui_frame(ctx).unwrap();
        egui::CentralPanel::default().show(ctx, |ui| {
            tree.show_in_gesture_frame(
                ui,
                BoxConstraints::loose(vec2(400.0, 100.0)).unwrap(),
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
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::Button && node.label() == Some("Draft")
        })
        .unwrap()
        .1;
    assert_eq!(node.description(), Some("Open draft"));
}

#[test]
#[cfg(not(target_os = "android"))]
fn plain_chip_tooltip_is_accessible_description() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let chip = Chip::new("Draft").tooltip("Unpublished item").into_widget();
    let mut tree = ElementTree::new(&ctx, MaterialApp::new(chip).into_widget()).unwrap();
    let output = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            tree.show(ui, BoxConstraints::loose(vec2(400.0, 100.0)).unwrap())
                .unwrap();
        });
    });
    let update = output.platform_output.accesskit_update.unwrap();
    let node = &update
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::Label && node.label() == Some("Draft")
        })
        .unwrap()
        .1;
    assert_eq!(node.description(), Some("Unpublished item"));
}
