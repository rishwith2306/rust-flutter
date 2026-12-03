use rust_flutter::{
    egui::{self, Color32, vec2},
    element::ElementTree,
    layout::BoxConstraints,
    material::{Divider, MaterialApp, ThemeData, VerticalDivider},
};

fn line_color(shape: &egui::Shape) -> Option<Color32> {
    match shape {
        egui::Shape::LineSegment { stroke, .. } => Some(stroke.color),
        egui::Shape::Vec(shapes) => shapes.iter().find_map(line_color),
        _ => None,
    }
}

#[test]
fn dividers_follow_theme_updates_and_explicit_color() {
    for vertical in [false, true] {
        let ctx = egui::Context::default();
        let root = |color: Color32, override_color: Option<Color32>| {
            let mut theme = ThemeData::default();
            theme.color_scheme.outline_variant = color;
            let divider = if vertical {
                let divider = VerticalDivider::new();
                match override_color {
                    Some(color) => divider.color(color).theme(ThemeData::default()),
                    None => divider,
                }
                .into_widget()
                .unwrap()
            } else {
                let divider = Divider::new();
                match override_color {
                    Some(color) => divider.color(color).theme(ThemeData::default()),
                    None => divider,
                }
                .into_widget()
                .unwrap()
            };
            MaterialApp::new(divider).theme(theme).into_widget()
        };
        let mut tree = ElementTree::new(&ctx, root(Color32::RED, None)).unwrap();
        let render = |tree: &mut ElementTree| {
            let output = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show(ui, BoxConstraints::tight(vec2(120.0, 40.0)).unwrap())
                        .unwrap();
                });
            });
            output
                .shapes
                .iter()
                .find_map(|s| line_color(&s.shape))
                .unwrap()
        };
        assert_eq!(render(&mut tree), Color32::RED);
        tree.update(root(Color32::BLUE, None)).unwrap();
        assert_eq!(render(&mut tree), Color32::BLUE);
        tree.update(root(Color32::BLUE, Some(Color32::GREEN)))
            .unwrap();
        assert_eq!(render(&mut tree), Color32::GREEN);
    }
}

#[test]
fn horizontal_divider_resolves_start_and_end_insets_from_direction() {
    use rust_flutter::{element::Directionality, layout::TextDirection};
    fn line(shape: &egui::Shape) -> Option<[egui::Pos2; 2]> {
        match shape {
            egui::Shape::LineSegment { points, .. } => Some(*points),
            egui::Shape::Vec(shapes) => shapes.iter().find_map(line),
            _ => None,
        }
    }
    let ctx = egui::Context::default();
    let root = |direction| {
        Directionality::provide(
            direction,
            Divider::new()
                .indent(10.0)
                .end_indent(30.0)
                .into_widget()
                .unwrap(),
        )
    };
    let mut tree = ElementTree::new(&ctx, root(TextDirection::Ltr)).unwrap();
    let render = |tree: &mut ElementTree| {
        let output = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show(ui, BoxConstraints::tight(vec2(120.0, 40.0)).unwrap())
                    .unwrap();
            });
        });
        output
            .shapes
            .iter()
            .find_map(|shape| line(&shape.shape))
            .unwrap()
    };
    let ltr = render(&mut tree);
    tree.update(root(TextDirection::Rtl)).unwrap();
    let rtl = render(&mut tree);
    assert!((rtl[0].x - ltr[0].x - 20.0).abs() < 0.01);
    assert!((rtl[1].x - ltr[1].x - 20.0).abs() < 0.01);
}

#[test]
fn divider_theme_color_updates_and_explicit_color_wins() {
    use rust_flutter::material::DividerThemeData;
    for vertical in [false, true] {
        let ctx = egui::Context::default();
        let root = |theme_color, explicit| {
            let theme = ThemeData::default().with_extension(DividerThemeData {
                color: Some(theme_color),
                ..Default::default()
            });
            let child = if vertical {
                let divider = VerticalDivider::new();
                if explicit {
                    divider.color(Color32::GREEN)
                } else {
                    divider
                }
                .into_widget()
                .unwrap()
            } else {
                let divider = Divider::new();
                if explicit {
                    divider.color(Color32::GREEN)
                } else {
                    divider
                }
                .into_widget()
                .unwrap()
            };
            MaterialApp::new(child).theme(theme).into_widget()
        };
        let mut tree = ElementTree::new(&ctx, root(Color32::RED, false)).unwrap();
        let render = |tree: &mut ElementTree| {
            let output = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show(ui, BoxConstraints::tight(vec2(120.0, 40.0)).unwrap())
                        .unwrap();
                });
            });
            output
                .shapes
                .iter()
                .find_map(|shape| line_color(&shape.shape))
                .unwrap()
        };
        assert_eq!(render(&mut tree), Color32::RED);
        tree.update(root(Color32::BLUE, false)).unwrap();
        assert_eq!(render(&mut tree), Color32::BLUE);
        tree.update(root(Color32::BLUE, true)).unwrap();
        assert_eq!(render(&mut tree), Color32::GREEN);
    }
}

