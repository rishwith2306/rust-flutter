use super::{ThemeData, ThemeExtension};
use crate::{
    egui::{self, Color32, Stroke},
    element::{BuildContext, Directionality, StatelessWidget, Widget},
    layout::TextDirection,
};

/// Shared divider defaults attached to a Material theme.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DividerThemeData {
    pub color: Option<Color32>,
    /// Default height or width; invalid values are ignored.
    pub space: Option<f32>,
    /// Default line thickness; invalid values are ignored.
    pub thickness: Option<f32>,
    /// Default leading inset; invalid values are ignored.
    pub indent: Option<f32>,
    /// Default trailing inset; invalid values are ignored.
    pub end_indent: Option<f32>,
    /// Optional rounded line radius in logical pixels.
    pub radius: Option<u8>,
}
/// Applies divider defaults to a subtree.
pub struct DividerTheme {
    data: DividerThemeData,
    child: Widget,
}
impl DividerTheme {
    pub fn new(data: DividerThemeData, child: Widget) -> Self {
        Self { data, child }
    }
    pub fn into_widget(self) -> Widget {
        Widget::inherited(self.data, self.child)
    }
}
impl ThemeExtension for DividerThemeData {
    fn lerp(&self, other: &Self, t: f32) -> Self {
        let color = match (self.color, other.color) {
            (Some(a), Some(b)) => Some(a.lerp_to_gamma(b, t)),
            (Some(a), None) if t < 0.5 => Some(a),
            (None, Some(b)) if t >= 0.5 => Some(b),
            _ => None,
        };
        fn metric(a: Option<f32>, b: Option<f32>, t: f32) -> Option<f32> {
            match (a, b) {
                (Some(a), Some(b)) => {
                    Some((f64::from(a) + (f64::from(b) - f64::from(a)) * f64::from(t)) as f32)
                }
                (Some(a), None) if t < 0.5 => Some(a),
                (None, Some(b)) if t >= 0.5 => Some(b),
                _ => None,
            }
        }
        Self {
            color,
            space: metric(self.space, other.space, t),
            thickness: metric(self.thickness, other.thickness, t),
            indent: metric(self.indent, other.indent, t),
            end_indent: metric(self.end_indent, other.end_indent, t),
            radius: match (self.radius, other.radius) {
                (Some(a), Some(b)) => Some(
                    (f32::from(a) + (f32::from(b) - f32::from(a)) * t)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                ),
                (Some(a), None) if t < 0.5 => Some(a),
                (None, Some(b)) if t >= 0.5 => Some(b),
                _ => None,
            },
        }
    }
}
fn resolve_color(
    context: &BuildContext,
    theme: Option<&ThemeData>,
    color: Option<Color32>,
) -> Color32 {
    if let Some(color) = color {
        return color;
    }
    if let Some(color) = context
        .depend_on::<DividerThemeData>()
        .expect("divider subtree theme")
        .and_then(|data| data.color)
    {
        return color;
    }
    let inherited;
    let theme = if let Some(theme) = theme {
        theme
    } else {
        inherited = ThemeData::of(context).expect("divider theme");
        &inherited
    };
    theme
        .extension::<DividerThemeData>()
        .and_then(|data| data.color)
        .unwrap_or(theme.color_scheme.outline_variant)
}

fn resolve_metric(
    context: &BuildContext,
    theme: Option<&ThemeData>,
    explicit: Option<f32>,
    pick: fn(&DividerThemeData) -> Option<f32>,
    fallback: f32,
) -> f32 {
    if let Some(value) = explicit {
        return value;
    }
    let local = context
        .depend_on::<DividerThemeData>()
        .expect("divider subtree theme");
    let inherited;
    let theme = if let Some(theme) = theme {
        theme
    } else {
        inherited = ThemeData::of(context).expect("divider theme");
        &inherited
    };
    local
        .as_deref()
        .and_then(pick)
        .filter(|v| v.is_finite() && *v >= 0.0)
        .or_else(|| {
            theme
                .extension::<DividerThemeData>()
                .and_then(pick)
                .filter(|v| v.is_finite() && *v >= 0.0)
        })
        .unwrap_or(fallback)
}

