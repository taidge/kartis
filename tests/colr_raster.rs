#![cfg(feature = "raster")]

#[cfg(feature = "widget")]
use std::rc::Rc;

#[cfg(feature = "widget")]
use glory::App;
use kartis::render::Canvas;
use kartis::render::raster::*;
use kartis::*;

const FONT: &[u8] = include_bytes!("fonts/KartisFixtureColrV0.ttf");
fn fonts(palette: u16) -> FontRegistry {
    registered(FONT, ColorGlyphMode::ColrV0 { palette })
}
fn registered(bytes: &[u8], mode: ColorGlyphMode) -> FontRegistry {
    let mut fonts = FontRegistry::new().with_color_glyphs(mode);
    fonts.register(bytes, 0).unwrap();
    fonts
}
fn scene(text: &str) -> Scene {
    let mut scene = ChartConfig {
        width: 240.,
        height: 180.,
        ..Default::default()
    }
    .scene()
    .unwrap();
    scene.labels.push(Label {
        text: text.into(),
        x: 40.,
        y: 140.,
        size: 100.,
        color: Color(0, 255, 0, 128),
        anchor: TextAnchor::Start,
        rotation: 0.,
    });
    scene
}
fn pixel(image: &RenderedImage, x: usize, y: usize) -> &[u8] {
    let index = (y * image.width as usize + x) * 4;
    &image.rgba[index..index + 4]
}
fn options() -> PaintedLabelOptions {
    PaintedLabelOptions {
        rotated_only: false,
        ..Default::default()
    }
}

#[test]
fn colr_requires_opt_in_and_preserves_layer_order_palette_rgba_and_whitespace_indices() {
    let rejected = registered(FONT, ColorGlyphMode::Reject);
    assert_eq!(
        FontRegistry::default().color_glyphs(),
        ColorGlyphMode::Reject
    );
    assert!(render_raster(&scene("B"), &rejected, &Default::default()).is_err());
    assert!(
        rejected
            .painted_label(&scene("B").labels[0], MissingGlyphPolicy::Error)
            .is_err()
    );
    let fonts = fonts(0);
    assert!(
        fonts
            .outline_label(&scene("B").labels[0], MissingGlyphPolicy::Error)
            .is_err()
    );
    let painted = fonts
        .painted_label(&scene("B B").labels[0], MissingGlyphPolicy::Error)
        .unwrap();
    assert_eq!(painted.glyph_count, 3);
    assert_eq!(painted.advance, 300.);
    assert_eq!(painted.layers.len(), 8);
    for (group, glyph) in painted.layers.as_chunks::<4>().0.iter().zip([0, 2]) {
        for (index, layer) in group.iter().enumerate() {
            assert_eq!((layer.glyph, layer.layer), (glyph, index));
            assert!(!layer.commands.is_empty());
        }
        assert_eq!(
            group.iter().map(|layer| layer.color).collect::<Vec<_>>(),
            [
                Color(255, 0, 0, 255),
                Color(0, 0, 255, 128),
                Color(0, 255, 0, 128),
                Color(0, 0, 0, 0),
            ]
        );
        assert_eq!(
            group[0]
                .commands
                .iter()
                .filter(|command| matches!(command, glory::render::PathCommand::Move(_)))
                .count(),
            2,
            "ring contours must remain one winding-rule layer"
        );
    }
}

#[test]
fn analytic_colr_source_over_pixels_cover_holes_palette_switches_and_transparent_foreground() {
    let mut scene = scene("B");
    let image = render_raster(&scene, &fonts(0), &Default::default()).unwrap();
    for (x, y, expected) in [
        (50, 50, [255, 0, 0, 255]),
        (70, 80, [255, 255, 255, 255]),
        (100, 80, [127, 127, 255, 255]),
        (125, 80, [127, 0, 128, 255]),
        (50, 125, [127, 128, 0, 255]),
        (25, 25, [255, 255, 255, 255]),
    ] {
        assert_eq!(pixel(&image, x, y), expected, "palette0 at {x},{y}");
    }

    let alternate = render_raster(&scene, &fonts(1), &Default::default()).unwrap();
    for (x, y, expected) in [
        (50, 50, [0, 180, 0, 255]),
        (70, 80, [255, 255, 255, 255]),
        (100, 80, [255, 255, 127, 255]),
        (125, 80, [128, 218, 0, 255]),
        (50, 125, [0, 218, 0, 255]),
    ] {
        assert_eq!(pixel(&alternate, x, y), expected, "palette1 at {x},{y}");
    }

    scene.labels[0].color.3 = 0;
    let transparent = render_raster(&scene, &fonts(0), &Default::default()).unwrap();
    assert_eq!(pixel(&transparent, 50, 125), [255, 0, 0, 255]);
    assert_eq!(pixel(&transparent, 100, 80), [127, 127, 255, 255]);
    let lowered = painted_labels(&scene, &fonts(0), &options()).unwrap();
    assert_eq!(lowered.layer_count, 4);
    assert_eq!(lowered.labels[&0].layers[2].color, Color(0, 255, 0, 0));
}

