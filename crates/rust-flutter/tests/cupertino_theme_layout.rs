use rust_flutter::{
    cupertino::{CupertinoApp, CupertinoTabBar, CupertinoTabDestination, CupertinoThemeData},
    egui::{self, Color32, vec2},
    element::ElementTree,
    gestures::GestureBinding,
    layout::BoxConstraints,
    text::{DefaultTextStyle, Text, TextStyle},
};

fn text_color(shape: &egui::Shape) -> Option<Color32> {
    match shape {
        egui::Shape::Text(text) if text.galley.job.text == "Theme sample" => {
            Some(text.galley.job.sections[0].format.color)
        }
        egui::Shape::Vec(shapes) => shapes.iter().find_map(text_color),
        _ => None,
    }
}

#[test]
fn cupertino_text_uses_theme_color_and_honors_explicit_defaults() {
    let ctx = egui::Context::default();
    let root = |theme: CupertinoThemeData, color| {
        let defaults = DefaultTextStyle {
            style: TextStyle {
                color,
                ..Default::default()
            },
            ..Default::default()
        };
        CupertinoApp::new(defaults.provide(Text::new("Theme sample").into_widget()))
            .theme(theme)
            .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(CupertinoThemeData::light(), None)).unwrap();
    let render = |tree: &mut ElementTree| {
        let output = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show(ui, BoxConstraints::loose(vec2(400.0, 100.0)).unwrap())
                    .unwrap();
            });
        });
        output
            .shapes
            .iter()
            .find_map(|shape| text_color(&shape.shape))
            .unwrap()
    };
    assert_eq!(render(&mut tree), CupertinoThemeData::light().text_color);
    tree.update(root(CupertinoThemeData::dark(), None)).unwrap();
    assert_eq!(render(&mut tree), CupertinoThemeData::dark().text_color);
    tree.update(root(CupertinoThemeData::light(), Some(Color32::RED)))
        .unwrap();
    assert_eq!(render(&mut tree), Color32::RED);
}

#[test]
fn cupertino_tab_bar_has_finite_height_in_unbounded_vertical_layout() {
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let bar = CupertinoTabBar::new(
        &binding,
        vec![
            CupertinoTabDestination::new("A", "First"),
            CupertinoTabDestination::new("B", "Second"),
        ],
        0,
        |_| {},
    )
    .into_widget()
    .unwrap();
    let mut tree = ElementTree::new(&ctx, CupertinoApp::new(bar).into_widget()).unwrap();
    let _ = ctx.run(Default::default(), |_| {
        let constraints = BoxConstraints::loose(vec2(400.0, f32::INFINITY)).unwrap();
        let size = tree.layout(constraints).unwrap().size;
        assert!(size.y.is_finite() && size.y > 0.0);
        assert_eq!(tree.dry_layout(constraints).unwrap(), size);
    });
}
