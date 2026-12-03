//! Controlled continuous and discrete Material slider.
use super::ThemeData;
use crate::{
    egui::{self, Color32, Pos2, Rect, Stroke, Vec2},
    element::{
        BuildContext, Directionality, InheritedNotifier, RenderBox, RenderContext,
        RenderObjectWidget, StatelessWidget, Widget,
    },
    focus::{FocusNode, FocusScopeNode, FocusTarget},
    gestures::{
        DragAxis, DragEndDetails, GestureBinding, GestureDetector, GestureTargetConfig,
        PanCallbacks, PanConfig, PointerEvent, TapCallbacks, TapConfig, TapDetails,
    },
    layout::{
        BoxChildren, BoxConstraints, BoxGeometry, BoxQueries, IntrinsicDimension, LayoutError,
        TextDirection,
    },
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy)]
pub(crate) struct SliderColors {
    pub active: Color32,
    pub inactive: Color32,
    pub thumb: Color32,
    pub outline: Color32,
}

// Range math is performed in f64: two finite f32 endpoints can have a span
// larger than f32::MAX, or an interval smaller than the least f32 subnormal.
#[derive(Clone, Copy)]
struct SliderRange {
    min: f64,
    max: f64,
    divisions: Option<u32>,
}

impl SliderRange {
    fn new(min: f32, max: f32, divisions: Option<u32>) -> Self {
        Self {
            min: f64::from(min),
            max: f64::from(max),
            divisions,
        }
    }
    fn span(self) -> f64 {
        self.max - self.min
    }
    fn step(self) -> f64 {
        self.span() / f64::from(self.divisions.unwrap_or(100))
    }
    fn fraction(self, value: f32) -> f64 {
        (f64::from(value) - self.min) / self.span()
    }
    fn at_fraction(self, fraction: f64) -> f32 {
        let fraction = fraction.clamp(0.0, 1.0);
        let fraction = self.divisions.map_or(fraction, |count| {
            (fraction * f64::from(count)).round() / f64::from(count)
        });
        (self.min + self.span() * fraction).clamp(self.min, self.max) as f32
    }
    fn normalize(self, value: f64) -> f32 {
        self.at_fraction((value.clamp(self.min, self.max) - self.min) / self.span())
    }
}

/// A controlled range slider. The owner supplies the updated value after
/// `on_changed` runs.
#[derive(Clone)]
pub struct Slider {
    binding: GestureBinding,
    value: f32,
    min: f32,
    max: f32,
    divisions: Option<u32>,
    width: f32,
    enabled: bool,
    on_changed: Rc<dyn Fn(f32)>,
    on_change_start: Option<Rc<dyn Fn(f32)>>,
    on_change_end: Option<Rc<dyn Fn(f32)>>,
    semantics_label: Option<String>,
    colors: Option<SliderColors>,
}

impl Slider {
    pub fn new(binding: &GestureBinding, value: f32, on_changed: impl Fn(f32) + 'static) -> Self {
        Self {
            binding: binding.clone(),
            value,
            min: 0.0,
            max: 1.0,
            divisions: None,
            width: 200.0,
            enabled: true,
            on_changed: Rc::new(on_changed),
            on_change_start: None,
            on_change_end: None,
            semantics_label: None,
            colors: None,
        }
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Set the number of intervals. `None` keeps the slider continuous.
    pub fn divisions(mut self, divisions: Option<u32>) -> Self {
        self.divisions = divisions;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn on_change_start(mut self, callback: impl Fn(f32) + 'static) -> Self {
        self.on_change_start = Some(Rc::new(callback));
        self
    }

    pub fn on_change_end(mut self, callback: impl Fn(f32) + 'static) -> Self {
        self.on_change_end = Some(Rc::new(callback));
        self
    }

    /// Sets the screen reader name for the numeric slider.
    pub fn semantics_label(mut self, label: impl Into<String>) -> Self {
        self.semantics_label = Some(label.into());
        self
    }

    pub(crate) fn with_colors(mut self, colors: SliderColors) -> Self {
        self.colors = Some(colors);
        self
    }

    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if !self.min.is_finite()
            || !self.max.is_finite()
            || self.min >= self.max
            || !self.value.is_finite()
            || self.value < self.min
            || self.value > self.max
            || self.divisions == Some(0)
            || !self.width.is_finite()
            || self.width <= 0.0
        {
            return Err("invalid slider value, range, divisions, or width");
        }
        Ok(())
    }

    pub fn into_widget(self) -> Result<Widget, &'static str> {
        self.validate()?;
        Ok(Widget::stateless(SliderView(self)))
    }
}

