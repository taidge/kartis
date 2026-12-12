//! Owned placement and frame data shared by chart layouts and live hosts.
use std::collections::{BTreeMap, BTreeSet};

use crate::{ClipRect, LayoutRect, Mark, TextSize};

/// Maximum simultaneous measured slots for a semantic chart.
pub const MAX_PLOT_WIDGET_SLOTS: usize = 128;

/// A caller-measured overlay placement in Scene coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlotWidgetPlacement {
    Rect(LayoutRect),
    /// Offset of the slot's top-left corner from its datum anchor.
    /// Paths require an accepted interaction anchor on a bound Chart or BrowserChart,
    /// or an explicit rectangle instead.
    AtDatum {
        offset: [f64; 2],
        measured: TextSize,
    },
}

/// Attach one measured Widget slot to a real chart datum.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotWidgetSlot {
    pub mark_id: String,
    /// A new revision asks for a new child while retaining the keyed wrapper.
    pub revision: u64,
    pub placement: PlotWidgetPlacement,
}

/// An application-owned set of measured slots in paint order. The optional
/// rectangle constrains slots to the plot; omission uses the whole Scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlotWidgetsLayout {
    pub plot: Option<ClipRect>,
    pub slots: Vec<PlotWidgetSlot>,
}

/// Current accepted context for one slot. Partial slots paint through their
/// clip and are inert, so clipped controls cannot take focus.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotWidgetFrame {
    pub mark: Mark,
    /// Rendered Scene coordinates. BrowserChart applies its current camera
    /// before this rectangle is normalized to the responsive surface box.
    pub rect: LayoutRect,
    /// Visible rectangle, or a conservative rectangular envelope of a
    /// partial BrowserChart path clip. The host draws the actual mask.
    pub visible: Option<LayoutRect>,
    pub interactive: bool,
}

/// Measured slots and owned source metadata proposed as one accepted packet.
/// The data keys must exactly equal the slot mark IDs, including empty packets.
/// Metadata is compared by value and updates without rebuilding retained children.
/// Explicit typed packets may attach to an actual decorative Mark whose label
/// is empty, such as a Waffle empty cell. This does not create a logical datum,
/// source control or picking site. The plain slot API keeps its data-Mark rule.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotWidgetsData<T: Clone + PartialEq + 'static> {
    pub layout: PlotWidgetsLayout,
    pub data: BTreeMap<String, T>,
}

/// A strict composition candidate. Replaced mark ink is omitted only when its
/// real child has been built successfully. Labels and source metadata remain.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotWidgetsComposition<T: Clone + PartialEq + 'static> {
    pub widgets: PlotWidgetsData<T>,
    pub replace_ink: BTreeSet<String>,
}

/// Geometry, visibility and typed source from the same accepted slot row.
#[derive(Clone, Debug, PartialEq)]
pub struct TypedPlotWidgetFrame<T: Clone + PartialEq + 'static> {
    pub frame: PlotWidgetFrame,
    pub data: T,
}
