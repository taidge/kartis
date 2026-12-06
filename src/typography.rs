//! Shared, bounded font selection for chart text and renderer-independent measurement.
//!
//! A named family is a CSS string, distinct from a generic family. Font data and
//! native face selection remain explicit application resources.
use std::borrow::Cow;
use std::collections::BTreeMap;

use glory::style::Color;
pub use glory::style::Family as FontFamily;

use crate::scene::ensure;
use crate::{Label, MAX_MARKS, Result};

/// Native glyph stroke, painted after the label fill with round joins.
/// Width is the full centered stroke width in Scene units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LabelStroke {
    pub color: Color,
    pub width: f64,
}
impl LabelStroke {
    pub fn validate(self) -> Result<()> {
        ensure(
            self.width.is_finite() && (0.0..=4096.0).contains(&self.width),
            "invalid label stroke width",
        )
    }
}

/// Explicit single-line whitespace behavior. Legacy leaves each host's old
/// behavior unchanged; Preserve retains spaces and maps each line/control
/// separator to one space, matching the existing native shaper's normalization.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelWhitespace {
    #[default]
    Legacy,
    Preserve,
}

impl LabelWhitespace {
    pub(crate) fn measurement_signature(self, font: &ResolvedFont) -> String {
        match self {
            Self::Legacy => font.signature(),
            Self::Preserve => format!("preserve:{}", font.signature()),
        }
    }

    pub fn normalize(self, text: &str) -> Cow<'_, str> {
        let separator = |c| {
            matches!(
                c,
                '\t' | '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
            )
        };
        if self == Self::Legacy || !text.chars().any(separator) {
            Cow::Borrowed(text)
        } else {
            Cow::Owned(
                text.chars()
                    .map(|c| if separator(c) { ' ' } else { c })
                    .collect(),
            )
        }
    }

    pub fn drawable_label(self, label: &Label) -> Cow<'_, Label> {
        match self.normalize(&label.text) {
            Cow::Borrowed(_) => Cow::Borrowed(label),
            Cow::Owned(text) => {
                let mut drawable = label.clone();
                drawable.text = text;
                Cow::Owned(drawable)
            }
        }
    }
}

/// Optional declarations, inherited independently for family and weight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FontOptions {
    pub family: Option<Vec<FontFamily>>,
    /// Absolute CSS weight, including fractional variable-font weights.
    pub weight: Option<f64>,
}

impl FontOptions {
    pub fn is_empty(&self) -> bool {
        self.family.is_none() && self.weight.is_none()
    }

    pub fn validate(&self) -> Result<()> {
        if let Some(family) = &self.family {
            validate_families(family)?;
        }
        ensure(
            self.weight
                .is_none_or(|weight| weight.is_finite() && (1.0..=1000.0).contains(&weight)),
            "font weight must be finite and in 1..=1000",
        )
    }

    /// Resolve declarations over an already resolved parent. Validate before
    /// publishing the resulting font to a host or measuring with it.
    pub fn resolve(&self, parent: &ResolvedFont) -> ResolvedFont {
        ResolvedFont {
            family: self.family.clone().unwrap_or_else(|| parent.family.clone()),
            weight: self.weight.unwrap_or(parent.weight),
        }
    }

    /// Overlay this declaration on an optional parent without losing whether
    /// the application actually requested a font.
    pub fn inherit(&self, parent: &Self) -> Self {
        Self {
            family: self.family.clone().or_else(|| parent.family.clone()),
            weight: self.weight.or(parent.weight),
        }
    }
}

/// The identical family list and weight supplied to drawing and measurement.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFont {
    pub family: Vec<FontFamily>,
    pub weight: f64,
}

impl Default for ResolvedFont {
    fn default() -> Self {
        Self {
            family: vec![FontFamily::Sans],
            weight: 400.0,
        }
    }
}

impl ResolvedFont {
    pub fn validate(&self) -> Result<()> {
        validate_families(&self.family)?;
        ensure(
            self.weight.is_finite() && (1.0..=1000.0).contains(&self.weight),
            "font weight must be finite and in 1..=1000",
        )
    }

