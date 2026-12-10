//! Typed mount builders for `BrowserTree`.
//!
//! Standard, Canvas, SVG-layer, and SVG-motion configurations each expose only
//! the capabilities supported by that backend and share initialization and
//! lifecycle validation before mount.
use super::canvas_owner::default_canvas_layout;
use super::motion_owner::{
    MotionSourceBuilder, Renderer, layout as default_motion_layout, ordinary_program,
};
use super::svg_owner::default_svg_layout;
use super::*;
use crate::browser::tree_animated_widgets::AnimatedFactory;
use crate::tree_motion_paint::{TreeMotionPaintFrame, tree_motion_paint};

fn adapt_layout_factory(mut build: Box<Builder>) -> Box<MotionSourceBuilder> {
    Box::new(move |context| {
        build(&BrowserTreeBuildContext {
            config: context.config,
            source: context.source,
            tree: context.tree,
            activity: context.activity,
        })
    })
}

/// Typed configuration for mounting a standard `BrowserTree`, or transitioning
/// into a backend-specific Canvas, SVG-layer, or SVG-motion mount.
pub struct BrowserTreeMount {
    source: Vec<HierarchyDatum>,
    config: ChartConfig,
    options: BrowserTreeOptions,
    build: Option<Box<Builder>>,
    components: Option<ComponentMount>,
}

impl BrowserTreeMount {
    pub fn new(
        source: Vec<HierarchyDatum>,
        config: ChartConfig,
        options: BrowserTreeOptions,
    ) -> Self {
        Self {
            source,
            config,
            options,
            build: None,
            components: None,
        }
    }

