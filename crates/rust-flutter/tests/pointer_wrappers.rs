use rust_flutter::{
    egui::{self, vec2},
    element::{
        AbsorbPointer, ElementTree, IgnorePointer, State, StateContext, StatefulWidget, Widget,
    },
    layout::{BoxConstraints, IntrinsicDimension, TextBaseline},
    text::Text,
};

#[test]
fn pointer_wrappers_preserve_layout_queries_and_baselines() {
    let ctx = egui::Context::default();
    let mut plain = ElementTree::new(&ctx, Text::new("Accessible text").into_widget()).unwrap();
    let mut ignored = ElementTree::new(
        &ctx,
        IgnorePointer::default().into_widget(Text::new("Accessible text").into_widget()),
    )
    .unwrap();
    let mut absorbed = ElementTree::new(
        &ctx,
        AbsorbPointer::default().into_widget(Text::new("Accessible text").into_widget()),
    )
    .unwrap();
    let _ = ctx.run(Default::default(), |_| {
        let constraints = BoxConstraints::loose(vec2(200.0, 100.0)).unwrap();
        let expected = plain.dry_layout(constraints).unwrap();
        for tree in [&mut ignored, &mut absorbed] {
            assert_eq!(tree.dry_layout(constraints).unwrap(), expected);
            assert_eq!(tree.layout(constraints).unwrap().size, expected);
            for dimension in [
                IntrinsicDimension::MinWidth,
                IntrinsicDimension::MaxWidth,
                IntrinsicDimension::MinHeight,
                IntrinsicDimension::MaxHeight,
            ] {
                assert_eq!(
                    tree.intrinsic(dimension, 100.0).unwrap(),
                    plain.intrinsic(dimension, 100.0).unwrap()
                );
            }
            for baseline in [TextBaseline::Alphabetic, TextBaseline::Ideographic] {
                assert_eq!(
                    tree.dry_baseline(constraints, baseline).unwrap(),
                    plain.dry_baseline(constraints, baseline).unwrap()
                );
            }
        }
    });
}

struct Child;
struct ChildState(i32);
impl StatefulWidget for Child {
    type State = ChildState;
    fn create_state(&self) -> ChildState {
        ChildState(1)
    }
}
impl State<Child> for ChildState {
    fn build(&mut self, _: &Child, _: &StateContext<Self>) -> Widget {
        Widget::empty()
    }
}
#[test]
fn toggling_pointer_wrappers_preserves_child_state() {
    for absorb in [false, true] {
        let ctx = egui::Context::default();
        let root = |active| {
            let child = Widget::stateful(Child).keyed("child");
            if absorb {
                AbsorbPointer::new(active).into_widget(child)
            } else {
                IgnorePointer::new(active).into_widget(child)
            }
        };
        let mut tree = ElementTree::new(&ctx, root(true)).unwrap();
        let id = tree
            .elements()
            .into_iter()
            .find(|e| e.key == Some("child".into()))
            .unwrap()
            .id;
        tree.state_handle::<ChildState>(id)
            .unwrap()
            .update(|state| state.0 = 42)
            .unwrap();
        tree.flush().unwrap();
        for active in [false, true] {
            tree.update(root(active)).unwrap();
            assert_eq!(tree.state::<ChildState>(id).unwrap().0, 42);
        }
    }
}

#[test]
#[cfg(not(target_os = "android"))]
fn pointer_wrappers_suppress_semantic_click_without_hiding_label() {
    use rust_flutter::{egui::accesskit, element::Semantics};
    use std::{cell::Cell, rc::Rc};
    for absorb in [false, true] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let calls = Rc::new(Cell::new(0));
        let root = |blocked| {
            let calls = calls.clone();
            let child = Semantics::new(accesskit::Role::Button)
                .label("Action")
                .on_click(move || calls.set(calls.get() + 1))
                .into_widget(Widget::empty());
            if absorb {
                AbsorbPointer::new(blocked).into_widget(child)
            } else {
                IgnorePointer::new(blocked).into_widget(child)
            }
        };
        let mut tree = ElementTree::new(&ctx, root(false)).unwrap();
        let render = |tree: &mut ElementTree, events| {
            ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        tree.show(ui, BoxConstraints::tight(vec2(100.0, 40.0)).unwrap())
                            .unwrap();
                    });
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
            .find(|(_, n)| n.label() == Some("Action"))
            .unwrap()
            .0;
        let click = || {
            egui::Event::AccessKitActionRequest(accesskit::ActionRequest {
                action: accesskit::Action::Click,
                target: id,
                data: None,
            })
        };
        tree.update(root(true)).unwrap();
        let blocked = render(&mut tree, vec![click()])
            .platform_output
            .accesskit_update
            .unwrap();
        let node = &blocked
            .nodes
            .iter()
            .find(|(node_id, _)| *node_id == id)
            .unwrap()
            .1;
        assert_eq!(node.label(), Some("Action"));
        assert!(!node.supports_action(accesskit::Action::Click));
        assert_eq!(calls.get(), 0);
        tree.update(root(false)).unwrap();
        render(&mut tree, vec![click()]);
        assert_eq!(calls.get(), 1);
    }
}

