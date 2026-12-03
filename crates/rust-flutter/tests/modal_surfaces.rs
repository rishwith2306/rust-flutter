use rust_flutter::{
    cupertino::CupertinoModalPopup,
    egui::{self, pos2, vec2},
    element::{ElementTree, Widget},
    gestures::{GestureBinding, GestureButton},
    layout::{BoxConstraints, Insets},
    material::MaterialDialogHost,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[test]
fn modal_panels_block_backdrop_taps_but_keep_their_actions() {
    for cupertino in [false, true] {
        let ctx = egui::Context::default();
        let binding = GestureBinding::new();
        let panel_calls = Rc::new(Cell::new(0));
        let selected = Rc::new(Cell::new(false));
        let present = Rc::new(RefCell::new(None::<Box<dyn Fn()>>));
        let panel = {
            let binding = binding.clone();
            let calls = panel_calls.clone();
            move || {
                let calls = calls.clone();
                Widget::padding(
                    Insets::all(40.0),
                    GestureButton::new(&binding, "Action", move || calls.set(calls.get() + 1))
                        .size(vec2(120.0, 40.0))
                        .into_widget(),
                )
            }
        };
        let root = if cupertino {
            let saved = present.clone();
            let active = selected.clone();
            CupertinoModalPopup::new(&binding, move |controller, id| {
                *saved.borrow_mut() = Some(Box::new(move || controller.present(1).unwrap()));
                active.set(id.is_some());
                (Widget::empty(), id.map(|_| (panel(), None)))
            })
            .into_widget()
        } else {
            let saved = present.clone();
            let active = selected.clone();
            MaterialDialogHost::new(&binding, move |controller, id| {
                *saved.borrow_mut() = Some(Box::new(move || controller.present(1).unwrap()));
                active.set(id.is_some());
                (Widget::empty(), id.map(|_| panel()))
            })
            .into_widget()
        };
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
        present.borrow().as_ref().unwrap()();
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
        tap(&mut tree, pos2(110.0, 200.0));
        assert!(
            selected.get(),
            "blank panel padding must not dismiss (cupertino={cupertino})"
        );
        tap(&mut tree, pos2(200.0, 250.0));
        assert_eq!(panel_calls.get(), 1);
        assert!(selected.get());
        tap(&mut tree, pos2(20.0, 20.0));
        assert!(
            !selected.get(),
            "backdrop dismisses (cupertino={cupertino})"
        );
    }
}
