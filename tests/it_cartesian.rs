#[cfg(feature = "widget")]
#[path = "../examples/shared/scatter_widgets.rs"]
mod scatter_model;

mod area_bump;
mod area_bump_labels;
mod bar_border_color;
mod bar_category_band;
mod bar_custom_geometry;
mod bar_index_legend;
mod bar_label_color;
mod bar_label_text;
mod bar_scale_options;
mod bar_styles;
#[cfg(feature = "widget")]
mod bar_widgets;
mod bar_widgets_audit;
#[cfg(feature = "widget")]
mod bar_widgets_hosts;
mod bar_zero_extent_labels;
mod box_colorby_hover_reference;
mod box_parts_ink_owners;
mod box_parts_surface_painted;
mod boxplot_category_scale;
mod boxplot_color_by;
mod boxplot_color_factory;
mod boxplot_color_factory_reference;
mod boxplot_color_legacy_errors;
mod boxplot_color_preflight_regression;
mod boxplot_domain_bounds;
mod boxplot_empty_power_domain;
mod boxplot_interaction;
mod boxplot_layout;
mod boxplot_legend_factory;
mod boxplot_legend_factory_controller;
mod boxplot_legend_factory_reference;
mod boxplot_legend_labels;
mod boxplot_legend_labels_reference;
mod boxplot_stroke_colors;
mod boxplot_summary_domain;
mod boxplot_summary_interpolation;
mod boxplot_value_scale;
mod boxplot_zero_border;
mod bullet_custom;
mod bullet_custom_audit;
mod bullet_layout;
mod bullet_value_scale;
mod bullet_widgets;
mod bump_endpoint_audit;
mod bump_endpoint_factory;
mod bump_endpoint_styles;
mod bump_layout;
mod bump_point_widget_reference;
#[cfg(feature = "widget")]
mod bump_widgets;
#[cfg(feature = "widget")]
mod bump_widgets_hosts;
mod cartesian;
mod combo;
mod combo_audit;
mod combo_intervals;
mod combo_scale_options;
mod curve_variants;
mod line_custom_points;
mod line_interaction;
mod line_scales;
mod line_styles;
mod marimekko_layout;
mod parallel_audit;
mod parallel_coordinates;
mod parallel_filters;
mod parallel_pixels;
mod parallel_scale_profiles;
mod scatter_custom;
mod scatter_layout;
mod scatter_profiles;
#[cfg(feature = "widget")]
mod scatter_widgets;
mod scatter_widgets_audit;
#[cfg(feature = "widget")]
mod scatter_widgets_hosts;
mod scatter_zero_circle;
mod stack;
mod stacked_radial_arc_style;
mod stacked_radial_bar;
mod stream_custom_dots;
mod stream_factories;
mod stream_factories_audit;
#[cfg(feature = "widget")]
mod stream_factories_hosts;
mod stream_layout;
#[cfg(feature = "widget")]
mod stream_widgets;
#[cfg(feature = "widget")]
mod stream_widgets_audit;
mod swarm_custom;
#[cfg(feature = "widget")]
mod swarm_custom_hosts;
mod swarm_layout;
#[cfg(feature = "widget")]
mod swarm_widgets;
mod swarm_widgets_audit;
#[cfg(feature = "widget")]
mod swarm_widgets_hosts;
mod swarm_widgets_model;
