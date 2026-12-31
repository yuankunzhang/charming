#![cfg_attr(docsrs, feature(doc_cfg))]
/*!
Charming is a powerful and versatile chart rendering library for Rust that
leverages the power of [Apache Echarts](https://echarts.apache.org/en/index.html)
to deliver high-quality data visualization. Built with the Rust programming
language, this library aims to provide the Rust ecosystem with an intuitive
and effective way to generate and visualize charts, using a declarative and
user-friendly API.

## Basic Usage

Refer to the documentation of the [`Chart`] struct for how to create a chart
with various components.

Choose a Cargo feature for your rendering target.

| Output | Cargo feature | Entry point |
| --- | --- | --- |
| Standalone HTML | `html` (enabled by default) | `HtmlRenderer` |
| Native SVG | `ssr` | `ImageRenderer::render`, `ImageRenderer::save` |
| Native PNG and other raster formats | `ssr-raster` (includes `ssr`) | `ImageFormat`, `ImageRenderer::render_format`, `ImageRenderer::save_format` |
| Interactive charts in browser WebAssembly | `wasm` | `WasmRenderer` |

Use `ssr` or `ssr-raster` for native image generation and `wasm` for browser
WebAssembly. See the [README](https://github.com/yuankunzhang/charming/blob/main/README.md#renderers)
for separate examples for each target.

To render a pie chart to an SVG file in a native program, enable `ssr`.

```sh
cargo add charming --features ssr
```

```rust
# #[cfg(feature = "ssr")]
# {
use charming::{
    Chart, ImageRenderer,
    component::Legend,
    element::ItemStyle,
    series::{Pie, PieRoseType},
};

let chart = Chart::new()
    .legend(Legend::new().top("bottom"))
    .series(
        Pie::new()
            .name("Nightingale Chart")
            .rose_type(PieRoseType::Radius)
            .radius(vec!["50", "250"])
            .center(vec!["50%", "50%"])
            .item_style(ItemStyle::new().border_radius(8))
            .data(vec![
                (40.0, "rose 1"),
                (38.0, "rose 2"),
                (32.0, "rose 3"),
                (30.0, "rose 4"),
                (28.0, "rose 5"),
                (26.0, "rose 6"),
                (22.0, "rose 7"),
                (18.0, "rose 8"),
            ]),
    );

let mut renderer = ImageRenderer::new(1000, 800);
renderer
    .save(&chart, "/tmp/nightingale.svg")
    .expect("save Nightingale chart as SVG");
# }
```

## Themes

Charming supports a number of themes out of the box. You can use the
[`theme::Theme`] enum to specify a theme for your chart. With `ssr` enabled,
you can use the `Westeros` theme in a native SVG.

```rust
# #[cfg(feature = "ssr")]
# {
use charming::{Chart, ImageRenderer, component::Title, theme::Theme};

ImageRenderer::new(1000, 800)
    .theme(Theme::Westeros)
    .save(
        &Chart::new().title(Title::new().text("Westeros")),
        "/tmp/westeros.svg",
    )
    .expect("save Westeros chart as SVG");
# }
```

Use [`theme::Theme::Custom`] with a static theme name and trusted JavaScript
registration source. The name passed to `echarts.registerTheme` in that
source must match the name passed to `Theme::Custom`. Select the theme with
your renderer's `theme` method.
 */
pub mod component;
pub mod datatype;
pub mod element;
mod render_option;
pub mod renderer;
pub mod series;
pub mod theme;

#[cfg(any(feature = "html", feature = "ssr", feature = "wasm"))]
pub use renderer::*;

