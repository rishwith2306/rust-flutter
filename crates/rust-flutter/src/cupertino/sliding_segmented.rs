use super::CupertinoThemeData;
use crate::{
    egui::{self, Align2, Color32, FontId, Rect, Vec2},
    element::{
        Directionality, InheritedNotifier, RenderBox, RenderContext, RenderObjectWidget, State,
        StateContext, StatefulWidget, Widget,
    },
    focus::{FocusNode, FocusScopeNode, FocusTarget},
    gestures::{
        DragAxis, GestureBinding, GestureDetector, GestureTargetConfig, PanCallbacks, PanConfig,
        PointerEvent, TapCallbacks, TapConfig, TapDetails,
    },
    layout::{
        Baselines, BoxChildren, BoxConstraints, BoxGeometry, BoxQueries, HitTestBehavior,
        IntrinsicDimension, LayoutError, TextBaseline, TextDirection,
    },
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// A typed option for [`CupertinoSlidingSegmentedControl`].
pub struct CupertinoSlidingSegment<T> {
    pub value: T,
    pub label: String,
    pub enabled: bool,
}

impl<T> CupertinoSlidingSegment<T> {
    pub fn new(value: T, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
            enabled: true,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// A controlled iOS 13 style segmented control that supports tap and drag.
pub struct CupertinoSlidingSegmentedControl<T: Clone + PartialEq + 'static> {
    binding: GestureBinding,
    segments: Vec<CupertinoSlidingSegment<T>>,
    selected: T,
    width: f32,
    height: f32,
    on_changed: Rc<dyn Fn(T)>,
}

impl<T: Clone + PartialEq + 'static> CupertinoSlidingSegmentedControl<T> {
    pub fn new(
        binding: &GestureBinding,
        segments: Vec<CupertinoSlidingSegment<T>>,
        selected: T,
        on_changed: impl Fn(T) + 'static,
    ) -> Result<Self, &'static str> {
        if segments.is_empty()
            || !segments.iter().any(|segment| segment.value == selected)
            || segments.iter().enumerate().any(|(index, segment)| {
                segments[..index]
                    .iter()
                    .any(|previous| previous.value == segment.value)
            })
        {
            return Err("sliding segmented control requires unique options and a selected value");
        }
        Ok(Self {
            binding: binding.clone(),
            segments,
            selected,
            width: 240.0,
            height: 36.0,
            on_changed: Rc::new(on_changed),
        })
    }

    /// Sets the preferred minimum width before parent constraints are applied.
    /// Long or scaled labels may require a wider control.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets the preferred minimum height before parent constraints are applied.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn into_widget(self) -> Result<Widget, &'static str> {
        if !self.width.is_finite()
            || self.width <= 0.0
            || !self.height.is_finite()
            || self.height <= 0.0
        {
            return Err("sliding segmented control dimensions must be positive and finite");
        }
        Ok(Widget::stateful(SlidingControlView(self)))
    }
}

struct SlidingControlView<T: Clone + PartialEq + 'static>(CupertinoSlidingSegmentedControl<T>);

struct SlidingControlState<T> {
    last_pan_value: Rc<RefCell<Option<T>>>,
    pending_focus: Rc<RefCell<Option<T>>>,
    focus: Rc<RefCell<SegmentFocus>>,
    option_keys: Vec<(T, u64)>,
    next_option_key: u64,
}

#[derive(Default)]
struct SegmentFocus {
    node: Option<FocusNode>,
    attached: Option<egui::Id>,
    scope: Option<FocusScopeNode>,
    targets: Vec<FocusTarget>,
}

impl<T: Clone + PartialEq + 'static> StatefulWidget for SlidingControlView<T> {
    type State = SlidingControlState<T>;
    fn create_state(&self) -> Self::State {
        SlidingControlState {
            last_pan_value: Rc::new(RefCell::new(None)),
            pending_focus: Rc::new(RefCell::new(None)),
            focus: Rc::new(RefCell::new(SegmentFocus::default())),
            option_keys: Vec::new(),
            next_option_key: 0,
        }
    }
}