#[test]
fn subtree_divider_theme_overrides_app_and_updates() {
    use rust_flutter::material::{DividerTheme, DividerThemeData};
    let ctx = egui::Context::default();
    let root = |local: Color32, explicit: bool| {
        let app = ThemeData::default().with_extension(DividerThemeData {
            color: Some(Color32::RED),
            ..Default::default()
        });
        let divider = Divider::new();
        let divider = if explicit {
            divider.color(Color32::GREEN)
        } else {
            divider
        }
        .into_widget()
        .unwrap();
        MaterialApp::new(
            DividerTheme::new(
                DividerThemeData {
                    color: Some(local),
                    ..Default::default()
                },
                divider,
            )
            .into_widget(),
        )
        .theme(app)
        .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(Color32::BLUE, false)).unwrap();
    let render = |tree: &mut ElementTree| {
        let output = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show(ui, BoxConstraints::tight(vec2(120.0, 40.0)).unwrap())
                    .unwrap();
            });
        });
        output
            .shapes
            .iter()
            .find_map(|shape| line_color(&shape.shape))
            .unwrap()
    };
    assert_eq!(render(&mut tree), Color32::BLUE);
    tree.update(root(Color32::YELLOW, false)).unwrap();
    assert_eq!(render(&mut tree), Color32::YELLOW);
    tree.update(root(Color32::YELLOW, true)).unwrap();
    assert_eq!(render(&mut tree), Color32::GREEN);
}

#[test]
fn divider_theme_space_relayouts_both_orientations_and_validates_fallbacks() {
    use rust_flutter::material::{DividerTheme, DividerThemeData};
    for vertical in [false, true] {
        let ctx = egui::Context::default();
        let root = |space, explicit| {
            let child = if vertical {
                let divider = VerticalDivider::new();
                if explicit {
                    divider.width(12.0)
                } else {
                    divider
                }
                .into_widget()
                .unwrap()
            } else {
                let divider = Divider::new();
                if explicit {
                    divider.height(12.0)
                } else {
                    divider
                }
                .into_widget()
                .unwrap()
            };
            DividerTheme::new(
                DividerThemeData {
                    space: Some(space),
                    ..Default::default()
                },
                child,
            )
            .into_widget()
        };
        let mut tree = ElementTree::new(&ctx, root(24.0, false)).unwrap();
        let c = BoxConstraints::loose(vec2(100.0, 100.0)).unwrap();
        let measure = |tree: &mut ElementTree| {
            let size = tree.layout(c).unwrap().size;
            if vertical { size.x } else { size.y }
        };
        assert_eq!(measure(&mut tree), 24.0);
        tree.update(root(36.0, false)).unwrap();
        assert_eq!(measure(&mut tree), 36.0);
        tree.update(root(f32::NAN, false)).unwrap();
        assert_eq!(measure(&mut tree), 16.0);
        tree.update(root(36.0, true)).unwrap();
        assert_eq!(measure(&mut tree), 12.0);
    }
}

