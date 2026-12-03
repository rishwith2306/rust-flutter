use rust_flutter::{
    egui,
    element::{ElementTree, State, StateContext, StatefulWidget, Widget},
    gestures::GestureBinding,
    material::Card,
};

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
fn adding_and_removing_card_action_preserves_child_state() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let root = |tappable| {
        let card = Card::new(Widget::stateful(Child).keyed("child"));
        if tappable {
            card.on_tap(&binding, || {})
        } else {
            card
        }
        .into_widget()
        .unwrap()
    };
    let mut tree = ElementTree::new(&ctx, root(false)).unwrap();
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
    for tappable in [true, false] {
        tree.update(root(tappable)).unwrap();
        assert_eq!(tree.state::<ChildState>(id).unwrap().0, 42);
    }
}