fn resolve_radius(
    context: &BuildContext,
    theme: Option<&ThemeData>,
    explicit: Option<u8>,
) -> Option<u8> {
    if explicit.is_some() {
        return explicit;
    }
    let local = context
        .depend_on::<DividerThemeData>()
        .expect("divider subtree theme");
    if let Some(radius) = local.and_then(|data| data.radius) {
        return Some(radius);
    }
    let inherited;
    let theme = if let Some(theme) = theme {
        theme
    } else {
        inherited = ThemeData::of(context).expect("divider theme");
        &inherited
    };
    theme
        .extension::<DividerThemeData>()
        .and_then(|data| data.radius)
}

fn default_thickness(context: &BuildContext, theme: Option<&ThemeData>) -> f32 {
    let material3 = theme.map_or_else(
        || ThemeData::of(context).expect("divider theme").use_material3,
        |theme| theme.use_material3,
    );
    if material3 { 1.0 } else { 0.0 }
}

/// A thin horizontal line with configurable height, thickness and insets.
pub struct Divider {
    height: Option<f32>,
    thickness: Option<f32>,
    indent: Option<f32>,
    end_indent: Option<f32>,
    color: Option<Color32>,
    radius: Option<u8>,
    theme: Option<ThemeData>,
}

impl Divider {
    pub fn new() -> Self {
        Self {
            height: None,
            thickness: None,
            indent: None,
            end_indent: None,
            color: None,
            radius: None,
            theme: None,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = Some(thickness);
        self
    }
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = Some(indent);
        self
    }
    pub fn end_indent(mut self, end_indent: f32) -> Self {
        self.end_indent = Some(end_indent);
        self
    }
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    pub fn radius(mut self, radius: u8) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn theme(mut self, theme: ThemeData) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn into_widget(self) -> Result<Widget, &'static str> {
        validate(
            self.height.unwrap_or(16.0),
            self.thickness.unwrap_or(1.0),
            self.indent.unwrap_or(0.0),
            self.end_indent.unwrap_or(0.0),
        )?;
        Ok(Widget::stateless(self))
    }
}

impl StatelessWidget for Divider {
    fn build(&self, context: &BuildContext) -> Widget {
        let color = resolve_color(context, self.theme.as_ref(), self.color);
        let radius = resolve_radius(context, self.theme.as_ref(), self.radius);
        let (height, thickness, indent, end_indent) = (
            resolve_metric(
                context,
                self.theme.as_ref(),
                self.height,
                |data| data.space,
                16.0,
            ),
            resolve_metric(
                context,
                self.theme.as_ref(),
                self.thickness,
                |data| data.thickness,
                default_thickness(context, self.theme.as_ref()),
            ),
            resolve_metric(
                context,
                self.theme.as_ref(),
                self.indent,
                |data| data.indent,
                0.0,
            ),
            resolve_metric(
                context,
                self.theme.as_ref(),
                self.end_indent,
                |data| data.end_indent,
                0.0,
            ),
        );
        let direction = Directionality::of(context).expect("divider direction");
        Widget::leaf(egui::vec2(0.0, height), move |ui| {
            let thickness = if thickness == 0.0 {
                1.0 / ui.ctx().pixels_per_point()
            } else {
                thickness
            };
            let rect = ui.max_rect();
            let (left, right) = match direction {
                TextDirection::Ltr => (indent, end_indent),
                TextDirection::Rtl => (end_indent, indent),
            };
            let start = rect.left() + left.min(rect.width());
            let end = rect.right() - right.min(rect.width());
            if end >= start {
                let y = rect.center().y;
                if let Some(radius) = radius {
                    ui.painter().rect_filled(
                        egui::Rect::from_min_max(
                            egui::pos2(start, y - thickness / 2.0),
                            egui::pos2(end, y + thickness / 2.0),
                        ),
                        egui::CornerRadius::same(radius),
                        color,
                    );
                } else {
                    ui.painter().line_segment(
                        [egui::pos2(start, y), egui::pos2(end, y)],
                        Stroke::new(thickness, color),
                    );
                }
            }
        })
    }
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}

