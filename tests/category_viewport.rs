use kartis::scales::{BandScale, BandScaleOptions};
use kartis::*;
#[test]
fn value_view_excluding_zero_crops_after_stacking_and_removes_invisible_hits() {
    let c = config();
    let categories = vec!["A".into(), "B".into()];
    let series = [
        BarSeries::new("base", vec![Some(20.), Some(-20.)]),
        BarSeries::new("tip", vec![Some(10.), Some(-10.)]),
    ];
    for horizontal in [false, true] {
        for domain in [[25., 40.], [-40., -25.]] {
            let s = bar(
                &c,
                &categories,
                &series,
                &BarOptions {
                    layout: BarLayout::Stacked,
                    horizontal,
                    value_domain: Some(domain),
                    ..Default::default()
                },
            )
            .unwrap();
            let marks = s
                .marks
                .iter()
                .filter(|m| !m.series.is_empty())
                .collect::<Vec<_>>();
            assert_eq!(marks.len(), 1);
            assert_eq!(marks[0].series, "tip");
            assert_eq!(marks[0].value, domain[0].signum() * 10.);
            if let Geometry::Rect { width, height, .. } = marks[0].geometry {
                let extent = if horizontal {
                    c.inner_width()
                } else {
                    c.inner_height()
                };
                let visible = if horizontal { width } else { height };
                assert!((visible / extent - 1. / 3.).abs() < 1e-10);
            }
        }
    }
}
fn categories() -> Vec<String> {
    (0..8).map(|i| format!("Category {i}")).collect()
}
fn config() -> ChartConfig {
    ChartConfig {
        width: 600.,
        height: 360.,
        ..Default::default()
    }
}
fn rect() -> ClipRect {
    ClipRect::plot(&config())
}
fn data() -> Vec<BarSeries> {
    vec![
        BarSeries::new("positive", vec![Some(10.); 8]),
        BarSeries::new("negative", vec![Some(-4.); 8]),
    ]
}
#[test]
fn fractional_bands_preserve_original_ids_and_inverse_in_both_directions() {
    for range in [[20., 420.], [420., 20.]] {
        let original = BandScale::new(categories(), range, 0.2).unwrap();
        let zoom = original.clone().windowed([0.25, 0.75]).unwrap();
        for i in 0..8 {
            let direction = (range[1] - range[0]).signum();
            let x = original.at(i).unwrap();
            let expected = if direction > 0. {
                range[0] + ((x - range[0]) - 400. * 0.25) * 2.
            } else {
                range[0] - ((range[0] - x - original.bandwidth) - 400. * 0.25) * 2. - zoom.bandwidth
            };
            assert!((zoom.at(i).unwrap() - expected).abs() < 1e-10);
            let center = zoom.at(i).unwrap() + zoom.bandwidth / 2.;
            if (20. ..=420.).contains(&center) {
                assert_eq!(zoom.invert(center), Some(categories()[i].as_str()));
            }
        }
        assert_eq!(zoom.invert(19.), None);
        assert_eq!(zoom.invert(421.), None);
        let reset = zoom.windowed([0., 1.]).unwrap();
        for i in 0..8 {
            assert!((reset.at(i).unwrap() - original.at(i).unwrap()).abs() < 1e-10);
        }
    }
}
#[test]
fn category_navigation_brushes_fractional_windows_and_resize_is_exact() {
    let mut v = CategoryViewport::new(categories(), rect(), ViewportLimits::default()).unwrap();
    assert_eq!(v.controller().limits().max_zoom, 8.);
    let p = rect();
    let w = v
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points((p.width / 4., 0.), (p.width * 0.75, p.height)).unwrap(),
            axes: ViewportSelection::X,
        })
        .unwrap();
    assert_eq!(w.domain, [2., 6.]);
    assert_eq!(w.normalized, [0.25, 0.75]);
    assert_eq!(w.categories, categories()[2..6]);
    let old = v.controller().domains();
    v.resize(ClipRect {
        x: 30.,
        y: 20.,
        width: 900.,
        height: 600.,
    })
    .unwrap();
    assert_eq!(old, v.controller().domains());
    let before = v.clone();
    assert!(
        v.apply(ViewportRequest::Pan {
            delta: (f64::NAN, 0.),
            axes: ViewportSelection::X
        })
        .is_err()
    );
    assert_eq!(before, v);
    assert_eq!(
        v.apply(ViewportRequest::Reset).unwrap().categories,
        categories()
    );
    assert!(
        CategoryViewport::new(
            categories(),
            rect(),
            ViewportLimits {
                min_zoom: 20.,
                max_zoom: 10.,
                bounded: true
            }
        )
        .is_err()
    );
    assert!(CategoryViewport::resolve(&["a".into(), "a".into()], [0., 1.]).is_err());
}
#[test]
fn zoomed_bars_crop_category_edges_without_changing_stacks_colors_or_ids() {
    for horizontal in [false, true] {
        for layout in [BarLayout::Grouped, BarLayout::Stacked, BarLayout::Percent] {
            let c = config();
            let base = bar(
                &c,
                &categories(),
                &data(),
                &BarOptions {
                    horizontal,
                    layout,
                    ..Default::default()
                },
            )
            .unwrap();
            let zoom = bar(
                &c,
                &categories(),
                &data(),
                &BarOptions {
                    horizontal,
                    layout,
                    category_window: Some([0.28, 0.72]),
                    category_axis: CategoryAxisOptions {
                        tick_count: 20,
                        ..Default::default()
                    },
                    ..Default::default()
                },
            )
            .unwrap();
            let data_marks = zoom
                .marks
                .iter()
                .filter(|m| !m.series.is_empty())
                .collect::<Vec<_>>();
            assert!(!data_marks.is_empty());
            assert!(data_marks.len() < base.marks.iter().filter(|m| !m.series.is_empty()).count());
            for m in data_marks {
                let old = base.marks.iter().find(|old| old.id == m.id).unwrap();
                assert_eq!(m.fill, old.fill);
                assert_eq!(m.value, old.value);
                if let Geometry::Rect {
                    x,
                    y,
                    width,
                    height,
                } = m.geometry
                {
                    let (s, e, lo, hi) = if horizontal {
                        (y, y + height, c.margin.top, c.height - c.margin.bottom)
                    } else {
                        (x, x + width, c.margin.left, c.width - c.margin.right)
                    };
                    assert!(s >= lo - 1e-9 && e <= hi + 1e-9);
                }
            }
            let ticks = zoom
                .labels
                .iter()
                .filter(|l| l.text.starts_with("Category "))
                .collect::<Vec<_>>();
            assert!(ticks.len() >= 3);
            zoom.validate().unwrap();
        }
    }
}
#[test]
fn categorical_combo_window_clips_real_paths_and_preserves_point_identity() {
    let values = categories();
    let data = [
        ComboSeries::new(
            "bars",
            ComboKind::Bar,
            values
                .iter()
                .map(|v| ComboPoint::new(v.as_str(), 10.))
                .collect(),
        ),
        ComboSeries::new(
            "line",
            ComboKind::Line,
            values
                .iter()
                .enumerate()
                .map(|(i, v)| ComboPoint::new(v.as_str(), i as f64 + 3.))
                .collect(),
        ),
    ];
    let options = ComboOptions {
        x: ComboXAxis::Categories {
            values,
            padding: 0.1,
        },
        category_window: Some([0.25, 0.75]),
        ..Default::default()
    };
    let scene = combo(&config(), &data, &options).unwrap();
    scene.validate().unwrap();
    assert!(
        scene
            .marks
            .iter()
            .any(|m| m.series == "line" && matches!(m.geometry, Geometry::Path(_)))
    );
    assert_eq!(
        scene
            .marks
            .iter()
            .filter(|m| m.series == "line" && matches!(m.geometry, Geometry::Circle { .. }))
            .count(),
        4
    );
    assert!(
        combo(
            &config(),
            &[],
            &ComboOptions {
                category_window: Some([0., 1.]),
                ..Default::default()
            }
        )
        .is_err()
    );
}
#[test]
fn independent_transform_roundtrips_and_invalid_proposals_are_atomic() {
    let mut v = DomainViewport::new(
        ViewportAxes {
            x: ViewportAxis::new([0., 8.], ScaleKind::Linear),
            left: Some(ViewportAxis::new([0., 100.], ScaleKind::Linear)),
            right: None,
        },
        rect(),
        ViewportLimits::default(),
    )
    .unwrap();
    let p = rect();
    let t = ViewportTransform {
        scale_x: 4.,
        scale_y: 2.,
        translate_x: -p.width,
        translate_y: -p.height / 2.,
    };
    let d = v
        .apply(ViewportRequest::TransformXY {
            transform: t,
            axes: ViewportSelection::Both,
        })
        .unwrap();
    assert_eq!(d.x, [2., 4.]);
    assert_eq!(d.left, Some([25., 75.]));
    assert_eq!(v.transform_xy(), t);
    assert!(v.transform_for(ViewportSelection::Both).is_err());
    let old = v.clone();
    assert!(
        v.apply(ViewportRequest::TransformXY {
            transform: ViewportTransform {
                scale_y: f64::NAN,
                ..t
            },
            axes: ViewportSelection::Both
        })
        .is_err()
    );
    assert_eq!(old, v);
    let d2 = v
        .apply(ViewportRequest::TransformXY {
            transform: t,
            axes: ViewportSelection::Both,
        })
        .unwrap();
    assert_eq!(d, d2);
}

