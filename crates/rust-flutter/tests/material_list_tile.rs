use rust_flutter::{
    egui::{self, vec2},
    element::{ElementTree, Widget},
    gestures::GestureBinding,
    layout::BoxConstraints,
    material::ListTile,
};

#[test]
fn three_line_tile_requires_subtitle_and_uses_expected_height() {
    let binding = GestureBinding::new();
    assert!(
        ListTile::new(&binding, Widget::empty())
            .is_three_line(true)
            .into_widget()
            .is_err()
    );
    for (dense, expected) in [(false, 88.0), (true, 76.0)] {
        let tile = ListTile::new(&binding, Widget::empty())
            .subtitle(Widget::empty())
            .is_three_line(true)
            .dense(dense)
            .into_widget()
            .unwrap();
        let ctx = egui::Context::default();
        let mut tree = ElementTree::new(&ctx, tile).unwrap();
        let _ = ctx.run(Default::default(), |_| {
            let size = tree
                .layout(BoxConstraints::loose(vec2(300.0, 200.0)).unwrap())
                .unwrap()
                .size;
            assert_eq!(size.y, expected);
        });
    }
}

#[test]
fn selected_tile_colors_title_subtitle_and_side_content() {
    use rust_flutter::{material::ThemeData, text::Text};
    fn colors(shape: &egui::Shape, out: &mut Vec<(String, egui::Color32)>) {
        match shape {
            egui::Shape::Text(text) => out.push((
                text.galley.job.text.clone(),
                text.galley.job.sections[0].format.color,
            )),
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    colors(shape, out);
                }
            }
            _ => {}
        }
    }
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let theme = ThemeData::default();
    let expected = theme.color_scheme.primary;
    let tile = ListTile::new(&binding, Text::new("title").into_widget())
        .subtitle(Text::new("subtitle").into_widget())
        .leading(Text::new("leading").into_widget())
        .trailing(Text::new("trailing").into_widget())
        .theme(theme)
        .selected(true)
        .into_widget()
        .unwrap();
    let mut tree = ElementTree::new(&ctx, tile).unwrap();
    let output = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            tree.show(ui, BoxConstraints::tight(vec2(400.0, 100.0)).unwrap())
                .unwrap();
        });
    });
    let mut found = Vec::new();
    for shape in output.shapes {
        colors(&shape.shape, &mut found);
    }
    for label in ["title", "subtitle", "leading", "trailing"] {
        assert_eq!(
            found.iter().find(|(text, _)| text == label).unwrap().1,
            expected
        );
    }
}

#[test]
fn selected_and_unselected_backgrounds_are_independent() {
    use egui::Color32;
    fn has_fill(shape: &egui::Shape, color: Color32) -> bool {
        match shape {
            egui::Shape::Rect(rect) => rect.fill == color,
            egui::Shape::Vec(shapes) => shapes.iter().any(|s| has_fill(s, color)),
            _ => false,
        }
    }
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    for (selected, explicit_selected, expected) in [
        (false, false, Some(Color32::RED)),
        (true, false, None),
        (true, true, Some(Color32::BLUE)),
    ] {
        let mut tile = ListTile::new(&binding, Widget::empty())
            .selected(selected)
            .background_color(Color32::RED);
        if explicit_selected {
            tile = tile.selected_background_color(Color32::BLUE);
        }
        let mut tree = ElementTree::new(&ctx, tile.into_widget().unwrap()).unwrap();
        let output = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show(ui, BoxConstraints::tight(vec2(200.0, 100.0)).unwrap())
                    .unwrap();
            });
        });
        for color in [Color32::RED, Color32::BLUE] {
            assert_eq!(
                output
                    .shapes
                    .iter()
                    .any(|shape| has_fill(&shape.shape, color)),
                expected == Some(color)
            );
        }
    }
}

