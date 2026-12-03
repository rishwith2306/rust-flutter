//! Text-dependent Material control sizing, deferred until the layout phase.
use crate::{
    egui::{self, Color32, FontId, Vec2},
    element::{BuildContext, RenderBox, RenderContext, RenderObjectWidget, Widget},
    layout::{
        Baselines, BoxChildren, BoxConstraints, BoxGeometry, BoxQueries, Clip, IntrinsicDimension,
        LayoutError, TextBaseline,
    },
    text::{DefaultTextStyle, PlatformTextScale},
};

#[derive(Clone)]
struct ChipSize {
    label: String,
    min_size: Vec2,
    font_size: f32,
}

pub(super) fn font_size(context: &BuildContext) -> f32 {
    let defaults =
        DefaultTextStyle::of(context).expect("Material control resolves text scale during build");
    let platform = PlatformTextScale::of(context)
        .expect("Material control resolves platform text scale during build");
    platform.scale(defaults.scale.scale(14.0))
}

pub(super) fn sized_chip(label: String, min_width: f32, font_size: f32, child: Widget) -> Widget {
    sized_control(label, egui::vec2(min_width, 32.0), font_size, child)
}

pub(super) fn sized_control(
    label: String,
    min_size: Vec2,
    font_size: f32,
    child: Widget,
) -> Widget {
    Widget::render_object(
        ChipSize {
            label,
            min_size,
            font_size,
        },
        vec![child],
    )
}

struct ChipSizeRender {
    config: ChipSize,
    context: egui::Context,
}

impl ChipSizeRender {
    fn preferred_size(&self) -> Result<Vec2, LayoutError> {
        if !self.config.font_size.is_finite()
            || self.config.font_size <= 0.0
            || !self.config.min_size.is_finite()
            || self.config.min_size.x < 0.0
            || self.config.min_size.y < 0.0
        {
            return Err(LayoutError::InvalidSize);
        }
        let text_size = self.context.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(
                    self.config.label.clone(),
                    FontId::proportional(self.config.font_size),
                    Color32::WHITE,
                )
                .size()
        });
        let size = egui::vec2(
            (text_size.x + 24.0).max(self.config.min_size.x),
            (text_size.y + 16.0).max(self.config.min_size.y),
        );
        if size.is_finite() {
            Ok(size)
        } else {
            Err(LayoutError::InvalidSize)
        }
    }

    fn validate(&self, children: usize) -> Result<(), LayoutError> {
        if children == 1 {
            Ok(())
        } else {
            Err(LayoutError::InvalidConfiguration(
                "Material control sizing requires one child",
            ))
        }
    }
}

impl RenderObjectWidget for ChipSize {
    type Object = ChipSizeRender;
    fn create_render_object(&self, ctx: &RenderContext) -> Self::Object {
        ChipSizeRender {
            config: self.clone(),
            context: ctx.egui().clone(),
        }
    }
    fn update_render_object(&self, object: &mut Self::Object, _: &RenderContext) {
        object.config = self.clone();
    }
}

impl RenderBox for ChipSizeRender {
    fn dry_layout(
        &self,
        c: BoxConstraints,
        children: &BoxQueries<'_>,
    ) -> Result<Vec2, LayoutError> {
        self.validate(children.len())?;
        c.constrain(self.preferred_size()?)
    }
    fn intrinsic(
        &self,
        d: IntrinsicDimension,
        _: f32,
        children: &BoxQueries<'_>,
    ) -> Result<f32, LayoutError> {
        self.validate(children.len())?;
        let size = self.preferred_size()?;
        Ok(match d {
            IntrinsicDimension::MinWidth | IntrinsicDimension::MaxWidth => size.x,
            _ => size.y,
        })
    }
    fn dry_baseline(
        &self,
        c: BoxConstraints,
        k: TextBaseline,
        children: &BoxQueries<'_>,
    ) -> Result<Option<f32>, LayoutError> {
        self.validate(children.len())?;
        children.dry_baseline(
            0,
            BoxConstraints::tight(c.constrain(self.preferred_size()?)?)?,
            k,
        )
    }
    fn layout(
        &mut self,
        c: BoxConstraints,
        children: &mut BoxChildren<'_>,
        _: &RenderContext,
    ) -> Result<BoxGeometry, LayoutError> {
        self.validate(children.len())?;
        let preferred = self.preferred_size()?;
        let size = c.constrain(preferred)?;
        children.layout(0, BoxConstraints::tight(size)?)?;
        children.place(0, Vec2::ZERO)?;
        let mut geometry = BoxGeometry::new(size);
        if size.x < preferred.x || size.y < preferred.y {
            geometry.clip = Clip::HardEdge;
        }
        geometry.baselines = Baselines {
            alphabetic: children.baseline(0, TextBaseline::Alphabetic, true)?,
            ideographic: children.baseline(0, TextBaseline::Ideographic, true)?,
        };
        Ok(geometry)
    }
}