#[test]
fn category_viewport_supports_reversed_directions_and_piecewise_value_scales() {
    let p = rect();
    let piecewise = ResolvedContinuousScale::piecewise(&PiecewiseScaleOptions {
        domain: vec![0., 10., 100.],
        range: vec![p.y + p.height, p.y + p.height / 2., p.y],
        continuous: ContinuousScaleOptions::default(),
    })
    .unwrap();
    let mut vp = CategoryViewport::with_value_axes(
        categories(),
        p,
        ViewportLimits::default(),
        Some(ViewportAxis::new([0., 100.], ScaleKind::Linear)),
        None,
    )
    .unwrap()
    .with_directions(ViewportDirections {
        x: true,
        left: false,
        right: false,
    })
    .unwrap()
    .with_piecewise_value_scales(Some(piecewise.chart_scale()), None)
    .unwrap();

    let w = vp
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points((0., 0.), (p.width * 0.25, p.height * 0.5)).unwrap(),
            axes: ViewportSelection::Both,
        })
        .unwrap();
    assert_eq!(w.domain, [6., 8.]);
    assert_eq!(w.normalized, [0.75, 1.]);
    assert_eq!(w.categories, categories()[6..8]);
    let stops = vp.controller().piecewise_domains().unwrap().left.unwrap();
    assert!((stops[0] - 10.).abs() < 1e-9);
    assert!((stops[2] - 100.).abs() < 1e-9);
}

