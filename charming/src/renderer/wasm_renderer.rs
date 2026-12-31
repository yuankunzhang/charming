use crate::{
    Chart, EchartsError,
    component::SaveAsImageType,
    element::Easing,
    render_option::{RenderOption, wasm_error},
    theme::Theme,
};
use charming_macros::CharmingSetters;
use serde::{Deserialize, Serialize};
use serde_wasm_bindgen::to_value;
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::*;

/// Configuration for rendering a chart into a browser container.
pub struct WasmRenderer {
    theme: Theme,
    width: Option<u32>,
    height: Option<u32>,
    locale: Option<String>,
    renderer: Option<Renderer>,
}

/// Rendering backend used when creating a browser chart.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Renderer {
    Canvas,
    Svg,
}

impl WasmRenderer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            theme: Theme::Default,
            locale: None,
            width: Some(width),
            height: Some(height),
            renderer: None,
        }
    }

    /// Override automatic renderer selection for new instances.
    /// Existing instances keep their renderer.
    pub fn renderer(mut self, renderer: Renderer) -> Self {
        self.renderer = Some(renderer);
        self
    }

    pub fn new_opt(width: Option<u32>, height: Option<u32>) -> Self {
        Self {
            theme: Theme::Default,
            locale: None,
            width,
            height,
            renderer: None,
        }
    }

    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// Set the locale passed to ECharts initialization.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Execute trusted registration source in the global ECharts environment.
    pub fn register_extension(source: &str) -> Result<(), EchartsError> {
        let source = serde_json::to_string(source).expect("a string serializes to JSON");
        js_sys::eval(&format!("(0, eval)({source})"))
            .map(|_| ())
            .map_err(wasm_error)
    }

    /// Render into the element with this ID in the current document.
    /// Repeated renders merge options into the element's existing instance.
    /// The renderer's initial settings apply when creating an instance.
    pub fn render(&self, id: &str, chart: &Chart) -> Result<Echarts, EchartsError> {
        self.render_with(chart, || {
            let window = web_sys::window().ok_or(EchartsError::WasmError(
                "no `window` object found".to_string(),
            ))?;
            let document = window.document().ok_or(EchartsError::WasmError(
                "no `document` object found".to_string(),
            ))?;
            document
                .get_element_by_id(id)
                .ok_or(EchartsError::WasmError(format!(
                    "no element with id `{id}` found",
                )))
        })
    }

    /// Render into an existing HTML chart container without assigning an ID.
    /// Reuses the existing ECharts instance on that element, as [`Self::render`] does.
    pub fn render_into(
        &self,
        element: &web_sys::Element,
        chart: &Chart,
    ) -> Result<Echarts, EchartsError> {
        self.render_with(chart, || Ok(element.clone()))
    }

    fn render_with(
        &self,
        chart: &Chart,
        resolve: impl FnOnce() -> Result<web_sys::Element, EchartsError>,
    ) -> Result<Echarts, EchartsError> {
        let option = prepare(chart)?;
        let (theme, source) = self.theme.to_str();
        if !source.is_empty() {
            Self::register_extension(source)?;
        }
        let element = resolve()?;
        let is_new = get_instance_by_dom(&element)
            .map_err(wasm_error)?
            .is_undefined();
        let echarts = init(
            &element,
            theme,
            to_value(&ChartInit {
                width: self.width,
                height: self.height,
                locale: self.locale.as_deref(),
                renderer: self
                    .renderer
                    .unwrap_or_else(|| match chart.save_as_image_type() {
                        Some(SaveAsImageType::Svg) => Renderer::Svg,
                        _ => Renderer::Canvas,
                    }),
            })
            .map_err(|error| EchartsError::WasmError(error.to_string()))?,
        )
        .map_err(wasm_error)?;
        if !is_new && echarts.get_dom().map_err(wasm_error)? != JsValue::from(element) {
            return Err(EchartsError::WasmError(
                "existing ECharts instance belongs to a different element".to_owned(),
            ));
        }
        let result = echarts
            .toolbox_option(chart, option)
            .and_then(|option| echarts.set_option(option).map_err(wasm_error));
        if let Err(error) = result {
            if is_new {
                let _ = echarts.dispose();
            }
            return Err(error);
        }

        Ok(echarts)
    }
}

