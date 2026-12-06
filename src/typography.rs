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
    table_strong_char_direction(ch)
}

#[cfg(any(test, not(feature = "raster-bidi")))]
fn table_strong_char_direction(ch: char) -> Option<&'static str> {
    const NON_LTR_BIDI_RANGES: &[u64] = &[
        0x00000000080,
        0x00016C000C0,
        0x0001EC00152,
        0x0002AC00168,
        0x0002D800172,
        0x0002EC0017E,
        0x00035C001AE,
        0x0003DC001EE,
        0x000AE400574,
        0x000B080059E,
        0x000B48005BE,
        0x000B94005DA,
        0x000BBC006DE,
        0x000DD0006EA,
        0x000DF8006FC,
        0x000E100070A,
        0x000E1C0070E,
        0x000FD8007EC,
        0x00120C00912,
        0x00162800B14,
        0x00163400B1E,
        0x00164000B21,
        0x00164400B7A,
        0x0016F800B7D,
        0x0016FC00B7E,
        0x00170000B81,
        0x00170400B84,
        0x00170C00B87,
        0x00171000B8A,
        0x00171800B8D,
        0x00171C00B8E,
        0x00172000BFF,
        0x00180000C0E,
        0x00182000C11,
        0x00182400C14,
        0x00182C00C17,
        0x00183000C18,
        0x00183400C1B,
        0x00183800C34,
        0x00186C00C95,
        0x00192C00CD8,
        0x0019B400CDF,
        0x0019C000CE0,
        0x0019C400DAB,
        0x001B5800DC8,
        0x001B9400DCD,
        0x001B9C00DDA,
        0x001BB800DDF,
        0x001BC000DF2,
        0x001BE800E21,
        0x001C4400E22,
        0x001C4800E5F,
        0x001CC000E94,
        0x001D2C00F4B,
        0x001E9800F60,
        0x001EC400FD5,
        0x001FAC00FE6,
        0x001FD000FEB,
        0x001FD800FF2,
        0x001FE800FF9,
        0x001FF400FFA,
        0x001FF80102B,
        0x00205801032,
        0x00206801035,
        0x00206C01046,
        0x00209001049,
        0x0020940104E,
        0x0020A001051,
        0x0020A40105A,
        0x0020B8010B1,
        0x002164010B6,
        0x0021700111F,
        0x00224001122,
        0x0022480112D,
        0x00225C0113E,
        0x00228001193,
        0x00232801204,
        0x0024E801274,
        0x0024F001278,
        0x00250401290,
        0x0025340129A,
        0x002544012AE,
        0x002588012C6,
        0x00260401302,
        0x0026F001378,
        0x00270401388,
        0x0027340139A,
        0x002788013C6,
        0x0027C8013E6,
        0x0027EC013F6,
        0x0027F8013FC,
        0x00280401404,
        0x0028F001478,
        0x00290401484,
        0x00291C01490,
        0x00292C0149A,
        0x002944014A2,
        0x0029C0014E2,
        0x0029D4014EA,
        0x002A0401504,
        0x002AF001578,
        0x002B040158A,
        0x002B1C01590,
        0x002B340159A,
        0x002B88015C6,
        0x002BC4015E2,
        0x002BE8015FE,
        0x002C0401602,
        0x002CF001678,
        0x002CFC0167E,
        0x002D0401688,
        0x002D340169A,
        0x002D54016AC,
        0x002D88016C6,
        0x002E0801704,
        0x002F0001780,
        0x002F340179A,
        0x002FCC017F4,
        0x00300001800,
        0x00301001808,
        0x0030F001878,
        0x0030F801880,
        0x00311801890,
        0x0031280189A,
        0x003154018AC,
        0x003188018C6,
        0x0031E0018FC,
        0x00320401902,
        0x0032F001978,
        0x0033300199A,
        0x003388019C6,
        0x00340001A02,
        0x0034EC01A78,
        0x00350401A88,
        0x00353401A9A,
        0x00358801AC6,
        0x00360401B02,
        0x00372801B94,
        0x00374801BA8,
        0x00375801BAC,
        0x0038C401C62,
        0x0038D001C74,
        0x0038FC01C7E,
        0x00391C01C9C,
        0x003AC401D62,
        0x003AD001D78,
        0x003B2001D9C,
        0x003C6001E32,
        0x003CD401E6A,
        0x003CDC01E6E,
        0x003CE401E7A,
        0x003DC401EFC,
        0x003E0001F08,
        0x003E1801F0E,
        0x003E3401F2E,
        0x003E6401F78,
        0x003F1801F8C,
        0x0040B402060,
        0x0040C80206E,
        0x0040E402074,
        0x0040F40207C,
        0x004160020B2,
        0x004178020C0,
        0x0041C4020E8,
        0x00420802104,
        0x0042140210C,
        0x0042340211A,
        0x0042740213A,
        0x004D74026BE,
        0x004E4002732,
        0x00500002800,
        0x005A0002D00,
        0x005A6C02D38,
        0x005C4802E28,
        0x005CC802E66,
        0x005D4802EA6,
        0x005DC802EE6,
        0x005ED002F6A,
        0x005EDC02F7A,
        0x005F1802F8C,
        0x005F2402FA6,
        0x005F6C02FB6,
        0x005F7402FBA,
        0x005FC002FF2,
        0x0060000301E,
        0x0062140310C,
        0x0062A403152,
        0x00648003244,
        0x00649C03250,
        0x0064C803264,
        0x0064E403276,
        0x00650003280,
        0x0065100328A,
        0x006778033FE,
        0x00685C03430,
        0x00686C03436,
        0x006958034AC,
        0x006960034BC,
        0x006980034C0,
        0x006988034C4,
        0x006994034D8,
        0x0069CC034F8,
        0x0069FC034FE,
        0x006AC00359C,
        0x006C0003606,
        0x006CD003668,
        0x006CD803674,
        0x006CF003678,
        0x006D0803684,
        0x006DAC036E6,
        0x006E0003702,
        0x006E880374A,
        0x006EA003752,
        0x006EAC0375A,
        0x006F98037CC,
        0x006FA0037D2,
        0x006FB4037DA,
        0x006FBC037E2,
        0x0070B003866,
        0x0070D80386E,
        0x007340039A4,
        0x007350039C0,
        0x007388039D0,
        0x0073B4039DA,
        0x0073D0039E8,
        0x0073E0039F2,
        0x00770003BFE,
        0x007EF403F7A,
        0x007EFC03F82,
        0x007F3403F9E,
        0x007F7403FBE,
        0x007FB403FDE,
        0x007FF403FFC,
        0x0080000401A,
        0x00803C0401F,
        0x008040040C8,
        0x008198040E0,
        0x0081D0040FC,
        0x0082000411C,
        0x008280041E0,
        0x00840004202,
        0x00840C0420C,
        0x00842004212,
        0x00845004228,
        0x00845804230,
        0x00847804246,
        0x0084940424A,
        0x00849C0424E,
        0x0084A404252,
        0x0084B80425C,
        0x0084E804276,
        0x00850004288,
        0x0085280429A,
        0x008540042BE,
        0x00862404316,
        0x0086400466A,
        0x008DEC04728,
        0x008E5804852,
        0x00910004894,
        0x00918004936,
        0x0093A804D56,
        0x009AB404FFE,
        0x00A400056E6,
        0x00ADD80572A,
        0x00AE5C057FE,
        0x00B394059D4,
        0x00B3BC059E2,
        0x00B3E4059FE,
        0x00B5FC05AFE,
        0x00B78005CBA,
        0x00BA0005D32,
        0x00BA6C05DE6,
        0x00BC0005FAA,
        0x00BFC006008,
        0x00C02006040,
        0x00C0A80605A,
        0x00C0C006060,
        0x00C0D80606E,
        0x00C0F40607E,
        0x00C26406138,
        0x00C28006140,
        0x00C3EC061F6,
        0x00C700063CA,
        0x00C7BC063DE,
        0x00C8740643C,
        0x00C940064BE,
        0x00C9F0064FC,
        0x00CAC40657E,
        0x00CB300659E,
        0x00CDDC066F4,
        0x00CF78067BE,
        0x00CFFC067FE,
        0x01370009BFE,
        0x0292401498C,
        0x02983414C1E,
        0x0299BC14CFE,
        0x029A7814D3E,
        0x029BC014DE2,
        0x029C0014E42,
        0x029E2014F10,
        0x02A00815004,
        0x02A0181500C,
        0x02A02C15016,
        0x02A0941504C,
        0x02A0A015058,
        0x02A0E015072,
        0x02A1D0150EE,
        0x02A3101518A,
        0x02A380151E2,
        0x02A3FC151FE,
        0x02A4981525A,
        0x02A51C152A2,
        0x02A60015304,
        0x02A6CC15366,
        0x02A6D815372,
        0x02A6F01537A,
        0x02A794153CA,
        0x02A8A41545C,
        0x02A8C415464,
        0x02A8D41546C,
        0x02A90C15486,
        0x02A93015498,
        0x02A9F0154F8,
        0x02AAC015560,
        0x02AAC815568,
        0x02AADC15570,
        0x02AAF81557E,
        0x02AB0415582,
        0x02ABB0155DA,
        0x02ABD8155EC,
        0x02ADA8156D6,
        0x02AF94157CA,
        0x02AFA0157D0,
        0x02AFB4157DA,
        0x03EC741F63B,
        0x03EC781F63C,
        0x03EC7C1F651,
        0x03ECA41F652,
        0x03ECA81FA7B,
        0x03F4F81FA9E,
        0x03F5401FB9D,
        0x03F73C1FB9E,
        0x03F7C01FBF9,
        0x03F7F41FC32,
        0x03F8801FCA4,
        0x03F9501FCCC,
        0x03F9A01FCD6,
        0x03F9C01FDFD,
        0x03FBFC1FDFE,
        0x03FC041FE40,
        0x03FCEC1FE80,
        0x03FD6C1FECA,
        0x03FF801FFCC,
        0x03FFA01FFDC,
        0x03FFE41FFFA,
        0x04040420202,
        0x04050020318,
        0x04064020338,
        0x04068020340,
        0x0407F4203FA,
        0x040B80205F6,
        0x040DD8206F4,
        0x0420002123D,
        0x04247C2123E,
        0x04248021401,
        0x04280421406,
        0x04281021409,
        0x0428142140C,
        0x04281C21417,
        0x0428302141E,
        0x0428402146F,
        0x0428E021474,
        0x0428EC2147D,
        0x0428FC2147E,
        0x042900215C9,
        0x042B94215CC,
        0x042B9C21671,
        0x042CE42167E,
        0x042D0021A47,
        0x04349021A4E,
        0x0434A021A5F,
        0x0434C021A72,
        0x0434E821A7F,
        0x04350021A92,
        0x04352821AD1,
        0x0435A421ADC,
        0x0435BC21CBF,
        0x04398021CFC,
        0x0439FC21D55,
        0x043AAC21D58,
        0x043AB421DF7,
        0x043BF021DFE,
        0x043C0021E8B,
        0x043D1821EA0,
        0x043D4421F03,
        0x043E0821F0A,
        0x043E1821FFF,
        0x04400422002,
        0x0440E02208C,
        0x044148220CA,
        0x0441C0220E0,
        0x0441CC220E8,
        0x0441FC22102,
        0x0442CC2216C,
        0x0442E422174,
        0x04430822184,
        0x04440022204,
        0x04449C22256,
        0x0444B422268,
        0x0445CC222E6,
        0x04460022302,
        0x0446D82237C,
        0x04472422398,
        0x04473C2239E,
        0x0448BC22462,
        0x0448D022468,
        0x0448D82246E,
        0x0448F82247C,
        0x04490422482,
        0x044B7C225BE,
        0x044B8C225D4,
        0x044C0022602,
        0x044CEC22678,
        0x044D0022680,
        0x044D98226D8,
        0x044DC0226E8,
        0x044EEC22780,
        0x044F382279C,
        0x044F40227A0,
        0x044F48227A4,
        0x044F84227C4,
        0x0450E02287E,
        0x04510822888,
        0x0451182288C,
        0x045178228BC,
        0x0452CC22970,
        0x0452E822974,
        0x0452FC22980,
        0x04530822986,
        0x0456C822B6A,
        0x0456F022B7A,
        0x0456FC22B80,
        0x04577022BBA,
        0x0458CC22C74,
        0x0458F422C7A,
        0x0458FC22C80,
        0x04598022CD8,
        0x045AAC22D56,
        0x045AB422D5A,
        0x045AC022D6A,
        0x045ADC22D6E,
        0x045C7422E3A,
        0x045C7C22E3E,
        0x045C8822E4A,
        0x045C9C22E56,
        0x0460BC2306E,
        0x0460E423074,
        0x0464EC23278,
        0x0464F82327C,
        0x04650C23286,
        0x046750233AE,
        0x046768233B6,
        0x046780233C0,
        0x0468042340C,
        0x04682423414,
        0x0468CC23470,
        0x0468EC2347C,
        0x04691C2348E,
        0x046944234AC,
        0x046964234B6,
        0x046A282352C,
        0x046A6023532,
        0x0470C02386C,
        0x0470E02387A,
        0x0472482394E,
        0x0472A823960,
        0x0472C823966,
        0x0472D42396C,
        0x0474C423A6C,
        0x0474E823A74,
        0x0474F023A7A,
        0x0474FC23A8A,
        0x04751C23A8E,
        0x04764023B22,
        0x04765423B2A,
        0x04765C23B2E,
        0x047BCC23DE8,
        0x047C0023E02,
        0x047CD823E74,
        0x047D0023E80,
        0x047D0823E84,
        0x047D6823EB4,
        0x047F5423FE2,
        0x04D10026880,
        0x04D11C268AA,
        0x0584782C252,
        0x0584B42C25E,
        0x05ABC02D5E8,
        0x05ACC02D66C,
        0x05BD3C2DE9E,
        0x05BE3C2DF24,
        0x05BF882DFC4,
        0x05BF902DFC8,
        0x06F2743793C,
        0x06F28037946,
        0x073000399AA,
        0x0733C0399F2,
        0x07340039D66,
        0x073C0039E5A,
        0x073CC039E8C,
        0x07459C3A2D2,
        0x0745CC3A304,
        0x0746143A316,
        0x0746A83A35A,
        0x0747A43A3D4,
        0x0748003A48A,
        0x074C003A6AC,
        0x075B043AD82,
        0x075B6C3ADB6,
        0x075BEC3ADF6,
        0x075C543AE2A,
        0x075CD43AE6A,
        0x075D3C3AE9E,
        0x075DBC3AEDE,
        0x075E243AF12,
        0x075EA43AF52,
        0x075F0C3AF86,
        0x075F383AFFE,
        0x0768003B46C,
        0x0768EC3B4D8,
        0x0769D43B4EA,
        0x076A103B508,
        0x076A6C3B53E,
        0x076A843B55E,
        0x0780003C00C,
        0x0780203C030,
        0x07806C3C042,
        0x07808C3C048,
        0x0780983C054,
        0x07823C3C11E,
        0x0784C03C26C,
        0x078AB83C55C,
        0x078BB03C5DE,
        0x078BFC3C5FE,
        0x0793B03C9DE,
        0x0797B83CBDE,
        0x07A0003D19F,
        0x07A3403D1AC,
        0x07A35C3D287,
        0x07A5103D294,
        0x07A52C3DDDF,
        0x07BBC03DDE2,
        0x07BBC83DFFF,
        0x07C0003E056,
        0x07C0C03E126,
        0x07C2803E15C,
        0x07C2C43E17E,
        0x07C3043E19E,
        0x07C3443E1EA,
        0x07C4003E21E,
        0x07C4BC3E25E,
        0x07C5A83E2DE,
        0x07C6B43E35A,
        0x07C9803E4CA,
        0x07CC003EDAE,
        0x07DB703EDD8,
        0x07DBC03EDF8,
        0x07DC003EEEC,
        0x07DDEC3EFB2,
        0x07DF803EFD6,
        0x07DFC03EFE0,
        0x07E0003F016,
        0x07E0403F08E,
        0x07E1403F0B2,
        0x07E1803F10E,
        0x07E2403F15A,
        0x07E2C03F176,
        0x07E3003F182,
        0x07E4003F4A6,
        0x07E9803F4DA,
        0x07E9C03F4F8,
        0x07EA003F512,
        0x07EA3C3F58C,
        0x07EB383F5B8,
        0x07EB7C3F5D2,
        0x07EBC03F5F0,
        0x07EC003F724,
        0x07EE503F7F2,
        0x380005C0002,
        0x380081C00FE,
        0x380401C03DE,
    ];
    let cp = u64::from(ch);
    match NON_LTR_BIDI_RANGES.binary_search_by(|&entry| {
        let lo = entry >> 22;
        let hi = (entry >> 1) & 0x1F_FFFF;
        if cp < lo {
            std::cmp::Ordering::Greater
        } else if cp > hi {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Equal
        }
    }) {
        Ok(idx) if NON_LTR_BIDI_RANGES[idx] & 1 == 1 => Some("rtl"),
        Ok(_) => None,
        Err(_) => Some("ltr"),
    }
}