struct SliderView(Slider);

impl StatelessWidget for SliderView {
    fn build(&self, context: &BuildContext) -> Widget {
        let slider = &self.0;
        let direction =
            Directionality::of(context).expect("slider resolves direction during build");
        let focus_node = context
            .depend_on::<InheritedNotifier<FocusNode>>()
            .expect("slider resolves focus during build")
            .and_then(|value| value.notifier.clone());
        let focus_scope = context
            .depend_on::<InheritedNotifier<FocusScopeNode>>()
            .expect("slider resolves focus scope during build")
            .and_then(|value| value.notifier.clone());
        let focus_id = Rc::new(Cell::new(None));
        let request_focus = {
            let focus_id = focus_id.clone();
            let focus_node = focus_node.clone();
            let ctx = context.egui().clone();
            Rc::new(move || {
                if focus_node.as_ref().is_none_or(FocusNode::can_request_focus)
                    && let Some(id) = focus_id.get()
                {
                    ctx.memory_mut(|memory| memory.request_focus(id));
                    ctx.request_repaint();
                }
            })
        };
        let colors = slider.colors.unwrap_or_else(|| {
            let scheme = ThemeData::of(context)
                .expect("Material sliders resolve theme during build")
                .color_scheme;
            if slider.enabled {
                SliderColors {
                    active: scheme.primary,
                    inactive: scheme.surface_container,
                    thumb: scheme.primary,
                    outline: scheme.primary,
                }
            } else {
                SliderColors {
                    active: scheme.on_surface.gamma_multiply(0.38),
                    inactive: scheme.on_surface.gamma_multiply(0.12),
                    thumb: scheme.on_surface.gamma_multiply(0.38),
                    outline: scheme.on_surface.gamma_multiply(0.12),
                }
            }
        });
        let position = Rc::new(Cell::new(Rect::NOTHING));
        let value_at = {
            let position = position.clone();
            let range = SliderRange::new(slider.min, slider.max, slider.divisions);
            Rc::new(move |event: PointerEvent| {
                let rect = position.get();
                if !rect.is_finite() || rect.width() <= 24.0 {
                    return None;
                }
                let t = ((event.position.x - (rect.left() + 12.0)) / (rect.width() - 24.0))
                    .clamp(0.0, 1.0);
                let t = if direction == TextDirection::Rtl {
                    1.0 - t
                } else {
                    t
                };
                Some(range.at_fraction(f64::from(t)))
            })
        };
        let mut config = GestureTargetConfig::default();
        if slider.enabled {
            let tap_position = value_at.clone();
            let changed = slider.on_changed.clone();
            let focus = request_focus.clone();
            config.tap = Some((
                TapConfig::default(),
                TapCallbacks {
                    on_tap: Some(Rc::new(move |details: TapDetails| {
                        if let Some(value) = tap_position(details.up) {
                            focus();
                            changed(value);
                        }
                    })),
                    ..Default::default()
                },
            ));
            let drag_position = value_at.clone();
            let changed = slider.on_changed.clone();
            let on_start = slider.on_change_start.clone();
            let start_value = value_at.clone();
            let on_end = slider.on_change_end.clone();
            let end_value = value_at;
            config.pan = Some((
                PanConfig {
                    axis: Some(DragAxis::Horizontal),
                    slop: 6.0,
                    ..Default::default()
                },
                PanCallbacks {
                    on_start: Some(Rc::new(move |event| {
                        if let Some(value) = start_value(event) {
                            request_focus();
                            if let Some(callback) = &on_start {
                                callback(value);
                            }
                        }
                    })),
                    on_update: Some(Rc::new(move |details| {
                        if let Some(value) = drag_position(details.event) {
                            changed(value);
                        }
                    })),
                    on_end: on_end.map(|callback| {
                        Rc::new(move |details: DragEndDetails| {
                            if let Some(value) = end_value(details.event) {
                                callback(value);
                            }
                        }) as Rc<dyn Fn(DragEndDetails)>
                    }),
                    ..Default::default()
                },
            ));
        }
        let track = SliderTrack {
            value: slider.value,
            min: slider.min,
            max: slider.max,
            width: slider.width,
            enabled: slider.enabled,
            active: colors.active,
            inactive: colors.inactive,
            thumb: colors.thumb,
            outline: colors.outline,
            position,
            divisions: slider.divisions,
            semantics_label: slider.semantics_label.clone(),
            on_changed: slider.on_changed.clone(),
            direction,
            focus_id,
            focus_node,
            focus_scope,
        };
        GestureDetector::new(&slider.binding, config)
            .expect("validated Material slider gesture configuration")
            .behavior(crate::layout::HitTestBehavior::Opaque)
            .into_widget(Widget::render_object(track, vec![]))
    }
}