/// A thin vertical line with configurable width, thickness and insets.
pub struct VerticalDivider {
    width: Option<f32>,
    thickness: Option<f32>,
    indent: Option<f32>,
    end_indent: Option<f32>,
    color: Option<Color32>,
    radius: Option<u8>,
    theme: Option<ThemeData>,
}

impl VerticalDivider {
    pub fn new() -> Self {
        Self {
            width: None,
            thickness: None,
            indent: None,
            end_indent: None,
            color: None,
            radius: None,
            theme: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = Some(thickness);
        self
    }
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = Some(indent);
        self
    }
    pub fn end_indent(mut self, end_indent: f32) -> Self {
        self.end_indent = Some(end_indent);
        self
    }
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    pub fn radius(mut self, radius: u8) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn theme(mut self, theme: ThemeData) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn into_widget(self) -> Result<Widget, &'static str> {
        validate(
            self.width.unwrap_or(16.0),
            self.thickness.unwrap_or(1.0),
            self.indent.unwrap_or(0.0),
            self.end_indent.unwrap_or(0.0),
        )?;
        Ok(Widget::stateless(self))
    }
}

impl StatelessWidget for VerticalDivider {
    fn build(&self, context: &BuildContext) -> Widget {
        let color = resolve_color(context, self.theme.as_ref(), self.color);
        let radius = resolve_radius(context, self.theme.as_ref(), self.radius);
        let (width, thickness, indent, end_indent) = (
            resolve_metric(
                context,
                self.theme.as_ref(),
                self.width,
                |data| data.space,
                16.0,
            ),
            resolve_metric(
                context,
                self.theme.as_ref(),
                self.thickness,
                |data| data.thickness,
                default_thickness(context, self.theme.as_ref()),
            ),
            resolve_metric(
                context,
                self.theme.as_ref(),
                self.indent,
                |data| data.indent,
                0.0,
            ),
            resolve_metric(
                context,
                self.theme.as_ref(),
                self.end_indent,
                |data| data.end_indent,
                0.0,
            ),
        );
        Widget::leaf(egui::vec2(width, 0.0), move |ui| {
            let thickness = if thickness == 0.0 {
                1.0 / ui.ctx().pixels_per_point()
            } else {
                thickness
            };
            let rect = ui.max_rect();
            let start = rect.top() + indent.min(rect.height());
            let end = rect.bottom() - end_indent.min(rect.height());
            if end >= start {
                let x = rect.center().x;
                if let Some(radius) = radius {
                    ui.painter().rect_filled(
                        egui::Rect::from_min_max(
                            egui::pos2(x - thickness / 2.0, start),
                            egui::pos2(x + thickness / 2.0, end),
                        ),
                        egui::CornerRadius::same(radius),
                        color,
                    );
                } else {
                    ui.painter().line_segment(
                        [egui::pos2(x, start), egui::pos2(x, end)],
                        Stroke::new(thickness, color),
                    );
                }
            }
        })
    }
}

impl Default for VerticalDivider {
    fn default() -> Self {
        Self::new()
    }
}

fn validate(extent: f32, thickness: f32, indent: f32, end_indent: f32) -> Result<(), &'static str> {
    if !extent.is_finite()
        || extent < 0.0
        || !thickness.is_finite()
        || thickness < 0.0
        || !indent.is_finite()
        || indent < 0.0
        || !end_indent.is_finite()
        || end_indent < 0.0
    {
        return Err("Material divider dimensions must be finite and nonnegative");
    }
    Ok(())
}