/// SVG and host block-flow directionality (`writing-mode`).
/// Default preserves horizontal top-to-bottom layout (`horizontal-tb`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SceneWritingMode {
    #[default]
    HorizontalTb,
    VerticalRl,
    VerticalLr,
}

impl SceneWritingMode {
    pub fn is_vertical(self) -> bool {
        !matches!(self, Self::HorizontalTb)
    }

    pub fn css_value(self) -> &'static str {
        match self {
            Self::HorizontalTb => "horizontal-tb",
            Self::VerticalRl => "vertical-rl",
            Self::VerticalLr => "vertical-lr",
        }
    }
}

/// CSS `text-orientation` applied when `SceneWritingMode` is vertical.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SceneTextOrientation {
    #[default]
    Mixed,
    Upright,
    Sideways,
}

impl SceneTextOrientation {
    pub fn css_value(self) -> &'static str {
        match self {
            Self::Mixed => "mixed",
            Self::Upright => "upright",
            Self::Sideways => "sideways",
        }
    }
}

/// Font declarations travel with a Scene, including retained updates, exports,
/// hiding and animation. Label keys refer to the corresponding Scene label slot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneTypography {
    pub direction: SceneTextDirection,
    pub writing_mode: SceneWritingMode,
    pub text_orientation: SceneTextOrientation,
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

#[cfg(all(test, feature = "raster-bidi"))]
mod tests {
    use super::*;

    #[test]
    fn fallback_strong_bidi_table_matches_unicode_bidi_for_all_scalar_values() {
        for cp in 0..=0x10_FFFFu32 {
            if let Some(ch) = char::from_u32(cp) {
                assert_eq!(
                    table_strong_char_direction(ch),
                    strong_char_direction(ch),
                    "U+{cp:04X}"
                );
            }
        }
    }
}
