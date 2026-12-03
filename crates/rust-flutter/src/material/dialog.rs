use super::ThemeData;
use crate::{
    decoration::{BoxDecoration, DecoratedBox},
    egui::{self, Color32, Stroke, Vec2},
    element::{
        Directionality, FlexItem, FlexStyle, RenderContext, RenderObjectWidget, StackItem,
        StackStyle, State, StateContext, StateHandle, StatefulWidget, Widget, Wrap, WrapAlignment,
        WrapCrossAlignment,
    },
    gestures::{GestureBinding, GestureDetector, GestureTargetConfig, TapCallbacks, TapConfig},
    layout::{
        Alignment, Axis, BoxConstraints, Clip, CrossAxisAlignment, HitTestBehavior, Insets,
        MainAxisSize, Positioned, StackFit, TextDirection,
    },
    navigation::{BackDispatcher, BackSubscription},
    text::{DefaultTextStyle, TextStyle},
};
use std::{any::Any, cell::Cell, cell::RefCell, rc::Rc};

/// Material alert dialog surface. Put it inside [`MaterialDialogHost`] to show
/// it modally with a dismissible scrim.
pub struct AlertDialog {
    title: Widget,
    content: Option<Widget>,
    actions: Vec<Widget>,
    width: f32,
    theme: ThemeData,
}

impl AlertDialog {
    pub fn new(title: Widget) -> Self {
        Self {
            title,
            content: None,
            actions: Vec::new(),
            width: 560.0,
            theme: ThemeData::default(),
        }
    }

    pub fn content(mut self, content: Widget) -> Self {
        self.content = Some(content);
        self
    }
    pub fn actions(mut self, actions: Vec<Widget>) -> Self {
        self.actions = actions;
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    pub fn theme(mut self, theme: ThemeData) -> Self {
        self.theme = theme;
        self
    }

    pub fn into_widget(self) -> Result<Widget, &'static str> {
        if !self.width.is_finite() || self.width <= 0.0 {
            return Err("Material alert dialog width must be positive and finite");
        }
        let colors = self.theme.color_scheme;
        let mut title_style = self.theme.text_theme.headline_small.clone();
        title_style.color = Some(colors.on_surface);
        let mut children = vec![FlexItem::fixed(Widget::padding(
            Insets {
                left: 24.0,
                top: 24.0,
                right: 24.0,
                bottom: 16.0,
            },
            DefaultTextStyle {
                style: title_style,
                ..Default::default()
            }
            .provide(self.title),
        ))];
        if let Some(content) = self.content {
            children.push(FlexItem::fixed(Widget::padding(
                Insets {
                    left: 24.0,
                    top: 0.0,
                    right: 24.0,
                    bottom: 24.0,
                },
                DefaultTextStyle {
                    style: TextStyle {
                        font_size: Some(14.0),
                        color: Some(colors.on_surface_variant),
                        ..Default::default()
                    },
                    ..Default::default()
                }
                .provide(content),
            )));
        }
        if !self.actions.is_empty() {
            let actions = Wrap {
                alignment: WrapAlignment::End,
                cross_axis_alignment: WrapCrossAlignment::Center,
                spacing: 8.0,
                run_spacing: 8.0,
                ..Wrap::default()
            };
            children.push(FlexItem::fixed(Widget::padding(
                Insets {
                    left: 16.0,
                    top: 0.0,
                    right: 16.0,
                    bottom: 16.0,
                },
                Widget::render_object(DirectionalDialogActions(actions), self.actions),
            )));
        }
        let mut column = FlexStyle::new(Axis::Vertical);
        column.main_size = MainAxisSize::Min;
        column.cross_alignment = CrossAxisAlignment::Stretch;
        let surface = DecoratedBox::new(BoxDecoration {
            color: colors.surface_container_high,
            border: Stroke::new(0.5_f32, colors.outline_variant),
            corner_radius: egui::CornerRadius::same(28),
        })
        .into_widget(Widget::flex(column, children));
        let constraints = BoxConstraints::loose(Vec2::new(self.width, 1200.0))
            .expect("validated finite Material alert dialog width");
        Ok(Widget::constrained(constraints, surface))
    }
}

// Keep action elements mounted while their wrap layout follows inherited direction.
struct DirectionalDialogActions(Wrap);
impl RenderObjectWidget for DirectionalDialogActions {
    type Object = Wrap;

    fn create_render_object(&self, context: &RenderContext) -> Wrap {
        let mut layout = self.0;
        layout.text_direction = context
            .read::<TextDirection>()
            .ok()
            .flatten()
            .map_or(TextDirection::default(), |direction| *direction);
        layout
    }

    fn update_render_object(&self, object: &mut Wrap, context: &RenderContext) {
        *object = self.0;
        object.text_direction =
            Directionality::of(context).expect("dialog actions resolve direction during update");
    }
}

type DialogBuilder = dyn Fn(MaterialDialogController, Option<u8>) -> (Widget, Option<Widget>);

/// Retained modal dialog host. The builder returns the page and an optional
/// dialog panel for the currently selected identifier.
pub struct MaterialDialogHost {
    binding: GestureBinding,
    builder: Rc<DialogBuilder>,
    selected: Rc<Cell<Option<u8>>>,
    result: Rc<RefCell<Option<Box<dyn Any>>>>,
    barrier_dismissible: bool,
    barrier_color: Color32,
    back_dispatcher: Option<BackDispatcher>,
}