#[test]
fn divider_theme_metrics_apply_and_explicit_values_override() {
    use rust_flutter::material::{DividerTheme, DividerThemeData};
    fn line(shape: &egui::Shape) -> Option<([egui::Pos2; 2], f32)> {
        match shape {
            egui::Shape::LineSegment { points, stroke } => Some((*points, stroke.width)),
            egui::Shape::Vec(shapes) => shapes.iter().find_map(line),
            _ => None,
        }
    }
    let ctx = egui::Context::default();
    let root = |explicit| {
        let divider = Divider::new();
        let divider = if explicit {
            divider.indent(3.0).end_indent(7.0).thickness(2.0)
        } else {
            divider
        }
        .into_widget()
        .unwrap();
        DividerTheme::new(
            DividerThemeData {
                thickness: Some(4.0),
                indent: Some(10.0),
                end_indent: Some(20.0),
                ..Default::default()
            },
            divider,
        )
        .into_widget()
    };
    let mut tree = ElementTree::new(&ctx, root(false)).unwrap();
    let render = |tree: &mut ElementTree| {
        let output = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                tree.show(ui, BoxConstraints::tight(vec2(120.0, 40.0)).unwrap())
                    .unwrap();
            });
        });
        output
            .shapes
            .iter()
            .find_map(|shape| line(&shape.shape))
            .unwrap()
    };
    let (themed, thickness) = render(&mut tree);
    assert_eq!(thickness, 4.0);
    assert!((themed[1].x - themed[0].x - 90.0).abs() < 0.01);
    tree.update(root(true)).unwrap();
    let (explicit, thickness) = render(&mut tree);
    assert_eq!(thickness, 2.0);
    assert!((explicit[1].x - explicit[0].x - 110.0).abs() < 0.01);
}

#[test]
fn divider_theme_interpolates_large_metrics_without_intermediate_overflow() {
    use rust_flutter::material::{DividerThemeData, ThemeExtension};
    let a = DividerThemeData {
        space: Some(-f32::MAX),
        thickness: Some(2.0),
        ..Default::default()
    };
    let b = DividerThemeData {
        space: Some(f32::MAX),
        thickness: Some(6.0),
        ..Default::default()
    };
    let middle = a.lerp(&b, 0.5);
    assert!(middle.space.unwrap().is_finite());
    assert_eq!(middle.space.unwrap(), 0.0);
    assert_eq!(middle.thickness, Some(4.0));
}

#[test]
fn partial_divider_theme_falls_back_per_property() {
    use rust_flutter::material::{DividerTheme, DividerThemeData};
    let ctx = egui::Context::default();
    let app = ThemeData::default().with_extension(DividerThemeData {
        color: Some(Color32::RED),
        space: Some(28.0),
        thickness: Some(3.0),
        ..Default::default()
    });
    let child = DividerTheme::new(
        DividerThemeData {
            color: Some(Color32::BLUE),
            space: Some(f32::NAN),
            ..Default::default()
        },
        Divider::new().into_widget().unwrap(),
    )
    .into_widget();
    let mut tree =
        ElementTree::new(&ctx, MaterialApp::new(child).theme(app).into_widget()).unwrap();
    let c = BoxConstraints::loose(vec2(120.0, 100.0)).unwrap();
    let _ = ctx.run(Default::default(), |_| {
        assert_eq!(tree.layout(c).unwrap().size.y, 28.0);
    });
    let output = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            tree.show(ui, BoxConstraints::tight(vec2(120.0, 40.0)).unwrap())
                .unwrap();
        });
    });
    fn line(shape: &egui::Shape) -> Option<egui::Stroke> {
        match shape {
            egui::Shape::LineSegment { stroke, .. } => Some(*stroke),
            egui::Shape::Vec(shapes) => shapes.iter().find_map(line),
            _ => None,
        }
    }
    let stroke = output
        .shapes
        .iter()
        .find_map(|shape| line(&shape.shape))
        .unwrap();
    assert_eq!(stroke.color, Color32::BLUE);
    assert_eq!(stroke.width, 3.0);
}

#[test]
fn divider_radius_uses_theme_and_explicit_override_in_both_orientations() {
    use rust_flutter::material::{DividerTheme, DividerThemeData};
    fn radius(shape: &egui::Shape) -> Option<u8> {
        match shape {
            egui::Shape::Rect(rect) if rect.fill == Color32::RED => Some(rect.corner_radius.nw),
            egui::Shape::Vec(shapes) => shapes.iter().find_map(radius),
            _ => None,
        }
    }
    for vertical in [false, true] {
        let ctx = egui::Context::default();
        let root = |explicit| {
            let child = if vertical {
                let divider = VerticalDivider::new().color(Color32::RED).thickness(8.0);
                if explicit { divider.radius(2) } else { divider }
                    .into_widget()
                    .unwrap()
            } else {
                let divider = Divider::new().color(Color32::RED).thickness(8.0);
                if explicit { divider.radius(2) } else { divider }
                    .into_widget()
                    .unwrap()
            };
            DividerTheme::new(
                DividerThemeData {
                    radius: Some(4),
                    ..Default::default()
                },
                child,
            )
            .into_widget()
        };
        let mut tree = ElementTree::new(&ctx, root(false)).unwrap();
        let render = |tree: &mut ElementTree| {
            let output = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show(ui, BoxConstraints::tight(vec2(120.0, 40.0)).unwrap())
                        .unwrap();
                });
            });
            output
                .shapes
                .iter()
                .find_map(|shape| radius(&shape.shape))
                .unwrap()
        };
        assert_eq!(render(&mut tree), 4);
        tree.update(root(true)).unwrap();
        assert_eq!(render(&mut tree), 2);
    }
}