#[test]
fn stream_swarm_and_heatmap_layouts_expose_viewport_adapters() {
    let c = config();
    let stream_keys: Vec<CategoryKey> =
        (0..5).map(|i| CategoryKey::from(format!("Q{i}"))).collect();
    let stream_series = [
        BarSeries::new(
            "a",
            vec![Some(10.), Some(20.), Some(15.), Some(30.), Some(25.)],
        ),
        BarSeries::new(
            "b",
            vec![Some(5.), Some(12.), Some(18.), Some(8.), Some(14.)],
        ),
    ];
    let stream = stream_layout(
        &c,
        &stream_keys,
        &stream_series,
        &StreamLayoutOptions {
            x_scale: PointScaleOptions {
                reverse: true,
                ..Default::default()
            },
            y_scale: ContinuousScaleOptions {
                reverse: true,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .unwrap();
    let y_opts = stream.viewport_y_scale_options();
    assert!(y_opts.reverse);
    assert_eq!(y_opts.nice, ScaleNice::Off);
    let mut sv = stream
        .viewport_controller(ViewportLimits::default())
        .unwrap();
    assert_eq!(
        sv.directions(),
        ViewportDirections {
            x: true,
            left: true,
            right: false
        }
    );
    let sd = sv
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points(
                (0., 0.),
                (stream.plot.width * 0.5, stream.plot.height * 0.5),
            )
            .unwrap(),
            axes: ViewportSelection::Both,
        })
        .unwrap();
    assert_eq!(sd.x, [2., 4.]);

    let swarm_points = [
        SwarmPoint::new("p1", "g0", 10.),
        SwarmPoint::new("p2", "g1", 30.),
        SwarmPoint::new("p3", "g2", 50.),
        SwarmPoint::new("p4", "g3", 90.),
    ];
    let vertical_swarm = swarm_layout(
        &c,
        &swarm_points,
        &SwarmLayoutOptions {
            groups: Some(
                ["g0", "g1", "g2", "g3"]
                    .into_iter()
                    .map(SwarmGroup::new)
                    .collect(),
            ),
            ..Default::default()
        },
    )
    .unwrap();
    let mut v_cat = vertical_swarm
        .category_viewport(ViewportLimits::default())
        .unwrap();
    let vw = v_cat
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points(
                (0., 0.),
                (vertical_swarm.plot.width * 0.5, vertical_swarm.plot.height),
            )
            .unwrap(),
            axes: ViewportSelection::X,
        })
        .unwrap();
    assert_eq!(vw.categories, vec!["g0", "g1"]);

    let horizontal_swarm = swarm_layout(
        &c,
        &swarm_points,
        &SwarmLayoutOptions {
            orientation: SwarmOrientation::Horizontal,
            groups: Some(
                ["g0", "g1", "g2", "g3"]
                    .into_iter()
                    .map(SwarmGroup::new)
                    .collect(),
            ),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        horizontal_swarm
            .category_viewport(ViewportLimits::default())
            .is_err()
    );
    let mut hv = horizontal_swarm
        .viewport_controller(ViewportLimits::default())
        .unwrap();
    let hd = hv
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points(
                (0., 0.),
                (
                    horizontal_swarm.plot.width * 0.5,
                    horizontal_swarm.plot.height * 0.5,
                ),
            )
            .unwrap(),
            axes: ViewportSelection::Both,
        })
        .unwrap();
    assert_eq!(hd.left, Some([0., 2.]));

    // Inset swarm value range: 100x100 plot with diameter-20 (radius-10) nodes
    // places domain [0, 100] at plot-local [10, 90]; brushing 10..50 resolves [0, 50].
    let inset_cfg = ChartConfig {
        width: 100.,
        height: 100.,
        margin: Margin {
            top: 0.,
            right: 0.,
            bottom: 0.,
            left: 0.,
        },
        ..Default::default()
    };
    let inset_points = [
        SwarmPoint::new("a", "g0", 0.),
        SwarmPoint::new("b", "g1", 100.),
    ];
    let inset_horiz = swarm_layout(
        &inset_cfg,
        &inset_points,
        &SwarmLayoutOptions {
            orientation: SwarmOrientation::Horizontal,
            value_domain: Some([0., 100.]),
            value_scale: ContinuousScaleOptions {
                nice: ScaleNice::Off,
                ..Default::default()
            },
            node: SwarmNodeStyle {
                shape: SwarmNodeShape::Circle { diameter: 20. },
                ..Default::default()
            },
            value_axis: None,
            group_axis: None,
            ..Default::default()
        },
    )
    .unwrap();
    let mut ih_vp = inset_horiz
        .viewport_controller(ViewportLimits::default())
        .unwrap();
    let ih_dom = ih_vp
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points((10., 0.), (50., 100.)).unwrap(),
            axes: ViewportSelection::X,
        })
        .unwrap();
    assert!((ih_dom.x[0] - 0.).abs() < 1e-12);
    assert!((ih_dom.x[1] - 50.).abs() < 1e-12);

    let inset_vert = swarm_layout(
        &inset_cfg,
        &inset_points,
        &SwarmLayoutOptions {
            orientation: SwarmOrientation::Vertical,
            value_domain: Some([0., 100.]),
            value_scale: ContinuousScaleOptions {
                nice: ScaleNice::Off,
                ..Default::default()
            },
            node: SwarmNodeStyle {
                shape: SwarmNodeShape::Circle { diameter: 20. },
                ..Default::default()
            },
            value_axis: None,
            group_axis: None,
            ..Default::default()
        },
    )
    .unwrap();
    let mut iv_cat = inset_vert
        .category_viewport(ViewportLimits::default())
        .unwrap();
    iv_cat
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points((0., 50.), (100., 90.)).unwrap(),
            axes: ViewportSelection::Y,
        })
        .unwrap();
    let iv_left = iv_cat.controller().domains().left.unwrap();
    assert!((iv_left[0] - 0.).abs() < 1e-12);
    assert!((iv_left[1] - 50.).abs() < 1e-12);

    let heat_cells = [
        HeatCell::new("r0", "c0", 1.),
        HeatCell::new("r0", "c3", 4.),
        HeatCell::new("r3", "c0", 2.),
        HeatCell::new("r1", "c1", 3.),
        HeatCell {
            row: "r2".into(),
            column: "c2".into(),
            value: None,
        },
    ];
    let heat = heatmap_layout(
        &c,
        &heat_cells,
        &HeatmapLayoutOptions {
            force_square: true,
            row_order: Some(["r0", "r1", "r2", "r3"].map(String::from).to_vec()),
            column_order: Some(["c0", "c1", "c2", "c3"].map(String::from).to_vec()),
            ..Default::default()
        },
    )
    .unwrap();
    let mut h_ctrl = heat.viewport_controller(ViewportLimits::default()).unwrap();
    assert_eq!(h_ctrl.plot(), heat.plot);
    let h_dom = h_ctrl
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points((0., 0.), (heat.plot.width * 0.5, heat.plot.height * 0.75))
                .unwrap(),
            axes: ViewportSelection::Both,
        })
        .unwrap();
    let (col_win, row_win) = heat.resolve_viewport_windows(h_dom).unwrap();
    assert_eq!(col_win.categories, vec!["c0", "c1"]);
    assert_eq!(row_win.categories, vec!["r0", "r1", "r2"]);
}

