use rust_flutter::{
    egui::{self, accesskit, vec2},
    element::{ElementTree, Semantics, Widget},
    layout::BoxConstraints,
};

#[test]
fn hint_is_emitted_as_description_and_updates() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let root = |hint| {
        Semantics::new(accesskit::Role::Button)
            .label("Save")
            .hint(hint)
            .into_widget(Widget::empty())
    };
    let mut tree = ElementTree::new(&ctx, root("Save changes")).unwrap();
    let render = |tree: &mut ElementTree| {
        ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show(ui, BoxConstraints::tight(vec2(100.0, 40.0)).unwrap())
                    .unwrap();
            });
        })
    };
    let first = render(&mut tree).platform_output.accesskit_update.unwrap();
    let (id, node) = first
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some("Save"))
        .unwrap();
    assert_eq!(node.description(), Some("Save changes"));
    let id = *id;
    tree.update(root("Save draft")).unwrap();
    let second = render(&mut tree).platform_output.accesskit_update.unwrap();
    let node = &second
        .nodes
        .iter()
        .find(|(node_id, _)| *node_id == id)
        .unwrap()
        .1;
    assert_eq!(node.label(), Some("Save"));
    assert_eq!(node.description(), Some("Save draft"));
    tree.update(
        Semantics::new(accesskit::Role::Button)
            .label("Save")
            .into_widget(Widget::empty()),
    )
    .unwrap();
    let third = render(&mut tree).platform_output.accesskit_update.unwrap();
    let node = &third
        .nodes
        .iter()
        .find(|(node_id, _)| *node_id == id)
        .unwrap()
        .1;
    assert_eq!(node.description(), None);
}