#[test]
fn list_tile_places_leading_and_trailing_in_text_direction() {
    use rust_flutter::layout::TextDirection;
    use std::{cell::Cell, rc::Rc};
    for direction in [TextDirection::Ltr, TextDirection::Rtl] {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let leading_x = Rc::new(Cell::new(0.0));
        let trailing_x = Rc::new(Cell::new(0.0));
        let child = |position: Rc<Cell<f32>>| {
            Widget::leaf(vec2(24.0, 24.0), move |ui| {
                position.set(ui.max_rect().center().x)
            })
        };
        let tile = ListTile::new(&binding, Widget::empty())
            .leading(child(leading_x.clone()))
            .trailing(child(trailing_x.clone()))
            .text_direction(direction)
            .into_widget()
            .unwrap();
        let mut tree = ElementTree::new(&ctx, tile).unwrap();
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show(ui, BoxConstraints::tight(vec2(300.0, 80.0)).unwrap())
                    .unwrap();
            });
        });
        match direction {
            TextDirection::Ltr => assert!(leading_x.get() < trailing_x.get()),
            TextDirection::Rtl => assert!(leading_x.get() > trailing_x.get()),
        }
    }
}

#[test]
fn enabling_tappable_tile_preserves_title_state() {
    use rust_flutter::element::{State, StateContext, StatefulWidget};
    struct Title;
    struct TitleState(i32);
    impl StatefulWidget for Title {
        type State = TitleState;
        fn create_state(&self) -> TitleState {
            TitleState(1)
        }
    }
    impl State<Title> for TitleState {
        fn build(&mut self, _: &Title, _: &StateContext<Self>) -> Widget {
            Widget::empty()
        }
    }
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let root = |enabled, tappable| {
        let tile = ListTile::new(&binding, Widget::stateful(Title).keyed("title")).enabled(enabled);
        if tappable { tile.on_tap(|| {}) } else { tile }
            .into_widget()
            .unwrap()
    };
    let mut tree = ElementTree::new(&ctx, root(true, true)).unwrap();
    let id = tree
        .elements()
        .into_iter()
        .find(|e| e.key == Some("title".into()))
        .unwrap()
        .id;
    tree.state_handle::<TitleState>(id)
        .unwrap()
        .update(|s| s.0 = 42)
        .unwrap();
    tree.flush().unwrap();
    for (enabled, tappable) in [(false, true), (true, false), (true, true)] {
        tree.update(root(enabled, tappable)).unwrap();
        assert_eq!(tree.state::<TitleState>(id).unwrap().0, 42);
    }
}

#[test]
#[cfg(not(target_os = "android"))]
fn disabled_tile_rejects_accessibility_activation_and_reenables() {
    use std::{cell::Cell, rc::Rc};
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let calls = Rc::new(Cell::new(0));
    let root = |enabled| {
        let calls = calls.clone();
        ListTile::new(&binding, Widget::empty())
            .semantics_label("Open")
            .enabled(enabled)
            .on_tap(move || calls.set(calls.get() + 1))
            .into_widget()
            .unwrap()
    };
    let mut tree = ElementTree::new(&ctx, root(true)).unwrap();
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
                        BoxConstraints::tight(vec2(200.0, 80.0)).unwrap(),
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
        .find(|(_, n)| n.label() == Some("Open"))
        .unwrap()
        .0;
    let click = || {
        egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target: id,
            data: None,
        })
    };
    render(&mut tree, vec![click()]);
    assert_eq!(calls.get(), 1);
    tree.update(root(false)).unwrap();
    let disabled = render(&mut tree, vec![click()])
        .platform_output
        .accesskit_update
        .unwrap();
    let node = &disabled
        .nodes
        .iter()
        .find(|(node_id, _)| *node_id == id)
        .unwrap()
        .1;
    assert!(node.is_disabled());
    assert!(!node.supports_action(egui::accesskit::Action::Click));
    assert_eq!(calls.get(), 1);
    tree.update(root(true)).unwrap();
    render(&mut tree, vec![click()]);
    assert_eq!(calls.get(), 2);
}

#[test]
fn passive_tile_can_be_built_after_binding_disposal() {
    let binding = GestureBinding::new();
    binding.dispose();
    assert!(
        ListTile::new(&binding, Widget::empty())
            .into_widget()
            .is_ok()
    );
    assert!(
        ListTile::new(&binding, Widget::empty())
            .enabled(false)
            .on_tap(|| {})
            .into_widget()
            .is_ok()
    );
    assert!(
        ListTile::new(&binding, Widget::empty())
            .on_tap(|| {})
            .into_widget()
            .is_err()
    );
}
