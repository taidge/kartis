use kartis::text_wrap::*;
use kartis::*;

fn label(text: &str) -> Label {
    Label {
        x: 20.,
        y: 30.,
        text: text.into(),
        size: 10.,
        rotation: 0.,
        anchor: TextAnchor::Start,
        color: Color(0, 0, 0, 255),
    }
}
fn measure(request: &SemanticTextRequest) -> Result<SemanticTextMeasurement> {
    let mut advance = 0.;
    for word in request.text.split_inclusive(' ') {
        advance += match word {
            "A " => 12.,
            "B " => 14.,
            "A" => 8.,
            "B" => 10.,
            "C" => 7.,
            "…" => 5.,
            _ => request.text.len() as f64 * 5.,
        };
    }
    request.measured(SemanticTextMetrics {
        advance,
        line_height: request.line_height,
        baseline_from_top: 8.,
        ink_bounds: None,
    })
}
#[test]
fn words_use_actual_candidate_measurements() {
    let result = wrap_label(
        &label("A B C"),
        &ResolvedFont::default(),
        &TextWrapOptions {
            max_width: 15.,
            ..Default::default()
        },
        &mut measure,
    )
    .unwrap();
    assert_eq!(
        result
            .labels
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>(),
        ["A", "B", "C"]
    );
    assert_eq!(result.labels[1].y, 42.);
    assert!(!result.truncated);
}
#[test]
fn nonmonotonic_advances_do_not_cause_premature_breaks() {
    let result = wrap_label(
        &label("fi"),
        &ResolvedFont::default(),
        &TextWrapOptions {
            max_width: 10.,
            mode: TextWrapMode::Graphemes,
            ..Default::default()
        },
        &mut |r| {
            r.measured(SemanticTextMetrics {
                advance: if r.text == "f" { 12. } else { 8. },
                line_height: r.line_height,
                baseline_from_top: 8.,
                ink_bounds: None,
            })
        },
    )
    .unwrap();
    assert_eq!(result.labels[0].text, "fi");
    assert_eq!(result.labels.len(), 1);
}
#[test]
fn clipping_and_measured_ellipsis_are_explicit() {
    let options = TextWrapOptions {
        max_width: 15.,
        max_lines: 1,
        overflow: TextWrapOverflow::Ellipsis,
        ..Default::default()
    };
    let result = wrap_label(
        &label("A B C"),
        &ResolvedFont::default(),
        &options,
        &mut |r| {
            r.measured(SemanticTextMetrics {
                advance: match r.text.as_str() {
                    "A" => 8.,
                    "A " => 12.,
                    "…" => 5.,
                    "A…" => 13.,
                    _ => 30.,
                },
                line_height: r.line_height,
                baseline_from_top: 8.,
                ink_bounds: None,
            })
        },
    )
    .unwrap();
    assert_eq!(result.labels[0].text, "A…");
    assert!(result.truncated);
    let result = wrap_label(
        &label("A B"),
        &ResolvedFont::default(),
        &TextWrapOptions {
            overflow: TextWrapOverflow::Clip,
            ..options
        },
        &mut measure,
    )
    .unwrap();
    assert_eq!(result.labels[0].text, "A");
    assert!(result.truncated);
}
#[test]
fn callback_and_work_failures_preserve_the_scene() {
    let mut scene = ChartConfig::default().scene().unwrap();
    scene.labels.push(label("A B C"));
    let before = scene.clone();
    assert!(
        wrap_scene_label(
            &mut scene,
            0,
            &TextWrapOptions {
                max_measurements: 1,
                ..Default::default()
            },
            &mut measure
        )
        .is_err()
    );
    assert_eq!(scene, before);
    assert!(
        wrap_scene_label(&mut scene, 0, &TextWrapOptions::default(), &mut |_| Err(
            ChartError("font unavailable".into())
        ))
        .is_err()
    );
    assert_eq!(scene, before);
}
#[test]
fn stale_font_resource_measurements_reject() {
    let other = SemanticTextRequest::for_label(
        &label("stale"),
        &ResolvedFont::default(),
        &SemanticTextProfile::default(),
    )
    .unwrap();
    let stale = measure(&other).unwrap();
    assert!(
        wrap_label(
            &label("A"),
            &ResolvedFont::default(),
            &TextWrapOptions {
                revision: 1,
                ..Default::default()
            },
            &mut |_| Ok(stale.clone())
        )
        .is_err()
    );
}
#[test]
fn one_cluster_wider_than_width_is_not_split() {
    let options = TextWrapOptions {
        max_width: 1.,
        mode: TextWrapMode::Graphemes,
        ..Default::default()
    };
    let text = "👩🏽‍🚀";
    assert!(
        wrap_label(
            &label(text),
            &ResolvedFont::default(),
            &options,
            &mut measure
        )
        .is_err()
    );
    let result = wrap_label(
        &label(text),
        &ResolvedFont::default(),
        &TextWrapOptions {
            long_word: TextWrapLongWord::Overflow,
            ..options
        },
        &mut measure,
    )
    .unwrap();
    assert_eq!(result.labels[0].text, text);
}