impl Echarts {
    /// Dispose of this chart and release its container for a fresh render.
    /// All handles to the same instance become invalid. JavaScript exceptions
    /// are returned as [`EchartsError::WasmError`].
    pub fn dispose(&self) -> Result<(), EchartsError> {
        self.dispose_raw().map_err(wasm_error)
    }

    /// Resize this live chart, returning synchronous serialization or JavaScript errors.
    pub fn resize(&self, chart_size: ChartResize) -> Result<(), EchartsError> {
        let options =
            to_value(&chart_size).map_err(|error| EchartsError::WasmError(error.to_string()))?;
        self.resize_raw(options).map_err(wasm_error)
    }

    /// Export the current rendered chart with ECharts options (or `JsValue::UNDEFINED`).
    /// The live painter determines the image format. Empty images and zero-size Canvas charts
    /// return `WasmError`. For animated updates, subscribe to `finished` before updating to
    /// capture the final frame.
    pub fn get_data_url(&self, options: JsValue) -> Result<String, EchartsError> {
        if self.is_disposed().map_err(wasm_error)?.is_falsy()
            && (self.get_width().map_err(wasm_error)? == 0.0
                || self.get_height().map_err(wasm_error)? == 0.0)
            && self
                .get_zr()
                .and_then(|zr| zr.painter())
                .and_then(|painter| painter.get_type())
                .map_err(wasm_error)?
                == "canvas"
        {
            // shortcut: guard only zero-size Canvas, revisit after ECharts restores components on export errors.
            return Err(EchartsError::WasmError(
                "cannot export a zero-size Canvas chart".to_owned(),
            ));
        }
        self.get_data_url_raw(options)
            .map_err(wasm_error)?
            .as_string()
            .filter(|url| !url.is_empty() && url != "data:,")
            .ok_or_else(|| {
                EchartsError::WasmError("getDataURL did not return a nonempty image URL".to_owned())
            })
    }

    /// Prepare all source before applying options. Synchronous failures return `WasmError`.
    /// Existing instances are retained on failure; updates do not promise rollback.
    /// Later interaction callback errors are handled by the JavaScript runtime.
    pub fn update(&self, chart: &Chart) -> Result<(), EchartsError> {
        let option = self.toolbox_option(chart, prepare(chart)?)?;
        self.set_option(option).map_err(wasm_error)
    }

    /// Apply chart options with the specified merge, timing and event settings.
    /// Callback preparation, serialization and synchronous JavaScript failures return
    /// [`EchartsError::WasmError`]. The instance is retained on failure, without rollback.
    /// Errors during deferred rendering are handled by the JavaScript runtime.
    pub fn update_with_opts(&self, chart: &Chart, opts: RenderOpts) -> Result<(), EchartsError> {
        let option = self.toolbox_option(chart, prepare(chart)?)?;
        let options =
            to_value(&opts).map_err(|error| EchartsError::WasmError(error.to_string()))?;
        self.set_option_with_options(option, options)
            .map_err(wasm_error)
    }

    /// Replace all options. Call this with the complete current chart before changing theme.
    pub fn replace(&self, chart: &Chart) -> Result<(), EchartsError> {
        self.update_with_opts(chart, RenderOpts::new().not_merge(true))
    }

    fn toolbox_option(&self, chart: &Chart, option: JsValue) -> Result<JsValue, EchartsError> {
        if matches!(chart.save_as_image_type(), Some(SaveAsImageType::Svg))
            && self
                .get_zr()
                .and_then(|zr| zr.painter())
                .and_then(|painter| painter.get_type())
                .map_err(wasm_error)?
                == "canvas"
        {
            // Canvas encodes PNG for an SVG request, but the toolbox uses the requested extension.
            let mut save_as_image = option.clone();
            for key in ["toolbox", "feature", "saveAsImage"] {
                save_as_image =
                    js_sys::Reflect::get(&save_as_image, &key.into()).map_err(wasm_error)?;
            }
            if !js_sys::Reflect::set(&save_as_image, &"type".into(), &"png".into())
                .map_err(wasm_error)?
            {
                return Err(EchartsError::WasmError(
                    "could not set toolbox saveAsImage.type to png".to_owned(),
                ));
            }
        }
        Ok(option)
    }