#[test]
fn zero_thickness_draws_a_physical_pixel_at_each_scale() {
    for vertical in [false, true] {
        for scale in [1.0, 2.0] {
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(scale);
            let child = if vertical {
                VerticalDivider::new().thickness(0.0).into_widget().unwrap()
            } else {
                Divider::new().thickness(0.0).into_widget().unwrap()
            };
            let mut tree = ElementTree::new(&ctx, child).unwrap();
            let output = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show(ui, BoxConstraints::tight(vec2(120.0, 40.0)).unwrap())
                        .unwrap();
                });
            });
            fn thickness(shape: &egui::Shape) -> Option<f32> {
                match shape {
                    egui::Shape::LineSegment { stroke, .. } => Some(stroke.width),
                    egui::Shape::Vec(shapes) => shapes.iter().find_map(thickness),
                    _ => None,
                }
            }
            let width = output
                .shapes
                .iter()
                .find_map(|shape| thickness(&shape.shape))
                .unwrap();
            assert_eq!(width, 1.0 / scale);
        }
    }
}

#[test]
fn divider_defaults_follow_material_version_and_theme_updates() {
    for vertical in [false, true] {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(2.0);
        let root = |material3| {
            let theme = ThemeData {
                use_material3: material3,
                ..Default::default()
            };
            let child = if vertical {
                VerticalDivider::new().into_widget().unwrap()
            } else {
                Divider::new().into_widget().unwrap()
            };
            MaterialApp::new(child).theme(theme).into_widget()
        };
        let mut tree = ElementTree::new(&ctx, root(false)).unwrap();
        let render = |tree: &mut ElementTree| {
            let output = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show(ui, BoxConstraints::tight(vec2(120.0, 40.0)).unwrap())
                        .unwrap();
                });
            });
            fn width(shape: &egui::Shape) -> Option<f32> {
                match shape {
                    egui::Shape::LineSegment { stroke, .. } => Some(stroke.width),
                    egui::Shape::Vec(shapes) => shapes.iter().find_map(width),
                    _ => None,
                }
            }
            output
                .shapes
                .iter()
                .find_map(|shape| width(&shape.shape))
                .unwrap()
        };
        assert_eq!(render(&mut tree), 0.5);
        tree.update(root(true)).unwrap();
        assert_eq!(render(&mut tree), 1.0);
    }
}

#[test]
fn explicit_hairline_overrides_theme_thickness_in_both_material_versions() {
    use rust_flutter::material::DividerThemeData;
    for material3 in [false, true] {
        for vertical in [false, true] {
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(2.0);
            let theme = ThemeData {
                use_material3: material3,
                ..Default::default()
            }
            .with_extension(DividerThemeData {
                thickness: Some(5.0),
                ..Default::default()
            });
            let child = if vertical {
                VerticalDivider::new().thickness(0.0).into_widget().unwrap()
            } else {
                Divider::new().thickness(0.0).into_widget().unwrap()
            };
            let mut tree =
                ElementTree::new(&ctx, MaterialApp::new(child).theme(theme).into_widget()).unwrap();
            let output = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    tree.show(ui, BoxConstraints::tight(vec2(120.0, 40.0)).unwrap())
                        .unwrap();
                });
            });
            fn width(shape: &egui::Shape) -> Option<f32> {
                match shape {
                    egui::Shape::LineSegment { stroke, .. } => Some(stroke.width),
                    egui::Shape::Vec(shapes) => shapes.iter().find_map(width),
                    _ => None,
                }
            }
            assert_eq!(
                output.shapes.iter().find_map(|shape| width(&shape.shape)),
                Some(0.5)
            );
        }
    }
}