    /// CSS family list. Named faces are always quoted and escaped, including
    /// names which happen to be spelled like a generic family.
    pub fn css_family(&self) -> String {
        self.family
            .iter()
            .map(|family| match family {
                FontFamily::Named(name) => {
                    let mut quoted = String::with_capacity(name.len() + 2);
                    quoted.push('"');
                    for ch in name.chars() {
                        if matches!(ch, '"' | '\\') {
                            quoted.push('\\');
                        }
                        quoted.push(ch);
                    }
                    quoted.push('"');
                    quoted
                }
                FontFamily::Serif => "serif".into(),
                FontFamily::Sans => "sans-serif".into(),
                FontFamily::Mono => "monospace".into(),
                FontFamily::System => "system-ui".into(),
                FontFamily::Cursive => "cursive".into(),
                FontFamily::Fantasy => "fantasy".into(),
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Canvas font shorthand. The ordinary 400 weight may be omitted without
    /// changing its meaning, preserving the existing default font string.
    pub fn canvas_font(&self, size: f64) -> String {
        if self.weight == 400.0 {
            format!("{size}px {}", self.css_family())
        } else {
            format!("{} {size}px {}", self.weight, self.css_family())
        }
    }

    /// Bounded, lossless font component for measured-layout signatures. CSS
    /// quoting preserves printable Unicode directly, avoiding Debug's expanded
    /// escapes for format/private-use characters in otherwise legal face names.
    pub(crate) fn signature(&self) -> String {
        let families = self.css_family();
        format!(
            "{}:{families}:{:016x}",
            families.len(),
            self.weight.to_bits()
        )
    }
}

fn validate_families(families: &[FontFamily]) -> Result<()> {
    ensure(
        !families.is_empty() && families.len() <= 16,
        "font family list must contain 1..=16 entries",
    )?;
    let mut bytes = 0;
    for family in families {
        if let FontFamily::Named(name) = family {
            ensure(
                !name.trim().is_empty() && name.len() <= 256 && !name.chars().any(char::is_control),
                "named font family must contain 1..=256 bytes without controls",
            )?;
            bytes += name.len();
        }
    }
    ensure(bytes <= 2048, "font family name budget exceeded")
}

/// Root SVG and host text directionality. Default preserves legacy `"ltr"`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SceneTextDirection {
    #[default]
    Ltr,
    Rtl,
    Auto,
}

impl SceneTextDirection {
    /// Root `<svg direction="...">` keyword. CSS/SVG `direction` accepts only
    /// `ltr` or `rtl`; `Auto` keeps the root at `ltr` and resolves per `<text>`.
    pub fn root_css_value(self) -> &'static str {
        match self {
            Self::Ltr | Self::Auto => "ltr",
            Self::Rtl => "rtl",
        }
    }

    /// Resolve a valid CSS/SVG `direction` (`"ltr"` or `"rtl"`) for one label
    /// using UAX #9 P2/P3 first-strong detection outside directional isolates.
    pub fn resolve_for_text(self, text: &str) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
            Self::Auto => first_strong_direction(text),
        }
    }
}

fn first_strong_direction(text: &str) -> &'static str {
    let mut isolate_depth = 0usize;
    for ch in text.chars() {
        match ch {
            '\u{2066}'..='\u{2068}' => isolate_depth += 1,
            '\u{2069}' => isolate_depth = isolate_depth.saturating_sub(1),
            _ if isolate_depth == 0 => {
                if let Some(dir) = strong_char_direction(ch) {
                    return dir;
                }
            }
            _ => {}
        }
    }
    "ltr"
}

#[cfg(feature = "raster-bidi")]
fn strong_char_direction(ch: char) -> Option<&'static str> {
    use unicode_bidi::{BidiClass, bidi_class};
    match bidi_class(ch) {
        BidiClass::R | BidiClass::AL => Some("rtl"),
        BidiClass::L => Some("ltr"),
        _ => None,
    }
}