struct SliderTrack {
    value: f32,
    min: f32,
    max: f32,
    width: f32,
    enabled: bool,
    active: Color32,
    inactive: Color32,
    thumb: Color32,
    outline: Color32,
    position: Rc<Cell<Rect>>,
    divisions: Option<u32>,
    semantics_label: Option<String>,
    on_changed: Rc<dyn Fn(f32)>,
    direction: TextDirection,
    focus_id: Rc<Cell<Option<egui::Id>>>,
    focus_node: Option<FocusNode>,
    focus_scope: Option<FocusScopeNode>,
}

struct SliderTrackRender {
    config: SliderTrack,
    handle: crate::element::RenderHandle,
    id: egui::Id,
    scope_target: Option<FocusTarget>,
}

impl RenderObjectWidget for SliderTrack {
    type Object = SliderTrackRender;

    fn create_render_object(&self, context: &RenderContext) -> Self::Object {
        let id = egui::Id::new(("rust_flutter_slider", context.element_id().value()));
        self.focus_id.set(Some(id));
        SliderTrackRender {
            config: SliderTrack {
                value: self.value,
                min: self.min,
                max: self.max,
                width: self.width,
                enabled: self.enabled,
                active: self.active,
                inactive: self.inactive,
                thumb: self.thumb,
                outline: self.outline,
                position: self.position.clone(),
                divisions: self.divisions,
                semantics_label: self.semantics_label.clone(),
                on_changed: self.on_changed.clone(),
                direction: self.direction,
                focus_id: self.focus_id.clone(),
                focus_node: self.focus_node.clone(),
                focus_scope: self.focus_scope.clone(),
            },
            handle: context.handle(),
            id,
            scope_target: None,
        }
    }

    fn update_render_object(&self, object: &mut Self::Object, context: &RenderContext) {
        if (object.config.focus_node != self.focus_node || !self.enabled)
            && let Some(node) = &object.config.focus_node
        {
            node.detach(object.id);
        }
        if object.config.focus_scope != self.focus_scope {
            object.scope_target = None;
        }
        self.focus_id.set(Some(object.id));
        object.config.value = self.value;
        object.config.min = self.min;
        object.config.max = self.max;
        object.config.width = self.width;
        object.config.enabled = self.enabled;
        object.config.active = self.active;
        object.config.inactive = self.inactive;
        object.config.thumb = self.thumb;
        object.config.outline = self.outline;
        object.config.position = self.position.clone();
        object.config.divisions = self.divisions;
        object.config.semantics_label = self.semantics_label.clone();
        object.config.on_changed = self.on_changed.clone();
        object.config.direction = self.direction;
        object.config.focus_id = self.focus_id.clone();
        object.config.focus_node = self.focus_node.clone();
        object.config.focus_scope = self.focus_scope.clone();
        object.handle = context.handle();
        let _ = object.handle.mark_needs_paint();
    }
}

