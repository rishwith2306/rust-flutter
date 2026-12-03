use rust_flutter::{
    egui::{self, pos2, vec2},
    element::{ElementTree, Widget},
    gestures::GestureBinding,
    layout::BoxConstraints,
    material::{ModalBottomSheetController, ModalBottomSheetHost, ThemeData},
};
use std::{cell::RefCell, rc::Rc};

#[test]
fn modal_sheet_wraps_short_content_and_respects_height_limit() {
    for (content_height, expected_height) in [(80.0, 80.0), (600.0, 200.0)] {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let controller = Rc::new(RefCell::new(None::<ModalBottomSheetController>));
        let store = controller.clone();
        let theme = ThemeData::default();
        let surface = theme.color_scheme.surface_container_low;
        let root = ModalBottomSheetHost::new(&binding, move |handle, presented| {
            *store.borrow_mut() = Some(handle);
            (
                Widget::empty(),
                presented.then(|| Widget::leaf(vec2(50.0, content_height), |_| {})),
            )
        })
        .show_drag_handle(false)
        .max_height(200.0)
        .unwrap()
        .theme(theme)
        .into_widget();
        let mut tree = ElementTree::new(&ctx, root).unwrap();
        let frame = |tree: &mut ElementTree| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        pos2(0.0, 0.0),
                        vec2(400.0, 500.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    let mut frame = binding.begin_egui_frame(ctx).unwrap();
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            tree.show_in_gesture_frame(
                                ui,
                                BoxConstraints::tight(vec2(400.0, 500.0)).unwrap(),
                                &mut frame,
                            )
                            .unwrap();
                        });
                    assert!(frame.finish().unwrap().failures.is_empty());
                },
            )
        };
        let _ = frame(&mut tree);
        controller.borrow().as_ref().unwrap().present().unwrap();
        let output = frame(&mut tree);
        let rect = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect) if rect.fill == surface => Some(rect.rect),
                _ => None,
            })
            .expect("modal sheet surface is painted");
        assert_eq!(rect.height(), expected_height);
        assert_eq!(rect.bottom(), 500.0);
    }
}

#[test]
fn modal_sheet_only_dismisses_for_taps_outside_its_surface() {
    use rust_flutter::layout::Insets;
    for dismissible in [false, true] {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let controller = Rc::new(RefCell::new(None::<ModalBottomSheetController>));
        let store = controller.clone();
        let root = ModalBottomSheetHost::new(&binding, move |handle, presented| {
            *store.borrow_mut() = Some(handle);
            (
                Widget::empty(),
                presented.then(|| {
                    Widget::padding(Insets::all(40.0), Widget::leaf(vec2(50.0, 20.0), |_| {}))
                }),
            )
        })
        .show_drag_handle(false)
        .barrier_dismissible(dismissible)
        .into_widget();
        let mut tree = ElementTree::new(&ctx, root).unwrap();
        let frame = |tree: &mut ElementTree, events| {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        pos2(0.0, 0.0),
                        vec2(400.0, 500.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    let mut frame = binding.begin_egui_frame(ctx).unwrap();
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            tree.show_in_gesture_frame(
                                ui,
                                BoxConstraints::tight(vec2(400.0, 500.0)).unwrap(),
                                &mut frame,
                            )
                            .unwrap();
                        });
                    assert!(frame.finish().unwrap().failures.is_empty());
                },
            );
        };
        frame(&mut tree, vec![]);
        controller.borrow().as_ref().unwrap().present().unwrap();
        frame(&mut tree, vec![]);
        let tap = |tree: &mut ElementTree, pos| {
            for pressed in [true, false] {
                frame(
                    tree,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
            frame(tree, vec![]);
        };
        tap(&mut tree, pos2(10.0, 410.0));
        assert!(
            controller.borrow().as_ref().unwrap().is_presented(),
            "tap inside sheet surface dismissed it"
        );
        tap(&mut tree, pos2(10.0, 200.0));
        assert_eq!(
            controller.borrow().as_ref().unwrap().is_presented(),
            !dismissible
        );
    }
}

#[test]
fn modal_sheet_blocks_background_but_keeps_child_actions_working() {
    use rust_flutter::{gestures::GestureButton, layout::Insets};
    use std::cell::Cell;
    let ctx = egui::Context::default();
    let binding = GestureBinding::new();
    let controller = Rc::new(RefCell::new(None::<ModalBottomSheetController>));
    let store = controller.clone();
    let page_calls = Rc::new(Cell::new(0));
    let sheet_calls = Rc::new(Cell::new(0));
    let page_count = page_calls.clone();
    let sheet_count = sheet_calls.clone();
    let sheet_binding = binding.clone();
    let root = ModalBottomSheetHost::new(&binding, move |handle, presented| {
        *store.borrow_mut() = Some(handle);
        let page_count = page_count.clone();
        let page = GestureButton::new(&sheet_binding, "Page", move || {
            page_count.set(page_count.get() + 1)
        })
        .size(vec2(400.0, 500.0))
        .into_widget();
        let sheet = presented.then(|| {
            let sheet_count = sheet_count.clone();
            Widget::padding(
                Insets::all(40.0),
                GestureButton::new(&sheet_binding, "Sheet", move || {
                    sheet_count.set(sheet_count.get() + 1)
                })
                .size(vec2(120.0, 40.0))
                .into_widget(),
            )
        });
        (page, sheet)
    })
    .show_drag_handle(false)
    .barrier_dismissible(false)
    .into_widget();
    let mut tree = ElementTree::new(&ctx, root).unwrap();
    let frame = |tree: &mut ElementTree, events| {
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    pos2(0.0, 0.0),
                    vec2(400.0, 500.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                let mut frame = binding.begin_egui_frame(ctx).unwrap();
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        tree.show_in_gesture_frame(
                            ui,
                            BoxConstraints::tight(vec2(400.0, 500.0)).unwrap(),
                            &mut frame,
                        )
                        .unwrap();
                    });
                assert!(frame.finish().unwrap().failures.is_empty());
            },
        );
    };
    frame(&mut tree, vec![]);
    controller.borrow().as_ref().unwrap().present().unwrap();
    frame(&mut tree, vec![]);
    for pos in [pos2(10.0, 200.0), pos2(100.0, 440.0)] {
        for pressed in [true, false] {
            frame(
                &mut tree,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
    }
    assert_eq!(page_calls.get(), 0);
    assert_eq!(sheet_calls.get(), 1);
    assert!(controller.borrow().as_ref().unwrap().is_presented());
}