#[test]
fn colored_ink_measurement_uses_painted_layers_and_excludes_transparent_extents() {
    let fonts = fonts(0);
    let mut scene = scene("B");
    let measured = fonts
        .measure_layout("B", 100., MissingGlyphPolicy::Error)
        .unwrap();
    assert_eq!(
        measured.ink_bounds.unwrap(),
        RasterTextBounds {
            x: 0.,
            y: -100.,
            width: 100.,
            height: 100.
        }
    );
    assert_eq!(
        fonts
            .measure_label(&scene.labels[0], MissingGlyphPolicy::Error)
            .unwrap()
            .unwrap(),
        RasterTextBounds {
            x: 40.,
            y: 40.,
            width: 100.,
            height: 100.
        }
    );
    scene.labels[0].anchor = TextAnchor::Middle;
    scene.labels[0].rotation = 90.;
    let measured = fonts
        .measure_label(&scene.labels[0], MissingGlyphPolicy::Error)
        .unwrap()
        .unwrap();
    assert!((measured.x - 40.).abs() < 1e-10);
    assert!((measured.y - 90.).abs() < 1e-10);
    assert!((measured.width - 100.).abs() < 1e-10 && (measured.height - 100.).abs() < 1e-10);
}

#[test]
fn cpu_matches_public_painted_geometry_through_rotation_mixed_shaping_and_clipping() {
    let vertical = fonts(0).with_vertical_layout(RasterVerticalLayout {
        orientation: RasterGlyphOrientation::Mixed,
        columns: RasterVerticalColumns::RightToLeft,
        column_advance_em: 1.5,
    });
    for (text, rotation) in [("B", 0.), ("\u{e000}", 0.), ("B\n\u{e000}", 27.)] {
        let mut scene = scene(text);
        scene.labels[0].size = 48.;
        scene.labels[0].x = 140.;
        scene.labels[0].y = 45.;
        scene.labels[0].rotation = rotation;
        scene
            .label_clips
            .insert(0, ClipPath::circle(135., 70., 48.));
        let raster = render_raster(&scene, &vertical, &Default::default()).unwrap();
        let text = vertical
            .painted_label(&scene.labels[0], MissingGlyphPolicy::Error)
            .unwrap();
        // U+E000 is upright and uses the actual OpenType `vert` substitution.
        if scene.labels[0].text == "\u{e000}" {
            assert_eq!(text.layers.len(), 1);
        }
        let clip = scene.label_clips.remove(&0).unwrap();
        scene.labels.clear();
        scene.marks = text
            .layers
            .into_iter()
            .enumerate()
            .map(|(index, layer)| {
                let mut mark = Mark::new(
                    format!("layer:{index}"),
                    Geometry::Path(layer.commands),
                    layer.color,
                );
                mark.clip_path = Some(Box::new(clip.clone()));
                mark
            })
            .collect();
        let vector = render_raster(&scene, &vertical, &Default::default()).unwrap();
        assert_eq!(raster.rgba, vector.rgba);
    }
    let mut canvas = RasterCanvas::new(fonts(0), Default::default()).unwrap();
    canvas.begin(240., 180., Color(255, 255, 255, 255)).unwrap();
    canvas
        .push_clip(ClipRect {
            x: 45.,
            y: 45.,
            width: 80.,
            height: 80.,
        })
        .unwrap();
    canvas.text(&scene("B").labels[0]).unwrap();
    canvas.pop_clip().unwrap();
    canvas.finish().unwrap();
    assert_eq!(pixel(canvas.frame().unwrap(), 42, 50), [255, 255, 255, 255]);
    assert_eq!(pixel(canvas.frame().unwrap(), 50, 50), [255, 0, 0, 255]);
}

