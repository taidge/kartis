//! Shared chart text style descriptors across Cartesian, radial, and grid layouts.
use glory_style::Color;
use glory_style::graphic::GraphicPoint;

use crate::scene::{ChartConfig, Label, Result, TextAnchor, ensure};

pub(crate) struct LabelPosition(pub [f64; 2]);

impl From<[f64; 2]> for LabelPosition {
    fn from(value: [f64; 2]) -> Self {
        Self(value)
    }
}

impl From<GraphicPoint> for LabelPosition {
    fn from(point: GraphicPoint) -> Self {
        Self([point.x, point.y])
    }
}

/// Shared optional color, font size, and rotation for chart value/axis/slice labels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartTextStyle {
    pub color: Option<Color>,
    pub size: Option<f64>,
    /// Degrees clockwise about the label's own anchor.
    pub rotation: f64,
}

impl ChartTextStyle {
    pub fn validate(&self) -> Result<()> {
        ensure(
            self.size
                .is_none_or(|v| v.is_finite() && (1. ..=256.).contains(&v))
                && self.rotation.is_finite()
                && (-360. ..=360.).contains(&self.rotation),
            "invalid chart text style",
        )
    }

    pub fn color(&self, config: &ChartConfig) -> Color {
        self.color.unwrap_or(config.theme.text)
    }

    pub fn size(&self, config: &ChartConfig) -> f64 {
        self.size.unwrap_or(config.theme.font_size)
    }

    pub(crate) fn label(
        &self,
        config: &ChartConfig,
        position: impl Into<LabelPosition>,
        text: String,
        anchor: TextAnchor,
    ) -> Label {
        let LabelPosition([x, y]) = position.into();
        Label {
            x,
            y,
            text,
            color: self.color(config),
            size: self.size(config),
            anchor,
            rotation: self.rotation,
        }
    }
}

/// Shared optional color and font size for unrotated chart labels and captions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnrotatedTextStyle {
    pub color: Option<Color>,
    pub size: Option<f64>,
}

impl UnrotatedTextStyle {
    pub fn validate(&self) -> Result<()> {
        ensure(
            self.size
                .is_none_or(|v| v.is_finite() && (1. ..=256.).contains(&v)),
            "invalid chart text size",
        )
    }

    pub fn color(&self, config: &ChartConfig) -> Color {
        self.color.unwrap_or(config.theme.text)
    }

    pub fn size(&self, config: &ChartConfig) -> f64 {
        self.size.unwrap_or(config.theme.font_size)
    }
}
