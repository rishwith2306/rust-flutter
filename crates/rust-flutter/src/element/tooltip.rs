use super::{RenderBox, RenderContext, RenderObjectWidget, StackItem, StackStyle, Widget};
use crate::{
    egui,
    layout::{
        BoxChildren, BoxConstraints, BoxGeometry, BoxQueries, Clip, IntrinsicDimension,
        LayoutError, Positioned, StackFit, TextBaseline,
    },
};

/// Shows a native egui tooltip when the pointer hovers over a retained child.
/// The hover layer does not claim clicks or gestures from the child.
pub struct Tooltip {
    child: Widget,
    message: String,
    enabled: bool,
}

impl Tooltip {
    pub fn new(child: Widget, message: impl Into<String>) -> Self {
        Self {
            child,
            message: message.into(),
            enabled: true,
        }
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    pub fn into_widget(self) -> Widget {
        let hover = Widget::render_object(TooltipHover(self.message, self.enabled), vec![]);
        Widget::stack(
            StackStyle {
                fit: StackFit::Passthrough,
                clip: Clip::None,
                ..StackStyle::default()
            },
            vec![
                StackItem::new(self.child),
                StackItem::positioned(hover, Positioned::fill()),
            ],
        )
    }
}

// A paint-only box: unlike a normal leaf, it does not absorb framework hit tests.
struct TooltipHover(String, bool);
struct TooltipHoverRender(String, bool);
impl RenderObjectWidget for TooltipHover {
    type Object = TooltipHoverRender;
    fn create_render_object(&self, _: &RenderContext) -> Self::Object {
        TooltipHoverRender(self.0.clone(), self.1)
    }
    fn update_render_object(&self, object: &mut Self::Object, _: &RenderContext) {
        object.0.clone_from(&self.0);
        object.1 = self.1;
    }
}
impl RenderBox for TooltipHoverRender {
    fn dry_baseline(
        &self,
        _: BoxConstraints,
        _: TextBaseline,
        _: &BoxQueries<'_>,
    ) -> Result<Option<f32>, LayoutError> {
        Ok(None)
    }
    fn intrinsic(
        &self,
        _: IntrinsicDimension,
        _: f32,
        _: &BoxQueries<'_>,
    ) -> Result<f32, LayoutError> {
        Ok(0.0)
    }
    fn dry_layout(
        &self,
        constraints: BoxConstraints,
        _: &BoxQueries<'_>,
    ) -> Result<egui::Vec2, LayoutError> {
        constraints.constrain(egui::Vec2::ZERO)
    }
    fn layout(
        &mut self,
        constraints: BoxConstraints,
        _: &mut BoxChildren<'_>,
        _: &RenderContext,
    ) -> Result<BoxGeometry, LayoutError> {
        Ok(BoxGeometry::new(constraints.constrain(egui::Vec2::ZERO)?))
    }
    fn paint(&mut self, ui: &mut egui::Ui, _: &RenderContext) {
        if !self.1 || self.0.is_empty() || crate::layout::ui_pointer_blocked(ui) {
            return;
        }
        ui.interact(
            ui.max_rect(),
            ui.id().with("rust_flutter_tooltip"),
            egui::Sense::hover(),
        )
        .on_hover_text(self.0.clone());
    }
}