impl RenderBox for SliderTrackRender {
    fn prepare_input(&mut self, rect: Rect, _: &RenderContext) {
        self.config.position.set(rect);
    }
    fn layout(
        &mut self,
        constraints: BoxConstraints,
        children: &mut BoxChildren<'_>,
        _: &RenderContext,
    ) -> Result<BoxGeometry, LayoutError> {
        if !children.is_empty() {
            return Err(LayoutError::InvalidConfiguration(
                "slider track cannot have children",
            ));
        }
        let size = constraints.constrain(Vec2::new(self.config.width, 40.0))?;
        let mut geometry = BoxGeometry::new(size);
        geometry.hit_test_self = true;
        Ok(geometry)
    }

    fn dry_layout(
        &self,
        constraints: BoxConstraints,
        children: &BoxQueries<'_>,
    ) -> Result<Vec2, LayoutError> {
        if !children.is_empty() {
            return Err(LayoutError::InvalidConfiguration(
                "slider track cannot have children",
            ));
        }
        constraints.constrain(Vec2::new(self.config.width, 40.0))
    }

    fn intrinsic(
        &self,
        dimension: IntrinsicDimension,
        _: f32,
        _: &BoxQueries<'_>,
    ) -> Result<f32, LayoutError> {
        Ok(match dimension {
            IntrinsicDimension::MinWidth => 24.0,
            IntrinsicDimension::MaxWidth => self.config.width,
            IntrinsicDimension::MinHeight | IntrinsicDimension::MaxHeight => 40.0,
        })
    }