impl MaterialDialogHost {
    pub fn new(
        binding: &GestureBinding,
        builder: impl Fn(MaterialDialogController, Option<u8>) -> (Widget, Option<Widget>) + 'static,
    ) -> Self {
        Self {
            binding: binding.clone(),
            builder: Rc::new(builder),
            selected: Rc::new(Cell::new(None)),
            result: Rc::new(RefCell::new(None)),
            barrier_dismissible: true,
            barrier_color: Color32::from_rgba_unmultiplied(0, 0, 0, 112),
            back_dispatcher: None,
        }
    }

    pub fn barrier_color(mut self, color: Color32) -> Self {
        self.barrier_color = color;
        self
    }

    pub fn barrier_dismissible(mut self, dismissible: bool) -> Self {
        self.barrier_dismissible = dismissible;
        self
    }

    /// Dismiss the dialog on Back before route handlers on the same dispatcher.
    pub fn back_dispatcher(mut self, dispatcher: &BackDispatcher) -> Self {
        self.back_dispatcher = Some(dispatcher.clone());
        self
    }
    pub fn into_widget(self) -> Widget {
        Widget::stateful(self)
    }
}

pub struct MaterialDialogState {
    selected: Option<u8>,
    back_dispatcher: Option<BackDispatcher>,
    back_subscription: Option<BackSubscription>,
}

#[derive(Clone)]
pub struct MaterialDialogController {
    state: StateHandle<MaterialDialogState>,
    selected: Rc<Cell<Option<u8>>>,
    result: Rc<RefCell<Option<Box<dyn Any>>>>,
}

impl MaterialDialogController {
    pub fn is_presented(&self) -> bool {
        self.selected.get().is_some()
    }
    pub fn present(&self, id: u8) -> Result<(), crate::element::Unmounted> {
        let previous = self.result.borrow_mut().take();
        if let Err(error) = self.state.update(move |state| state.selected = Some(id)) {
            *self.result.borrow_mut() = previous;
            return Err(error);
        }
        self.selected.set(Some(id));
        Ok(())
    }
    pub fn dismiss(&self) -> Result<(), crate::element::Unmounted> {
        self.state.update(|state| state.selected = None)?;
        self.selected.set(None);
        Ok(())
    }

    pub fn dismiss_with_result<T: 'static>(
        &self,
        result: T,
    ) -> Result<(), crate::element::Unmounted> {
        let previous = self.result.borrow_mut().replace(Box::new(result));
        if let Err(error) = self.state.update(|state| state.selected = None) {
            *self.result.borrow_mut() = previous;
            return Err(error);
        }
        self.selected.set(None);
        Ok(())
    }

    pub fn take_result<T: 'static>(&self) -> Result<Option<T>, &'static str> {
        let Some(result) = self.result.borrow_mut().take() else {
            return Ok(None);
        };
        match result.downcast::<T>() {
            Ok(result) => Ok(Some(*result)),
            Err(result) => {
                *self.result.borrow_mut() = Some(result);
                Err("Material dialog result type does not match the requested type")
            }
        }
    }
}

impl StatefulWidget for MaterialDialogHost {
    type State = MaterialDialogState;
    fn create_state(&self) -> Self::State {
        MaterialDialogState {
            selected: None,
            back_dispatcher: None,
            back_subscription: None,
        }
    }
}

impl State<MaterialDialogHost> for MaterialDialogState {
    fn build(&mut self, widget: &MaterialDialogHost, context: &StateContext<Self>) -> Widget {
        let controller = MaterialDialogController {
            state: context.handle(),
            selected: widget.selected.clone(),
            result: widget.result.clone(),
        };
        let same_dispatcher = match (&self.back_dispatcher, &widget.back_dispatcher) {
            (Some(current), Some(next)) => current.same_source(next),
            (None, None) => true,
            _ => false,
        };
        if !same_dispatcher {
            self.back_subscription = None;
            self.back_dispatcher = widget.back_dispatcher.clone();
        }
        if self.back_subscription.is_none()
            && let Some(dispatcher) = &widget.back_dispatcher
        {
            let back_controller = controller.clone();
            self.back_subscription = Some(
                dispatcher.register_with_priority(BackDispatcher::MODAL_PRIORITY, move || {
                    back_controller.is_presented() && back_controller.dismiss().is_ok()
                }),
            );
        }
        widget.selected.set(self.selected);
        let (page, dialog) = (widget.builder)(controller.clone(), self.selected);
        let mut layers = vec![StackItem::new(page)];
        if let Some(dialog) = dialog {
            let dismiss = controller;
            let scrim = DecoratedBox::new(BoxDecoration::solid(widget.barrier_color))
                .into_widget(Widget::empty());
            let barrier = if widget.barrier_dismissible {
                GestureDetector::new(
                    &widget.binding,
                    GestureTargetConfig {
                        tap: Some((
                            TapConfig::default(),
                            TapCallbacks {
                                on_tap: Some(Rc::new(move |_| {
                                    let _ = dismiss.dismiss();
                                })),
                                ..Default::default()
                            },
                        )),
                        ..Default::default()
                    },
                )
                .expect("live Material dialog gesture binding")
                .behavior(HitTestBehavior::Opaque)
                .into_widget(scrim)
            } else {
                scrim
            };
            layers.push(StackItem::positioned(barrier, Positioned::fill()));
            let dialog = GestureDetector::new(&widget.binding, GestureTargetConfig::default())
                .expect("live Material dialog gesture binding")
                .behavior(HitTestBehavior::Opaque)
                .into_widget(dialog);
            layers.push(StackItem::new(Widget::align(
                Alignment::CENTER,
                Widget::safe_area(dialog),
            )));
        }
        Widget::stack(
            StackStyle {
                alignment: Alignment::TOP_LEFT,
                fit: StackFit::Expand,
                clip: Clip::HardEdge,
            },
            layers,
        )
    }
}