#[cfg(not(feature = "raster-bidi"))]
fn strong_char_direction(ch: char) -> Option<&'static str> {
    const RTL_RANGES: &[(u32, u32)] = &[
        (0x05BE, 0x05BE),
        (0x05C0, 0x05C0),
        (0x05C3, 0x05C3),
        (0x05C6, 0x05C6),
        (0x05D0, 0x05EA),
        (0x05EF, 0x05F4),
        (0x0608, 0x0608),
        (0x060B, 0x060B),
        (0x060D, 0x060D),
        (0x061B, 0x064A),
        (0x066D, 0x066F),
        (0x0671, 0x06D5),
        (0x06E5, 0x06E6),
        (0x06EE, 0x06EF),
        (0x06FA, 0x070D),
        (0x070F, 0x0710),
        (0x0712, 0x072F),
        (0x074D, 0x07A5),
        (0x07B1, 0x07B1),
        (0x07C0, 0x07EA),
        (0x07F4, 0x07F5),
        (0x07FA, 0x07FA),
        (0x07FE, 0x0815),
        (0x081A, 0x081A),
        (0x0824, 0x0824),
        (0x0828, 0x0828),
        (0x0830, 0x083E),
        (0x0840, 0x0858),
        (0x085E, 0x085E),
        (0x0860, 0x086A),
        (0x0870, 0x088E),
        (0x08A0, 0x08C9),
        (0x200F, 0x200F),
        (0xFB1D, 0xFB1D),
        (0xFB1F, 0xFB28),
        (0xFB2A, 0xFB36),
        (0xFB38, 0xFB3C),
        (0xFB3E, 0xFB3E),
        (0xFB40, 0xFB41),
        (0xFB43, 0xFB44),
        (0xFB46, 0xFBC2),
        (0xFBD3, 0xFD3D),
        (0xFD50, 0xFD8F),
        (0xFD92, 0xFDC7),
        (0xFDF0, 0xFDFC),
        (0xFE70, 0xFE74),
        (0xFE76, 0xFEFC),
        (0x10800, 0x10805),
        (0x10808, 0x10808),
        (0x1080A, 0x10835),
        (0x10837, 0x10838),
        (0x1083C, 0x1083C),
        (0x1083F, 0x10855),
        (0x10857, 0x1089E),
        (0x108A7, 0x108AF),
        (0x108E0, 0x108F2),
        (0x108F4, 0x108F5),
        (0x108FB, 0x1091B),
        (0x10920, 0x10939),
        (0x1093F, 0x1093F),
        (0x10980, 0x109B7),
        (0x109BC, 0x109CF),
        (0x109D2, 0x10A00),
        (0x10A10, 0x10A13),
        (0x10A15, 0x10A17),
        (0x10A19, 0x10A35),
        (0x10A40, 0x10A48),
        (0x10A50, 0x10A58),
        (0x10A60, 0x10A9F),
        (0x10AC0, 0x10AE4),
        (0x10AEB, 0x10AF6),
        (0x10B00, 0x10B35),
        (0x10B40, 0x10B55),
        (0x10B58, 0x10B72),
        (0x10B78, 0x10B91),
        (0x10B99, 0x10B9C),
        (0x10BA9, 0x10BAF),
        (0x10C00, 0x10C48),
        (0x10C80, 0x10CB2),
        (0x10CC0, 0x10CF2),
        (0x10CFA, 0x10D23),
        (0x10D4A, 0x10D65),
        (0x10D6F, 0x10D85),
        (0x10D8E, 0x10D8F),
        (0x10E80, 0x10EA9),
        (0x10EAD, 0x10EAD),
        (0x10EB0, 0x10EB1),
        (0x10EC2, 0x10EC4),
        (0x10F00, 0x10F27),
        (0x10F30, 0x10F45),
        (0x10F51, 0x10F59),
        (0x10F70, 0x10F81),
        (0x10F86, 0x10F89),
        (0x10FB0, 0x10FCB),
        (0x10FE0, 0x10FF6),
        (0x1E800, 0x1E8C4),
        (0x1E8C7, 0x1E8CF),
        (0x1E900, 0x1E943),
        (0x1E94B, 0x1E94B),
        (0x1E950, 0x1E959),
        (0x1E95E, 0x1E95F),
        (0x1EC71, 0x1ECB4),
        (0x1ED01, 0x1ED3D),
        (0x1EE00, 0x1EE03),
        (0x1EE05, 0x1EE1F),
        (0x1EE21, 0x1EE22),
        (0x1EE24, 0x1EE24),
        (0x1EE27, 0x1EE27),
        (0x1EE29, 0x1EE32),
        (0x1EE34, 0x1EE37),
        (0x1EE39, 0x1EE39),
        (0x1EE3B, 0x1EE3B),
        (0x1EE42, 0x1EE42),
        (0x1EE47, 0x1EE47),
        (0x1EE49, 0x1EE49),
        (0x1EE4B, 0x1EE4B),
        (0x1EE4D, 0x1EE4F),
        (0x1EE51, 0x1EE52),
        (0x1EE54, 0x1EE54),
        (0x1EE57, 0x1EE57),
        (0x1EE59, 0x1EE59),
        (0x1EE5B, 0x1EE5B),
        (0x1EE5D, 0x1EE5D),
        (0x1EE5F, 0x1EE5F),
        (0x1EE61, 0x1EE62),
        (0x1EE64, 0x1EE64),
        (0x1EE67, 0x1EE6A),
        (0x1EE6C, 0x1EE72),
        (0x1EE74, 0x1EE77),
        (0x1EE79, 0x1EE7C),
        (0x1EE7E, 0x1EE7E),
        (0x1EE80, 0x1EE89),
        (0x1EE8B, 0x1EE9B),
        (0x1EEA1, 0x1EEA3),
        (0x1EEA5, 0x1EEA9),
        (0x1EEAB, 0x1EEBB),
    ];
    let cp = ch as u32;
    if RTL_RANGES
        .binary_search_by(|&(lo, hi)| {
            if cp < lo {
                std::cmp::Ordering::Greater
            } else if cp > hi {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
    {
        return Some("rtl");
    }
    if ch == '\u{200E}'
        || (ch.is_alphabetic()
            && !matches!(
                cp,
                0x02B9..=0x02BA
                    | 0x02C6..=0x02CF
                    | 0x02EC
                    | 0x0374
                    | 0x2E2F
                    | 0xA67F
                    | 0xA717..=0xA71F
                    | 0xA788
            ))
    {
        return Some("ltr");
    }
    None
}

/// Font declarations travel with a Scene, including retained updates, exports,
/// hiding and animation. Label keys refer to the corresponding Scene label slot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneTypography {
    pub direction: SceneTextDirection,
    pub default: FontOptions,
    pub labels: BTreeMap<usize, FontOptions>,
    /// Sparse opt-in label modes; absent slots retain legacy host behavior.
    pub label_whitespace: BTreeMap<usize, LabelWhitespace>,
    /// Sparse native glyph strokes; absent slots retain their original paint.
    pub label_strokes: BTreeMap<usize, LabelStroke>,
    pub legend: FontOptions,
    pub tooltip: FontOptions,
}

impl SceneTypography {
    pub fn validate(&self, label_count: usize) -> Result<()> {
        self.default.validate()?;
        self.legend.validate()?;
        self.tooltip.validate()?;
        ensure(
            self.labels.len() <= label_count && self.labels.len() <= MAX_MARKS,
            "label font budget exceeded",
        )?;
        for (index, font) in &self.labels {
            ensure(*index < label_count, "label font references an absent slot")?;
            font.validate()?;
        }
        ensure(
            self.label_strokes.len() <= label_count && self.label_strokes.len() <= MAX_MARKS,
            "label stroke budget exceeded",
        )?;
        for (&index, stroke) in &self.label_strokes {
            ensure(
                index < label_count,
                "label stroke references an absent slot",
            )?;
            stroke.validate()?;
        }
        ensure(
            self.label_whitespace.len() <= label_count && self.label_whitespace.len() <= MAX_MARKS,
            "label whitespace budget exceeded",
        )?;
        ensure(
            self.label_whitespace
                .keys()
                .all(|index| *index < label_count),
            "label whitespace references an absent slot",
        )?;
        Ok(())
    }

    pub fn label_whitespace(&self, index: usize) -> LabelWhitespace {
        self.label_whitespace
            .get(&index)
            .copied()
            .unwrap_or_default()
    }

    pub fn drawable_label<'a>(&self, index: usize, label: &'a Label) -> Cow<'a, Label> {
        self.label_whitespace(index).drawable_label(label)
    }

    pub fn label_options(&self, index: usize) -> FontOptions {
        self.labels
            .get(&index)
            .map_or_else(|| self.default.clone(), |font| font.inherit(&self.default))
    }

    /// False allows existing explicit-byte raster registries to retain their
    /// registration-order fallback when no font declaration was authored.
    pub fn has_label_font(&self, index: usize) -> bool {
        !self.default.is_empty() || self.labels.get(&index).is_some_and(|font| !font.is_empty())
    }

    pub fn label_font(&self, index: usize) -> ResolvedFont {
        self.label_options(index).resolve(&ResolvedFont::default())
    }

    /// Role inheritance is local declarations, then Scene role declarations,
    /// then Scene default declarations, then the legacy presentation weight.
    pub fn legend_font(&self, local: &FontOptions, legacy_weight: f64) -> ResolvedFont {
        self.role_font(&self.legend, local, legacy_weight)
    }

    pub fn tooltip_font(&self, local: &FontOptions, legacy_weight: f64) -> ResolvedFont {
        self.role_font(&self.tooltip, local, legacy_weight)
    }

    fn role_font(
        &self,
        role: &FontOptions,
        local: &FontOptions,
        legacy_weight: f64,
    ) -> ResolvedFont {
        local
            .inherit(&role.inherit(&self.default))
            .resolve(&ResolvedFont {
                weight: legacy_weight,
                ..ResolvedFont::default()
            })
    }

    /// Remap surviving labels after filtering, expansion, or removal. The map
    /// is from old slots to new slots; declarations for removed labels disappear.
    pub fn remap_labels(&mut self, slots: &BTreeMap<usize, usize>) {
        self.label_strokes = self
            .label_strokes
            .iter()
            .filter_map(|(old, stroke)| slots.get(old).map(|new| (*new, *stroke)))
            .collect();
        self.labels = self
            .labels
            .iter()
            .filter_map(|(old, font)| slots.get(old).map(|new| (*new, font.clone())))
            .collect();
        self.label_whitespace = self
            .label_whitespace
            .iter()
            .filter_map(|(old, mode)| slots.get(old).map(|new| (*new, *mode)))
            .collect();
    }
}
