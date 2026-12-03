//! Shared text-dependent sizing for equal-width segmented controls.
use crate::{
    egui::{self, Color32, FontId, Vec2},
    element::{BuildContext, RenderBox, RenderContext, RenderObjectWidget, Widget},
    layout::{
        Baselines, BoxChildren, BoxConstraints, BoxGeometry, BoxQueries, Clip, IntrinsicDimension,
        LayoutError, TextBaseline,
    },
    text::{DefaultTextStyle, PlatformTextScale},
};

pub(super) fn font_size(context: &BuildContext) -> f32 {
    let local = DefaultTextStyle::of(context)
        .expect("segmented control resolves text scale during build")
        .scale;
    let platform = PlatformTextScale::of(context)
        .expect("segmented control resolves platform text scale during build");
    platform.scale(local.scale(13.0))
}

#[derive(Clone)]
struct SegmentSize {
    labels: Vec<String>,
    font_size: f32,
    preferred: Vec2,
}

pub(super) fn sized(labels: Vec<String>, font_size: f32, preferred: Vec2, child: Widget) -> Widget {
    Widget::render_object(
        SegmentSize {
            labels,
            font_size,
            preferred,
        },
        vec![child],
    )
}

/// Clip one option independently so constrained text cannot cover its neighbor.
pub(super) fn clip_option(child: Widget) -> Widget {
    Widget::render_object(OptionClip, vec![child])
}

#[derive(Clone, Copy)]
struct OptionClip;
impl RenderObjectWidget for OptionClip {
    type Object = Self;
    fn create_render_object(&self, _: &RenderContext) -> Self {
        *self
    }
    fn update_render_object(&self, _: &mut Self, _: &RenderContext) {}
}
impl RenderBox for OptionClip {
    fn dry_layout(
        &self,
        c: BoxConstraints,
        children: &BoxQueries<'_>,
    ) -> Result<Vec2, LayoutError> {
        children.dry_layout(0, c)
    }
    fn intrinsic(
        &self,
        d: IntrinsicDimension,
        extent: f32,
        children: &BoxQueries<'_>,
    ) -> Result<f32, LayoutError> {
        children.intrinsic(0, d, extent)
    }
    fn dry_baseline(
        &self,
        c: BoxConstraints,
        k: TextBaseline,
        children: &BoxQueries<'_>,
    ) -> Result<Option<f32>, LayoutError> {
        children.dry_baseline(0, c, k)
    }
    fn layout(
        &mut self,
        c: BoxConstraints,
        children: &mut BoxChildren<'_>,
        _: &RenderContext,
    ) -> Result<BoxGeometry, LayoutError> {
        let size = children.layout(0, c)?;
        let mut geometry = BoxGeometry::new(size);
        geometry.clip = Clip::HardEdge;
        geometry.baselines = Baselines {
            alphabetic: children.baseline(0, TextBaseline::Alphabetic, true)?,
            ideographic: children.baseline(0, TextBaseline::Ideographic, true)?,
        };
        children.place(0, Vec2::ZERO)?;
        Ok(geometry)
    }
}

struct SegmentSizeRender {
    config: SegmentSize,
    context: egui::Context,
}
impl SegmentSizeRender {
    fn preferred_size(&self) -> Result<Vec2, LayoutError> {
        if !self.config.font_size.is_finite() || self.config.font_size <= 0.0 {
            return Err(LayoutError::InvalidSize);
        }
        let mut widest = 0.0_f32;
        let mut tallest = 0.0_f32;
        self.context.fonts_mut(|fonts| {
            for label in &self.config.labels {
                let size = fonts
                    .layout_no_wrap(
                        label.clone(),
                        FontId::proportional(self.config.font_size),
                        Color32::WHITE,
                    )
                    .size();
                widest = widest.max(size.x);
                tallest = tallest.max(size.y);
            }
        });
        let width = (f64::from(widest) + 24.0) * self.config.labels.len() as f64;
        let height = f64::from(tallest) + 16.0;
        if !width.is_finite()
            || width > f64::from(f32::MAX)
            || !height.is_finite()
            || height > f64::from(f32::MAX)
            || !self.config.preferred.is_finite()
        {
            return Err(LayoutError::InvalidSize);
        }
        Ok(egui::vec2(
            self.config.preferred.x.max(width as f32),
            self.config.preferred.y.max(height as f32),
        ))
    }
    fn validate(&self, count: usize) -> Result<(), LayoutError> {
        if count == 1 {
            Ok(())
        } else {
            Err(LayoutError::InvalidConfiguration(
                "segmented control requires one child",
            ))
        }
    }
}
impl RenderObjectWidget for SegmentSize {
    type Object = SegmentSizeRender;
    fn create_render_object(&self, context: &RenderContext) -> Self::Object {
        SegmentSizeRender {
            config: self.clone(),
            context: context.egui().clone(),
        }
    }
    fn update_render_object(&self, object: &mut Self::Object, _: &RenderContext) {
        object.config = self.clone();
    }
}
impl RenderBox for SegmentSizeRender {
    fn dry_layout(
        &self,
        constraints: BoxConstraints,
        children: &BoxQueries<'_>,
    ) -> Result<Vec2, LayoutError> {
        self.validate(children.len())?;
        constraints.constrain(self.preferred_size()?)
    }
    fn intrinsic(
        &self,
        dimension: IntrinsicDimension,
        _: f32,
        children: &BoxQueries<'_>,
    ) -> Result<f32, LayoutError> {
        self.validate(children.len())?;
        let size = self.preferred_size()?;
        Ok(match dimension {
            IntrinsicDimension::MinWidth | IntrinsicDimension::MaxWidth => size.x,
            _ => size.y,
        })
    }
    fn dry_baseline(
        &self,
        constraints: BoxConstraints,
        kind: TextBaseline,
        children: &BoxQueries<'_>,
    ) -> Result<Option<f32>, LayoutError> {
        self.validate(children.len())?;
        children.dry_baseline(
            0,
            BoxConstraints::tight(constraints.constrain(self.preferred_size()?)?)?,
            kind,
        )
    }
    fn layout(
        &mut self,
        constraints: BoxConstraints,
        children: &mut BoxChildren<'_>,
        _: &RenderContext,
    ) -> Result<BoxGeometry, LayoutError> {
        self.validate(children.len())?;
        let size = constraints.constrain(self.preferred_size()?)?;
        children.layout(0, BoxConstraints::tight(size)?)?;
        children.place(0, Vec2::ZERO)?;
        let mut geometry = BoxGeometry::new(size);
        geometry.clip = Clip::HardEdge;
        geometry.baselines = Baselines {
            alphabetic: children.baseline(0, TextBaseline::Alphabetic, true)?,
            ideographic: children.baseline(0, TextBaseline::Ideographic, true)?,
        };
        Ok(geometry)
    }
}