use charming_macros::CharmingSetters;
use component::{
    AngleAxis, Aria, Axis, Axis3D, BrushComponent, Calendar, DataZoom, Geo, GeoMap, Grid, Grid3D,
    LegendConfig, Matrix, ParallelAxis, ParallelCoordinate, PolarCoordinate, RadarCoordinate,
    RadiusAxis, SaveAsImageType, SingleAxis, Thumbnail, Timeline, Title, Toolbox, VisualMap,
};
use datatype::Dataset;
use element::{
    AnimationTime, AxisPointer, BooleanOrAuto, Color, Easing, MarkLine, TextStyle, Tooltip,
};
use serde::{Deserialize, Serialize};
use serde_with::{OneOrMany, formats::PreferOne, serde_as};
use series::Series;
/**
The chart representation.

## Anatomy of a Chart

A chart is a collection of different components, each of which is responsible
for rendering a specific part of the chart. Below is a sample chart with a
few components:

```txt
                   Sales Report
  |                                                        # coffee
30|                  x                                     x juice
  |      @           x             @                       @ milk
20|    # @           x@           x@          #
  |    #x@          #x@          #x@          #x
10|    #x@          #x@          #x@          #x@
  |    #x@          #x@          #x@          #x@
 0+-----------------------------------------------------
       Jan          Feb          Mar          Apr
```

The chart above has the following components: **an x axis**, **an y axis**,
**a title** on the top center, and **a legend** on the top right.

The creation of charts in Charming is done in a builder-like fashion. Once you
get a hang of this pattern, you will find that it is very easy to compose a
chart. For instance, the following code snippet shows how to create the chart
above:

```rust
use charming::Chart;
use charming::component::{Axis, Legend, Title};

let chart = Chart::new()
    .title(Title::new().text("Sales Report"))
    .x_axis(Axis::new().data(vec!["Jan", "Feb", "Mar", "Apr"]))
    .y_axis(Axis::new())
    .legend(Legend::new().data(vec!["coffee", "juice", "milk"]));
```

## Components of a Chart

The following sections describe the components of a chart in detail.

### Title

[`Title`] is the title of a chart, including main title and subtitle. A chart
can have multiple titles, which is useful when you want to show multiple sub-
charts in a single chart.

```rust
use charming::Chart;
use charming::component::Title;

let chart = Chart::new()
    .title(Title::new().text("Sales Report"));
```

### Legend

[`Legend`](crate::component::Legend) is the legend of a chart, which is used to show the meaning of the
symbols and colors in the chart. A chart can have multiple legends.

```rust
use charming::Chart;
use charming::component::Legend;

let chart = Chart::new()
    .legend(Legend::new().data(vec!["coffee", "juice", "milk"]));
```

### Grid

[`Grid`] is the background grid in a cartesian coordinate system. A chart can
have multiple grids.

```rust
use charming::Chart;
use charming::component::Grid;

let chart = Chart::new()
    .grid(Grid::new());
```

### X Axis and Y Axis

[`Axis`] is the axis in a cartesian coordinate system.

```rust
use charming::Chart;
use charming::component::Axis;

let chart = Chart::new()
    .x_axis(Axis::new().data(vec!["Jan", "Feb", "Mar", "Apr"]))
    .y_axis(Axis::new());
```

### Polar Coordinate

[`PolarCoordinate`] is the polar coordinate system. Polar coordinate can be used in
scatter and line charts. Every polar coordinate has an [`AngleAxis`] and a
[`RadiusAxis`].

### Radar Coordinate

[`RadarCoordinate`] is the radar coordinate system. Radar coordinate can be in
radar charts.

### Data Zoom

[`DataZoom`] is used for zooming a specific area, which enables user to view
data in different scales. A chart can have multiple data zooms.

### Visual Map

[`VisualMap`] is a visual encoding component. It maps data to visual channels,
such as color, symbol size or symbol shape. A chart can have multiple visual
maps.

### Tooltip

[`Tooltip`] is a floating box that appears when user hovers over a data item.

### AxisPointer

[`AxisPointer`] is a tool for displaying reference line and axis value under
mouse pointer.

### Toolbox

[`Toolbox`] is a feature toolbox that includes data view, save as image, data
zoom, restore, and reset.
 */
