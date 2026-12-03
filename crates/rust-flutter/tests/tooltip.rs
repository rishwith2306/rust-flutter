use rust_flutter::{
    egui::{self, vec2},
    element::{ElementTree, Tooltip},
    layout::{BoxConstraints, IntrinsicDimension, TextBaseline},
    text::Text,
};

#[test]
fn tooltip_preserves_its_childs_dry_baseline() {
    let ctx = egui::Context::default();
    let mut plain = ElementTree::new(&ctx, Text::new("Label").into_widget()).unwrap();
    let mut tooltip = ElementTree::new(
        &ctx,
        Tooltip::new(Text::new("Label").into_widget(), "Help").into_widget(),
    )
    .unwrap();
    let _ = ctx.run(Default::default(), |_| {
        let constraints = BoxConstraints::loose(vec2(200.0, 100.0)).unwrap();
        for dimension in [
            IntrinsicDimension::MinWidth,
            IntrinsicDimension::MaxWidth,
            IntrinsicDimension::MinHeight,
            IntrinsicDimension::MaxHeight,
        ] {
            assert_eq!(
                tooltip.intrinsic(dimension, 100.0).unwrap(),
                plain.intrinsic(dimension, 100.0).unwrap()
            );
        }
        for kind in [TextBaseline::Alphabetic, TextBaseline::Ideographic] {
            assert_eq!(
                tooltip.dry_baseline(constraints, kind).unwrap(),
                plain.dry_baseline(constraints, kind).unwrap()
            );
        }
    });
}

#[test]
fn tooltip_passes_tight_constraints_through_to_its_child() {
    use rust_flutter::element::Widget;
    use std::{cell::Cell, rc::Rc};
    let ctx = egui::Context::default();
    let size = Rc::new(Cell::new(vec2(0.0, 0.0)));
    let observed = size.clone();
    let child = Widget::leaf(vec2(20.0, 20.0), move |ui| {
        observed.set(ui.max_rect().size())
    });
    let mut tree = ElementTree::new(&ctx, Tooltip::new(child, "Help").into_widget()).unwrap();
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            tree.show(ui, BoxConstraints::tight(vec2(160.0, 60.0)).unwrap())
                .unwrap();
        });
    });
    assert_eq!(size.get(), vec2(160.0, 60.0));
}

#[test]
fn toggling_tooltip_preserves_child_element_identity() {
    use rust_flutter::element::{Key, Widget};
    let ctx = egui::Context::default();
    let root = |enabled, message| {
        Tooltip::new(Widget::empty().keyed("child"), message)
            .enabled(enabled)
            .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(true, "Help")).unwrap();
    let child_id = |tree: &ElementTree| {
        tree.elements()
            .into_iter()
            .find(|e| e.key == Some(Key::from("child")))
            .unwrap()
            .id
    };
    let id = child_id(&tree);
    tree.update(root(false, "Help")).unwrap();
    assert_eq!(child_id(&tree), id);
    tree.update(root(true, "")).unwrap();
    assert_eq!(child_id(&tree), id);
    tree.update(root(true, "Updated")).unwrap();
    assert_eq!(child_id(&tree), id);
}

#[test]
fn tooltip_configuration_changes_keep_stateful_child_state() {
    use rust_flutter::element::{State, StateContext, StatefulWidget, Widget};
    struct Child;
    struct ChildState(i32);
    impl StatefulWidget for Child {
        type State = ChildState;
        fn create_state(&self) -> ChildState {
            ChildState(7)
        }
    }
    impl State<Child> for ChildState {
        fn build(&mut self, _: &Child, _: &StateContext<Self>) -> Widget {
            Widget::empty()
        }
    }
    let ctx = egui::Context::default();
    let root = |enabled, message| {
        Tooltip::new(Widget::stateful(Child).keyed("stateful"), message)
            .enabled(enabled)
            .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(true, "Help")).unwrap();
    let id = tree
        .elements()
        .into_iter()
        .find(|e| e.key == Some("stateful".into()))
        .unwrap()
        .id;
    tree.state_handle::<ChildState>(id)
        .unwrap()
        .update(|s| s.0 = 42)
        .unwrap();
    tree.flush().unwrap();
    for (enabled, message) in [(false, "Help"), (true, ""), (true, "New")] {
        tree.update(root(enabled, message)).unwrap();
        assert_eq!(tree.state::<ChildState>(id).unwrap().0, 42);
    }
}

#[test]
fn pointer_blocked_tooltip_does_not_show_on_hover() {
    use rust_flutter::{
        egui::{Event, RawInput, pos2},
        element::Widget,
    };
    fn has_tip(shape: &egui::Shape) -> bool {
        match shape {
            egui::Shape::Text(text) => text.galley.job.text.contains("Pointer help"),
            egui::Shape::Vec(shapes) => shapes.iter().any(has_tip),
            _ => false,
        }
    }
    for blocked in [false, true] {
        let ctx = egui::Context::default();
        let child = Widget::leaf(vec2(80.0, 40.0), |_| {});
        let mut tree = ElementTree::new(
            &ctx,
            Widget::ignore_pointer(blocked, Tooltip::new(child, "Pointer help").into_widget()),
        )
        .unwrap();
        let render = |tree: &mut ElementTree, time, events| {
            ctx.run(
                RawInput {
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        tree.show(ui, BoxConstraints::tight(vec2(80.0, 40.0)).unwrap())
                            .unwrap();
                    });
                },
            )
        };
        render(&mut tree, 0.0, vec![Event::PointerMoved(pos2(20.0, 20.0))]);
        render(&mut tree, 0.1, vec![]);
        render(&mut tree, 1.0, vec![]);
        let output = render(&mut tree, 2.0, vec![]);
        assert_eq!(
            output.shapes.iter().any(|shape| has_tip(&shape.shape)),
            !blocked
        );
    }
}

#[test]
fn tooltip_hides_and_returns_when_pointer_blocking_changes() {
    use rust_flutter::{
        egui::{Event, RawInput, pos2},
        element::Widget,
    };
    fn visible(output: &egui::FullOutput) -> bool {
        fn has_text(shape: &egui::Shape) -> bool {
            match shape {
                egui::Shape::Text(text) => text.galley.job.text.contains("Pointer help"),
                egui::Shape::Vec(shapes) => shapes.iter().any(has_text),
                _ => false,
            }
        }
        output.shapes.iter().any(|shape| has_text(&shape.shape))
    }
    let ctx = egui::Context::default();
    let root = |blocked| {
        Widget::ignore_pointer(
            blocked,
            Tooltip::new(Widget::leaf(vec2(80.0, 40.0), |_| {}), "Pointer help").into_widget(),
        )
    };
    let mut tree = ElementTree::new(&ctx, root(false)).unwrap();
    let render = |tree: &mut ElementTree, time, events| {
        ctx.run(
            RawInput {
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show(ui, BoxConstraints::tight(vec2(80.0, 40.0)).unwrap())
                        .unwrap();
                });
            },
        )
    };
    render(&mut tree, 0.0, vec![Event::PointerMoved(pos2(20.0, 20.0))]);
    render(&mut tree, 0.1, vec![]);
    render(&mut tree, 1.0, vec![]);
    assert!(visible(&render(&mut tree, 2.0, vec![])));
    tree.update(root(true)).unwrap();
    assert!(!visible(&render(&mut tree, 2.1, vec![])));
    tree.update(root(false)).unwrap();
    render(&mut tree, 2.2, vec![]);
    render(&mut tree, 3.0, vec![]);
    assert!(visible(&render(&mut tree, 4.0, vec![])));
}
