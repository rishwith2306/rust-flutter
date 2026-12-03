use rust_flutter::{
    cupertino::CupertinoListTile,
    egui,
    element::{ElementTree, State, StateContext, StatefulWidget, Widget},
    gestures::GestureBinding,
};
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
#[test]
fn action_and_enabled_updates_keep_title_state() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let root = |enabled, tappable| {
        let tile = CupertinoListTile::new(&binding, Widget::stateful(Title).keyed("title"))
            .enabled(enabled);
        if tappable { tile.on_tap(|| {}) } else { tile }
            .into_widget()
            .unwrap()
    };
    let mut tree = ElementTree::new(&ctx, root(true, false)).unwrap();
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
    for (enabled, tappable) in [(true, true), (false, true), (true, false)] {
        tree.update(root(enabled, tappable)).unwrap();
        assert_eq!(tree.state::<TitleState>(id).unwrap().0, 42);
    }
}

#[test]
#[cfg(not(target_os = "android"))]
fn accessibility_action_tracks_enabled_state() {
    use rust_flutter::{egui::vec2, layout::BoxConstraints};
    use std::{cell::Cell, rc::Rc};
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let binding = GestureBinding::new();
    let calls = Rc::new(Cell::new(0));
    let root = |enabled| {
        let calls = calls.clone();
        CupertinoListTile::new(&binding, Widget::empty())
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
    let update = render(&mut tree, vec![click()])
        .platform_output
        .accesskit_update
        .unwrap();
    let node = &update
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