#[serde_as]
#[serde_with::apply(
  Option => #[serde(skip_serializing_if = "Option::is_none")],
  Vec => #[serde(default, skip_serializing_if = "Vec::is_empty")]
)]
#[derive(Serialize, Deserialize, CharmingSetters, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Chart {
    #[serde_as(deserialize_as = "OneOrMany<_>")]
    title: Vec<Title>,
    animation: Option<bool>,
    animation_duration: Option<AnimationTime>,
    animation_threshold: Option<f64>,
    animation_easing: Option<Easing>,
    animation_delay: Option<AnimationTime>,
    animation_duration_update: Option<AnimationTime>,
    animation_easing_update: Option<Easing>,
    animation_delay_update: Option<AnimationTime>,
    tooltip: Option<Tooltip>,
    legend: Option<LegendConfig>,
    toolbox: Option<Toolbox>,
    #[serde_as(deserialize_as = "OneOrMany<_>")]
    grid: Vec<Grid>,
    #[serde(rename = "grid3D")]
    grid3d: Vec<Grid3D>,
    #[serde_as(as = "OneOrMany<_, PreferOne>")]
    x_axis: Vec<Axis>,
    #[serde(rename = "xAxis3D")]
    x_axis3d: Vec<Axis3D>,
    #[serde_as(as = "OneOrMany<_, PreferOne>")]
    y_axis: Vec<Axis>,
    #[serde(rename = "yAxis3D")]
    y_axis3d: Vec<Axis3D>,
    #[serde(rename = "zAxis3D")]
    z_axis3d: Vec<Axis3D>,
    polar: Vec<PolarCoordinate>,
    angle_axis: Vec<AngleAxis>,
    radius_axis: Vec<RadiusAxis>,
    single_axis: Option<SingleAxis>,
    parallel_axis: Vec<ParallelAxis>,
    axis_pointer: Vec<AxisPointer>,
    visual_map: Vec<VisualMap>,
    data_zoom: Vec<DataZoom>,
    parallel: Option<ParallelCoordinate>,
    calendar: Vec<Calendar>,
    geo: Vec<Geo>,
    matrix: Vec<Matrix>,
    thumbnail: Vec<Thumbnail>,
    timeline: Option<Timeline>,
    brush: Option<BrushComponent>,
    options: Vec<Chart>,
    base_option: Option<Box<Chart>>,
    text_style: Option<TextStyle>,
    rich_inherit_plain_label: Option<bool>,
    dark_mode: Option<BooleanOrAuto>,
    legacy_view_coord_sys_center_base: Option<bool>,
    legacy_min_max_dont_inverse_axis: Option<bool>,
    dataset: Option<Dataset>,
    radar: Vec<RadarCoordinate>,
    #[charming_set_vec]
    color: Vec<Color>,
    background_color: Option<Color>,
    mark_line: Option<MarkLine>,
    aria: Option<Aria>,
    series: Vec<Series>,
    #[serde(skip_serializing)]
    geo_map: Vec<GeoMap>,
}
impl Chart {
    /// Export an expression that builds ECharts options from data and trusted JavaScript source.
    ///
    /// Use Serde to save JSON. This method replaces `Chart`'s `Display` implementation.
    /// Export does not validate JavaScript syntax. HTML executes it in the browser
    /// (inline scripts must be allowed); SSR reports execution errors as `JsRuntimeError`.
    pub fn to_javascript(&self) -> Result<String, EchartsError> {
        render_option::RenderOption::new(self)?.to_javascript()
    }

    pub fn save_as_image_type(&self) -> Option<&SaveAsImageType> {
        self.toolbox
            .as_ref()
            .and_then(|toolbox| toolbox.save_as_image_type())
    }
}

#[derive(Debug)]
pub enum EchartsError {
    SerializationError(String),
    HtmlRenderingError(String),
    ImageRenderingError(String),
    JsRuntimeError(String),
    WasmError(String),
}

impl std::error::Error for EchartsError {}
impl std::fmt::Display for EchartsError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::SerializationError(msg) => write!(f, "Serialization error: {msg}"),
            Self::HtmlRenderingError(msg) => write!(f, "HTML rendering error: {msg}"),
            Self::ImageRenderingError(msg) => write!(f, "Image rendering error: {msg}"),
            Self::JsRuntimeError(msg) => write!(f, "JavaScript runtime error: {msg}"),
            Self::WasmError(msg) => write!(f, "WebAssembly runtime error: {msg}"),
        }
    }
}
