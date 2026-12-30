# Changelog

## Unreleased

- Breaking WASM API: move live chart operations from `WasmRenderer` onto
  `Echarts`. Replace both resize entry points with fallible typed `resize`.
  `ChartResize::silent` is now `Option<bool>`. Omit it to inherit a pending
  update's event setting. `ChartResize::new` still accepts a `bool`.
- Render directly into a caller-provided DOM element without requiring an ID.
  Repeated renders merge options into the target's existing instance and
  reject instances associated with a different element.
- Export the live chart as a data URL using ECharts options. Reject zero-size
  Canvas exports before they can hide components, and report empty Canvas
  data URLs as errors. See the [WASM migration guide](README.md#wasm-instance-api-08-migration)
  for synchronous and animated exports.
- Add `Echarts::dispose()` to release a live WASM chart and reuse its container
  for a fresh chart. Disposal invalidates all handles to the same instance
  ([#217](https://github.com/yuankunzhang/charming/pull/217)).
- Complete candlestick options for coordinates, widths, interaction states,
  large and progressive rendering, data mapping, markers, layering, and animation
  ([#206](https://github.com/yuankunzhang/charming/pull/206)). Replace
  `Candlestick::coordiate_system(...)` with `Candlestick::coordinate_system(...)`
  and rename `coordiateSystem` to `coordinateSystem` in saved candlestick JSON.
  Axis IDs are strings. Use `data` or `box` for `coordinateSystemUsage`,
  `CompositeValue` for `coord`, `Dimension` objects for `dimensions`, and numbers
  or percentage strings for all three bar widths. `progressiveChunkMode` takes
  `sequential` or `mod`. Candlestick duration and delay accept numbers or
  `JsFunction`, and candlestick easing accepts strings.
  `SelectedMode` accepts booleans and `single`, `multiple`, or `series`.
  `UniversalTransition` accepts a boolean or an options object with boolean
  `enabled`, a string or string array `seriesKey`, `clone` or `split` for
  `divideShape`, and a `JsFunction` for `delay`.
- Extend shared `MarkPoint` options with symbol rotation, aspect preservation,
  silence, and animation. Rotation, duration, and delay accept numbers or
  `JsFunction`. Initial and update easing use the `Easing` enum.
- Bar, Pie, Line, and Scatter share selection modes, selected item styles,
  and universal transitions for visible data points. See the
  [WASM switching example](docs/echarts6.md#switching-between-bar-and-pie-in-wasm).
  `Pie::selected_mode` now accepts `Into<SelectedMode>`. Direct boolean calls
  and boolean JSON still work. Convert generic arguments or wrappers that
  implement only `Into<bool>` to an explicit `bool` before calling the setter.
  Saved JSON can now fail to deserialize if previously ignored options have
  invalid values. This includes `select` on all four series and
  `selectedMode` or `universalTransition` on Line and Scatter.
- Add per-series animation, thresholds, and initial and update durations, delays,
  and easing to Bar, Pie, Line, and Scatter. Unset fields stay omitted from JSON.
  Previously ignored values can now fail deserialization, including unknown
  easing names, custom `cubic-bezier(...)` strings, and bare function strings.
  Valid function objects in duration and delay fields can now execute during
  rendering. See [series animation](docs/echarts6.md#controlling-animation-by-series).

## 0.7.0

- Raise the minimum supported Rust version from 1.85 to 1.98.1.
- `MarkPoint` and `Map` no longer implement `PartialOrd`. If you sort or compare
  these types, choose an explicit comparison key in your application.

- Upgrade all engine entry points to ECharts 6.1.0 and GL 2.1.0, adopting v6
  styling and layout. Add Chord, Matrix, Thumbnail, nested coordinates, axis
  breaks/jitter, new text and interaction options, and usable Map/Lines,
  Timeline, Brush and Treemap data entry points.
- Add explicit extension/map/locale registration for HTML, native and WASM
  rendering. Apply themes, locales and the SVG painter selection consistently.
  Add WASM full replacement, theme changes, coordinate conversions and action/
  event methods. Verify official violin and barRange extensions.
- Serialize calendars as arrays. Custom render-item strings now name a
  registered renderer; callbacks require explicit `JsFunction`. Correct
  `AriaLabel` and extend public union variants. See the
  [migration guide](docs/echarts6.md) for Rust, JSON and engine behavior changes.

- Store callback source identically on native and WASM targets. Functions use
  `{"type":"function","source":"..."}` JSON; dataset expressions use
  `{"type":"expression","source":"..."}`. Readback checks the tags and preserves
  callback variants. Equality and ordering compare source text.
- Fix Dataset readback losing its first transform. Invalid sources and sources
  appearing after transforms now return errors.
- Remove `Chart`'s `Display` implementation and raw string markers. Use
  `Chart::to_javascript()` for executable options and Serde for saved JSON.
  Plain formatter strings, including old marker literals, remain data.
- Return `Result` from `WasmRenderer::update`; propagate preparation, `init` and
  `setOption` exceptions. A failed render disposes only its newly created
  instance; existing instances remain, without an update rollback guarantee.
- Callbacks require trusted source. HTML checks syntax only on execution,
  SSR returns `JsRuntimeError`, and synchronous WASM failures return `WasmError`.
  Serialization failures return `SerializationError`; later interaction errors
  remain JavaScript runtime errors.
- Integrate #221 with the shared callback source contract: add
  `Color::Function(JsFunction)` and axis label `inside` and `rich` styles.
  The new `Color` variant requires downstream exhaustive matches to be updated.
- Extend slider and inside DataZoom options with label templates and callbacks,
  data shadow visibility, handle and brush styles, emphasis, sizing, drawing
  order, mouse modifiers and two-ended range modes. Add `NumberOrArray`,
  `StringOrNumber`, `MouseZoom`, `MouseWheelModifier`, `RangeMode` and
  `DataZoomEmphasis`; reuse `ItemStyle` with new dash offset, cap, join and miter
  limit properties and the `BorderCap` and `BorderJoin` enums.

Old callback JSON has no compatibility reader. See the migration guide above
before opening charts saved by earlier releases.

## 0.6.0
- Add deserialization support [#172](https://github.com/yuankunzhang/charming/pull/172)
- Add a custom derive macro to reduce internal code [#181](https://github.com/yuankunzhang/charming/pull/181)
- Add a sycamore example [#184](https://github.com/yuankunzhang/charming/pull/184)
- Update CI to check for wasm builds [#185](https://github.com/yuankunzhang/charming/pull/185)
- Replace RawString with JsFunction [#186](https://github.com/yuankunzhang/charming/pull/186)
- Update docs (especially user facing macros) [#188](https://github.com/yuankunzhang/charming/pull/188)
- Add devenv - Nix developer environment [#191](https://github.com/yuankunzhang/charming/pull/191)
- Add calendar support [#192](https://github.com/yuankunzhang/charming/pull/192)
- Update dependencies and many more small changes

### Breaking changes
- Name change in GeoMap [#181](https://github.com/yuankunzhang/charming/pull/181)
- Change GraphNodeModel FontSize type [#181](https://github.com/yuankunzhang/charming/pull/181)
- Change dataset_index type [#181](https://github.com/yuankunzhang/charming/pull/181)
- More implicit call of `.into` [#181](https://github.com/yuankunzhang/charming/pull/181)
- Remove FormatterFunction [#186](https://github.com/yuankunzhang/charming/pull/186)
- Replace RawString with JsFunction in components [#186](https://github.com/yuankunzhang/charming/pull/186)

## 0.5.1
- Updated leptos example to fix warnings [#173](https://github.com/yuankunzhang/charming/pull/173)
- Updated image generation to include themes [#174](https://github.com/yuankunzhang/charming/pull/174)
- Fix nightly clippy lints [#175](https://github.com/yuankunzhang/charming/pull/175)
- Updated README.md to show images on crates.io [#176](https://github.com/yuankunzhang/charming/pull/176)
- Added image snapshot testing [#177](https://github.com/yuankunzhang/charming/pull/177)

## 0.5.0
- Start of Changelog
- Deriving a lot of common functionality (Debug, Clone, etc.) [#86](https://github.com/yuankunzhang/charming/pull/86)
- The wonderful dz! macro [#100](https://github.com/yuankunzhang/charming/pull/100)
- Some new fields, e.g. Label for Scatter plot, ItemSyle for BoxPlot, MarkLine's precision, Tooltips [#96](https://github.com/yuankunzhang/charming/pull/96), [#99](https://github.com/yuankunzhang/charming/pull/99), [#102](https://github.com/yuankunzhang/charming/pull/102)
- Updated the leptos example to the latest stable version [#103](https://github.com/yuankunzhang/charming/pull/103)
- Upgraded to echarts 5.5.1 [#122](https://github.com/yuankunzhang/charming/pull/122)
- Added custome font setting [#112](https://github.com/yuankunzhang/charming/pull/112)
- Fixed some serialization bugs [#97](https://github.com/yuankunzhang/charming/pull/97)
- Fixed a bug where the ssr renderer did not work [#88](https://github.com/yuankunzhang/charming/pull/88)
- Added startValue to axis types [#123](https://github.com/yuankunzhang/charming/pull/123)
- Added step line support [#107](https://github.com/yuankunzhang/charming/pull/107)
- Updated dependencies [#153](https://github.com/yuankunzhang/charming/pull/153)
- Added animation fields to chart [#162](https://github.com/yuankunzhang/charming/pull/162) [#165](https://github.com/yuankunzhang/charming/pull/165)
- Added sampling configuration [#166](https://github.com/yuankunzhang/charming/pull/166)
- Updated dioxus examples [#149](https://github.com/yuankunzhang/charming/pull/149) [#150](https://github.com/yuankunzhang/charming/pull/150)
- Updated leptos examples [#134](https://github.com/yuankunzhang/charming/pull/134)
- Many more smaller changes

### Breaking changes
- Enable the use of formatter in wasm [#148](https://github.com/yuankunzhang/charming/pull/148)
- Disable default image import with ssr feature [#154](https://github.com/yuankunzhang/charming/pull/154)