    /// Change theme after [`Self::replace`]; merge-only updates may not survive a theme change.
    pub fn set_theme(&self, theme: Theme, silent: bool) -> Result<(), EchartsError> {
        let (name, source) = theme.to_str();
        if !source.is_empty() {
            WasmRenderer::register_extension(source)?;
        }
        let options = js_sys::Object::new();
        js_sys::Reflect::set(&options, &"silent".into(), &silent.into()).map_err(wasm_error)?;
        self.change_theme(
            if name.is_empty() { "default" } else { name },
            options.into(),
        )
        .map_err(wasm_error)
    }

    pub fn convert_to_layout(
        &self,
        finder: JsValue,
        value: JsValue,
        options: Option<JsValue>,
    ) -> Result<JsValue, EchartsError> {
        self.to_layout(finder, value, options.unwrap_or(JsValue::UNDEFINED))
            .map_err(wasm_error)
    }

    pub fn convert_to_pixel(
        &self,
        finder: JsValue,
        value: JsValue,
        options: Option<JsValue>,
    ) -> Result<JsValue, EchartsError> {
        self.to_pixel(finder, value, options.unwrap_or(JsValue::UNDEFINED))
            .map_err(wasm_error)
    }

    pub fn convert_from_pixel(
        &self,
        finder: JsValue,
        value: JsValue,
        options: Option<JsValue>,
    ) -> Result<JsValue, EchartsError> {
        self.from_pixel(finder, value, options.unwrap_or(JsValue::UNDEFINED))
            .map_err(wasm_error)
    }

    pub fn dispatch_action(&self, payload: JsValue) -> Result<(), EchartsError> {
        self.action(payload).map_err(wasm_error)
    }

    /// The caller must retain the function (and its Rust Closure) until it is unbound.
    pub fn on(&self, event: &str, handler: &js_sys::Function) -> Result<(), EchartsError> {
        self.bind_event(event, handler).map_err(wasm_error)
    }

    /// Unbind the same function previously passed to [`Self::on`].
    pub fn off(&self, event: &str, handler: &js_sys::Function) -> Result<(), EchartsError> {
        self.unbind_event(event, handler).map_err(wasm_error)
    }
}

fn prepare(chart: &Chart) -> Result<JsValue, EchartsError> {
    RenderOption::new(chart)
        .map_err(|error| EchartsError::WasmError(error.to_string()))?
        .to_wasm()
}

/// Options for updating a live chart with [`Echarts::update_with_opts`].
/// Omitted fields use ECharts defaults.
#[serde_with::apply(Option => #[serde(skip_serializing_if = "Option::is_none")])]
#[derive(CharmingSetters, Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RenderOpts {
    /// Replace all chart options when true. The default is to merge.
    not_merge: Option<bool>,
    /// Defer rendering and its related events to a later frame when true.
    /// ECharts can still update the internal model immediately. The default is false.
    lazy_update: Option<bool>,
    /// Suppress update-related event notifications when true. The default is false.
    silent: Option<bool>,
    /// Remove unmatched components of the specified types, such as `series` or `xAxis`.
    /// Components with matching IDs still merge. The default is an empty list.
    replace_merge: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Copy)]
struct ChartInit<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    locale: Option<&'a str>,
    renderer: Renderer,
}

/// A fixed pixel dimension or the current container dimension.
#[derive(Clone, Debug, Serialize, Copy)]
#[serde(rename_all = "lowercase")]
pub enum ResizeDimension {
    Auto,
    #[serde(untagged)]
    Pixels(u32),
}

#[derive(Clone, Debug, Default, Serialize, Copy)]
pub struct ChartResize {
    /// New width; omit to keep the current sizing mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<ResizeDimension>,
    /// New height; omit to keep the current sizing mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<ResizeDimension>,
    /// Suppress events with `Some(true)` or allow them with `Some(false)`.
    /// Omit to inherit the silence setting of a pending update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silent: Option<bool>,
    /// Resize animation options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
}