#[test]
fn svg_exports_scene_text_direction_and_default_wrap_handles_long_cjk_paragraphs() {
    let mut scene = ChartConfig::default().scene().unwrap();
    for (y, text) in [
        (30., "Revenue 2026"),
        (60., "(שלום 123)"),
        (90., "\u{2067}שלום\u{2069} Revenue"),
        (120., "\u{2066}Revenue\u{2069} مرحبا"),
        (150., "123%"),
    ] {
        scene.labels.push(Label {
            x: 100.,
            y,
            text: text.into(),
            color: Color(0, 0, 0, 255),
            size: 12.,
            anchor: TextAnchor::Start,
            rotation: 0.,
        });
    }
    let ltr_svg = render::to_svg(&scene).unwrap();
    assert!(ltr_svg.starts_with("<svg ") && ltr_svg.contains("role=\"img\" direction=\"ltr\""));
    assert!(!ltr_svg.contains("unicode-bidi="));

    scene.typography.direction = SceneTextDirection::Rtl;
    let rtl_svg = render::to_svg(&scene).unwrap();
    assert!(rtl_svg.contains("role=\"img\" direction=\"rtl\""));
    assert!(!rtl_svg.contains("unicode-bidi="));

    scene.typography.direction = SceneTextDirection::Auto;
    let auto_svg = render::to_svg(&scene).unwrap();
    assert!(!auto_svg.contains("direction=\"auto\""));
    assert!(auto_svg.contains("role=\"img\" direction=\"ltr\""));
    assert!(auto_svg.contains("direction=\"ltr\" unicode-bidi=\"isolate\">Revenue 2026</text>"));
    assert!(auto_svg.contains("direction=\"rtl\" unicode-bidi=\"isolate\">(שלום 123)</text>"));
    assert!(auto_svg.contains(
        "direction=\"ltr\" unicode-bidi=\"isolate\">\u{2067}שלום\u{2069} Revenue</text>"
    ));
    assert!(auto_svg.contains(
        "direction=\"rtl\" unicode-bidi=\"isolate\">\u{2066}Revenue\u{2069} مرحبا</text>"
    ));
    assert!(auto_svg.contains("direction=\"ltr\" unicode-bidi=\"isolate\">123%</text>"));

    // Non-spacing alphabetic marks (BidiClass::NSM) must be skipped, while
    // non-alphabetic L-class characters (e.g. Devanagari digits) count as L.
    assert_eq!(
        SceneTextDirection::Auto.resolve_for_text("\u{064B}مرحبا"),
        "rtl"
    );
    assert_eq!(
        SceneTextDirection::Auto.resolve_for_text("\u{05B0}abc"),
        "ltr"
    );
    assert_eq!(
        SceneTextDirection::Auto.resolve_for_text("\u{0967} שלום"),
        "ltr"
    );

    let uax9 = include_str!("fixtures/bidi-unicode-16.txt");
    let mut auto_cases = 0usize;
    for row in uax9
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let parts: Vec<_> = row.split(';').collect();
        if parts[1] == "2" {
            auto_cases += 1;
            let input: String = parts[0]
                .split_ascii_whitespace()
                .map(|cp| char::from_u32(u32::from_str_radix(cp, 16).unwrap()).unwrap())
                .collect();
            let expected = if parts[2] == "1" { "rtl" } else { "ltr" };
            assert_eq!(
                SceneTextDirection::Auto.resolve_for_text(&input),
                expected,
                "UAX #9 P2/P3 mismatch on {row}"
            );
        }
    }
    assert_eq!(auto_cases, 19);

    // 242 CJK characters (726 UTF-8 bytes <= MAX_LABEL_BYTES) require > 2,048
    // prefix measurements under full non-monotonic advance scanning.
    let paragraph = "数据可视化排版测试段落".repeat(22);
    let options = TextWrapOptions {
        mode: TextWrapMode::Graphemes,
        max_width: 80.,
        ..Default::default()
    };
    assert!(
        wrap_label(
            &label(&paragraph),
            &ResolvedFont::default(),
            &TextWrapOptions {
                max_measurements: 2048,
                ..options.clone()
            },
            &mut measure,
        )
        .is_err()
    );
    let wrapped = wrap_label(
        &label(&paragraph),
        &ResolvedFont::default(),
        &options,
        &mut measure,
    )
    .unwrap();
    assert!(wrapped.labels.len() > 20);
}