#[test]
fn scaled_bar_and_boxplot_layouts_expose_category_and_domain_viewports() {
    let c = config();
    let cats = categories();
    let series = data();
    let bar_scaled = bar_layout_with_scale_options(
        &c,
        &cats,
        &series,
        &BarOptions::default(),
        &BarStyleOptions {
            category_scale: Some(BandScaleOptions::default()),
            category_reverse: true,
            ..Default::default()
        },
        &ContinuousScaleOptions {
            reverse: true,
            nice: ScaleNice::Default,
            ..Default::default()
        },
    )
    .unwrap();
    let bar_v_opts = bar_scaled.viewport_value_scale_options();
    assert!(bar_v_opts.reverse);
    assert_eq!(bar_v_opts.nice, ScaleNice::Off);
    let mut bar_vp = bar_scaled
        .category_viewport(ViewportLimits::default())
        .unwrap();
    let p = rect();
    let bw = bar_vp
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points((0., 0.), (p.width * 0.25, p.height)).unwrap(),
            axes: ViewportSelection::X,
        })
        .unwrap();
    assert_eq!(bw.categories, cats[6..8]);

    let bar_horiz = bar_layout_with_scale_options(
        &c,
        &cats,
        &series,
        &BarOptions {
            horizontal: true,
            category_window: Some([0.25, 0.75]),
            ..Default::default()
        },
        &BarStyleOptions::default(),
        &ContinuousScaleOptions::default(),
    )
    .unwrap();
    assert!(
        bar_horiz
            .category_viewport(ViewportLimits::default())
            .is_err()
    );
    let mut bh_ctrl = bar_horiz
        .viewport_controller(ViewportLimits::default())
        .unwrap();
    let bh_dom = bh_ctrl
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points((0., 0.), (p.width, p.height * 0.5)).unwrap(),
            axes: ViewportSelection::Y,
        })
        .unwrap();
    assert_eq!(bh_dom.left, Some([2., 4.]));

    let observations = [
        BoxObservation::new("o1", "G0", "", Some(10.)),
        BoxObservation::new("o2", "G0", "", Some(20.)),
        BoxObservation::new("o3", "G1", "", Some(15.)),
        BoxObservation::new("o4", "G2", "", Some(30.)),
        BoxObservation::new("o5", "G3", "", Some(40.)),
    ];
    let box_vert = boxplot_layout_with_scale_options(
        &c,
        &observations,
        &BoxPlotLayoutOptions {
            category_scale: Some(BandScaleOptions::default()),
            category_reverse: true,
            ..Default::default()
        },
        &ContinuousScaleOptions::default(),
    )
    .unwrap();
    let mut box_vp = box_vert
        .category_viewport(ViewportLimits::default())
        .unwrap();
    let box_win = box_vp
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points((0., 0.), (p.width * 0.5, p.height)).unwrap(),
            axes: ViewportSelection::X,
        })
        .unwrap();
    assert_eq!(box_win.categories, vec!["G2", "G3"]);

    let box_horiz = boxplot_layout_with_scale_options(
        &c,
        &observations,
        &BoxPlotLayoutOptions {
            orientation: StatisticsOrientation::Horizontal,
            ..Default::default()
        },
        &ContinuousScaleOptions::default(),
    )
    .unwrap();
    assert!(
        box_horiz
            .category_viewport(ViewportLimits::default())
            .is_err()
    );
    let mut box_h_ctrl = box_horiz
        .viewport_controller(ViewportLimits::default())
        .unwrap();
    let box_h_dom = box_h_ctrl
        .apply(ViewportRequest::Brush {
            bounds: Brush::from_points((0., 0.), (p.width, p.height * 0.5)).unwrap(),
            axes: ViewportSelection::Y,
        })
        .unwrap();
    assert_eq!(box_h_dom.left, Some([0., 2.]));
}
