#[path = "../examples/shared/waffle_regions.rs"]
mod waffle_model;

mod calendar;
mod calendar_layout;
mod calendar_month_spacing;
mod calendar_year_legend;
mod calendar_zoned;
mod funnel_annotations;
mod funnel_annotations_degenerate;
mod funnel_annotations_hosts;
mod funnel_annotations_reference;
mod funnel_custom;
mod funnel_data_model;
mod funnel_factories;
mod funnel_factories_audit;
mod funnel_layout;
mod funnel_motion;
mod funnel_motion_dormant;
mod funnel_paths;
mod funnel_svg;
mod funnel_svg_frame;
#[cfg(feature = "widget")]
mod funnel_widgets;
mod funnel_widgets_audit;
#[cfg(feature = "widget")]
mod funnel_widgets_hosts;
mod heatmap_border_color;
mod heatmap_custom;
mod heatmap_label_color;
mod heatmap_label_text;
mod heatmap_layout;
mod heatmap_provenance_revision2;
#[cfg(feature = "widget")]
mod heatmap_widgets;
mod interaction_regions_audit;
mod pie_layout;
mod pie_styles;
mod polar_axes;
mod radar_custom_points;
mod radar_interaction;
mod radar_point_colors;
mod radar_point_labels;
mod radar_styles;
mod radar_value_scale;
mod radial;
mod radial_box_stroke_reference;
mod radial_layout_interaction;
mod radialbar_border_color;
mod radialbar_label_color;
mod waffle_custom;
mod waffle_custom_audit;
mod waffle_data;
mod waffle_data_svg;
mod waffle_factories;
mod waffle_layout;
mod waffle_regions;
#[cfg(feature = "widget")]
mod waffle_regions_hosts;
mod waffle_svg_audit;
mod waffle_svg_plan;
mod waffle_svg_reference;
#[cfg(feature = "widget")]
mod waffle_widgets;