#[derive(Clone)]
struct SegmentBounds {
    bounds: Rc<Cell<Rect>>,
    focus_base: Rc<Cell<Option<egui::Id>>>,
}

impl RenderObjectWidget for SegmentBounds {
    type Object = Self;
    fn create_render_object(&self, context: &RenderContext) -> Self::Object {
        self.focus_base.set(Some(egui::Id::new((
            "cupertino_sliding_segments",
            context.element_id().value(),
        ))));
        self.clone()
    }
    fn update_render_object(&self, object: &mut Self::Object, context: &RenderContext) {
        self.focus_base.set(Some(egui::Id::new((
            "cupertino_sliding_segments",
            context.element_id().value(),
        ))));
        *object = self.clone();
    }
}

impl RenderBox for SegmentBounds {
    fn prepare_input(&mut self, rect: Rect, _: &RenderContext) {
        self.bounds.set(rect);
    }
    fn dry_layout(
        &self,
        constraints: BoxConstraints,
        children: &BoxQueries<'_>,
    ) -> Result<Vec2, LayoutError> {
        children.dry_layout(0, constraints)
    }
    fn intrinsic(
        &self,
        dimension: IntrinsicDimension,
        extent: f32,
        children: &BoxQueries<'_>,
    ) -> Result<f32, LayoutError> {
        children.intrinsic(0, dimension, extent)
    }
    fn dry_baseline(
        &self,
        constraints: BoxConstraints,
        kind: TextBaseline,
        children: &BoxQueries<'_>,
    ) -> Result<Option<f32>, LayoutError> {
        children.dry_baseline(0, constraints, kind)
    }
    fn layout(
        &mut self,
        constraints: BoxConstraints,
        children: &mut BoxChildren<'_>,
        _: &RenderContext,
    ) -> Result<BoxGeometry, LayoutError> {
        let size = children.layout(0, constraints)?;
        let mut geometry = BoxGeometry::new(size);
        geometry.baselines = Baselines {
            alphabetic: children.baseline(0, TextBaseline::Alphabetic, true)?,
            ideographic: children.baseline(0, TextBaseline::Ideographic, true)?,
        };
        children.place(0, Vec2::ZERO)?;
        Ok(geometry)
    }
}

