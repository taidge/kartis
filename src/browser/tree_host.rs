//! Tree-specific host state, queued frame commands, DOM target classification,
//! and resource teardown, separated from the generic `BrowserChart` host.
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use web_sys::{Element, Event};

use super::{
    Input, plot_widgets, tree_animated_widgets, tree_canvas_frame, tree_svg_frame, tree_svg_layers,
    tree_tooltip_host,
};
use crate::surface::SurfaceModel;
use crate::widget::plot_widgets::composition::CompositionStage;
use crate::{ChartError, PreparedTreeCanvas, Result};

/// Frame-local Tree presentation state carried by `State` and `GestureState`.
#[derive(Clone, Default)]
pub(super) struct TreeFrameState {
    pub labels_passive: bool,
    pub canvas: Option<PreparedTreeCanvas>,
    pub tooltip: Option<Rc<tree_tooltip_host::Stage>>,
    pub svg: Option<Rc<tree_svg_frame::Stage>>,
}

impl TreeFrameState {
    pub(super) fn is_active(&self) -> bool {
        self.canvas.is_some() || self.svg.is_some() || self.tooltip.is_some()
    }
}

/// Tree-specific frame publication commands queued into the host engine.
pub(super) enum TreeCommand {
    Canvas(Box<tree_canvas_frame::Candidate>),
    Svg(Rc<tree_svg_frame::Stage>),
    Tooltip(Box<tree_tooltip_host::Candidate>),
}

impl TreeCommand {
    pub(super) fn composition_stage(&self) -> Option<Rc<CompositionStage>> {
        match self {
            Self::Canvas(candidate) => candidate.composition.as_ref().map(|c| c.1.clone()),
            Self::Tooltip(candidate) => candidate.source_stage.clone(),
            Self::Svg(_) => None,
        }
    }

    pub(super) fn tooltip_stage(&self) -> Option<Rc<tree_tooltip_host::Stage>> {
        match self {
            Self::Tooltip(candidate) => Some(candidate.stage.clone()),
            _ => None,
        }
    }

    pub(super) fn svg_stage(&self) -> Option<Rc<tree_svg_frame::Stage>> {
        match self {
            Self::Svg(stage) => Some(stage.clone()),
            Self::Tooltip(candidate) => match candidate.input.as_deref() {
                Some(Input::Tree(Self::Svg(stage))) => Some(stage.clone()),
                _ => None,
            },
            Self::Canvas(_) => None,
        }
    }

    pub(super) fn is_tooltip_only(&self) -> bool {
        matches!(self, Self::Tooltip(candidate) if candidate.input.is_none())
    }

    pub(super) fn is_raw_frame(&self) -> bool {
        matches!(self, Self::Canvas(_) | Self::Svg(_))
    }
}

/// Tree-owned host resources and DOM interaction state.
#[derive(Default)]
pub(super) struct TreeHost {
    pub canvas_repaint: RefCell<Option<tree_canvas_frame::Repaint>>,
    pub tooltips: RefCell<Option<Rc<tree_tooltip_host::Host>>>,
    pub svg_host: RefCell<Option<Rc<tree_svg_layers::Host>>>,
    pub svg_sources: RefCell<Option<Rc<plot_widgets::svg_occurrences::Sources>>>,
    pub animated_widgets: RefCell<Option<Rc<tree_animated_widgets::AnimatedWidgets>>>,
    pub svg_publication: Cell<u64>,
    pub svg_retarget_model: RefCell<Option<SurfaceModel>>,
    pub svg_mesh_contacts: RefCell<BTreeSet<i32>>,
    pub mouse_double_click: RefCell<Option<Event>>,
}

impl TreeHost {
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// Stop and release all Tree-owned DOM hosts, animated widgets, tooltips,
    /// repaint closures, and transient pointer state.
    pub(super) fn stop(&self) {
        self.canvas_repaint.borrow_mut().take();
        self.svg_retarget_model.borrow_mut().take();
        self.svg_mesh_contacts.borrow_mut().clear();
        self.mouse_double_click.borrow_mut().take();
        if let Some(sources) = self.svg_sources.borrow_mut().take() {
            sources.stop();
        }
        if let Some(animated) = self.animated_widgets.borrow_mut().take() {
            animated.stop();
        }
        if let Some(host) = self.svg_host.borrow_mut().take() {
            host.stop();
        }
        if let Some(host) = self.tooltips.borrow_mut().take() {
            host.stop();
        }
    }

    /// Whether a DOM element resides inside a Tree SVG custom layer host.
    pub(super) fn is_custom_layer_target(element: &Element) -> bool {
        element
            .closest(".kartis-tree-svg-custom-host")
            .ok()
            .flatten()
            .is_some()
    }

    pub(super) fn record_mesh_contact(&self, pointer_id: i32, active: bool) {
        if active {
            self.svg_mesh_contacts.borrow_mut().insert(pointer_id);
        } else {
            self.svg_mesh_contacts.borrow_mut().remove(&pointer_id);
        }
    }

    pub(super) fn has_mesh_contact(&self, pointer_id: i32) -> bool {
        self.svg_mesh_contacts.borrow().contains(&pointer_id)
    }

    pub(super) fn take_mesh_contact(&self, pointer_id: i32) -> bool {
        self.svg_mesh_contacts.borrow_mut().remove(&pointer_id)
    }

    pub(super) fn take_matching_double_click(&self, event: &Event) -> bool {
        self.mouse_double_click
            .borrow_mut()
            .take()
            .is_some_and(|owned| owned == *event)
    }

    pub(super) fn next_svg_publication(&self) -> Result<u64> {
        let next = self
            .svg_publication
            .get()
            .checked_add(1)
            .ok_or_else(|| ChartError("Tree SVG publication exhausted".into()))?;
        self.svg_publication.set(next);
        Ok(next)
    }
}
