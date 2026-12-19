# Kartis

[简体中文](README.zh-CN.md)

Kartis is a Rust charting library for Glory. Render the same chart as SVG, draw it on a browser canvas, or embed it as an interactive Glory widget.

[Live gallery](https://kartis.taidge.org) · [API reference](https://docs.rs/kartis) · [Rust examples](examples/)

## Building this checkout

This checkout pins the matching Glory revision for shared path and stroke types in `glory_style::graphic`. Before publishing, use a released Glory version containing those types and update the example manifests together.

## Getting started

Add Kartis to a project using Rust 1.99 or later.

```sh
cargo add kartis
```

To try the examples locally, run this from the Kartis repository and open `target/gallery/index.html` in your browser.

```sh
cargo run --example gallery
```

## Offline SVG

For a server or command-line exporter, disable default features to keep the Glory
runtime, widgets and browser bindings out of the normal dependency graph.

```toml
[dependencies]
kartis = { version = "0.13.0", default-features = false }
```

Run the [offline example](examples/offline_svg.rs) from this checkout with
`cargo run --no-default-features --example offline_svg > chart.svg`. Layouts, SVG,
hit testing and text measurement use the same scene and the same `glory-style::graphic`
types as interactive charts with Glory 0.14.

- `widget` and `delaunay` are enabled by default. Enable either independently.
- `raster` enables CPU image export. Combine it with `widget` for `RasterSurface` and `raster_chart`.
- `canvas` enables the standalone Wasm canvas adapter. `web` includes `canvas` and `widget`.

[Apache 2.0 license](https://github.com/taidge/kartis/blob/main/LICENSE)