impl ChartResize {
    /// Switch both dimensions to the container size.
    pub fn auto() -> Self {
        Self {
            width: Some(ResizeDimension::Auto),
            height: Some(ResizeDimension::Auto),
            ..Self::default()
        }
    }

    pub fn new(width: u32, height: u32, silent: bool, animation: Option<Animation>) -> Self {
        Self {
            width: Some(ResizeDimension::Pixels(width)),
            height: Some(ResizeDimension::Pixels(height)),
            silent: Some(silent),
            animation,
        }
    }
}

#[derive(Clone, Debug, Serialize, Copy)]
pub struct Animation {
    /// duration of the animation
    pub duration: u32,
    /// easing function used for the animation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub easing: Option<Easing>,
}

/// available easing functions in echarts
impl Default for Animation {
    fn default() -> Self {
        Self {
            duration: 0,
            easing: Some(Easing::default()),
        }
    }
}

impl Animation {
    pub fn new(duration: u32, easing: Option<Easing>) -> Self {
        Self {
            duration,
            easing: easing.or_else(|| Some(Easing::default())),
        }
    }
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = echarts)]
    pub type Echarts;

    #[wasm_bindgen(catch, js_namespace = echarts, js_name = init)]
    fn init(id: &web_sys::Element, theme: &str, size: JsValue) -> Result<Echarts, JsValue>;

    #[wasm_bindgen(catch, js_namespace = echarts, js_name = getInstanceByDom)]
    fn get_instance_by_dom(element: &web_sys::Element) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(catch, method, js_name = getDom)]
    fn get_dom(this: &Echarts) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(catch, method, js_name = "setOption")]
    fn set_option(this: &Echarts, option: JsValue) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, method, js_name = setOption)]
    fn set_option_with_options(
        this: &Echarts,
        option: JsValue,
        options: JsValue,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, method, js_name = setTheme)]
    fn change_theme(this: &Echarts, name: &str, options: JsValue) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, method, js_name = convertToLayout)]
    fn to_layout(
        this: &Echarts,
        finder: JsValue,
        value: JsValue,
        options: JsValue,
    ) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(catch, method, js_name = convertToPixel)]
    fn to_pixel(
        this: &Echarts,
        finder: JsValue,
        value: JsValue,
        options: JsValue,
    ) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(catch, method, js_name = convertFromPixel)]
    fn from_pixel(
        this: &Echarts,
        finder: JsValue,
        value: JsValue,
        options: JsValue,
    ) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(catch, method, js_name = dispatchAction)]
    fn action(this: &Echarts, payload: JsValue) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, method, js_name = on)]
    fn bind_event(this: &Echarts, event: &str, handler: &js_sys::Function) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, method, js_name = off)]
    fn unbind_event(this: &Echarts, event: &str, handler: &js_sys::Function)
    -> Result<(), JsValue>;

    #[wasm_bindgen(catch, method, js_name = dispose)]
    fn dispose_raw(this: &Echarts) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, method, js_name = resize)]
    fn resize_raw(this: &Echarts, opts: JsValue) -> Result<(), JsValue>;

    // ECharts returns undefined for live instances.
    #[wasm_bindgen(catch, method, js_name = isDisposed)]
    fn is_disposed(this: &Echarts) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(catch, method, js_name = getWidth)]
    fn get_width(this: &Echarts) -> Result<f64, JsValue>;

    #[wasm_bindgen(catch, method, js_name = getHeight)]
    fn get_height(this: &Echarts) -> Result<f64, JsValue>;

    type ZRender;
    type Painter;

    #[wasm_bindgen(catch, method, js_name = getZr)]
    fn get_zr(this: &Echarts) -> Result<ZRender, JsValue>;

    #[wasm_bindgen(catch, method, getter)]
    fn painter(this: &ZRender) -> Result<Painter, JsValue>;

    #[wasm_bindgen(catch, method, js_name = getType)]
    fn get_type(this: &Painter) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(catch, method, js_name = getDataURL)]
    fn get_data_url_raw(this: &Echarts, opts: JsValue) -> Result<JsValue, JsValue>;
}
