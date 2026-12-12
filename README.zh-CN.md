# Kartis

[English](README.md)

Kartis 是面向 Glory 的 Rust 图表库。同一张图可以导出为 SVG、绘制到浏览器 Canvas，或嵌入 Glory 应用作为交互组件。

[在线图表演示](https://kartis.taidge.org) · [API 文档](https://docs.rs/kartis) · [Rust 示例](examples/)

## 快速开始

在项目中添加 Kartis，需要 Rust 1.99 或更高版本。

```sh
cargo add kartis
```

要在本地查看示例，在 Kartis 仓库根目录运行以下命令，然后用浏览器打开 `target/gallery/index.html`。

```sh
cargo run --example gallery
```

## 离线 SVG

服务器或命令行导出工具可关闭默认特性，让普通依赖树不再包含 Glory 响应式运行时、控件和浏览器绑定。

以下配置使用相邻目录中的源码。已发布的 0.11.0 版本关闭默认特性后仍会引入 UI。

```toml
[dependencies]
kartis = { path = "../kartis", default-features = false }
```

在仓库根目录运行 `cargo run --no-default-features --example offline_svg > chart.svg` 即可查看[离线示例](examples/offline_svg.rs)。布局、SVG、命中测试和文本测量与交互图表共用场景模型，以及 `glory-render` 和 `glory-style` 中的类型。

- `widget` 与 `delaunay` 默认启用，也可单独选择。
- `raster` 支持 CPU 图像导出。使用 `RasterSurface` 和 `raster_chart` 时还需启用 `widget`。
- `canvas` 提供独立的 Wasm 画布适配器。`web` 会同时启用 `canvas` 和 `widget`。

[Apache 2.0 许可证](LICENSE)