#[test]
#[cfg(not(target_os = "android"))]
fn blocked_gesture_button_does_not_expose_or_accept_accessibility_click() {
    use rust_flutter::{
        egui::accesskit,
        gestures::{GestureBinding, GestureButton, GestureSemanticRole},
    };
    use std::{cell::Cell, rc::Rc};
    for absorb in [false, true] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let binding = GestureBinding::new();
        let calls = Rc::new(Cell::new(0));
        let root = |blocked| {
            let calls = calls.clone();
            let child = GestureButton::new(&binding, "Action", move || calls.set(calls.get() + 1))
                .accessibility_role(GestureSemanticRole::Button)
                .accessibility_label("Action")
                .into_widget();
            if absorb {
                AbsorbPointer::new(blocked).into_widget(child)
            } else {
                IgnorePointer::new(blocked).into_widget(child)
            }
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
                            BoxConstraints::tight(vec2(100.0, 40.0)).unwrap(),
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
            .find(|(_, n)| n.label() == Some("Action") && n.role() == accesskit::Role::Button)
            .unwrap()
            .0;
        let click = || {
            egui::Event::AccessKitActionRequest(accesskit::ActionRequest {
                action: accesskit::Action::Click,
                target: id,
                data: None,
            })
        };
        tree.update(root(true)).unwrap();
        let blocked = render(&mut tree, vec![click()])
            .platform_output
            .accesskit_update
            .unwrap();
        let node = &blocked
            .nodes
            .iter()
            .find(|(node_id, _)| *node_id == id)
            .unwrap()
            .1;
        assert!(!node.supports_action(accesskit::Action::Click));
        assert_eq!(calls.get(), 0);
        tree.update(root(false)).unwrap();
        render(&mut tree, vec![click()]);
        assert_eq!(calls.get(), 1);
    }
}

#[test]
fn blocked_gesture_button_does_not_use_hover_visuals() {
    use rust_flutter::{
        egui::{Color32, Event, RawInput, Shape, pos2},
        gestures::{GestureBinding, GestureButton},
    };
    fn contains_fill(shape: &Shape, color: Color32) -> bool {
        match shape {
            Shape::Rect(rect) => rect.fill == color,
            Shape::Vec(shapes) => shapes.iter().any(|shape| contains_fill(shape, color)),
            _ => false,
        }
    }
    for blocked in [false, true] {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let child = GestureButton::new(&binding, "Action", || {})
            .size(vec2(80.0, 40.0))
            .into_widget();
        let mut tree = ElementTree::new(&ctx, Widget::ignore_pointer(blocked, child)).unwrap();
        let render = |events| {
            ctx.run(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    let mut frame = binding.begin_egui_frame(ctx).unwrap();
                    egui::CentralPanel::default().show(ctx, |ui| {
                        ui.visuals_mut().widgets.inactive.bg_fill = Color32::RED;
                        ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::RED;
                        ui.visuals_mut().widgets.hovered.bg_fill = Color32::BLUE;
                        ui.visuals_mut().widgets.hovered.weak_bg_fill = Color32::BLUE;
                        tree.show_in_gesture_frame(
                            ui,
                            BoxConstraints::tight(vec2(80.0, 40.0)).unwrap(),
                            &mut frame,
                        )
                        .unwrap();
                    });
                    assert!(frame.finish().unwrap().failures.is_empty());
                },
            )
        };
        let mut render = render;
        render(vec![Event::PointerMoved(pos2(20.0, 20.0))]);
        let output = render(vec![]);
        let expected = if blocked { Color32::RED } else { Color32::BLUE };
        assert!(
            output
                .shapes
                .iter()
                .any(|shape| contains_fill(&shape.shape, expected))
        );
    }
}
