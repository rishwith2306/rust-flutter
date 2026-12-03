use super::{ChipThemeData, ThemeData};
use crate::{
    egui::{self, Align2, FontId, Stroke},
    element::{
        BuildContext, Directionality, FlexItem, FlexStyle, Semantics, StatelessWidget, Tooltip,
        Widget,
    },
    gestures::{GestureBinding, GestureButton, GestureSemanticRole},
    layout::{Axis, CrossAxisAlignment, MainAxisSize},
};
use std::rc::Rc;

/// A compact Material label chip with an optional independent delete action.
pub struct Chip {
    label: String,
    enabled: bool,
    tooltip: Option<String>,
    delete_tooltip: Option<String>,
    delete_semantics_label: Option<String>,
    on_deleted: Option<(GestureBinding, Rc<dyn Fn()>)>,
}

impl Chip {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            enabled: true,
            tooltip: None,
            delete_tooltip: None,
            delete_semantics_label: None,
            on_deleted: None,
        }
    }

    pub fn on_deleted(mut self, binding: &GestureBinding, callback: impl Fn() + 'static) -> Self {
        self.on_deleted = Some((binding.clone(), Rc::new(callback)));
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn tooltip(mut self, message: impl Into<String>) -> Self {
        self.tooltip = Some(message.into());
        self
    }

    pub fn delete_tooltip(mut self, message: impl Into<String>) -> Self {
        self.delete_tooltip = Some(message.into());
        self
    }

    /// Overrides the delete action's accessible name. Blank names use the default
    /// `Remove {label}`. Supply a localized name when appropriate.
    pub fn delete_semantics_label(mut self, label: impl Into<String>) -> Self {
        self.delete_semantics_label = Some(label.into());
        self
    }

    pub fn into_widget(self) -> Widget {
        Widget::stateless(self)
    }
}

impl StatelessWidget for Chip {
    fn build(&self, context: &BuildContext) -> Widget {
        let theme = ThemeData::of(context).expect("Material chip resolves theme during build");
        let scheme = theme.color_scheme;
        let chip_theme = theme
            .extension::<ChipThemeData>()
            .cloned()
            .unwrap_or_default();
        let (fill, foreground, outline) = chip_theme.resolve(scheme, false, self.enabled);
        let font_size = super::chip_size::font_size(context);
        let font = FontId::proportional(font_size);
        let label = self.label.clone();
        let chip = Widget::leaf(egui::vec2(24.0, 32.0), move |ui| {
            let rect = ui.max_rect();
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::same(8), fill);
            ui.painter().rect_stroke(
                rect,
                egui::CornerRadius::same(8),
                Stroke::new(1.0_f32, outline),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                label.clone(),
                font.clone(),
                foreground,
            );
        });
        let chip = super::chip_size::sized_chip(self.label.clone(), 0.0, font_size, chip);
        let mut semantics = Semantics::new(egui::accesskit::Role::Label)
            .label(self.label.clone())
            .enabled(self.enabled);
        if let Some(hint) = &self.tooltip
            && hint != &self.label
        {
            semantics = semantics.hint(hint.clone());
        }
        let chip = semantics.into_widget(chip);
        let row = if let Some((binding, callback)) = &self.on_deleted {
            let callback = callback.clone();
            let label = self.label.clone();
            let mut delete = GestureButton::new(binding, "×", move || callback())
                .size(egui::vec2(28.0, 32.0))
                .fill(fill)
                .stroke(Stroke::new(1.0_f32, outline))
                .corner_radius(egui::CornerRadius::same(8))
                .enabled(self.enabled)
                .accessibility_role(GestureSemanticRole::Button)
                .accessibility_label(
                    self.delete_semantics_label
                        .as_ref()
                        .filter(|label| !label.trim().is_empty())
                        .cloned()
                        .unwrap_or_else(|| format!("Remove {label}")),
                );
            if let Some(hint) = &self.delete_tooltip {
                delete = delete.accessibility_hint(hint.clone());
            }
            let delete = delete.into_widget();
            let mut style = FlexStyle::new(Axis::Horizontal);
            style.main_size = MainAxisSize::Min;
            style.cross_alignment = CrossAxisAlignment::Center;
            style.text_direction =
                Directionality::of(context).expect("Material chip resolves direction during build");
            style.spacing = 0.0;
            let delete =
                Tooltip::new(delete, self.delete_tooltip.clone().unwrap_or_default()).into_widget();
            Widget::flex(style, vec![FlexItem::fixed(chip), FlexItem::fixed(delete)])
        } else {
            chip
        };
        Tooltip::new(row, self.tooltip.clone().unwrap_or_default()).into_widget()
    }
}