impl<T: Clone + PartialEq + 'static> State<SlidingControlView<T>> for SlidingControlState<T> {
    fn build(&mut self, widget: &SlidingControlView<T>, context: &StateContext<Self>) -> Widget {
        let control = &widget.0;
        self.option_keys.retain(|(value, _)| {
            control
                .segments
                .iter()
                .any(|segment| segment.value == *value)
        });
        let keys: Vec<u64> = control
            .segments
            .iter()
            .map(|segment| {
                if let Some((_, key)) = self
                    .option_keys
                    .iter()
                    .find(|(value, _)| *value == segment.value)
                {
                    *key
                } else {
                    let key = self.next_option_key;
                    self.next_option_key = self
                        .next_option_key
                        .checked_add(1)
                        .expect("sliding segment identity space exhausted");
                    self.option_keys.push((segment.value.clone(), key));
                    key
                }
            })
            .collect();
        let theme = CupertinoThemeData::of(context).unwrap_or_default();
        let font_size = super::segment_size::font_size(context);
        let direction = Directionality::of(context)
            .expect("sliding segmented control resolves direction during build");
        let focus_node = context
            .depend_on::<InheritedNotifier<FocusNode>>()
            .expect("sliding segmented control resolves focus during build")
            .and_then(|value| value.notifier.clone());
        let focus_scope = context
            .depend_on::<InheritedNotifier<FocusScopeNode>>()
            .expect("sliding segmented control resolves focus scope during build")
            .and_then(|value| value.notifier.clone());
        let (old_node, old_id, old_targets) = {
            let mut focus = self.focus.borrow_mut();
            let (node, id) = if focus.node != focus_node {
                (
                    std::mem::replace(&mut focus.node, focus_node.clone()),
                    focus.attached.take(),
                )
            } else {
                (None, None)
            };
            let targets = if focus.scope != focus_scope {
                focus.scope = focus_scope.clone();
                std::mem::take(&mut focus.targets)
            } else {
                Vec::new()
            };
            (node, id, targets)
        };
        if let (Some(node), Some(id)) = (old_node, old_id) {
            node.detach(id);
        }
        drop(old_targets);
        let bounds = Rc::new(Cell::new(Rect::NOTHING));
        let focus_base = Rc::new(Cell::new(None::<egui::Id>));
        let focus_segment = {
            let pending = self.pending_focus.clone();
            let ctx = context.egui().clone();
            let focus_node = focus_node.clone();
            Rc::new(move |value| {
                if focus_node.as_ref().is_none_or(FocusNode::can_request_focus) {
                    pending.replace(Some(value));
                    ctx.request_repaint();
                }
            })
        };
        let last_pan_value = self.last_pan_value.clone();
        let index_at = {
            let bounds = bounds.clone();
            let count = control.segments.len();
            Rc::new(move |event: PointerEvent| {
                let rect = bounds.get();
                if !rect.is_finite() || rect.width() <= 0.0 || !rect.contains(event.position) {
                    return None;
                }
                let fraction = ((event.position.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                let visual_index = ((fraction * count as f32).floor() as usize).min(count - 1);
                Some(if direction == TextDirection::Rtl {
                    count - 1 - visual_index
                } else {
                    visual_index
                })
            })
        };
        let mut gestures = GestureTargetConfig::default();
        let tap_index = index_at.clone();
        let on_tap = control.on_changed.clone();
        let selected = control.selected.clone();
        let tap_focus = focus_segment.clone();
        let values: Vec<_> = control
            .segments
            .iter()
            .map(|item| item.value.clone())
            .collect();
        let enabled: Vec<_> = control.segments.iter().map(|item| item.enabled).collect();
        gestures.tap = Some((
            TapConfig::default(),
            TapCallbacks {
                on_tap: Some(Rc::new(move |details: TapDetails| {
                    if let Some(index) = tap_index(details.up)
                        && enabled[index]
                    {
                        tap_focus(values[index].clone());
                        if values[index] != selected {
                            on_tap(values[index].clone());
                        }
                    }
                })),
                ..Default::default()
            },
        ));
        let pan_start_index = index_at.clone();
        let pan_update_index = index_at;
        let pan_values: Vec<_> = control
            .segments
            .iter()
            .map(|item| item.value.clone())
            .collect();
        let pan_enabled: Vec<_> = control.segments.iter().map(|item| item.enabled).collect();
        let pan_callback = control.on_changed.clone();
        let start_callback = control.on_changed.clone();
        let start_values = pan_values.clone();
        let start_enabled = pan_enabled.clone();
        let start_selected = control.selected.clone();
        let last_start = last_pan_value.clone();
        let last_update = last_pan_value;
        let start_focus = focus_segment.clone();
        let update_focus = focus_segment;
        gestures.pan = Some((
            PanConfig {
                axis: Some(DragAxis::Horizontal),
                slop: 5.0,
                ..Default::default()
            },
            PanCallbacks {
                on_start: Some(Rc::new(move |event| {
                    let index = pan_start_index(event);
                    last_start.replace(index.map(|index| start_values[index].clone()));
                    if let Some(index) = index
                        && start_enabled[index]
                    {
                        start_focus(start_values[index].clone());
                    }
                    if let Some(index) = index
                        && start_enabled[index]
                        && start_values[index] != start_selected
                    {
                        start_callback(start_values[index].clone());
                    }
                })),
                on_update: Some(Rc::new(move |details| {
                    if let Some(index) = pan_update_index(details.event)
                        && pan_enabled[index]
                        && last_update.borrow().as_ref() != Some(&pan_values[index])
                    {
                        last_update.replace(Some(pan_values[index].clone()));
                        update_focus(pan_values[index].clone());
                        pan_callback(pan_values[index].clone());
                    }
                })),
                ..Default::default()
            },
        ));
        let labels: Vec<_> = control
            .segments
            .iter()
            .map(|item| item.label.clone())
            .collect();
        let enabled = control
            .segments
            .iter()
            .map(|item| item.enabled)
            .collect::<Vec<_>>();
        let semantic_values: Vec<_> = control
            .segments
            .iter()
            .map(|segment| segment.value.clone())
            .collect();
        let semantic_on_changed = control.on_changed.clone();
        let selected_index = control
            .segments
            .iter()
            .position(|item| item.value == control.selected)
            .expect("selected value is validated by the constructor");
        let selected_text = theme.text_color;
        let unselected_text = theme.disabled_color;
        let background = match theme.brightness {
            super::Brightness::Light => Color32::from_gray(225),
            super::Brightness::Dark => Color32::from_gray(55),
        };
        let paint_focus_base = focus_base.clone();
        let pending_focus = self.pending_focus.clone();
        let focus_state = self.focus.clone();
        let measure_labels = labels.clone();
        let child = Widget::leaf(Vec2::new(control.width, control.height), move |ui| {
            let rect = ui.max_rect();
            let base = paint_focus_base
                .get()
                .expect("segment focus identity is initialized");
            if let Some(scope) = &focus_scope {
                scope.prepare_keyboard_navigation(ui.ctx());
            }
            let can_request = focus_node.as_ref().is_none_or(FocusNode::can_request_focus);
            let ui_enabled = ui.is_enabled();
            let focusable = |index: usize| enabled[index] && ui_enabled && can_request;
            let focused_index = (0..labels.len()).find(|&index| {
                focusable(index) && ui.memory(|memory| memory.has_focus(base.with(keys[index])))
            });
            let attach_index = focused_index
                .or_else(|| focusable(selected_index).then_some(selected_index))
                .or_else(|| (0..labels.len()).find(|&index| focusable(index)));
            if let Some(node) = &focus_node {
                let old = focus_state.borrow().attached;
                let next = attach_index.map(|index| base.with(keys[index]));
                if old != next
                    && let Some(id) = old
                {
                    node.detach(id);
                }
                if let Some(id) = next {
                    node.attach(ui.ctx(), id);
                }
                focus_state.borrow_mut().attached = next;
            }
            if let Some(scope) = &focus_scope {
                let count = labels.len();
                let ordered = (0..count).map(|visual| {
                    if direction == TextDirection::Rtl {
                        count - 1 - visual
                    } else {
                        visual
                    }
                });
                // Keep registrations by identity while updating visual traversal order.
                let ids: Vec<_> = ordered
                    .map(|index| {
                        (
                            base.with(keys[index]),
                            focusable(index) && !crate::layout::ui_is_offstage(ui),
                        )
                    })
                    .collect();
                let reconcile = {
                    let focus = focus_state.borrow();
                    focus.targets.len() != ids.len()
                        || focus
                            .targets
                            .iter()
                            .zip(&ids)
                            .any(|(target, (id, _))| !target.is_for(scope, *id))
                };
                if reconcile {
                    let mut old_targets = std::mem::take(&mut focus_state.borrow_mut().targets);
                    let targets = ids
                        .iter()
                        .map(|(id, enabled)| {
                            if let Some(index) = old_targets
                                .iter()
                                .position(|target| target.is_for(scope, *id))
                            {
                                let target = old_targets.swap_remove(index);
                                scope.update_target(ui.ctx(), *id, *enabled);
                                target
                            } else {
                                scope.register_target(ui.ctx(), *id, *enabled)
                            }
                        })
                        .collect();
                    focus_state.borrow_mut().targets = targets;
                    drop(old_targets);
                } else {
                    for (id, enabled) in &ids {
                        scope.update_target(ui.ctx(), *id, *enabled);
                    }
                }
            }
            let painter = ui.painter();
            painter.rect_filled(rect, egui::CornerRadius::same(8), background);
            let segment_width = rect.width() / labels.len() as f32;
            let selected_visual_index = if direction == TextDirection::Rtl {
                labels.len() - 1 - selected_index
            } else {
                selected_index
            };
            let selected_rect = Rect::from_min_size(
                egui::pos2(
                    rect.left() + selected_visual_index as f32 * segment_width,
                    rect.top(),
                ),
                Vec2::new(segment_width, rect.height()),
            );
            let inset = 2.0_f32.min(segment_width * 0.5).min(rect.height() * 0.5);
            let thumb = selected_rect.shrink(inset);
            if thumb.is_positive() {
                painter.rect_filled(
                    thumb,
                    egui::CornerRadius::same(7),
                    theme.scaffold_background_color,
                );
            }
            for (index, label) in labels.iter().enumerate() {
                let visual_index = if direction == TextDirection::Rtl {
                    labels.len() - 1 - index
                } else {
                    index
                };
                let segment_rect = Rect::from_min_max(
                    egui::pos2(
                        rect.left() + visual_index as f32 * segment_width,
                        rect.top(),
                    ),
                    egui::pos2(
                        rect.left() + (visual_index + 1) as f32 * segment_width,
                        rect.bottom(),
                    ),
                );
                let center = egui::pos2(
                    rect.left() + (visual_index as f32 + 0.5) * segment_width,
                    rect.center().y,
                );
                let color = if !enabled[index] {
                    theme.disabled_color
                } else if index == selected_index {
                    selected_text
                } else {
                    unselected_text
                };
                painter.with_clip_rect(segment_rect).text(
                    center,
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional(font_size),
                    color,
                );
                let id = paint_focus_base
                    .get()
                    .expect("segment focus identity is initialized")
                    .with(keys[index]);
                let active = enabled[index] && ui.is_enabled();
                let can_focus = active && can_request;
                if !can_focus {
                    ui.memory_mut(|memory| memory.surrender_focus(id));
                }
                let response = ui.interact(
                    segment_rect,
                    id,
                    if can_focus {
                        egui::Sense::focusable_noninteractive()
                    } else {
                        egui::Sense::hover()
                    },
                );
                if can_focus {
                    ui.memory_mut(|memory| {
                        memory.set_focus_lock_filter(
                            id,
                            egui::EventFilter {
                                tab: focus_scope.is_some(),
                                horizontal_arrows: true,
                                ..Default::default()
                            },
                        )
                    });
                }
                if response.has_focus() && can_focus {
                    let inset = 1.0_f32
                        .min(segment_rect.width() * 0.5)
                        .min(segment_rect.height() * 0.5);
                    let focus_rect = segment_rect.shrink(inset);
                    if focus_rect.is_positive() {
                        painter.rect_stroke(
                            focus_rect,
                            egui::CornerRadius::same(6),
                            egui::Stroke::new(1.5_f32, theme.primary_color),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
                if !crate::layout::ui_is_offstage(ui) {
                    ui.ctx().accesskit_node_builder(response.id, |node| {
                        node.set_role(egui::accesskit::Role::RadioButton);
                        node.set_label(label.clone());
                        node.set_selected(index == selected_index);
                        if !active {
                            node.set_disabled();
                        } else if !crate::layout::ui_pointer_blocked(ui) {
                            node.add_action(egui::accesskit::Action::Click);
                        }
                        if crate::layout::ui_pointer_blocked(ui) {
                            node.remove_action(egui::accesskit::Action::Click);
                        }
                    });
                }
                if active
                    && !crate::layout::ui_is_offstage(ui)
                    && !crate::layout::ui_pointer_blocked(ui)
                {
                    let mut activate = false;
                    ui.input_mut(|input| {
                        input.consume_accesskit_action_requests(response.id, |request| {
                            if request.action == egui::accesskit::Action::Click {
                                activate = true;
                                true
                            } else {
                                false
                            }
                        });
                    });
                    if activate && index != selected_index {
                        semantic_on_changed(semantic_values[index].clone());
                    }
                }
                if can_focus && response.has_focus() {
                    let movement = ui.input_mut(|input| {
                        if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight) {
                            Some(1_i32)
                        } else if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft) {
                            Some(-1_i32)
                        } else {
                            None
                        }
                    });
                    if let Some(movement) = movement {
                        let logical_delta = if direction == TextDirection::Rtl {
                            -movement
                        } else {
                            movement
                        };
                        let count = labels.len();
                        let next = (1..=count)
                            .map(|step| {
                                (index as i64 + i64::from(logical_delta) * step as i64)
                                    .rem_euclid(count as i64)
                                    as usize
                            })
                            .find(|&candidate| enabled[candidate]);
                        if let Some(next) = next
                            && next != index
                        {
                            ui.memory_mut(|memory| {
                                memory
                                    .request_focus(paint_focus_base.get().unwrap().with(keys[next]))
                            });
                            if next != selected_index {
                                semantic_on_changed(semantic_values[next].clone());
                            }
                        }
                    } else if index != selected_index
                        && ui.input_mut(|input| {
                            input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                                || input.consume_key(egui::Modifiers::NONE, egui::Key::Space)
                        })
                    {
                        semantic_on_changed(semantic_values[index].clone());
                    }
                }
            }
            let requested_focus = pending_focus.borrow_mut().take();
            if let Some(value) = requested_focus
                && let Some(index) = semantic_values
                    .iter()
                    .position(|candidate| *candidate == value)
                && enabled[index]
                && ui.is_enabled()
                && can_request
                && !crate::layout::ui_is_offstage(ui)
            {
                ui.memory_mut(|memory| {
                    memory.request_focus(paint_focus_base.get().unwrap().with(keys[index]))
                });
            }
            if let Some(scope) = &focus_scope {
                scope.refresh_focus();
            }
            if let Some(node) = &focus_node {
                let focused = (0..labels.len()).find(|&index| {
                    focusable(index) && ui.memory(|memory| memory.has_focus(base.with(keys[index])))
                });
                if let Some(index) = focused {
                    let id = base.with(keys[index]);
                    if focus_state.borrow().attached != Some(id) {
                        node.attach(ui.ctx(), id);
                        focus_state.borrow_mut().attached = Some(id);
                    }
                }
                let attached = focus_state.borrow().attached;
                node.sync(attached.is_some_and(|id| ui.memory(|memory| memory.has_focus(id))));
            }
        });
        let child = super::segment_size::sized(
            measure_labels,
            font_size,
            Vec2::new(control.width, control.height),
            child,
        );
        let child = Widget::render_object(SegmentBounds { bounds, focus_base }, vec![child]);
        GestureDetector::new(&control.binding, gestures)
            .expect("validated Cupertino sliding gesture configuration")
            .behavior(HitTestBehavior::Opaque)
            .into_widget(child)
    }
    fn dispose(&mut self) {
        let (node, id, targets) = {
            let mut focus = self.focus.borrow_mut();
            let node = focus.node.take();
            let id = focus.attached.take();
            focus.scope = None;
            (node, id, std::mem::take(&mut focus.targets))
        };
        if let (Some(node), Some(id)) = (node, id) {
            node.detach(id);
        }
        drop(targets);
    }
}