#[cfg(feature = "widget")]
#[test]
fn svg_vertical_writing_mode_and_text_orientation_export_and_guard_non_vertical_hosts() {
    let mut scene = ChartConfig::default().scene().unwrap();
    scene.labels.push(label("縦書き A"));
    assert!(!render::to_svg(&scene).unwrap().contains("writing-mode="));

    scene.typography.writing_mode = SceneWritingMode::VerticalRl;
    let vertical_mixed = render::to_svg(&scene).unwrap();
    assert!(vertical_mixed.contains("writing-mode=\"vertical-rl\""));
    assert!(!vertical_mixed.contains("text-orientation"));

    scene.typography.writing_mode = SceneWritingMode::VerticalLr;
    scene.typography.text_orientation = SceneTextOrientation::Upright;
    scene
        .typography
        .label_whitespace
        .insert(0, LabelWhitespace::Preserve);
    let vertical_upright = render::to_svg(&scene).unwrap();
    assert!(vertical_upright.contains("writing-mode=\"vertical-lr\""));
    assert!(vertical_upright.contains("style=\"white-space:pre;text-orientation:upright\""));

    scene.typography.text_orientation = SceneTextOrientation::Sideways;
    assert!(
        render::to_svg(&scene)
            .unwrap()
            .contains("style=\"white-space:pre;text-orientation:sideways\"")
    );

    assert!(glory::ssr::render(chart(scene.clone())).is_err());
    assert!(glory::ssr::render(chart(scene.clone()).plot(false)).is_ok());

    #[cfg(feature = "raster")]
    {
        use kartis::render::raster::{
            FontRegistry, RasterGlyphOrientation, RasterOptions, RasterVerticalColumns,
            RasterVerticalLayout, render_raster,
        };
        let mut fonts = FontRegistry::new();
        fonts
            .register(include_bytes!("fonts/ABeeZee-Regular.ttf").as_slice(), 0)
            .unwrap();
        let mut ascii_scene = ChartConfig::default().scene().unwrap();
        ascii_scene.labels.push(label("AB"));
        ascii_scene.typography.writing_mode = SceneWritingMode::VerticalRl;
        ascii_scene.typography.text_orientation = SceneTextOrientation::Upright;
        // Horizontal FontRegistry rejects vertical SceneWritingMode.
        assert!(render_raster(&ascii_scene, &fonts, &RasterOptions::default()).is_err());
        // Vertical FontRegistry with matching Upright + RightToLeft renders cleanly.
        let v_fonts = fonts.clone().with_vertical_layout(RasterVerticalLayout {
            orientation: RasterGlyphOrientation::Upright,
            columns: RasterVerticalColumns::RightToLeft,
            column_advance_em: 1.2,
        });
        assert!(render_raster(&ascii_scene, &v_fonts, &RasterOptions::default()).is_ok());
        // Mismatched column direction (VerticalLr on RightToLeft fonts) rejects.
        ascii_scene.typography.writing_mode = SceneWritingMode::VerticalLr;
        assert!(render_raster(&ascii_scene, &v_fonts, &RasterOptions::default()).is_err());

        // Lowered upright vertical labels (outline_labels / painted_labels with
        // rotated_only = false) mount cleanly when fonts match, and reject
        // either remaining semantic labels (rotated_only = true) or mismatched fonts.
        ascii_scene.typography.writing_mode = SceneWritingMode::VerticalRl;
        assert!(
            glory::ssr::render(chart(ascii_scene.clone()).outline_labels(
                v_fonts.clone(),
                OutlineLabelOptions {
                    rotated_only: false,
                    ..Default::default()
                },
            ))
            .is_ok()
        );
        assert!(
            glory::ssr::render(chart(ascii_scene.clone()).painted_labels(
                v_fonts.clone(),
                PaintedLabelOptions {
                    rotated_only: false,
                    ..Default::default()
                },
            ))
            .is_ok()
        );
        assert!(
            glory::ssr::render(chart(ascii_scene.clone()).outline_labels(
                v_fonts.clone(),
                OutlineLabelOptions {
                    rotated_only: true,
                    ..Default::default()
                },
            ))
            .is_err()
        );
        assert!(
            glory::ssr::render(chart(ascii_scene.clone()).outline_labels(
                fonts.clone(),
                OutlineLabelOptions {
                    rotated_only: false,
                    ..Default::default()
                },
            ))
            .is_err()
        );
    }

    // SpringMotion and PropertyMotion reject crossfading visible outgoing labels
    // across different writing modes, while permitting immediate label replacement.
    let mut horiz = ChartConfig::default().scene().unwrap();
    horiz.labels.push(label("Horizontal"));
    let mut vert = horiz.clone();
    vert.typography.writing_mode = SceneWritingMode::VerticalRl;
    let mut spring =
        motion::SpringMotion::new(horiz.clone(), motion::SpringConfig::default()).unwrap();
    assert!(spring.retarget(vert.clone()).is_err());
    let mut prop_fade =
        motion::PropertyMotion::new(horiz.clone(), motion::PropertyMotionOptions::default())
            .unwrap();
    assert!(prop_fade.retarget(vert.clone()).is_err());
    let mut prop_immediate = motion::PropertyMotion::new(
        horiz,
        motion::PropertyMotionOptions {
            topology: motion::FadeMode::Immediate,
            exit: motion::FadeMode::Immediate,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(prop_immediate.retarget(vert).is_ok());
}