#[cfg(feature = "widget")]
#[test]
fn palette_metadata_and_colr_version_errors_preserve_the_last_frame() {
    for bytes in [
        include_bytes!("fonts/KartisFixtureColrBadPalette.ttf").as_slice(),
        include_bytes!("fonts/KartisFixtureColrTooManyLayers.ttf").as_slice(),
    ] {
        let fonts = registered(bytes, ColorGlyphMode::ColrV0 { palette: 0 });
        let app = App::memory();
        let scope = app.scope().child().unwrap();
        let surface =
            RasterSurface::mount(&scope, scene("B"), fonts.clone(), Default::default()).unwrap();
        let handle = surface.handle();
        let before = handle.snapshot().unwrap();
        let frame = handle.frame().unwrap();
        assert!(handle.set_scene(scene("B\u{e001}")).is_err());
        assert_eq!(handle.snapshot().unwrap(), before);
        assert!(Rc::ptr_eq(&handle.frame().unwrap(), &frame));
        assert!(painted_labels(&scene("B\u{e001}"), &fonts, &options()).is_err());
    }
    assert!(render_raster(&scene("B"), &fonts(2), &Default::default()).is_err());
    let version1 = registered(
        include_bytes!("fonts/KartisFixtureColrV1.ttf").as_slice(),
        ColorGlyphMode::ColrV0 { palette: 0 },
    );
    assert!(
        version1
            .painted_label(&scene("B").labels[0], MissingGlyphPolicy::Error)
            .is_err()
    );

    // Replace COLR/CPAL tags with an OpenType `SVG ` color table in-memory and
    // verify ColrV0 mode reports an explicit bitmap/SVG diagnostic rather than
    // "malformed COLR v0/CPAL glyph data".
    let mut svg_font = FONT.to_vec();
    let num_tables = u16::from_be_bytes([svg_font[4], svg_font[5]]) as usize;
    let svg_offset = svg_font.len() as u32;
    let mut svg_table = Vec::new();
    svg_table.extend_from_slice(&0u16.to_be_bytes()); // version
    svg_table.extend_from_slice(&10u32.to_be_bytes()); // offsetToSVGDocumentList
    svg_table.extend_from_slice(&0u32.to_be_bytes()); // reserved
    svg_table.extend_from_slice(&1u16.to_be_bytes()); // numEntries
    svg_table.extend_from_slice(&0u16.to_be_bytes()); // startGlyphID
    svg_table.extend_from_slice(&64u16.to_be_bytes()); // endGlyphID
    svg_table.extend_from_slice(&14u32.to_be_bytes()); // svgDocOffset
    svg_table.extend_from_slice(&6u32.to_be_bytes()); // svgDocLength
    svg_table.extend_from_slice(b"<svg/>");
    let svg_len = svg_table.len() as u32;
    svg_font.extend_from_slice(&svg_table);
    for idx in 0..num_tables {
        let rec = 12 + idx * 16;
        if &svg_font[rec..rec + 4] == b"COLR" {
            svg_font[rec..rec + 4].copy_from_slice(b"SVG ");
            svg_font[rec + 8..rec + 12].copy_from_slice(&svg_offset.to_be_bytes());
            svg_font[rec + 12..rec + 16].copy_from_slice(&svg_len.to_be_bytes());
        } else if &svg_font[rec..rec + 4] == b"CPAL" {
            svg_font[rec..rec + 4].copy_from_slice(b"ZZZZ");
        }
    }
    let (records, _) = svg_font[12..12 + num_tables * 16].as_chunks::<16>();
    let mut records = records.to_vec();
    records.sort_by_key(|rec| [rec[0], rec[1], rec[2], rec[3]]);
    for (idx, rec) in records.into_iter().enumerate() {
        svg_font[12 + idx * 16..12 + (idx + 1) * 16].copy_from_slice(&rec);
    }
    let svg_fonts = registered(&svg_font, ColorGlyphMode::ColrV0 { palette: 0 });
    let err = svg_fonts
        .painted_label(&scene("B").labels[0], MissingGlyphPolicy::Error)
        .unwrap_err();
    assert_eq!(
        err.0,
        "bitmap/SVG glyph requires an outline font or supported COLR v0 font"
    );

    // Build a dual-compatible COLR v1+v0 font (version 1 header + valid v1
    // BaseGlyphList + populated v0 BaseGlyphRecord/LayerRecord fallback tables)
    // and verify it renders identically to COLR v0 while pure-v1 fonts reject.
    fn find_colr(bytes: &[u8]) -> (usize, &[u8]) {
        let n = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
        for idx in 0..n {
            let rec = 12 + idx * 16;
            if &bytes[rec..rec + 4] == b"COLR" {
                let off = u32::from_be_bytes(bytes[rec + 8..rec + 12].try_into().unwrap()) as usize;
                let len =
                    u32::from_be_bytes(bytes[rec + 12..rec + 16].try_into().unwrap()) as usize;
                return (rec, &bytes[off..off + len]);
            }
        }
        panic!("missing COLR table");
    }
    let v1_bytes = include_bytes!("fonts/KartisFixtureColrV1.ttf").as_slice();
    let (_, v0_colr) = find_colr(FONT);
    let (_, v1_colr) = find_colr(v1_bytes);
    let v0_base_off = u32::from_be_bytes(v0_colr[4..8].try_into().unwrap()) as usize;
    let v0_layer_off = u32::from_be_bytes(v0_colr[8..12].try_into().unwrap()) as usize;
    let dual_base_off = v1_colr.len() as u32;
    let dual_layer_off = dual_base_off + (v0_layer_off - v0_base_off) as u32;
    let mut dual_colr = Vec::new();
    dual_colr.extend_from_slice(&1u16.to_be_bytes());
    dual_colr.extend_from_slice(&v0_colr[2..4]); // numBaseGlyphRecords
    dual_colr.extend_from_slice(&dual_base_off.to_be_bytes());
    dual_colr.extend_from_slice(&dual_layer_off.to_be_bytes());
    dual_colr.extend_from_slice(&v0_colr[12..14]); // numLayerRecords
    dual_colr.extend_from_slice(&v1_colr[14..]); // v1 offsets + BaseGlyphList
    dual_colr.extend_from_slice(&v0_colr[v0_base_off..]); // v0 fallback arrays
    let mut dual_font = FONT.to_vec();
    let (dual_rec, _) = find_colr(&dual_font);
    let dual_offset = dual_font.len() as u32;
    let dual_len = dual_colr.len() as u32;
    dual_font.extend_from_slice(&dual_colr);
    dual_font[dual_rec + 8..dual_rec + 12].copy_from_slice(&dual_offset.to_be_bytes());
    dual_font[dual_rec + 12..dual_rec + 16].copy_from_slice(&dual_len.to_be_bytes());
    let dual_fonts = registered(&dual_font, ColorGlyphMode::ColrV0 { palette: 0 });
    assert_eq!(
        render_raster(&scene("B"), &dual_fonts, &Default::default())
            .unwrap()
            .rgba,
        render_raster(&scene("B"), &fonts(0), &Default::default())
            .unwrap()
            .rgba,
    );
}

#[test]
fn painted_lowering_and_cpu_operation_budgets_are_enforced() {
    let scene = scene("B");
    let fonts = fonts(0);
    let lowered = painted_labels(&scene, &fonts, &options()).unwrap();
    assert_eq!(lowered.glyph_count, 1);
    assert_eq!(lowered.layer_count, 4);
    assert!(
        painted_labels(
            &scene,
            &fonts,
            &PaintedLabelOptions {
                max_layers: 3,
                ..options()
            }
        )
        .is_err()
    );
    assert!(
        painted_labels(
            &scene,
            &fonts,
            &PaintedLabelOptions {
                max_commands: 1,
                ..options()
            }
        )
        .is_err()
    );
    assert!(
        painted_labels(
            &scene,
            &fonts,
            &PaintedLabelOptions {
                max_glyphs: 0,
                ..options()
            }
        )
        .is_err()
    );
    assert!(
        render_raster(
            &scene,
            &fonts,
            &RasterOptions {
                max_operations: 10,
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        painted_labels(
            &scene,
            &fonts,
            &PaintedLabelOptions {
                rotated_only: true,
                ..Default::default()
            }
        )
        .unwrap()
        .labels
        .is_empty()
    );
}