    fn paint(&mut self, ui: &mut egui::Ui, _: &RenderContext) {
        let bounds = ui.max_rect();
        if let Some(scope) = &self.config.focus_scope {
            scope.prepare_keyboard_navigation(ui.ctx());
        }
        let enabled = self.config.enabled && ui.is_enabled();
        let can_focus = enabled
            && self
                .config
                .focus_node
                .as_ref()
                .is_none_or(FocusNode::can_request_focus);
        if !can_focus {
            ui.memory_mut(|memory| memory.surrender_focus(self.id));
        }
        let response = ui.interact(
            bounds,
            self.id,
            if can_focus {
                egui::Sense::focusable_noninteractive()
            } else {
                egui::Sense::hover()
            },
        );
        if let Some(node) = &self.config.focus_node {
            if enabled {
                node.attach(ui.ctx(), self.id);
                node.sync(response.has_focus());
            } else {
                node.detach(self.id);
            }
        }
        if let Some(scope) = self.config.focus_scope.clone() {
            let can_focus = can_focus && !crate::layout::ui_is_offstage(ui);
            if self
                .scope_target
                .as_ref()
                .is_some_and(|target| !target.is_for(&scope, self.id))
            {
                self.scope_target = None;
            }
            if self.scope_target.is_none() {
                self.scope_target = Some(scope.register_target(ui.ctx(), self.id, can_focus));
            } else {
                scope.update_target(ui.ctx(), self.id, can_focus);
            }
            scope.refresh_focus();
        } else {
            self.scope_target = None;
        }
        let range = SliderRange::new(self.config.min, self.config.max, self.config.divisions);
        let step = range.step();
        let offstage = crate::layout::ui_is_offstage(ui);
        let pointer_blocked = crate::layout::ui_pointer_blocked(ui);
        if !offstage {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_role(egui::accesskit::Role::Slider);
                if let Some(label) = &self.config.semantics_label {
                    node.set_label(label.clone());
                }
                node.set_numeric_value(self.config.value as f64);
                node.set_min_numeric_value(self.config.min as f64);
                node.set_max_numeric_value(self.config.max as f64);
                node.set_numeric_value_step(step);
                if enabled && !pointer_blocked {
                    node.add_action(egui::accesskit::Action::Increment);
                    node.add_action(egui::accesskit::Action::Decrement);
                    node.add_action(egui::accesskit::Action::SetValue);
                } else if !enabled {
                    node.set_disabled();
                }
                if pointer_blocked {
                    node.remove_action(egui::accesskit::Action::Increment);
                    node.remove_action(egui::accesskit::Action::Decrement);
                    node.remove_action(egui::accesskit::Action::SetValue);
                }
            });
        }
        let mut requested_value = None;
        if enabled {
            if !offstage && !pointer_blocked {
                ui.input_mut(|input| {
                    input.consume_accesskit_action_requests(response.id, |request| {
                        let current = requested_value.unwrap_or(f64::from(self.config.value));
                        let value = match request.action {
                            egui::accesskit::Action::Increment => Some(current + step),
                            egui::accesskit::Action::Decrement => Some(current - step),
                            egui::accesskit::Action::SetValue => match request.data.as_ref() {
                                Some(egui::accesskit::ActionData::NumericValue(value)) => {
                                    Some(*value)
                                }
                                Some(egui::accesskit::ActionData::Value(value)) => {
                                    value.parse::<f64>().ok()
                                }
                                _ => None,
                            },
                            _ => None,
                        };
                        if let Some(value) = value.filter(|value| value.is_finite()) {
                            requested_value = Some(value);
                            true
                        } else {
                            false
                        }
                    });
                });
            }
            if response.has_focus() {
                let horizontal_step = if self.config.direction == TextDirection::Rtl {
                    -step
                } else {
                    step
                };
                let keyboard_value = ui.input_mut(|input| {
                    let mut value = None;
                    for (key, delta) in [
                        (egui::Key::ArrowRight, horizontal_step),
                        (egui::Key::ArrowUp, step),
                        (egui::Key::ArrowLeft, -horizontal_step),
                        (egui::Key::ArrowDown, -step),
                        (egui::Key::PageUp, step * 10.0),
                        (egui::Key::PageDown, -step * 10.0),
                    ] {
                        if input.consume_key(egui::Modifiers::NONE, key) {
                            value = Some(value.unwrap_or(f64::from(self.config.value)) + delta);
                        }
                    }
                    if input.consume_key(egui::Modifiers::NONE, egui::Key::Home) {
                        value = Some(f64::from(self.config.min));
                    }
                    if input.consume_key(egui::Modifiers::NONE, egui::Key::End) {
                        value = Some(f64::from(self.config.max));
                    }
                    value
                });
                if keyboard_value.is_some() {
                    requested_value = keyboard_value;
                }
            }
        }
        if let Some(value) = requested_value {
            let value = range.normalize(value);
            if value != self.config.value {
                (self.config.on_changed)(value);
            }
        }
        let left = Pos2::new(bounds.left() + 12.0, bounds.center().y);
        let right = Pos2::new(bounds.right() - 12.0, bounds.center().y);
        let (start, end) = if self.config.direction == TextDirection::Rtl {
            (right, left)
        } else {
            (left, right)
        };
        let t = range.fraction(self.config.value).clamp(0.0, 1.0) as f32;
        let thumb = Pos2::new(start.x + (end.x - start.x) * t, bounds.center().y);
        let painter = ui.painter();
        painter.line_segment([start, end], Stroke::new(4.0_f32, self.config.inactive));
        painter.line_segment([start, thumb], Stroke::new(4.0_f32, self.config.active));
        painter.circle_filled(thumb, 10.0, self.config.thumb);
        painter.circle_stroke(thumb, 10.0, Stroke::new(1.0_f32, self.config.outline));
    }

    fn dispose(&mut self) {
        self.scope_target = None;
        if let Some(node) = &self.config.focus_node {
            node.detach(self.id);
        }
        self.config.focus_id.set(None);
    }
}