    pub fn with_factory(
        mut self,
        build: impl FnMut(&BrowserTreeBuildContext<'_>) -> Result<TreeActivityLayout> + 'static,
    ) -> Self {
        self.build = Some(Box::new(build));
        self
    }

    /// Retain typed node/link widgets in the same strict candidate as activity/paint.
    pub fn with_widgets<W: glory::Widget + 'static>(
        mut self,
        widgets: BrowserTreeWidgetOptions,
        placement: impl FnMut(&TreeActivityWidgetContext<'_>) -> Result<Option<PlotWidgetPlacement>>
        + 'static,
        factory: impl FnMut(PlotWidgetCompositionContext<TreeActivityWidgetData>) -> Result<W> + 'static,
    ) -> Self {
        self.components = Some(ComponentMount::new(widgets, placement, factory));
        self
    }

    /// Retain node, link and real label components in one accepted owner packet.
    pub fn with_components<W: glory::Widget + 'static>(
        mut self,
        widgets: BrowserTreeWidgetOptions,
        placement: impl FnMut(&TreeActivityComponentContext<'_>) -> Result<Option<PlotWidgetPlacement>>
        + 'static,
        factory: impl FnMut(SceneWidgetCompositionContext<TreeActivityComponentData>) -> Result<W>
        + 'static,
    ) -> Self {
        self.components = Some(ComponentMount::components(widgets, placement, factory));
        self
    }

    /// Transition to a Canvas-specific mount accepting a typed `BrowserTreeCanvasProgram`.
    pub fn canvas(self, program: BrowserTreeCanvasProgram) -> BrowserTreeCanvasMount {
        BrowserTreeCanvasMount {
            source: self.source,
            config: self.config,
            options: self.options,
            build: self.build,
            components: self.components,
            program,
        }
    }

    /// Transition to an SVG-layer mount, retaining the configured layout factory.
    /// Set [BrowserTreeSvgMount::with_factory] to use the SVG program's layer metadata.
    pub fn svg_layers(self, program: BrowserTreeSvgProgram) -> BrowserTreeSvgMount {
        BrowserTreeSvgMount {
            source: self.source,
            config: self.config,
            options: self.options,
            build: self.build.map(adapt_layout_factory),
            components: self.components,
            program,
        }
    }

    /// Transition to an SVG-motion mount with automatic or manual motion clock.
    ///
    /// Returns an error if static widgets or components have already been configured.
    /// Configure animated components on the returned motion builder.
    pub fn motion(self, motion: TreeMotionOptions) -> Result<BrowserTreeMotionMount> {
        scene::ensure(
            self.components.is_none(),
            "Tree motion only supports animated component configuration via with_animated_components",
        )?;
        Ok(BrowserTreeMotionMount {
            source: self.source,
            config: self.config,
            options: self.options,
            program: None,
            build: self.build.map(adapt_layout_factory),
            motion,
            renderer: None,
            animated_widgets: None,
        })
    }

    pub fn mount(self, root: Element) -> Result<BrowserTree> {
        BrowserTree::mount_inner(
            root,
            self.source,
            self.config,
            self.options,
            self.build.unwrap_or_else(|| Box::new(default_layout)),
            self.components,
        )
    }
}

/// Canvas-specific `BrowserTree` mount configuration.
pub struct BrowserTreeCanvasMount {
    source: Vec<HierarchyDatum>,
    config: ChartConfig,
    options: BrowserTreeOptions,
    build: Option<Box<Builder>>,
    components: Option<ComponentMount>,
    program: BrowserTreeCanvasProgram,
}

impl BrowserTreeCanvasMount {
    /// Use an authoritative `tree_canvas_layout_*` builder.
    pub fn with_factory(
        mut self,
        build: impl FnMut(&BrowserTreeBuildContext<'_>) -> Result<TreeActivityLayout> + 'static,
    ) -> Self {
        self.build = Some(Box::new(build));
        self
    }

    /// Attach typed overlay components sharing the same accepted candidate as Canvas paint.
    pub fn with_components<W: glory::Widget + 'static>(
        mut self,
        widgets: BrowserTreeWidgetOptions,
        placement: impl FnMut(&TreeActivityComponentContext<'_>) -> Result<Option<PlotWidgetPlacement>>
        + 'static,
        factory: impl FnMut(SceneWidgetCompositionContext<TreeActivityComponentData>) -> Result<W>
        + 'static,
    ) -> Self {
        self.components = Some(ComponentMount::components(widgets, placement, factory));
        self
    }

    pub fn mount(self, root: Element) -> Result<BrowserTree> {
        BrowserTree::mount_program(
            root,
            self.source,
            self.config,
            self.options,
            self.build
                .unwrap_or_else(|| Box::new(default_canvas_layout)),
            self.components,
            Some(self.program),
            None,
        )
    }
}

/// SVG-layer `BrowserTree` mount configuration.
pub struct BrowserTreeSvgMount {
    source: Vec<HierarchyDatum>,
    config: ChartConfig,
    options: BrowserTreeOptions,
    build: Option<Box<MotionSourceBuilder>>,
    components: Option<ComponentMount>,
    program: BrowserTreeSvgProgram,
}

impl BrowserTreeSvgMount {
    pub fn with_factory(
        mut self,
        build: impl FnMut(&BrowserTreeSvgBuildContext<'_>) -> Result<TreeActivityLayout> + 'static,
    ) -> Self {
        self.build = Some(Box::new(build));
        self
    }

    pub fn with_components<W: glory::Widget + 'static>(
        mut self,
        widgets: BrowserTreeWidgetOptions,
        placement: impl FnMut(&TreeActivityComponentContext<'_>) -> Result<Option<PlotWidgetPlacement>>
        + 'static,
        factory: impl FnMut(SceneWidgetCompositionContext<TreeActivityComponentData>) -> Result<W>
        + 'static,
    ) -> Self {
        self.components = Some(ComponentMount::components(widgets, placement, factory));
        self
    }

    /// Upgrade this SVG-layer mount into an animated SVG-motion mount.
    ///
    /// Returns an error if static components have already been configured.
    /// Configure animated components on the returned motion builder.
    pub fn with_motion(self, motion: TreeMotionOptions) -> Result<BrowserTreeMotionMount> {
        scene::ensure(
            self.components.is_none(),
            "Tree motion only supports animated component configuration via with_animated_components",
        )?;
        Ok(BrowserTreeMotionMount {
            source: self.source,
            config: self.config,
            options: self.options,
            program: Some(self.program),
            build: self.build,
            motion,
            renderer: None,
            animated_widgets: None,
        })
    }

    pub fn mount(self, root: Element) -> Result<BrowserTree> {
        let build = self.build.unwrap_or_else(|| Box::new(default_svg_layout));
        BrowserTree::mount_program(
            root,
            self.source,
            self.config,
            self.options,
            Box::new(default_layout),
            self.components,
            None,
            Some(SvgMount::new(self.program, build)?),
        )
    }
}

/// SVG-motion `BrowserTree` mount configuration.
pub struct BrowserTreeMotionMount {
    source: Vec<HierarchyDatum>,
    config: ChartConfig,
    options: BrowserTreeOptions,
    program: Option<BrowserTreeSvgProgram>,
    build: Option<Box<MotionSourceBuilder>>,
    motion: TreeMotionOptions,
    renderer: Option<Box<Renderer>>,
    animated_widgets: Option<(BrowserTreeWidgetOptions, AnimatedFactory)>,
}

impl BrowserTreeMotionMount {
    pub fn with_factory(
        mut self,
        build: impl FnMut(&BrowserTreeBuildContext<'_>) -> Result<TreeActivityLayout> + 'static,
    ) -> Self {
        self.build = Some(adapt_layout_factory(Box::new(build)));
        self
    }

    pub fn with_svg_factory(
        mut self,
        build: impl FnMut(&BrowserTreeSvgBuildContext<'_>) -> Result<TreeActivityLayout> + 'static,
    ) -> Self {
        self.build = Some(Box::new(build));
        self
    }

    pub fn with_svg_layers(mut self, program: BrowserTreeSvgProgram) -> Self {
        self.program = Some(program);
        self
    }

    /// Supply an explicit per-frame native presenter supporting edited source geometry.
    pub fn with_renderer(
        mut self,
        renderer: impl FnMut(&TreeMotionFrame) -> Result<TreeMotionPaintFrame> + 'static,
    ) -> Self {
        self.renderer = Some(Box::new(renderer));
        self
    }

    /// Attach retained animated components driven by the owner's single motion clock.
    pub fn with_animated_components<W: glory::Widget + 'static>(
        mut self,
        widgets: BrowserTreeWidgetOptions,
        mut factory: impl FnMut(BrowserTreeAnimatedWidgetContext) -> Result<W> + 'static,
    ) -> Self {
        let factory: AnimatedFactory = Box::new(move |context| Ok(Box::new(factory(context)?)));
        self.animated_widgets = Some((widgets, factory));
        self
    }

    pub fn mount(self, root: Element) -> Result<BrowserTree> {
        let (program, ordinary) = match self.program {
            Some(program) => (program, false),
            None => (ordinary_program()?, true),
        };
        BrowserTree::mount_motion_inner(
            root,
            self.source,
            self.config,
            self.options,
            program,
            self.build
                .unwrap_or_else(|| Box::new(default_motion_layout)),
            self.motion,
            ordinary,
            self.renderer.unwrap_or_else(|| Box::new(tree_motion_paint)),
            self.animated_widgets,
        )
    }
}
