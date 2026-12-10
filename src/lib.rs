//! Deterministic Rust layouts with shared SVG, Canvas and Glory Widget rendering.
#![doc = include_str!("../README.md")]
pub mod advanced;
pub use advanced::{
    MarimekkoOptions, PolarBarOptions, SwarmDatum, SwarmOptions, marimekko, polar_bar, swarmplot,
};
pub mod annotations;
pub use annotations::{
    Annotation, AnnotationKind, AnnotationLayer, Brush, MAX_ANNOTATIONS, ZoomConstraints,
    ZoomTransform, annotate,
};
pub mod brush;
pub use brush::{
    BrushAxis, BrushHandle, BrushHandleRect, BrushMode, BrushModifiers, BrushPhase,
    BrushReconfigure, BrushSession, BrushSource, BrushTarget, EditableBrush, EditableBrushEvent,
    EditableBrushInput, EditableBrushOptions,
};
pub mod axes;
pub mod cartesian;
pub mod combo;
pub use combo::{
    ComboKind, ComboLayout, ComboOptions, ComboPoint, ComboPointLabels, ComboScaleOptions,
    ComboSeries, ComboSeriesStyle, ComboSite, ComboSpread, ComboXAxis, ComboXValue,
    MAX_COMBO_POINTS, ResolvedComboXScale, combo, combo_layout_with_scale_options,
};
pub mod contour;
pub use contour::{
    ContourGrid, ContourLayout, ContourLayoutOptions, ContourLevel, ContourLevelMetadata,
    ContourLimits, ContourOptions, ContourPoint, ContourPolygon, ContourRing, ContourSceneLimits,
    ContourThresholds, DensityField, DensityObservation, DensityOptions, DensityPoint,
    DensityThresholds, DensityWeights, ScatterDensityLayout, ScatterDensityOptions, contour,
    contour_layout, contour_levels_layout, contours, density_layout, estimate_density,
    scatter_density_layout,
};
pub mod boxplot_interaction;
pub mod clipping;
pub mod coordinates;
#[cfg(feature = "delaunay")]
pub mod delaunay;
pub use boxplot_interaction::{BoxPlotInteraction, BoxPlotInteractionOptions, BoxPlotKey};
pub mod mesh;
#[cfg(feature = "delaunay")]
pub use delaunay::{
    Delaunay, DelaunayDiagram, DelaunayDiagramOptions, DelaunayProjectedSite, DelaunaySite,
    MAX_DELAUNAY_SITES,
};
pub mod network;
pub use network::{
    Force, ForceAxis, ForceEdge, ForceNodeState, ForceOptions, ForceSimulation, ForceStats,
    MAX_FORCE_COORDINATE, MAX_FORCE_NODES, MAX_FORCE_TICKS_PER_STEP, MAX_QUADTREE_DEPTH,
    ManyBodyForces, NetworkDragController, NetworkDragMapping, NetworkDragOptions,
    NetworkDragRelease, NetworkDragSession, many_body_forces,
};
pub mod network_glyphs;
pub use network_glyphs::{
    NetworkGlyphLayout, NetworkGlyphOptions, NetworkGlyphSite, NetworkLinkContext,
    NetworkLinkGeometry, NetworkLinkLayout, NetworkLinkMetadata, NetworkLinkWidgetContext,
    NetworkLinkWidgetData, NetworkNodeGlyph, NetworkNodeWidgetContext, NetworkNodeWidgetData,
    NetworkWidgetContext, NetworkWidgetData, network_glyph_layout,
    network_glyph_layout_with_link_factory, network_glyph_relation_layout,
    network_glyph_relation_layout_with_link_factory, network_link_widget_frame,
    network_link_widgets, network_node_widgets, network_widget_frame, network_widgets,
};
pub mod relations;
pub use relations::{
    MAX_RELATION_EDGES, MAX_RELATION_NODES, RelationEdge, RelationFocus, RelationGraph,
    RelationLayout, RelationMode, RelationNode, RelationOptions, RelationPaint, RelationSet,
    RelationTraversal, TreeRelationOptions, chord_relation_edge_id, chord_relation_layout,
    network_relation_layout, tree_relation_layout,
};
pub mod calendar;
pub use calendar::{
    CalendarAggregation, CalendarDate, CalendarInstant, CalendarOrientation, CalendarRangeOptions,
    MAX_CALENDAR_INSTANTS, aggregate_calendar_instants, calendar_date_at, calendar_day_at,
    calendar_range, calendar_range_zoned,
};
pub mod geo;
pub use geo::{
    ComputedGeoLine, ComputedGeoUsaLine, GeoAlbersUsaProjection, GeoCircleOptions,
    GeoConicParallels, GeoFit, GeoGlyphLayer, GeoGlyphOptions, GeoGlyphSite, GeoGraticuleAxis,
    GeoGraticuleLine, GeoGraticuleOptions, GeoLegendOptions, GeoLineFeature, GeoLineStyle,
    GeoMapLayout, GeoMapOptions, GeoMissingSymbol, GeoPathOptions, GeoPathStats, GeoProjection,
    GeoProjectionContext, GeoProjectionDisk, GeoRectClipOptions, GeoRectClipResult,
    GeoRectClipStats, GeoRectLineClipResult, GeoSizeLegend, GeoSphericalGeometry, GeoStreamLayout,
    GeoStreamMetadata, GeoStreamOptions, GeoSymbol, GeoSymbolColor, GeoSymbolOptions,
    GeoSymbolShape, GeoSymbolSize, GeoUsaInverse, GeoUsaLinePart, GeoUsaMapOptions, GeoUsaMapStats,
    GeoUsaProjectedPoint, GeoUsaRegion, GeoUsaStreamMetadata, MAX_GEO_SYMBOL_LEGEND_VALUES,
    MAX_GEO_SYMBOLS, choropleth_layout, choropleth_layout_with_path_options, choropleth_usa_layout,
    choropleth_usa_map, choropleth_with_options, clip_geo_planar_lines, clip_geo_planar_polygon,
    geo_circle, geo_graticule, geo_spherical_area, geo_spherical_centroid, geo_spherical_contains,
    geo_spherical_distance, geo_spherical_length, geographic_lines, geographic_map,
    geographic_map_layout, geographic_map_layout_with_path_options, geographic_usa_map,
    geographic_usa_map_layout, project_geo_point,
};
pub mod layers;
pub use layers::{
    ChartLayer, CustomLayer, LayerContent, LayerPlan, MAX_CHART_LAYERS, NamedLayer, compose_layers,
};
pub mod waffle_data;
pub use waffle_data::{
    WaffleDataBorderContext, WaffleDataBorderFactory, WaffleDataCellContext, WaffleDataCellFactory,
    WaffleDataCellWidgetContext, WaffleDataCellWidgetData, WaffleDataColorContext,
    WaffleDataColorFactory, WaffleDataFactories, WaffleDataFrame, WaffleDatum,
};
pub mod waffle_svg;
pub use waffle_svg::{
    MAX_WAFFLE_SVG_COMPONENTS, MAX_WAFFLE_SVG_KEY_BYTES, MAX_WAFFLE_SVG_LAYERS,
    MAX_WAFFLE_SVG_SOURCE_COMMANDS, MAX_WAFFLE_SVG_WORK, WaffleSvgArea, WaffleSvgBudget,
    WaffleSvgEmptyStyle, WaffleSvgFrame, WaffleSvgItem, WaffleSvgLayer, WaffleSvgLayerKind,
    WaffleSvgLegend, WaffleSvgLegendItem, WaffleSvgLegendSpec, WaffleSvgOccurrence, WaffleSvgPlan,
};
pub mod scene_widgets;
pub mod widget_paint_plan;
pub use scene_widgets::{
    SceneLabelWidgetFrame, SceneWidgetCompositionContext, SceneWidgetContext, SceneWidgetFrame,
    SceneWidgetSlot, SceneWidgetTarget, SceneWidgetTransform, SceneWidgetsComposition,
    SceneWidgetsData, SceneWidgetsLayout, TypedSceneWidgetFrame,
};
pub mod category_viewport;
pub mod clock;
pub mod format;
pub mod surface;
pub mod viewport;
#[cfg(any(test, all(feature = "web", target_arch = "wasm32")))]
mod widget_hit_mask;
pub use category_viewport::{CategoryViewport, CategoryWindow};
pub use viewport::{
    DomainViewport, PiecewiseViewportDomains, ResolvedDomains, ViewportAxes, ViewportAxis,
    ViewportDirections, ViewportGesture, ViewportLimits, ViewportRequest, ViewportSelection,
    ViewportTransform, ViewportWindows,
};
pub mod blend;
pub mod clip_path;
pub mod paint;
pub use blend::{BlendMode, MarkBlends};
pub use clip_path::{
    CLIP_PICK_TOLERANCE, ClipPath, ClipPickingStats, ClipRule, MAX_CLIP_COMMANDS,
    MAX_CLIP_PICK_SEGMENTS, MAX_CLIP_PICK_WORK,
};
pub mod stroke_dash;
pub use stroke_dash::{
    DashDot, DashedGeometry, MAX_DASH_COMMANDS, MAX_DASH_SEGMENTS, MAX_DASH_WORK, StrokeDash,
    StrokeDashLimits, dash_dot_geometry, dash_geometry, dash_geometry_detailed,
};
pub mod presentation;
pub mod semantic_text;
pub mod text_style;
pub use text_style::{ChartTextStyle, UnrotatedTextStyle};
pub mod typography;
#[cfg(feature = "raster")]
pub use paint::PatternRasterTile;
pub use paint::{
    FillPaint, GradientStop, MAX_GRADIENT_STOPS, MAX_PATTERN_TILE_OPERATIONS,
    MAX_PATTERN_TILE_PIXELS, MAX_PATTERN_TILE_SIDE, MAX_SCENE_GRADIENT_STOPS, PatternFill,
    PatternShape, PatternTile,
};
pub use semantic_text::{
    SemanticTextMeasurement, SemanticTextMetrics, SemanticTextPlacement, SemanticTextProfile,
    SemanticTextRequest,
};
pub use typography::{
    FontFamily, FontOptions, LabelStroke, LabelWhitespace, ResolvedFont, SceneTextDirection,
    SceneTextOrientation, SceneTypography, SceneWritingMode,
};
#[cfg(feature = "raster")]
pub mod text_outline;
#[cfg(feature = "raster")]
pub use text_outline::{
    OutlineLabelOptions, OutlinedLabels, PaintedLabelOptions, PaintedLabels, outline_labels,
    painted_labels,
};
#[cfg(feature = "raster")]
pub mod painted_scene;
#[cfg(feature = "raster")]
pub use painted_scene::scene_with_painted_labels;
pub mod presentation_layout;
pub use presentation_layout::{
    LabelCandidate, LabelCollisionOptions, LabelPlacement, LayoutRect, LegendLayout,
    LegendLayoutOptions, LegendMeasuredItem, PlacedLegendItem, TextSize, TooltipAnchor,
    TooltipLayoutOptions, TooltipPlacement, layout_labels, layout_legend, place_tooltip,
};
pub mod circular_sankey;
pub use circular_sankey::{
    CircularFlowLink, CircularLinkLayout, CircularLinkRoute, CircularNodeLayout,
    CircularReturnSide, CircularSankeyLayout, CircularSankeyMetrics, CircularSankeyOptions,
    MAX_CIRCULAR_LINKS, MAX_CIRCULAR_NODES, ReturnSide, layout_sankey_circular, sankey_circular,
};
pub use format::{
    FormatLocale, NumberFormat, PrefixFormat, format_number, format_prefix, format_text,
};
pub use presentation::{
    LegendActivation, LegendDirection, LegendOptions, LegendRenderContext, LegendSymbol,
    MissingValue, PresentationAlign, PresentationText, TooltipDatum, TooltipOptions, TooltipPart,
    TooltipRenderContext, legend_control_label, legend_item_style, legend_label, legend_style,
    legend_symbol_style, text_style, tooltip_data_text, tooltip_style, tooltip_text,
};
#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub mod browser;
pub mod datetime;
pub mod zoned_time;
pub use zoned_time::{
    FoldPolicy, GapPolicy, MAX_CALENDAR_WORK, MAX_ZONED_TICKS, TimeCalendar, TimeInterval,
    TimeUnit, WeekStart, ZonedTimeScale,
};
#[cfg(feature = "raster")]
pub mod raster_widget;
#[cfg(feature = "raster")]
pub use raster_widget::{MAX_RASTER_IMAGE_SOURCE_BYTES, raster_chart};
pub mod color_scale;
pub mod inherited_color;
pub mod ordinal_color;
pub mod parallel_coordinates;
pub mod pie_layout;
pub mod radial;
pub use pie_layout::{
    PieColorStyles, PieFit, PieLayout, PieLayoutOptions, PieLinkLabelCandidate,
    PieLinkPlacementOptions, PieMeasuredLinkLabel, PiePadRadius, PiePadding, PiePlacedLinkLabel,
    PieSliceLayout, pie_layout, pie_layout_with_color_factory, pie_layout_with_ordinal_colors,
    pie_with_layout_options,
};
pub mod render;
pub mod sankey_styles;
pub mod scale_options;
pub mod scales;
pub use scale_options::{
    CategoryKey, ContinuousScaleOptions, PiecewiseScaleOptions, PointScale, PointScaleOptions,
    ResolvedContinuousScale, ScaleNice,
};
pub mod glyph;
pub use color_scale::{
    ColorInterpolation, ColorScale, ColorScaleBin, ColorScaleExtent, ColorScaleKind,
    ColorScaleOptions, ColorScaleProfile, ColorScaleStop, ColorScaleTransform, ColorScheme,
    HueInterpolation,
};
pub use glyph::{
    FilledGlyph, GlyphGeometry, GlyphOptions, GlyphPaintMode, GlyphShape, StrokedGlyph,
    glyph_geometry, glyph_mark,
};
pub use inherited_color::{ColorModifier, InheritedColor, InheritedColorContext};
pub use ordinal_color::{
    CategoricalColorScheme, OrdinalColorOptions, OrdinalColorOverflow, OrdinalColorPalette,
    OrdinalColorScale, OrdinalColorUnknown,
};
pub mod color_legend;
pub use color_legend::{
    ColorLegendLayout, ColorLegendOptions, ColorLegendOrientation, ColorLegendTick,
    append_color_legend,
};
pub mod color_charts;
pub use color_charts::{
    ColorMappedCalendarLayout, ColorMappedGeoLayout, calendar_range_with_color_profile,
    calendar_range_with_color_scale, choropleth_usa_with_color_profile,
    choropleth_usa_with_color_scale, choropleth_with_color_profile, choropleth_with_color_scale,
};
pub mod boxplot_layout;
pub use boxplot_layout::{
    BoxObservation, BoxOutlier, BoxOutlierShape, BoxPlotAutoDomainSource, BoxPlotColorBy,
    BoxPlotColorContext, BoxPlotColorFactory, BoxPlotDomainBounds, BoxPlotFactories, BoxPlotLayout,
    BoxPlotLayoutOptions, BoxPlotLegendContext, BoxPlotLegendLabelFactory, BoxPlotLegendMode,
    BoxWhiskers, ComputedBox, ScaledBoxPlotLayout, StatisticsOrientation, boxplot_layout,
    boxplot_layout_with_factories, boxplot_layout_with_legend_label_factory,
    boxplot_layout_with_scale_options, boxplot_layout_with_scale_options_and_factories,
    boxplot_layout_with_scale_options_and_legend_label_factory, boxplot_series_id,
    boxplot_with_options,
};
pub mod bullet_layout;
pub use bullet_layout::{
    BulletDomainMode, BulletLayout, BulletLayoutOptions, BulletPart, BulletPartContext,
    BulletPartKind, BulletPartWidgetContext, BulletPartWidgetData, BulletPosition, BulletRowLayout,
    CustomBulletLayout, CustomScaledBulletLayout, ScaledBulletLayout, bullet_layout,
    bullet_layout_with_part_factory, bullet_layout_with_scale_options,
    bullet_layout_with_scale_options_and_part_factory, bullet_part_widgets, bullet_with_options,
};
pub mod chord_layout;
pub use chord_layout::{
    ChordGroup, ChordLabelOptions, ChordLabelOrientation, ChordLabelText, ChordLayout,
    ChordLayoutOptions, ChordPaintOptions, ChordRibbon, ChordSubgroup, MAX_CHORD_GROUPS,
    chord_layout, chord_with_options,
};
pub mod funnel_layout;
pub use funnel_layout::{
    FunnelColorContext, FunnelColorFactory, FunnelComputedPartStyle, FunnelDatum, FunnelDirection,
    FunnelFactories, FunnelInterpolation, FunnelLabelOptions, FunnelLabelText, FunnelLayout,
    FunnelLayoutOptions, FunnelMotionGeometryOrigin, FunnelPart, FunnelPartStyleContext,
    FunnelProfilePoint, FunnelSeparator, FunnelSeparatorOptions, FunnelSeparatorSide, FunnelSize,
    FunnelSizeContext, FunnelStageContext, FunnelStageGeometry, FunnelStyleColorFactory,
    FunnelValueFormatter, FunnelWidgetContext, FunnelWidgetData, FunnelWidgetLabels,
    FunnelWidgetRole, funnel_layout, funnel_layout_with_factories,
    funnel_layout_with_factories_and_stage_factory, funnel_layout_with_size,
    funnel_layout_with_size_and_factories, funnel_layout_with_size_factories_and_stage_factory,
    funnel_layout_with_stage_factory, funnel_part_border_geometry, funnel_part_geometry,
    funnel_svg_validate_inputs, funnel_widget_frame, funnel_widgets,
};
pub mod funnel_data;
pub use funnel_data::{
    FunnelDataAnnotationFactories, FunnelDataAnnotationMatchContext, FunnelDataAnnotationMatcher,
    FunnelDataAnnotationNoteContext, FunnelDataAnnotationNoteRenderer, FunnelDataColorContext,
    FunnelDataColorFactory, FunnelDataDatum, FunnelDataFactories, FunnelDataFrame,
    FunnelDataSizeContext, FunnelDataSizeFactory, FunnelDataStageContext, FunnelDataStageFactory,
    FunnelDataStyleContext, FunnelDataStyleFactory, FunnelDataWidgetContext, FunnelDataWidgetData,
};
pub mod funnel_annotations;
pub use funnel_annotations::{
    BoundFunnelAnnotation, FunnelAnnotationBudget, FunnelAnnotationFactories,
    FunnelAnnotationInstructions, FunnelAnnotationKind, FunnelAnnotationMatch,
    FunnelAnnotationMatchContext, FunnelAnnotationMatcher, FunnelAnnotationNote,
    FunnelAnnotationNoteContext, FunnelAnnotationNoteRenderer, FunnelAnnotationPaint,
    FunnelAnnotationPosition, FunnelAnnotationSpec, FunnelAnnotationStyle,
    FunnelAnnotationTextStyle, FunnelAnnotationTheme, FunnelAnnotations, funnel_annotations,
    funnel_annotations_with_budget,
};
pub mod funnel_svg;
pub use funnel_svg::{
    FunnelSvgBudget, FunnelSvgExtrasPolicy, FunnelSvgFrame, FunnelSvgLayer, FunnelSvgLayerKind,
    FunnelSvgMarkRole, FunnelSvgOccurrence, FunnelSvgPlan, MAX_FUNNEL_SVG_COMPONENTS,
    MAX_FUNNEL_SVG_KEY_BYTES, MAX_FUNNEL_SVG_LAYERS, MAX_FUNNEL_SVG_SOURCE_COMMANDS,
    MAX_FUNNEL_SVG_WORK,
};
pub mod funnel_motion;
pub use funnel_motion::{
    FunnelMotion, FunnelMotionFrame, FunnelMotionLabel, FunnelMotionLabelChannel,
    FunnelMotionMarkChannel, FunnelMotionOptions, FunnelMotionPaintFrame, FunnelMotionPart,
    FunnelMotionPartRole, FunnelMotionSeparator, FunnelMotionSeparatorKey, funnel_motion_paint,
};
pub mod calendar_layout;
pub use calendar_layout::{
    CalendarCell, CalendarCivilDate, CalendarDayLabel, CalendarLayout, CalendarLayoutMode,
    CalendarLayoutOptions, CalendarLegendPosition, CalendarPanel, CalendarTextStyle,
    CalendarWeekday, CalendarYearLegendContext, CalendarYearLegendOptions,
    CalendarYearLegendTextFactory, ComputedCalendarDay, ComputedCalendarMonth,
    MAX_CALENDAR_LAYOUT_DAYS, calendar_layout, calendar_layout_with_color_profile,
    calendar_layout_with_color_profile_and_year_legend, calendar_layout_with_year_legend,
    calendar_layout_zoned, calendar_layout_zoned_with_color_profile,
};
pub mod area_bump;
pub use area_bump::{
    AreaBumpAlign, AreaBumpAxis, AreaBumpCell, AreaBumpComputedSeries, AreaBumpDatum,
    AreaBumpFocusStyle, AreaBumpInterpolation, AreaBumpLabelCandidate,
    AreaBumpLabelPlacementOptions, AreaBumpLabelSide, AreaBumpLabelText, AreaBumpLabels,
    AreaBumpLayout, AreaBumpMeasuredLabel, AreaBumpMissing, AreaBumpOptions, AreaBumpPlacedLabel,
    AreaBumpSeries, AreaBumpSeriesStyle, AreaBumpSlice, AreaBumpTieBreak, AreaBumpX,
    MAX_AREA_BUMP_CELLS, area_bump, layout_area_bump,
};
pub mod bump_layout;
pub use bump_layout::{
    BumpAxes, BumpComputedSeries, BumpDatum, BumpEndpoint, BumpEndpointLabelContext,
    BumpEndpointLabelFactory, BumpEndpointLabelStyle, BumpEndpointLabels, BumpFactories,
    BumpInterpolation, BumpLayout, BumpLayoutOptions, BumpPoint, BumpPointContext,
    BumpPointFactory, BumpPointStyle, BumpPointWidgetContext, BumpPointWidgetData, BumpSeries,
    BumpSeriesStyle, MAX_BUMP_POINTS, bump_layout, bump_layout_with_factories,
    bump_layout_with_label_factory, bump_layout_with_point_factory, bump_point_widgets,
    bump_widget_frame,
};
pub mod marimekko_layout;
pub use marimekko_layout::{
    ComputedMarimekkoCategory, MAX_MARIMEKKO_CELLS, MarimekkoAxes, MarimekkoCategory,
    MarimekkoCategoryAxis, MarimekkoCell, MarimekkoDimensionStyle, MarimekkoGrid, MarimekkoLayout,
    MarimekkoLayoutOptions, marimekko_layout, marimekko_with_options,
};
pub mod tree_canvas;
pub use tree_canvas::{
    MAX_TREE_CANVAS_LAYERS, MAX_TREE_CANVAS_PIXELS, MAX_TREE_CANVAS_WORK, TreeCanvasBudget,
    TreeCanvasFrame, TreeCanvasLabelContext, TreeCanvasLabelQualification, TreeCanvasLayer,
    TreeCanvasLayerContext, TreeCanvasLayerPlan, TreeCanvasLinkContext, TreeCanvasLinkGenerator,
    TreeCanvasMeshOptions, TreeCanvasNodeContext, TreeCanvasOptions, TreeCanvasPlan,
    TreeCanvasRole,
};
#[cfg(all(feature = "canvas", target_arch = "wasm32"))]
pub use tree_canvas::{
    PreparedTreeCanvas, TreeCanvasCallbacks, TreeCanvasLabelRenderer, TreeCanvasLayerRenderer,
    TreeCanvasLinkRenderer, TreeCanvasNodeRenderer, draw_tree_canvas, prepare_tree_canvas,
};
pub mod tree_events;
pub use tree_events::{TreeEventFrame, TreeLinkEventData, TreeNodeEventData};
pub mod tree_motion;
pub use tree_motion::{
    TreeMotion, TreeMotionFrame, TreeMotionLabel, TreeMotionLabelData, TreeMotionLabelProps,
    TreeMotionLink, TreeMotionLinkKey, TreeMotionLinkProps, TreeMotionNode, TreeMotionNodeProps,
    TreeMotionOptions, TreeMotionPhase,
};
pub mod tree_motion_paint;
pub mod tree_tooltip;
pub use tree_tooltip::TreeTooltipData;
pub mod tree_link_tooltip;
pub use tree_link_tooltip::TreeLinkTooltipData;
pub mod tree_svg;
pub use tree_svg::{
    MAX_TREE_SVG_COMPONENTS, MAX_TREE_SVG_KEY_BYTES, MAX_TREE_SVG_LAYERS,
    MAX_TREE_SVG_SOURCE_COMMANDS, MAX_TREE_SVG_WORK, TreeSvgBudget, TreeSvgExtrasPolicy,
    TreeSvgFrame, TreeSvgLayer, TreeSvgLayerKind, TreeSvgLinkGenerator, TreeSvgOccurrence,
    TreeSvgPlan, tree_svg_layout, tree_svg_layout_with_activity, tree_svg_layout_with_factories,
};
pub mod hierarchy_layout;
pub use hierarchy_layout::{
    CirclePackingLayoutOptions, HierarchyFill, HierarchyLabelCandidate,
    HierarchyLabelPlacementOptions, HierarchyLabelStyle, HierarchyLabelText, HierarchyLayout,
    HierarchyLayoutNode, HierarchyMeasuredLabel, HierarchyNodeStyle, HierarchyNodeWidgetContext,
    HierarchyNodeWidgetData, HierarchyNodeWidgetLabel, HierarchyPlacedLabel, HierarchyStyleOptions,
    HierarchyTreemapTile, HierarchyView, HierarchyWidgetKind, IcicleDirection, IcicleLayoutOptions,
    TreemapLayoutOptions, TreemapLayoutState, TreemapParentLabelPosition, circle_packing_layout,
    hierarchy_node_widgets, hierarchy_widget_frame, icicle_layout, treemap_layout,
};
pub mod hierarchy_focus;
pub use hierarchy_focus::{
    HierarchyFocusController, HierarchyFocusMotion, MAX_HIERARCHY_FOCUS_HISTORY,
};
pub mod heatmap_layout;
pub use heatmap_layout::{
    ComputedHeatmapCell, HeatmapAxes, HeatmapAxis, HeatmapBandPadding, HeatmapCellContext,
    HeatmapCellFactory, HeatmapCellGeometry, HeatmapCellKey, HeatmapCellWidgetContext,
    HeatmapCellWidgetData, HeatmapFactories, HeatmapHoverTarget, HeatmapLabelContext,
    HeatmapLabelFactory, HeatmapLayout, HeatmapLayoutOptions, HeatmapShape, HeatmapSizeVariation,
    HeatmapTextStyle, MAX_HEATMAP_AXIS_TICKS, MAX_HEATMAP_CELLS, heatmap_cell_widgets,
    heatmap_layout, heatmap_layout_with_cell_factory, heatmap_layout_with_color_profile,
    heatmap_layout_with_color_profile_and_cell_factory,
    heatmap_layout_with_color_profile_and_factories, heatmap_layout_with_factories,
};
pub mod bar_styles;
pub use bar_styles::{
    BarColorBy, BarDatumContext, BarDatumGeometry, BarFactories, BarGeometryFactory,
    BarLabelContext, BarLabelFactory, BarLabelPosition, BarLabelValue, BarLabels, BarLegendSource,
    BarStyleOptions, BarTextStyle, BarTotalKind, BarTotalMode, BarTotals, BarWidgetContext,
    BarWidgetData, BarZeroExtentLabels, CustomBarLayout, ScaledBarLayout, ScaledCustomBarLayout,
    StyledBarDatum, StyledBarLayout, StyledBarTotal, bar_layout_with_bar_factory,
    bar_layout_with_factories, bar_layout_with_ordinal_colors, bar_layout_with_scale_options,
    bar_layout_with_scale_options_and_bar_factory, bar_layout_with_scale_options_and_factories,
    bar_layout_with_style, bar_widget_frame, bar_widgets, bar_with_style,
};
pub mod polar_axes;
pub use polar_axes::{
    MAX_POLAR_TICKS, PolarAxesOptions, PolarAxisStyle, PolarFrame, PolarGridStyle,
    PolarTextRotation, PolarTick, PolarTickOptions, append_polar_axes, polar_axes,
    polar_bar_with_axes, polar_category_ticks, polar_numeric_ticks,
};
pub mod radial_bar;
pub use radial_bar::{
    MAX_RADIAL_BAR_CELLS, RadialBarLabelText, RadialBarLabels, StackedRadialArcStyle,
    StackedRadialBarLayout, StackedRadialBarOptions, StackedRadialRing, StackedRadialSegment,
    layout_stacked_radial_bar, layout_stacked_radial_bar_with_arc_style, stacked_radial_bar,
    stacked_radial_bar_with_arc_style,
};
pub mod sunburst_layout;
pub use sunburst_layout::{
    MAX_SUNBURST_LABEL_MASK_WORK, SunburstArc, SunburstColorBy, SunburstLabelCandidate,
    SunburstLabelClip, SunburstLabelContext, SunburstLabelFactory, SunburstLabelOptions,
    SunburstLabelPlacementOptions, SunburstLabelPlacementStats, SunburstLabelText, SunburstLayout,
    SunburstLayoutNode, SunburstLayoutOptions, SunburstMeasuredLabel, SunburstPlacedLabel,
    sunburst_layout, sunburst_layout_with_label_factory, sunburst_with_options,
};
pub mod waffle_layout;
pub use waffle_layout::{
    WaffleAllocation, WaffleBorderColorContext, WaffleBorderColorFactory, WaffleBorderTarget,
    WaffleCell, WaffleCellContext, WaffleCellWidgetContext, WaffleCellWidgetData, WaffleEmptyStyle,
    WaffleFactories, WaffleFillDirection, WaffleGroup, WaffleGroupColorContext,
    WaffleGroupColorFactory, WaffleLayout, WaffleLayoutOptions, WaffleMode, WaffleValueFormatter,
    waffle_area_interaction, waffle_cell_widgets, waffle_layout, waffle_layout_with_cell_factory,
    waffle_layout_with_factories, waffle_layout_with_factories_and_cell_factory,
    waffle_svg_validate_inputs,
};
pub mod scene;
pub mod specialized;
pub mod text_wrap;
pub use sankey_styles::{
    SankeyLabelOrientation, SankeyLabelPosition, SankeyLabelStyle, SankeyLinkColor,
    SankeyLinkStyle, SankeyNodeStyle, SankeyOrientation, SankeyReturnSide, SankeyStyleLink,
    SankeyStyleOptions, SankeyStyledLayout, SankeyStyledLink, SankeyStyledNode, SankeyStyledRoute,
    circular_sankey_with_style, sankey_with_style,
};
pub mod line_styles;
pub use line_styles::{
    LineLayout, LinePointContext, LinePointGeometry, LinePointLabelSite, LinePointLabelText,
    LinePointLabels, LinePointX, LineSeriesStyle, LineSite, LineSlice, LineStyleOptions,
    line_layout_with_ordinal_colors, line_layout_with_point_factory, line_layout_with_style,
    line_with_style,
};
pub mod line_scales;
pub use line_scales::{
    LineScaleOptions, PiecewiseLineLayout, PiecewiseLineScaleOptions, PointLineDatum,
    PointLineLayout, PointLineOptions, PointLineSeries, PointLineSite, ResolvedLinePointScale,
    ScaledLineLayout, line_layout_with_piecewise_scale_options,
    line_layout_with_piecewise_scale_options_and_point_factory, line_layout_with_scale_options,
    line_layout_with_scale_options_and_colors, line_layout_with_scale_options_and_point_factory,
    point_line_layout, point_line_layout_with_point_factory,
};
pub mod scatter_layout;
pub use scatter_layout::{
    ResolvedScatterAxis, ScatterAxes, ScatterAxisScale, ScatterBound, ScatterDatum,
    ScatterLabelText, ScatterLabels, ScatterLayout, ScatterLayoutOptions, ScatterMissingSize,
    ScatterNodeContext, ScatterNodeGeometry, ScatterNodeMetadata, ScatterNodeShape,
    ScatterNodeStyle, ScatterNodeWidgetContext, ScatterNodeWidgetData, ScatterPointScale,
    ScatterScaleOptions, ScatterSeries, ScatterSite, ScatterSize, ScatterSizeUnit, scatter_layout,
    scatter_layout_with_node_factory, scatter_node_widgets,
};
pub mod swarm_layout;
pub use swarm_layout::{
    SwarmGroup, SwarmGroupLayout, SwarmLayout, SwarmLayoutOptions, SwarmNodeContext,
    SwarmNodeShape, SwarmNodeStyle, SwarmNodeWidgetContext, SwarmNodeWidgetData, SwarmOrientation,
    SwarmPoint, SwarmPointMetadata, SwarmSite, SwarmValueFit, swarm_layout,
    swarm_layout_with_node_factory, swarm_node_widgets, swarm_widget_frame,
};
pub mod stream_layout;
pub use stream_layout::{
    MAX_STREAM_CELLS, StreamDotColorFactory, StreamDotContext, StreamDotOptions, StreamDotPosition,
    StreamDotSizeFactory, StreamDotStyleContext, StreamDotWidgetContext, StreamDotWidgetData,
    StreamFactories, StreamLayer, StreamLayerBorderColorFactory, StreamLayerColorFactory,
    StreamLayerLabelFactory, StreamLayerPathContext, StreamLayerStyle, StreamLayerStyleContext,
    StreamLayout, StreamLayoutOptions, StreamSample, StreamSlice, StreamValueFormatter,
    stream_dot_widgets, stream_layout, stream_layout_with_dot_factory,
    stream_layout_with_factories, stream_layout_with_factories_and_dot_factory,
};
pub mod crosshair;
pub use crosshair::{
    ActiveInteraction, CROSSHAIR_X_ID, CROSSHAIR_Y_ID, CrosshairOptions, CrosshairType,
    InteractionAnchor, InteractionBinding, InteractionPartDatum, InteractionRegion,
    InteractionSite, POLAR_SPOKE_ID, PickingProfile, SceneInteraction, append_crosshair,
    crosshair_marks, interaction_tooltip_text, validate_motion_scene,
};
pub mod radar_interaction;
pub use parallel_coordinates::{
    MAX_PARALLEL_AXIS_TICKS, MAX_PARALLEL_DIMENSIONS, MAX_PARALLEL_RECORDS, ParallelAxisStyle,
    ParallelCoordinatesLayout, ParallelCoordinatesOptions, ParallelDatum, ParallelDimension,
    ParallelDimensionLayout, ParallelFilterController, ParallelFilterMissing, ParallelFilterRange,
    ParallelLayout, ParallelLineStyle, ParallelMissing, ParallelRowLayout, ParallelScaleOptions,
    ParallelTextStyle, ParallelTicksPosition, parallel_coordinates_with_options,
    parallel_layout_with_scale_options,
};
pub use radar_interaction::{
    PolarSlice, PolarSliceDirection, PolarSliceIndex, RadarInteractionOptions, RadarLayout,
    RadarScaledLayout, RadarSliceMetadata, RadarSliceOrder, RadarSliceRow, radar_layout,
    radar_layout_with_point_and_label_factories, radar_layout_with_point_factory,
    radar_layout_with_point_label_factory, radar_layout_with_value_scale,
    radar_layout_with_value_scale_and_point_and_label_factories,
    radar_layout_with_value_scale_and_point_factory,
    radar_layout_with_value_scale_and_point_label_factory,
};
pub mod time;
pub use datetime::{
    DateTimeFormat, DateTimeParseOptions, MAX_TIME_FORMAT_BYTES, MAX_TIME_FORMAT_TOKENS,
    MAX_TIME_TEMPLATE_DEPTH, ParseFold, ParseGap, SUPPORTED_TIME_LOCALES,
    TIME_LOCALE_UPSTREAM_COMMIT, TIME_LOCALE_UPSTREAM_VERSION, TimeLocale, TimeZone,
};
#[cfg(feature = "timezone")]
pub use datetime::{iana_time_database_version, iana_timestamp_bounds};
#[cfg(feature = "raster")]
pub mod raster_surface;
pub mod widget;
mod widget_source_eq;
pub use axes::{
    AxisOptions, AxisSide, CartesianAxes, CategoryAxisOptions, ChartScale, ScaleKind, ValueFormat,
    axis,
};
#[cfg(feature = "raster")]
pub use raster_surface::{
    RasterEditableBrushSnapshot, RasterSurface, RasterSurfaceBounds, RasterSurfaceHandle,
    RasterSurfaceOptions, RasterSurfaceSnapshot, RasterSurfaceWidget,
};
#[cfg(feature = "geojson")]
pub mod geodata;
pub mod motion;
pub mod stack;
pub use cartesian::{
    BarLayout, BarOptions, BarSeries, Curve, DualAxisOptions, DualAxisSeries, HeatCell,
    HeatmapOptions, LineOptions, Point, ScatterOptions, Series, StreamOffset, StreamOptions,
    YAxisOptions, YAxisSide, bar, bump, dual_axis, heatmap, line, scatter, stream,
};
pub use glory::style::Color;
pub use radial::{
    ArcLabelRadiusMeasure, CirclePackingAlgorithm, FlowLink, FlowNode, FunnelOptions,
    HierarchyDatum, HierarchyOptions, MAX_ENCLOSURE_TESTS, PackingCircle, PieArcLabels,
    PieLabelText, PieLinkColor, PieLinkLabels, PieOptions, PieStyleOptions, PieTextStyle,
    RadarGridOptions, RadarGridShape, RadarGridTickMode, RadarLayoutOptions, RadarLineStyle,
    RadarOptions, RadarPointContext, RadarPointGeometry, RadarPointLabelContext, RadarPointOptions,
    RadarPointShape, RadarSeries, RadarSeriesStyle, RadarTextStyle, RadarValueScale,
    RadarValueScaleKind, RadarValueScaleOptions, RadarValueTick, RadialBarOptions, RadialDatum,
    Resquarify, ResquarifyStats, SankeyAlignment, SankeyLayoutOptions, SankeyOptions,
    TreeActivityComponentContext, TreeActivityComponentData, TreeActivityFactories,
    TreeActivityLayout, TreeActivityOptions, TreeActivityState, TreeActivityWidgetContext,
    TreeActivityWidgetData, TreeComponentContext, TreeComponentData, TreeComputedCanvasLabel,
    TreeComputedLinkStyle, TreeFactories, TreeLabelFactory, TreeLabelFunctionContext,
    TreeLabelOptions, TreeLabelPosition, TreeLabelRotation, TreeLabelWidgetContext,
    TreeLabelWidgetData, TreeLabels, TreeLayout, TreeLink, TreeLinkColor, TreeLinkColorFactory,
    TreeLinkCurve, TreeLinkFunctionContext, TreeLinkModifierContext, TreeLinkOptions,
    TreeLinkThicknessFactory, TreeLinkThicknessModifierFactory, TreeLinkWidgetContext,
    TreeLinkWidgetData, TreeMode, TreeNode, TreeNodeColorFactory, TreeNodeFill,
    TreeNodeFunctionContext, TreeNodeModifierContext, TreeNodeShape, TreeNodeSizeFactory,
    TreeNodeSizeModifierFactory, TreeNodeStyle, TreeNodeWidgetContext, TreeNodeWidgetData,
    TreeOptions, TreeOrientation, TreeStyleOptions, TreeWidgetContext, TreeWidgetData,
    TreeWidgetLabels, TreemapRow, TreemapRowOrientation, TreemapTile, WaffleOptions,
    circle_packing, circle_packing_with_algorithm, enclosing_circle, funnel, icicle, pie, radar,
    radar_with_options, radar_with_point_label_factory, radar_with_value_scale,
    radar_with_value_scale_and_point_label_factory, radial_bar, sankey, sankey_with_iterations,
    sankey_with_layout, squarified_treemap, sunburst, tree, tree_activity_components,
    tree_activity_frame, tree_activity_widgets, tree_canvas_layout,
    tree_canvas_layout_with_activity, tree_canvas_layout_with_factories, tree_components,
    tree_label_widgets, tree_layout, tree_layout_with_activity, tree_layout_with_factories,
    tree_link_widgets, tree_node_widgets, tree_widget_frame, tree_widgets, tree_with_options,
    treemap, treemap_with_tile, waffle,
};
pub use scene::{
    ChartConfig, ChartError, ClipRect, DrawItem, Geometry, Label, LegendItem, LegendRole,
    LegendTarget, MAX_LABEL_BYTES, MAX_MARKS, Margin, Mark, MarkOpacityGroup, PaintItem, Result,
    Scene, TextAnchor, Theme,
};
pub use specialized::{
    BoxSample, BulletDatum, CalendarDay, GeoFeature, NetworkLink, NetworkNode, NetworkOptions,
    ParallelRecord, Projection, boxplot, bullet, calendar, chord, choropleth, network,
    parallel_coordinates,
};
pub use surface::{SurfaceFrameToken, SurfacePhysicalHit};
pub use time::{MAX_TIMESTAMP_MS, TimeTick, UtcTimeScale, format_utc};
pub use widget::{
    Chart, MAX_PLOT_WIDGET_SLOTS, PlotWidgetCompositionContext, PlotWidgetContext, PlotWidgetFrame,
    PlotWidgetPlacement, PlotWidgetSlot, PlotWidgetsComposition, PlotWidgetsData,
    PlotWidgetsLayout, TypedPlotWidgetContext, TypedPlotWidgetFrame, chart, chart_layout,
};
