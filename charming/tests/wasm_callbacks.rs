#![cfg(all(target_arch = "wasm32", feature = "wasm"))]

use charming::{
    Chart, ChartResize, EchartsError, RenderOpts, Renderer, ResizeDimension, WasmRenderer,
    component::{
        Axis, DataZoom, DataZoomType, Feature, Grid, Legend, RangeMode, SaveAsImage,
        SaveAsImageType, Title, Toolbox,
    },
    datatype::{Dataset, Source, Transform},
    element::{
        AnimationTime, AreaStyle, AxisLabel, AxisType, Color, DataBackground, Formatter, ItemStyle,
        JsFunction, Label, Select, SelectedMode, Symbol, SymbolSize, TextStyle, Tooltip,
        UniversalTransition,
    },
    series::{Bar, Custom, Line, Pie, Scatter},
};
use js_sys::{Array, Promise, Reflect, eval, futures::JsFuture};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

fn js(source: &str) -> JsValue {
    eval(source).unwrap()
}

fn setup() {
    js(include_str!("../src/asset/echarts-6.1.0.min.js"));
    js(
        "document.getElementById('charming-test-root')?.remove(); const fixture = document.createElement('div'); fixture.id = 'charming-test-root'; fixture.innerHTML = '<div id=chart></div><div id=expression></div>'; document.body.appendChild(fixture); globalThis.customCalls = 0; globalThis.formatterCalls = 0;",
    );
    assert_eq!(js("echarts.version").as_string().unwrap(), "6.1.0");
}

fn chart() -> Chart {
    Chart::new().animation(false)
        .x_axis(Axis::new()).y_axis(Axis::new())
        .dataset(Dataset::new()
            .source(Source::from(vec![vec![1, 10], vec![3, 30]]).id("input").dimensions(vec!["x", "y"]))
            .transform(Transform::from("{type: 'filter', config: {dimension: 0, gte: value}}")
                .id("filtered").from_dataset_id("input")))
        .series(Line::new().dataset_id("filtered").label(Label::new().show(true)
            .formatter(JsFunction::new_with_args("p", "globalThis.formatterCalls++; globalThis.formatted = option + values + p.value[0]; return globalThis.formatted;"))))
        .series(Custom::new().data(vec![vec![0, 0]]).render_item(JsFunction::from(
            "function() { globalThis.customCalls++; return {type: 'circle', shape: {cx: 10, cy: 10, r: 2}}; }")))
}

fn read_back(chart: &Chart) -> Chart {
    serde_json::from_str(&serde_json::to_string(chart).unwrap()).unwrap()
}

#[wasm_bindgen_test]
fn update_options_control_which_components_are_replaced() {
    use serde_json::{Value, json};

    setup();
    let bar = |id, value| Bar::new().id(id).data(vec![value]);
    let initial = Chart::new()
        .animation(false)
        .title(Title::new().text("Dataset comparison"))
        .x_axis(
            Axis::new()
                .name("Category")
                .type_(AxisType::Category)
                .data(vec!["one"]),
        )
        .y_axis(Axis::new().name("Value"))
        .series(bar("A", 1).name("First"))
        .series(bar("B", 2).name("Second"));
    let instance = WasmRenderer::new(400, 300)
        .render("chart", &initial)
        .unwrap();
    Reflect::set(&js_sys::global(), &"instance".into(), instance.as_ref()).unwrap();
    let calls = js(r#"
        (() => {
            const calls = [];
            const setOption = instance.setOption;
            instance.setOption = function(...args) {
                calls.push(args.slice(1));
                return setOption.apply(this, args);
            };
            return calls;
        })()
    "#);
    let state = || -> Value {
        let snapshot = js(r#"
            (() => {
                const {title, xAxis, yAxis, series} = instance.getOption();
                return JSON.stringify({
                    title: title?.[0]?.text ?? null,
                    xAxis: xAxis?.[0]?.name ?? null,
                    yAxis: yAxis?.[0]?.name ?? null,
                    series: Object.fromEntries(series.filter(Boolean).map(s => [s.id, [s.name, s.data]])),
                });
            })()
        "#);
        serde_json::from_str(&snapshot.as_string().unwrap()).unwrap()
    };
    let only_b = |value| Chart::new().series(bar("B", value));
    instance.update(&only_b(20)).unwrap();
    let merged = state();
    instance
        .update_with_opts(&only_b(30), RenderOpts::default())
        .unwrap();
    let default = state();
    instance
        .update_with_opts(
            &only_b(40),
            RenderOpts::new()
                .not_merge(false)
                .lazy_update(false)
                .silent(false)
                .replace_merge(Vec::<String>::new()),
        )
        .unwrap();
    let explicit_defaults = state();
    instance
        .update_with_opts(
            &only_b(50),
            RenderOpts::new().replace_merge(vec!["series".to_owned()]),
        )
        .unwrap();
    let selective = state();

    let replacement = Chart::new()
        .animation(false)
        .series(Pie::new().id("C").name("New").data(vec![60]));
    instance
        .update_with_opts(&replacement, RenderOpts::new().not_merge(true))
        .unwrap();
    let full = state();
    instance.update(&initial).unwrap();
    instance.replace(&replacement).unwrap();
    let replaced = state();
    js("delete instance.setOption; delete globalThis.instance;");
    instance.dispose().unwrap();
    js("document.getElementById('charming-test-root').remove();");

    for (actual, value) in [(merged, 20), (default, 30), (explicit_defaults, 40)] {
        assert_eq!(
            actual,
            json!({
                "title": "Dataset comparison", "xAxis": "Category", "yAxis": "Value",
                "series": {"A": ["First", [1]], "B": ["Second", [value]]},
            })
        );
    }
    assert_eq!(
        selective,
        json!({
            "title": "Dataset comparison", "xAxis": "Category", "yAxis": "Value",
            "series": {"B": ["Second", [50]]},
        })
    );
    assert_eq!(
        full,
        json!({"title": null, "xAxis": null, "yAxis": null, "series": {"C": ["New", [60]]}})
    );
    assert_eq!(replaced, full);
    let options: Value = serde_json::from_str(
        &js_sys::JSON::stringify(&calls)
            .unwrap()
            .as_string()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        options,
        json!([
            [], [{}], [{"notMerge": false, "lazyUpdate": false, "silent": false, "replaceMerge": []}],
            [{"replaceMerge": ["series"]}], [{"notMerge": true}], [], [{"notMerge": true}],
        ])
    );
}

#[wasm_bindgen_test]
fn renderer_selection_and_instance_reuse() {
    setup();
    let element = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .get_element_by_id("chart")
        .unwrap();
    for (choice, svg_export, expected) in [
        (Some(Renderer::Svg), false, "svg"),
        (Some(Renderer::Canvas), true, "canvas"),
        (None, false, "canvas"),
        (None, true, "svg"),
    ] {
        let mut renderer = WasmRenderer::new(400, 300);
        if let Some(choice) = choice {
            renderer = renderer.renderer(choice);
        }
        let mut chart = Chart::new().animation(false);
        if svg_export {
            chart = chart.toolbox(Toolbox::new().feature(
                Feature::new().save_as_image(SaveAsImage::new().type_(SaveAsImageType::Svg)),
            ));
        }
        let instance = renderer.render("chart", &chart).unwrap();
        Reflect::set(&js_sys::global(), &"instance".into(), instance.as_ref()).unwrap();
        assert_eq!(
            js("instance.getZr().painter.getType()")
                .as_string()
                .as_deref(),
            Some(expected)
        );
        let opposite = if expected == "svg" {
            Renderer::Canvas
        } else {
            Renderer::Svg
        };
        let reused = renderer
            .renderer(opposite)
            .render_into(&element, &chart)
            .unwrap();
        assert_eq!(JsValue::from(reused), js("instance"));
        assert_eq!(
            js("instance.getZr().painter.getType()")
                .as_string()
                .as_deref(),
            Some(expected)
        );
        instance.dispose().unwrap();
    }
}

fn toolbox_chart(name: &str, image_type: SaveAsImageType) -> Chart {
    Chart::new().animation(false).toolbox(
        Toolbox::new()
            .feature(Feature::new().save_as_image(SaveAsImage::new().name(name).type_(image_type))),
    )
}

#[wasm_bindgen_test]
fn toolbox_download_matches_the_live_renderer() {
    setup();
    let host = js("document.getElementById('chart')").unchecked_into::<web_sys::Element>();
    let chart = toolbox_chart("created", SaveAsImageType::Svg);
    let original = serde_json::to_string(&chart).unwrap();
    let advanced = toolbox_chart("merged", SaveAsImageType::Svg);
    let advanced_original = serde_json::to_string(&advanced).unwrap();
    let mut downloads = Vec::new();
    let mut capture = || {
        downloads.push(eval(r#"
            (() => {
                const chart = echarts.getInstanceByDom(document.getElementById('chart'));
                const view = chart.getViewOfComponentModel(chart.getModel().getComponent('toolbox'));
                const anchor = HTMLAnchorElement.prototype;
                const dispatch = Object.getOwnPropertyDescriptor(anchor, 'dispatchEvent');
                let name, href;
                anchor.dispatchEvent = function() {
                    ({download: name, href} = this);
                    return true;
                };
                try {
                    view.group.children().find(el => el.__title).trigger('click', {});
                } finally {
                    if (dispatch) Object.defineProperty(anchor, 'dispatchEvent', dispatch);
                    else delete anchor.dispatchEvent;
                }
                const [header, data] = href.split(',', 2);
                const png = header === 'data:image/png;base64' &&
                    atob(data).startsWith('\x89PNG\r\n\x1a\n');
                const svg = header === 'data:image/svg+xml;charset=UTF-8' &&
                    decodeURIComponent(data).startsWith('<svg');
                return {name, format: png ? 'png' : svg ? 'svg' : header};
            })()
        "#));
    };
    let result = (|| -> Result<bool, EchartsError> {
        let instance = WasmRenderer::new(400, 300)
            .renderer(Renderer::Canvas)
            .render("chart", &chart)?;
        capture();
        let svg = WasmRenderer::new(400, 300).renderer(Renderer::Svg);
        let reused = svg.render_into(&host, &toolbox_chart("reused", SaveAsImageType::Svg))?;
        capture();
        instance.update(&toolbox_chart("updated", SaveAsImageType::Svg))?;
        capture();
        instance.update_with_opts(&advanced, RenderOpts::new().silent(true))?;
        capture();
        instance.replace(&toolbox_chart("replaced", SaveAsImageType::Svg))?;
        capture();
        instance.dispose()?;
        for (renderer, name, image_type) in [
            (Renderer::Svg, "svg-with-png", SaveAsImageType::Png),
            (Renderer::Svg, "svg-with-svg", SaveAsImageType::Svg),
            (Renderer::Canvas, "canvas-with-png", SaveAsImageType::Png),
        ] {
            let instance = WasmRenderer::new(400, 300)
                .renderer(renderer)
                .render_into(&host, &toolbox_chart(name, image_type))?;
            capture();
            instance.dispose()?;
        }
        Ok(JsValue::from(reused) == JsValue::from(instance))
    })();
    js(
        "echarts.dispose(document.getElementById('chart')); document.getElementById('charming-test-root').remove();",
    );
    assert!(result.unwrap(), "the Canvas instance should be reused");
    assert_eq!(serde_json::to_string(&chart).unwrap(), original);
    assert_eq!(serde_json::to_string(&advanced).unwrap(), advanced_original);
    let expected = [
        ("created.png", "png"),
        ("reused.png", "png"),
        ("updated.png", "png"),
        ("merged.png", "png"),
        ("replaced.png", "png"),
        ("svg-with-png.svg", "svg"),
        ("svg-with-svg.svg", "svg"),
        ("canvas-with-png.png", "png"),
    ];
    assert_eq!(downloads.len(), expected.len());
    for (download, (name, format)) in downloads.into_iter().zip(expected) {
        let download = download.unwrap();
        let field = |key: &str| Reflect::get(&download, &key.into()).unwrap().as_string();
        assert_eq!(field("name").as_deref(), Some(name));
        assert_eq!(field("format").as_deref(), Some(format), "{name}");
    }
}

#[wasm_bindgen_test]
fn toolbox_painter_failure_respects_instance_ownership() {
    setup();
    let renderer = WasmRenderer::new(400, 300).renderer(Renderer::Canvas);
    let chart = toolbox_chart("painter-failure", SaveAsImageType::Svg);
    for reuse in [false, true] {
        let existing = reuse.then(|| renderer.render("chart", &Chart::new()).unwrap());
        js(r#"
            globalThis.savedToolboxInit = echarts.init;
            globalThis.toolboxSetCalls = 0;
            echarts.init = function(...args) {
                const chart = savedToolboxInit(...args);
                globalThis.toolboxInstance = chart;
                chart.getZr = () => { throw new Error('toolbox painter lookup failed'); };
                chart.setOption = () => { toolboxSetCalls++; };
                return chart;
            };
        "#);
        let result = renderer.render("chart", &chart);
        let observed = js(r#"
            (() => {
                echarts.init = savedToolboxInit;
                const chart = toolboxInstance;
                const live = echarts.getInstanceByDom(document.getElementById('chart'));
                const observed = {live, disposed: !!chart.isDisposed(), calls: toolboxSetCalls};
                delete chart.getZr;
                delete chart.setOption;
                live?.dispose();
                delete globalThis.savedToolboxInit;
                delete globalThis.toolboxInstance;
                delete globalThis.toolboxSetCalls;
                return observed;
            })()
        "#);
        assert!(
            matches!(result, Err(EchartsError::WasmError(message)) if message.contains("toolbox painter lookup failed")),
            "reuse={reuse}"
        );
        let field = |key: &str| Reflect::get(&observed, &key.into()).unwrap();
        assert_eq!(field("calls").as_f64(), Some(0.0));
        assert_eq!(field("disposed").as_bool(), Some(!reuse));
        assert_eq!(
            field("live"),
            existing.map_or(JsValue::UNDEFINED, JsValue::from)
        );
    }
    js("document.getElementById('charming-test-root').remove();");
}

const FRUIT_FILL: &str = "#2468ac";
const FRUIT_SELECTED_FILL: &str = "#e76f51";

fn fruit_chart(kind: &str, transition: UniversalTransition) -> Chart {
    let show_axes = kind != "pie";
    let data = vec![(8, "A"), (4, "B"), (5, "C")];
    let item_style = ItemStyle::new().color(FRUIT_FILL);
    let select = Select::new().item_style(ItemStyle::new().color(FRUIT_SELECTED_FILL));
    let chart = Chart::new()
        .animation(true)
        .animation_duration(0)
        .animation_duration_update(1000)
        .x_axis(
            Axis::new()
                .type_(AxisType::Category)
                .data(vec!["A", "B", "C"])
                .show(show_axes),
        )
        .y_axis(Axis::new().type_(AxisType::Value).show(show_axes));
    match kind {
        "bar" => chart.series(
            Bar::new()
                .id("fruit")
                .data(data)
                .item_style(item_style)
                .selected_mode(SelectedMode::Multiple)
                .select(select)
                .universal_transition(transition),
        ),
        "pie" => chart.series(
            Pie::new()
                .id("fruit")
                .data(data)
                .item_style(item_style)
                .selected_mode(SelectedMode::Multiple)
                .select(select)
                .universal_transition(transition),
        ),
        "line" => chart.series(
            Line::new()
                .id("fruit")
                .data(data)
                .show_symbol(true)
                .symbol(Symbol::Circle)
                .symbol_size(16.0)
                .item_style(item_style)
                .selected_mode(SelectedMode::Multiple)
                .select(select)
                .universal_transition(transition),
        ),
        "scatter" => chart.series(
            Scatter::new()
                .id("fruit")
                .data(data)
                .symbol(Symbol::Diamond)
                .symbol_size(16.0)
                .item_style(item_style)
                .selected_mode(SelectedMode::Multiple)
                .select(select)
                .universal_transition(transition),
        ),
        _ => unreachable!("unexpected fruit series {kind}"),
    }
}

#[wasm_bindgen_test]
async fn series_select_and_restore_item_styles() {
    setup();
    let renderer = WasmRenderer::new(400, 300);
    let normal = FRUIT_FILL;
    let selected = FRUIT_SELECTED_FILL;
    for kind in ["bar", "pie", "line", "scatter"] {
        let chart = fruit_chart(kind, false.into()).animation(false);
        let instance = renderer.render("chart", &chart).unwrap();
        for (action, items, indices, fills) in [
            ("initial", [].as_slice(), [].as_slice(), [normal; 3]),
            ("select", &[0, 2], &[0, 2], [selected, normal, selected]),
            ("unselect", &[0], &[2], [normal, normal, selected]),
            ("unselect", &[2], &[], [normal; 3]),
        ] {
            for index in items {
                instance
                    .dispatch_action(js(&format!(
                        "({{type:'{action}',seriesIndex:0,dataIndex:{index}}})"
                    )))
                    .unwrap();
            }
            // ECharts applies selected styles on animation frames after dispatch.
            JsFuture::from(
                js("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))")
                    .unchecked_into::<Promise>(),
            )
            .await
            .unwrap();
            let state = js(r#"
                (() => {
                    const chart = echarts.getInstanceByDom(document.getElementById('chart'));
                    const series = chart.getModel().getSeriesByIndex(0);
                    const data = series.getData();
                    const fills = [0, 1, 2].map(i => {
                        const item = data.getItemGraphicEl(i);
                        return (item.type === 'group' ? item.childAt(0) : item).style.fill;
                    });
                    return JSON.stringify([series.getSelectedDataIndices(), fills]);
                })()
            "#);
            let expected = serde_json::json!([indices, fills]).to_string();
            assert_eq!(
                state.as_string().as_deref(),
                Some(expected.as_str()),
                "{kind} {action} {items:?}"
            );
        }
        instance.dispose().unwrap();
    }
}

#[wasm_bindgen_test]
fn series_transition_requires_enabled_target_in_both_directions() {
    setup();
    let renderer = WasmRenderer::new(400, 300);
    for (source_kind, target_kind) in [
        ("bar", "pie"),
        ("pie", "bar"),
        ("line", "scatter"),
        ("scatter", "line"),
    ] {
        for target_enabled in [false, true] {
            let source = fruit_chart(source_kind, (!target_enabled).into());
            let target = fruit_chart(
                target_kind,
                UniversalTransition::Options {
                    enabled: Some(target_enabled),
                    series_key: None,
                    divide_shape: None,
                    delay: Some(JsFunction::new_with_args(
                        "index, count",
                        "globalThis.fruitTransitionCalls++; return 0;",
                    )),
                },
            );
            let instance = renderer.render("chart", &source).unwrap();
            js("globalThis.fruitTransitionCalls = 0;");
            let update = instance.update(&target);
            let calls = js("globalThis.fruitTransitionCalls").as_f64().unwrap();
            let view = js(r#"
                (() => {
                    const chart = echarts.getInstanceByDom(document.getElementById('chart'));
                    const {series, xAxis, yAxis} = chart.getOption();
                    return JSON.stringify([series.map(s => s.type), xAxis.map(a => a.show), yAxis.map(a => a.show)]);
                })()
            "#);
            instance.dispose().unwrap();
            js("delete globalThis.fruitTransitionCalls;");
            update.unwrap();
            let expected = format!(
                r#"[["{target_kind}"],[{show}],[{show}]]"#,
                show = target_kind != "pie"
            );
            assert_eq!(
                view.as_string().as_deref(),
                Some(expected.as_str()),
                "{source_kind} to {target_kind}"
            );
            assert!(
                if target_enabled {
                    calls > 0.0
                } else {
                    calls == 0.0
                },
                "{source_kind} to {target_kind}, transition enabled={target_enabled}, delay calls={calls}"
            );
        }
    }
}

#[wasm_bindgen_test]
fn series_animation_overrides_chart_settings() {
    setup();
    let renderer = WasmRenderer::new(400, 300);
    let reset_calls = "globalThis.fruitAnimationCalls = [0, 0, 0, 0];";
    let calls = || {
        let counts = js("globalThis.fruitAnimationCalls").unchecked_into::<js_sys::Array>();
        [0, 1, 2, 3].map(|index| counts.get(index).as_f64().unwrap())
    };

    for kind in ["bar", "pie", "line", "scatter"] {
        for (global_animation, global_threshold, series_animation, series_threshold) in
            [(false, 1, true, 3), (true, 3, false, 3), (true, 3, true, 2)]
        {
            let chart = |values: [i32; 3]| -> Chart {
                let data: Vec<_> = ["A", "B", "C"]
                    .into_iter()
                    .zip(values)
                    .map(|(name, value)| serde_json::json!({"name": name, "value": value}))
                    .collect();
                let mut series = serde_json::json!({
                    "type": kind,
                    "id": "fruit",
                    "data": data,
                    "animation": series_animation,
                    "animationThreshold": series_threshold,
                });
                match kind {
                    "line" => {
                        series["showSymbol"] = serde_json::json!(true);
                        series["symbol"] = serde_json::json!("circle");
                        series["symbolSize"] = serde_json::json!(16);
                    }
                    "scatter" => {
                        series["symbol"] = serde_json::json!("diamond");
                        series["symbolSize"] = serde_json::json!(16);
                    }
                    _ => {}
                }
                for (index, (field, milliseconds)) in [
                    ("animationDuration", 500),
                    ("animationDelay", 10),
                    ("animationDurationUpdate", 500),
                    ("animationDelayUpdate", 10),
                ]
                .into_iter()
                .enumerate()
                {
                    series[field] = serde_json::json!(JsFunction::from(format!(
                        "function() {{ globalThis.fruitAnimationCalls[{index}]++; return {milliseconds}; }}"
                    )));
                }
                let show_axes = kind != "pie";
                serde_json::from_value(serde_json::json!({
                    "animation": global_animation,
                    "animationThreshold": global_threshold,
                    "xAxis": {"type": "category", "data": ["A", "B", "C"], "show": show_axes},
                    "yAxis": {"type": "value", "min": 0, "max": 10, "show": show_axes},
                    "series": [series],
                }))
                .unwrap()
            };
            let initial = chart([8, 4, 5]);
            let updated = chart([3, 8, 9]);
            js(reset_calls);
            let instance = renderer.render("chart", &initial).unwrap();
            let initial_calls = calls();
            js(reset_calls);
            let update = instance.update(&updated);
            let update_calls = calls();
            let dispose = instance.dispose();
            js("delete globalThis.fruitAnimationCalls;");
            update.unwrap();
            dispose.unwrap();

            if !series_animation {
                assert_eq!(
                    initial_calls, [0.0; 4],
                    "{kind}: animation disabled at render"
                );
                assert_eq!(
                    update_calls, [0.0; 4],
                    "{kind}: animation disabled at update"
                );
            } else if series_threshold == 3 {
                assert!(
                    initial_calls[..2].iter().all(|&count| count > 0.0),
                    "{kind}: initial animation callbacks {initial_calls:?}"
                );
                assert!(
                    update_calls[2..].iter().all(|&count| count > 0.0),
                    "{kind}: update animation callbacks {update_calls:?}"
                );
            } else {
                assert_eq!(
                    update_calls[2..],
                    [0.0; 2],
                    "{kind}: update callbacks above the series threshold"
                );
            }
        }
    }
}

fn assert_executed(instance: &JsValue) {
    Reflect::set(&js_sys::global(), &"instance".into(), instance).unwrap();
    assert_eq!(
        js("instance.getModel().getSeriesByIndex(0).getData().count()").as_f64(),
        Some(1.0)
    );
    assert_eq!(
        js("instance.getModel().getSeriesByIndex(0).getData().getRawDataItem(0)[0]").as_f64(),
        Some(3.0)
    );
    assert_eq!(
        js("globalThis.formatted").as_string().as_deref(),
        Some("kept-3")
    );
    assert!(
        js("globalThis.customCalls > 0 && globalThis.formatterCalls > 0")
            .as_bool()
            .unwrap()
    );
}

#[wasm_bindgen_test]
fn wasm_and_javascript_execute_readback_custom_formatter_and_transform() {
    setup();
    // Bare global names must remain visible to both callbacks and transform expressions.
    js("globalThis.value = 2; globalThis.option = 'kept'; globalThis.values = '-';");
    let chart = read_back(&chart());
    let renderer = WasmRenderer::new(400, 300);
    let instance = renderer.render("chart", &chart).unwrap();
    assert_executed(instance.as_ref());
    js("globalThis.customCalls = 0; globalThis.formatterCalls = 0; globalThis.formatted = null;");
    let option = js(&chart.to_javascript().unwrap());
    Reflect::set(&js_sys::global(), &"exportedOption".into(), &option).unwrap();
    let instance = js(
        "echarts.init(document.getElementById('expression'), null, {renderer:'svg', width:400, height:300})",
    );
    Reflect::set(&js_sys::global(), &"expressionInstance".into(), &instance).unwrap();
    js("expressionInstance.setOption(exportedOption)");
    assert_executed(&instance);
    js(
        "echarts.dispose(document.getElementById('chart')); expressionInstance.dispose(); delete globalThis.value; delete globalThis.option; delete globalThis.values; delete globalThis.formatted;",
    );
}

#[wasm_bindgen_test]
fn source_contract_and_nested_callback_paths() {
    setup();
    let f = JsFunction::new_with_args("v", "return v * 2;");
    assert_eq!(
        f,
        JsFunction::from("function(v) { return v * 2; }".to_string())
    );
    assert!(JsFunction::from("a") < JsFunction::from("b"));
    assert_eq!(
        serde_json::to_value(&f).unwrap(),
        serde_json::json!({"type":"function", "source":"function(v) { return v * 2; }"})
    );
    for value in [
        serde_json::json!({"type":"expression","source":"x"}),
        serde_json::json!("x"),
    ] {
        assert!(serde_json::from_value::<JsFunction>(value).is_err());
    }
    let chart = read_back(
        &Chart::new()
            .animation_duration(f.clone())
            .legend(vec![Legend::new().animation_duration_update(f.clone())])
            .x_axis(Axis::new())
            .y_axis(Axis::new())
            .series(
                Line::new()
                    .symbol(Symbol::Callback(f.clone()))
                    .symbol_size(f.clone()),
            )
            .tooltip(Tooltip::new().formatter(f.clone())),
    );
    let json = serde_json::to_value(&chart).unwrap();
    assert_eq!(
        json["tooltip"]["formatter"],
        serde_json::to_value(Formatter::Function(f.clone())).unwrap()
    );
    assert_eq!(
        serde_json::from_value::<AnimationTime>(json["animationDuration"].clone()).unwrap(),
        AnimationTime::Function(f.clone())
    );
    assert_eq!(
        serde_json::from_value::<SymbolSize>(json["series"][0]["symbolSize"].clone()).unwrap(),
        SymbolSize::Function(f)
    );
    js(
        "globalThis.originalInit = echarts.init; echarts.init = function(...args) { const c = originalInit(...args); c.setOption = function(o) { globalThis.captured = o; }; return c; };",
    );
    WasmRenderer::new(400, 300).render("chart", &chart).unwrap();
    assert!(js("captured.animationDuration(3) === 6 && captured.legend[0].animationDurationUpdate(3) === 6 && captured.series[0].symbol(3) === 6 && captured.series[0].symbolSize(3) === 6 && captured.tooltip.formatter(3) === 6").as_bool().unwrap());
    js("echarts.dispose(document.getElementById('chart')); echarts.init = originalInit;");
}

#[wasm_bindgen_test]
fn ordinary_data_maps_and_nonfinite_numbers_stay_data() {
    setup();
    let literal = "</script>#*#*#*#globalThis.shouldNotRun = true#*#*#*#";
    let chart = Chart::new()
        .title(Title::new().text(literal))
        .legend(Legend::new().selected([("other", true), ("line", false)]))
        .tooltip(Tooltip::new().formatter(literal))
        .series(Line::new().data(vec![f64::NAN, f64::INFINITY, f64::NEG_INFINITY]));
    js(
        "globalThis.originalInit = echarts.init; echarts.init = function(...args) { const c = originalInit(...args); c.setOption = function(o) { globalThis.captured = o; }; return c; };",
    );
    WasmRenderer::new(400, 300).render("chart", &chart).unwrap();
    assert!(js("Object.getPrototypeOf(captured.legend.selected) === Object.prototype && captured.legend.selected.other === true && captured.legend.selected.line === false && Number.isNaN(captured.series[0].data[0]) && captured.series[0].data[1] === Infinity && captured.series[0].data[2] === -Infinity").as_bool().unwrap());
    let script = chart.to_javascript().unwrap();
    assert!(!script.contains("</script>"));
    let option = js(&script);
    Reflect::set(&js_sys::global(), &"option".into(), &option).unwrap();
    assert!(js("option.series[0].data.every(v => v === null) && option.tooltip.formatter === captured.tooltip.formatter && globalThis.shouldNotRun === undefined && option.legend.selected.other === true").as_bool().unwrap());
    js("echarts.dispose(document.getElementById('chart')); echarts.init = originalInit;");
}

#[wasm_bindgen_test]
fn preparation_errors_and_instance_ownership() {
    setup();
    let renderer = WasmRenderer::new(400, 300);
    js(
        "globalThis.originalInit = echarts.init; globalThis.initCalls = 0; echarts.init = function(...args) { globalThis.initCalls++; return originalInit(...args); };",
    );
    for source in [
        "function(",
        "42",
        "(() => { throw new Error('prepare'); })()",
    ] {
        let chart = Chart::new().tooltip(Tooltip::new().formatter(JsFunction::from(source)));
        assert!(matches!(
            renderer.render("chart", &chart),
            Err(EchartsError::WasmError(_))
        ));
        assert!(eval(&chart.to_javascript().unwrap()).is_err());
    }
    assert_eq!(js("initCalls").as_f64(), Some(0.0));
    js("echarts.init = originalInit;");
    let instance = renderer.render("chart", &Chart::new()).unwrap();
    Reflect::set(&js_sys::global(), &"instance".into(), instance.as_ref()).unwrap();
    js(
        "globalThis.setCalls = 0; instance.setOption = function() { globalThis.setCalls++; throw new Error('setOption failed'); };",
    );
    let invalid = Chart::new().tooltip(Tooltip::new().formatter(JsFunction::from("42")));
    assert!(instance.update(&invalid).is_err());
    assert_eq!(js("setCalls").as_f64(), Some(0.0));
    assert!(matches!(
        instance.update_with_opts(&invalid, RenderOpts::new().lazy_update(true)),
        Err(EchartsError::WasmError(_))
    ));
    assert_eq!(js("setCalls").as_f64(), Some(0.0));
    assert!(instance.update(&Chart::new()).is_err());
    assert!(renderer.render("chart", &Chart::new()).is_err());
    let advanced = instance.update_with_opts(&Chart::new(), RenderOpts::new().silent(true));
    js("delete instance.setOption;");
    assert!(
        matches!(advanced, Err(EchartsError::WasmError(message)) if message.contains("setOption failed"))
    );
    assert!(js("echarts.getInstanceByDom(document.getElementById('chart')) === instance && !instance.isDisposed()").as_bool().unwrap());
    js(
        "instance.dispose(); echarts.init = function(...args) { const c = originalInit(...args); globalThis.created = c; c.setOption = function() { throw new Error('new setOption failed'); }; return c; };",
    );
    assert!(renderer.render("chart", &Chart::new()).is_err());
    assert!(js("created.isDisposed() && echarts.getInstanceByDom(document.getElementById('chart')) === undefined").as_bool().unwrap());
    js("echarts.init = function() { throw new Error('init failed'); };");
    assert!(matches!(
        renderer.render("chart", &Chart::new()),
        Err(EchartsError::WasmError(_))
    ));
    js(
        "echarts.init = originalInit; delete globalThis.instance; delete globalThis.created; delete globalThis.initCalls; delete globalThis.setCalls; delete globalThis.originalInit;",
    );
}

#[wasm_bindgen_test]
fn dispose_allows_a_fresh_chart_on_the_same_element() {
    setup();
    let renderer = WasmRenderer::new(400, 300);
    let first = renderer
        .render("chart", &Chart::new().title(Title::new().text("old")))
        .unwrap();
    Reflect::set(&js_sys::global(), &"first".into(), first.as_ref()).unwrap();
    first.dispose().unwrap();
    assert!(js("first.isDisposed()").is_truthy());
    assert!(js("echarts.getInstanceByDom(document.getElementById('chart'))").is_undefined());

    let fresh = renderer.render("chart", &Chart::new()).unwrap();
    Reflect::set(&js_sys::global(), &"fresh".into(), fresh.as_ref()).unwrap();
    assert!(js("fresh !== first && !fresh.getOption().title?.length").is_truthy());
    fresh
        .update(&Chart::new().title(Title::new().text("new")))
        .unwrap();
    assert!(js("fresh.getOption().title[0].text === 'new'").is_truthy());
    fresh.dispose().unwrap();
    js("delete globalThis.first; delete globalThis.fresh;");
}

#[wasm_bindgen_test]
fn dispose_returns_javascript_errors() {
    setup();
    let instance = WasmRenderer::new(400, 300)
        .render("chart", &Chart::new())
        .unwrap();
    Reflect::set(&js_sys::global(), &"instance".into(), instance.as_ref()).unwrap();
    js("instance.dispose = () => { throw new Error('dispose failed'); };");
    assert!(matches!(
        instance.dispose(),
        Err(EchartsError::WasmError(_))
    ));
    js("delete instance.dispose; delete globalThis.instance;");
    instance.dispose().unwrap();
}

#[wasm_bindgen_test]
fn repeated_render_and_update_use_current_source() {
    setup();
    let renderer = WasmRenderer::new(400, 300);
    let make =
        |body| Chart::new().tooltip(Tooltip::new().formatter(JsFunction::new_with_args("", body)));
    let instance = renderer.render("chart", &make("return 'first';")).unwrap();
    Reflect::set(&js_sys::global(), &"instance".into(), instance.as_ref()).unwrap();
    assert_eq!(
        js("instance.getOption().tooltip[0].formatter()")
            .as_string()
            .as_deref(),
        Some("first")
    );
    instance.update(&make("return 'second';")).unwrap();
    assert_eq!(
        js("instance.getOption().tooltip[0].formatter()")
            .as_string()
            .as_deref(),
        Some("second")
    );
    instance
        .update_with_opts(&make("return 'advanced';"), RenderOpts::new().silent(true))
        .unwrap();
    assert_eq!(
        js("instance.getOption().tooltip[0].formatter()")
            .as_string()
            .as_deref(),
        Some("advanced")
    );
    let again = renderer
        .render("chart", &read_back(&make("return 'third';")))
        .unwrap();
    assert_eq!(JsValue::from(again), JsValue::from(instance));
    assert_eq!(
        js("instance.getOption().tooltip[0].formatter()")
            .as_string()
            .as_deref(),
        Some("third")
    );
    js("instance.dispose(); delete globalThis.instance;");
}

#[wasm_bindgen_test]
async fn update_options_control_updated_event_delivery() {
    setup();
    let make = |value| {
        Chart::new()
            .animation(false)
            .series(Pie::new().data(vec![value]))
    };
    let instance = WasmRenderer::new(400, 300)
        .render("chart", &make(1))
        .unwrap();
    Reflect::set(&js_sys::global(), &"instance".into(), instance.as_ref()).unwrap();
    js(r#"
        globalThis.updatedCalls = 0;
        globalThis.countUpdate = () => { updatedCalls++; };
        instance.on('updated', countUpdate);
    "#);
    instance.update(&make(2)).unwrap();
    let immediate = js("updatedCalls").as_f64();

    js("updatedCalls = 0;");
    instance
        .update_with_opts(&make(3), RenderOpts::new().silent(true))
        .unwrap();
    let silent = js("updatedCalls").as_f64();
    let silent_data = js("instance.getOption().series[0].data[0]").as_f64();

    instance
        .update_with_opts(&make(4), RenderOpts::new().lazy_update(true))
        .unwrap();
    let before_frame = js("updatedCalls").as_f64();
    JsFuture::from(
        js("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))")
            .unchecked_into::<Promise>(),
    )
    .await
    .unwrap();
    let after_frame = js("updatedCalls").as_f64();
    js(
        "instance.off('updated', countUpdate); delete globalThis.countUpdate; delete globalThis.updatedCalls; delete globalThis.instance;",
    );
    instance.dispose().unwrap();
    js("document.getElementById('charming-test-root').remove();");

    assert_eq!(immediate, Some(1.0));
    assert_eq!(silent, Some(0.0));
    assert_eq!(silent_data, Some(3.0));
    assert_eq!(before_frame, Some(0.0));
    assert_eq!(after_frame, Some(1.0));
}

#[wasm_bindgen_test]
fn color_rich_axis_and_data_zoom_execute_after_readback() {
    setup();
    let make = |shadow, formatter: Formatter| {
        read_back(&Chart::new()
            .animation(false)
            .grid(Grid::new().bottom(90))
            .x_axis(Axis::new().type_(AxisType::Category).data(vec!["A", "B", "C"])
                .axis_label(AxisLabel::new().inside(false).interval(0).formatter("{accent|{value}}")
                    .rich(HashMap::from([("accent".to_owned(), TextStyle::new().color("#13579b"))]))))
            .y_axis(Axis::new())
            .series(Bar::new().data(vec![10, 20, 30]).item_style(ItemStyle::new()
                .color(Color::Function(JsFunction::new_with_args("p",
                    "globalThis.integrationColorCalls++; return p.dataIndex % 2 ? '#2b7d91' : '#c13a57';")))))
            .data_zoom(DataZoom::new().type_(DataZoomType::Slider).x_axis_index(0)
                .bottom(20).height(30).start(0).end(100)
                .range_mode([RangeMode::Percent, RangeMode::Percent])
                .show_data_shadow(shadow).show_detail(true).label_formatter(formatter)
                .data_background(DataBackground::new().area_style(AreaStyle::new().color("#9b31e7")))
                .selected_data_background(DataBackground::new().area_style(AreaStyle::new().color("#9b31e7"))))
            .data_zoom(DataZoom::new().type_(DataZoomType::Inside).x_axis_index(0)
                .range_mode([RangeMode::Percent, RangeMode::Percent])))
    };
    let initial = make(
        true,
        JsFunction::new_with_args(
            "value, text",
            "globalThis.integrationLabelCalls++; return 'fn-' + text;",
        )
        .into(),
    );
    let updated = make(false, "template-{value}".into());
    for use_wasm in [true, false] {
        js(r#"
            globalThis.integrationColorCalls = 0;
            globalThis.integrationLabelCalls = 0;
            (() => {
                const init = echarts.init;
                globalThis.integrationRestoreInit = () => { echarts.init = init; };
                echarts.init = function(...args) {
                    const instance = init(...args);
                    const setOption = instance.setOption;
                    instance.setOption = function(option, ...rest) {
                        globalThis.integrationCaptured = option;
                        return setOption.call(this, option, ...rest);
                    };
                    return instance;
                };
            })();
        "#);
        let result = (|| -> Result<(), JsValue> {
            let instance = if use_wasm {
                Some(
                    WasmRenderer::new(400, 300)
                        .render("chart", &initial)
                        .map_err(|error| JsValue::from_str(&error.to_string()))?,
                )
            } else {
                None
            };
            if let Some(instance) = &instance {
                Reflect::set(
                    &js_sys::global(),
                    &"integrationInstance".into(),
                    instance.as_ref(),
                )?;
            } else {
                eval(
                    "globalThis.integrationInstance = echarts.init(document.getElementById('expression'), null, {renderer:'svg', width:400, height:300})",
                )?;
                let option = eval(&initial.to_javascript().unwrap())?;
                Reflect::set(&js_sys::global(), &"integrationOption".into(), &option)?;
                eval("integrationInstance.setOption(integrationOption)")?;
            }
            // Slider labels remain hidden until interaction; inspect the engine's text objects.
            eval(
                r#"
                (() => {
                    const data = integrationInstance.getModel().getSeriesByIndex(0).getData();
                    if (!(integrationColorCalls > 0 && data.count() === 3 &&
                        ['#c13a57', '#2b7d91', '#c13a57'].every((color, i) => data.getItemGraphicEl(i).style.fill === color)))
                        throw new Error('color callback did not paint the bars');
                    const rich = integrationCaptured.xAxis.axisLabel.rich;
                    if (!(Object.getPrototypeOf(rich) === Object.prototype &&
                        Object.keys(rich).join(',') === 'accent' && rich.accent.color === '#13579b'))
                        throw new Error('rich styles were not preserved as an ordinary object');
                    const drawn = integrationInstance.getZr().storage.getDisplayList(true);
                    const labels = drawn.filter(el => el.type === 'tspan' && el.style.fill === '#13579b');
                    if (labels.map(el => el.style.text).sort().join(',') !== 'A,B,C')
                        throw new Error('rich axis text or fill was not rendered');
                    if (!drawn.some(el => el.type === 'polygon' && el.style.fill === '#9b31e7'))
                        throw new Error('enabled slider data shadow was not drawn');
                    const view = integrationInstance.getViewOfComponentModel(integrationInstance.getModel().getComponent('dataZoom', 0));
                    if (!(integrationLabelCalls > 0 && view._displayables.handleLabels.map(el => el.style.text).join(',') === 'fn-A,fn-C'))
                        throw new Error('function slider labels were not generated');
                })();
            "#,
            )?;
            if let Some(instance) = &instance {
                instance
                    .update(&updated)
                    .map_err(|error| JsValue::from_str(&error.to_string()))?;
            } else {
                let option = eval(&updated.to_javascript().unwrap())?;
                Reflect::set(&js_sys::global(), &"integrationOption".into(), &option)?;
                eval("integrationInstance.setOption(integrationOption)")?;
            }
            eval(
                r#"
                (() => {
                    const drawn = integrationInstance.getZr().storage.getDisplayList(true);
                    if (drawn.some(el => el.type === 'polygon' && el.style.fill === '#9b31e7'))
                        throw new Error('disabled slider data shadow is still drawn');
                    const view = integrationInstance.getViewOfComponentModel(integrationInstance.getModel().getComponent('dataZoom', 0));
                    if (view._displayables.handleLabels.map(el => el.style.text).join(',') !== 'template-A,template-C')
                        throw new Error('template slider labels were not generated');
                    integrationInstance.dispatchAction({type:'dataZoom', dataZoomIndex:1, start:50, end:100});
                    const data = integrationInstance.getModel().getSeriesByIndex(0).getData();
                    if (!(data.count() === 2 && data.getName(0) === 'B' && data.getName(1) === 'C'))
                        throw new Error('inside zoom did not retain only B and C');
                })();
            "#,
            )?;
            Ok(())
        })();
        js(r#"
            echarts.dispose(document.getElementById('chart'));
            echarts.dispose(document.getElementById('expression'));
            integrationRestoreInit();
            delete globalThis.integrationRestoreInit;
            delete globalThis.integrationInstance;
            delete globalThis.integrationCaptured;
            delete globalThis.integrationOption;
            delete globalThis.integrationColorCalls;
            delete globalThis.integrationLabelCalls;
        "#);
        result.unwrap();
    }
}

#[wasm_bindgen_test]
fn render_into_uses_dom_identity_and_preserves_ownership() {
    setup();
    js(r#"globalThis.firstHost = document.createElement('div');
        globalThis.secondHost = document.createElement('div');
        for (const host of [firstHost, secondHost]) {
            host.style.cssText = 'width:400px;height:300px';
            document.getElementById('charming-test-root').appendChild(host);
        }
        globalThis.savedInit = echarts.init; globalThis.created = null;
        globalThis.initCalls = 0;
        echarts.init = function(...args) { initCalls++; return savedInit(...args); };
    "#);
    let result = (|| -> Result<(), EchartsError> {
        let first = js("firstHost").unchecked_into::<web_sys::Element>();
        let second = js("secondHost").unchecked_into::<web_sys::Element>();
        let renderer = WasmRenderer::new_opt(None, None);
        let make = |n| {
            Chart::new()
                .animation(false)
                .x_axis(Axis::new().type_(AxisType::Category).data(vec!["A"]))
                .y_axis(Axis::new())
                .series(Bar::new().data(vec![n]))
        };
        let invalid = Chart::new().tooltip(Tooltip::new().formatter(JsFunction::from("42")));
        assert!(renderer.render_into(&first, &invalid).is_err());
        assert_eq!(js("initCalls").as_f64(), Some(0.0));
        let a = renderer.render_into(&first, &make(10))?;
        let b = renderer.render_into(&second, &make(20))?;
        Reflect::set(&js_sys::global(), &"firstInstance".into(), a.as_ref()).unwrap();
        Reflect::set(&js_sys::global(), &"secondInstance".into(), b.as_ref()).unwrap();
        assert_eq!(js("initCalls").as_f64(), Some(2.0));
        assert!(js("!firstHost.hasAttribute('id') && !secondHost.hasAttribute('id') && echarts.getInstanceByDom(firstHost) === firstInstance && echarts.getInstanceByDom(secondHost) === secondInstance && firstInstance !== secondInstance && firstInstance.getOption().series[0].data[0] === 10 && secondInstance.getOption().series[0].data[0] === 20").as_bool().unwrap());
        let again = renderer.render_into(&first, &make(30))?;
        assert_eq!(JsValue::from(again), JsValue::from(a));
        assert!(js("firstInstance.getOption().series[0].data[0] === 30 && secondInstance.getOption().series[0].data[0] === 20").as_bool().unwrap());

        let clone = js("firstHost.parentNode.appendChild(firstHost.cloneNode(false))")
            .unchecked_into::<web_sys::Element>();
        clone.set_id("cloned-chart");
        let into_clone = renderer.render_into(&clone, &make(40));
        let by_id = renderer.render("cloned-chart", &make(40));
        let empty = !clone.has_child_nodes();
        clone.remove();
        assert!(matches!(into_clone, Err(EchartsError::WasmError(_))));
        assert!(matches!(by_id, Err(EchartsError::WasmError(_))));
        assert!(empty);

        js("firstInstance.getDom = () => { throw new Error('getDom failed'); };");
        let result = renderer.render_into(&first, &make(40));
        js("delete firstInstance.getDom;");
        assert!(
            matches!(result, Err(EchartsError::WasmError(message)) if message.contains("getDom failed"))
        );
        assert!(
            js(r#"
            echarts.getInstanceByDom(firstHost) === firstInstance && !firstInstance.isDisposed() &&
            echarts.getInstanceByDom(secondHost) === secondInstance &&
            firstInstance.getOption().series[0].data[0] === 30 &&
            secondInstance.getOption().series[0].data[0] === 20
        "#)
            .as_bool()
            .unwrap()
        );

        js("firstInstance.setOption = () => { throw new Error('existing'); };");
        assert!(matches!(
            renderer.render_into(&first, &make(40)),
            Err(EchartsError::WasmError(_))
        ));
        assert!(js("echarts.getInstanceByDom(firstHost) === firstInstance && !firstInstance.isDisposed()").as_bool().unwrap());
        js(
            "firstInstance.dispose(); echarts.init = function(...args) { const c = savedInit(...args); globalThis.created = c; c.setOption = () => { throw new Error('new'); }; return c; };",
        );
        assert!(matches!(
            renderer.render_into(&first, &make(40)),
            Err(EchartsError::WasmError(_))
        ));
        assert!(js("created.isDisposed() && echarts.getInstanceByDom(firstHost) === undefined && echarts.getInstanceByDom(secondHost) === secondInstance").as_bool().unwrap());
        js("echarts.init = () => { throw new Error('init'); };");
        assert!(matches!(
            renderer.render_into(&first, &make(40)),
            Err(EchartsError::WasmError(_))
        ));
        js("echarts.init = savedInit;");
        assert!(
            matches!(renderer.render("does-not-exist", &make(1)), Err(EchartsError::WasmError(message)) if message.contains("no element with id"))
        );
        Ok(())
    })();
    js(
        "echarts.init = savedInit; echarts.dispose(firstHost); echarts.dispose(secondHost); firstHost.remove(); secondHost.remove(); delete globalThis.firstHost; delete globalThis.secondHost; delete globalThis.firstInstance; delete globalThis.secondInstance; delete globalThis.created; delete globalThis.savedInit; delete globalThis.initCalls;",
    );
    js("document.getElementById('charming-test-root').remove();");
    result.unwrap();
}

#[wasm_bindgen_test]
fn typed_resize_uses_live_instance_and_propagates_failure() {
    setup();
    let instance = WasmRenderer::new(400, 300)
        .render("chart", &Chart::new())
        .unwrap();
    Reflect::set(&js_sys::global(), &"instance".into(), instance.as_ref()).unwrap();
    instance
        .resize(ChartResize::new(640, 360, false, None))
        .unwrap();
    assert!(
        js("instance.getWidth()===640 && instance.getHeight()===360")
            .as_bool()
            .unwrap()
    );
    // Omitting dimensions preserves the engine's current sizing mode.
    js("document.getElementById('chart').style.cssText = 'width:480px;height:240px';");
    instance.resize(ChartResize::default()).unwrap();
    assert!(
        js("instance.getWidth()===640 && instance.getHeight()===360")
            .as_bool()
            .unwrap()
    );
    instance
        .resize(ChartResize {
            width: Some(ResizeDimension::Auto),
            ..ChartResize::default()
        })
        .unwrap();
    assert!(
        js("instance.getWidth()===480 && instance.getHeight()===360")
            .as_bool()
            .unwrap()
    );
    instance.resize(ChartResize::auto()).unwrap();
    assert!(
        js("instance.getWidth()===480 && instance.getHeight()===240")
            .as_bool()
            .unwrap()
    );
    js("document.getElementById('chart').style.cssText = 'width:500px;height:250px';");
    instance.resize(ChartResize::default()).unwrap();
    assert!(
        js("instance.getWidth()===500 && instance.getHeight()===250")
            .as_bool()
            .unwrap()
    );

    js(r#"
        globalThis.updatedCalls = 0;
        globalThis.countUpdate = () => { updatedCalls++; };
        instance.on('updated', countUpdate);
    "#);
    for (options, expected) in [
        (None, 0.0),
        (Some(ChartResize::default()), 0.0),
        (Some(ChartResize::auto()), 0.0),
        (Some(ChartResize::new(500, 250, false, None)), 1.0),
        (Some(ChartResize::new(500, 250, true, None)), 0.0),
    ] {
        js(
            "updatedCalls = 0; instance.setOption({title:{text:'resize test'}}, {lazyUpdate:true,silent:true});",
        );
        if let Some(options) = options {
            instance.resize(options).unwrap();
        } else {
            js("instance.resize(undefined);");
        }
        assert_eq!(js("updatedCalls").as_f64(), Some(expected), "{options:?}");
    }
    js(
        "instance.off('updated', countUpdate); delete globalThis.countUpdate; delete globalThis.updatedCalls;",
    );

    js(
        "globalThis.savedResize = instance.resize; instance.resize = () => { throw new Error('resize failed'); };",
    );
    let result = instance.resize(ChartResize::new(400, 300, false, None));
    js("instance.resize = savedResize; delete globalThis.savedResize; instance.dispose();");
    js("delete globalThis.instance; document.getElementById('charming-test-root').remove();");
    assert!(matches!(result, Err(EchartsError::WasmError(_))));
}

fn zoom_range(event: &JsValue) -> Option<(f64, f64)> {
    let get = |entry: &JsValue, key: &str| Reflect::get(entry, &key.into()).ok();
    let range = |entry: &JsValue| {
        if !matches!(
            get(entry, "dataZoomId")?.as_string().as_deref(),
            Some("slider" | "inside")
        ) {
            return None;
        }
        let start = get(entry, "start")?.as_f64()?;
        let end = get(entry, "end")?.as_f64()?;
        (start.is_finite() && end.is_finite()).then_some((start, end))
    };
    if let Some(batch) = get(event, "batch").and_then(|batch| batch.dyn_into::<Array>().ok()) {
        batch.iter().find_map(|entry| range(&entry))
    } else {
        range(event)
    }
}

#[wasm_bindgen_test]
fn datazoom_reports_direct_and_batched_percentage_ranges() {
    setup();
    let chart = Chart::new()
        .animation(false)
        .x_axis(
            Axis::new()
                .type_(AxisType::Category)
                .data(vec!["A", "B", "C"]),
        )
        .y_axis(Axis::new())
        .series(Bar::new().data(vec![10, 20, 30]))
        .data_zoom(
            DataZoom::new()
                .id("slider")
                .type_(DataZoomType::Slider)
                .x_axis_index(0),
        )
        .data_zoom(
            DataZoom::new()
                .id("inside")
                .type_(DataZoomType::Inside)
                .x_axis_index(0),
        );
    let instance = WasmRenderer::new(400, 300).render("chart", &chart).unwrap();
    let observations = Rc::new(RefCell::new(Vec::new()));
    let captured = Rc::clone(&observations);
    let on_zoom = Closure::<dyn FnMut(JsValue)>::new(move |event| {
        let batched =
            Reflect::get(&event, &"batch".into()).is_ok_and(|batch| Array::is_array(&batch));
        captured.borrow_mut().push((batched, zoom_range(&event)));
    });
    let callback = on_zoom.as_ref().unchecked_ref();
    instance.on("datazoom", callback).unwrap();
    for action in [
        "({type:'dataZoom',dataZoomId:'slider',start:1,end:73})",
        "({type:'dataZoom',batch:[{dataZoomId:'inside',start:1,end:73}]})",
        "({type:'dataZoom',dataZoomId:'slider',start:0,end:60})",
    ] {
        instance.dispatch_action(js(action)).unwrap();
    }
    instance.off("datazoom", callback).unwrap();
    instance
        .dispatch_action(js(
            "({type:'dataZoom',dataZoomId:'slider',start:20,end:80})",
        ))
        .unwrap();
    let observed = observations.take();
    let disposed = instance.dispose();
    js("document.getElementById('charming-test-root').remove();");
    disposed.unwrap();
    drop(on_zoom);

    assert_eq!(
        observed,
        [
            (false, Some((1.0, 73.0))),
            (true, Some((1.0, 73.0))),
            (false, Some((0.0, 60.0))),
        ]
    );
    assert_eq!(
        zoom_range(&js("({type:'datazoom',batch:[
                {dataZoomId:'other',start:70,end:100},
                {dataZoomId:'inside',start:0,end:60}
            ]})")),
        Some((0.0, 60.0))
    );
    for invalid in [
        "({dataZoomId:'other',start:0,end:60})",
        "({start:0,end:60})",
        "({dataZoomId:'slider',end:60})",
        "({dataZoomId:'slider',start:0})",
        "({dataZoomId:'slider',start:'0',end:60})",
        "({dataZoomId:'slider',start:0,end:Infinity})",
        "({dataZoomId:'slider',startValue:0,endValue:2})",
        "({batch:[{dataZoomId:'slider',start:0},{dataZoomId:'inside',end:60}]})",
    ] {
        assert_eq!(zoom_range(&js(invalid)), None, "{invalid}");
    }
}

async fn png_pixels(data_url: &str) -> JsValue {
    Reflect::set(
        &js_sys::global(),
        &"exportedUrl".into(),
        &JsValue::from_str(data_url),
    )
    .unwrap();
    let result = JsFuture::from(js(r#"new Promise((resolve,reject) => {
        const img = new Image(); img.onerror = () => reject(new Error('PNG decode failed'));
        img.onload = () => { const canvas = document.createElement('canvas');
            canvas.width = img.width; canvas.height = img.height;
            const ctx = canvas.getContext('2d'); ctx.drawImage(img,0,0);
            const p = ctx.getImageData(0,0,canvas.width,canvas.height).data;
            let red=0, green=0; for(let i=0;i<p.length;i+=4) {
                if (p[i]>220 && p[i+1]<40 && p[i+2]<40 && p[i+3]===255) red++;
                if (p[i]<40 && p[i+1]>180 && p[i+2]<40 && p[i+3]===255) green++;
            }
            resolve({width:img.width,height:img.height,red,green,background:[...p.slice(0,4)].join(',')});
        }; img.src = exportedUrl;
    })"#).unchecked_into::<Promise>()).await.unwrap();
    let _ = js("delete globalThis.exportedUrl");
    result
}

#[wasm_bindgen_test(async)]
async fn live_export_tracks_zoom_and_validates_js_results() {
    setup();
    let chart = Chart::new()
        .animation(false)
        .grid(Grid::new().bottom(70))
        .x_axis(
            Axis::new()
                .type_(AxisType::Category)
                .data(vec!["A", "B", "C"]),
        )
        .y_axis(Axis::new())
        .series(
            Bar::new()
                .data(vec![10, 20, 30])
                .item_style(
                    ItemStyle::new().color(Color::Function(JsFunction::new_with_args(
                        "p",
                        "return p.dataIndex === 0 ? '#ff0000' : '#00ee00';",
                    ))),
                ),
        )
        .data_zoom(
            DataZoom::new()
                .type_(DataZoomType::Inside)
                .x_axis_index(0)
                .start(0)
                .end(100),
        );
    let renderer = WasmRenderer::new(400, 300);
    let instance = renderer.render("chart", &chart).unwrap();
    Reflect::set(&js_sys::global(), &"instance".into(), instance.as_ref()).unwrap();
    let options = || js("({type:'png',pixelRatio:2,backgroundColor:'#0E0E0E'})");
    let before = instance.get_data_url(options()).unwrap();
    assert!(before.starts_with("data:image/png;base64,"));
    let before_pixels = png_pixels(&before).await;
    let value = |object: &JsValue, key: &str| Reflect::get(object, &key.into()).unwrap();
    assert_eq!(value(&before_pixels, "width").as_f64(), Some(800.0));
    assert_eq!(value(&before_pixels, "height").as_f64(), Some(600.0));
    assert_eq!(
        value(&before_pixels, "background").as_string().as_deref(),
        Some("14,14,14,255")
    );
    assert!(value(&before_pixels, "red").as_f64().unwrap() > 100.0);
    instance
        .dispatch_action(js("({type:'dataZoom',dataZoomIndex:0,start:50,end:100})"))
        .unwrap();
    assert!(js("instance.getModel().getSeriesByIndex(0).getData().count() === 2 && instance.getModel().getSeriesByIndex(0).getData().getName(0) === 'B'").as_bool().unwrap());
    let after = instance.get_data_url(options()).unwrap();
    assert_ne!(before, after);
    assert_eq!(
        after,
        js("instance.getDataURL({type:'png',pixelRatio:2,backgroundColor:'#0E0E0E'})")
            .as_string()
            .unwrap()
    );
    let pixels = png_pixels(&after).await;
    assert_eq!(value(&pixels, "red").as_f64(), Some(0.0));
    assert!(value(&pixels, "green").as_f64().unwrap() > 100.0);
    assert_eq!(value(&pixels, "width").as_f64(), Some(800.0));
    assert_eq!(value(&pixels, "height").as_f64(), Some(600.0));
    assert_eq!(
        value(&pixels, "background").as_string().as_deref(),
        Some("14,14,14,255")
    );
    assert!(
        instance
            .get_data_url(JsValue::UNDEFINED)
            .unwrap()
            .starts_with("data:image/png;base64,")
    );
    for mock in [
        "() => { throw new Error('export'); }",
        "() => undefined",
        "() => 42",
        "() => ''",
        "() => 'data:,'",
    ] {
        js("globalThis.savedExport = instance.getDataURL;");
        js(&format!("instance.getDataURL = {mock}"));
        let outcome = instance.get_data_url(options());
        js("instance.getDataURL = savedExport; delete globalThis.savedExport;");
        assert!(matches!(outcome, Err(EchartsError::WasmError(_))));
    }
    js("instance.dispose();");
    assert!(matches!(
        instance.get_data_url(options()),
        Err(EchartsError::WasmError(_))
    ));
    let svg = chart.toolbox(
        Toolbox::new()
            .show(false)
            .feature(Feature::new().save_as_image(SaveAsImage::new().type_(SaveAsImageType::Svg))),
    );
    let instance = renderer.render("chart", &svg).unwrap();
    Reflect::set(&js_sys::global(), &"instance".into(), instance.as_ref()).unwrap();
    assert!(
        instance
            .get_data_url(js("({type:'png'})"))
            .unwrap()
            .starts_with("data:image/svg+xml")
    );
    instance
        .resize(ChartResize::new(0, 300, false, None))
        .unwrap();
    // ECharts generates fresh SVG CSS identifiers on each export.
    let observed = js(r#"
        (() => {
            const getDataURL = instance.getDataURL;
            const observed = { calls: 0 };
            instance.getDataURL = function(options) {
                observed.calls++;
                observed.width = this.getWidth();
                observed.options = options;
                observed.url = getDataURL.call(this, options);
                return observed.url;
            };
            return observed;
        })()
    "#);
    let options = js("({type:'png'})");
    let rust_url = instance.get_data_url(options.clone());
    js(
        "delete instance.getDataURL; instance.dispose(); delete globalThis.instance; document.getElementById('charming-test-root').remove();",
    );
    assert_eq!(value(&observed, "width").as_f64(), Some(0.0));
    assert_eq!(value(&observed, "calls").as_f64(), Some(1.0));
    assert_eq!(value(&observed, "options"), options);
    let rust_url = rust_url.unwrap();
    assert!(rust_url.starts_with("data:image/svg+xml"));
    assert_eq!(rust_url, value(&observed, "url").as_string().unwrap());
}

#[wasm_bindgen_test(async)]
async fn canvas_export_preserves_title_across_zero_size_and_captures_sync_updates() {
    setup();
    let make = |value| {
        Chart::new()
            .animation(false)
            .title(Title::new().text("Export").background_color("#ff0000"))
            .x_axis(Axis::new().type_(AxisType::Category).data(vec!["A"]))
            .y_axis(Axis::new().min(0).max(50))
            .series(
                Bar::new()
                    .data(vec![value])
                    .item_style(ItemStyle::new().color("#00ee00")),
            )
    };
    js("document.getElementById('chart').style.cssText = 'width:400px;height:300px';");
    let instance = WasmRenderer::new_opt(None, None)
        .render("chart", &make(10))
        .unwrap();
    Reflect::set(&js_sys::global(), &"instance".into(), instance.as_ref()).unwrap();
    let options = js("({pixelRatio:1})");
    let exclude_title = js("({pixelRatio:1,excludeComponents:['title']})");
    let initial_url = instance.get_data_url(options.clone()).unwrap();
    let initial = png_pixels(&initial_url).await;

    let zero_sizes = [("width", 400), ("height", 300)].map(|(dimension, size)| {
        js(&format!("instance.getDom().style.{dimension} = '0px';"));
        instance.resize(ChartResize::auto()).unwrap();
        js(r#"
            globalThis.exportCalls = 0;
            instance.getDataURL = function(options) {
                exportCalls++;
                return Object.getPrototypeOf(this).getDataURL.call(this, options);
            };
        "#);
        let result = instance.get_data_url(exclude_title.clone());
        let calls = js("exportCalls").as_f64();
        js("delete instance.getDataURL; delete globalThis.exportCalls;");
        js(&format!(
            "instance.getDom().style.{dimension} = '{size}px';"
        ));
        instance.resize(ChartResize::default()).unwrap();
        (
            dimension,
            result,
            calls,
            instance.get_data_url(options.clone()),
        )
    });

    instance.update(&make(40)).unwrap();
    let updated = instance.get_data_url(options);
    let [one_pixel, two_pixels] = [1, 2].map(|width| {
        instance
            .resize(ChartResize::new(width, 300, false, None))
            .unwrap();
        instance.get_data_url(js("({pixelRatio:0.5})"))
    });
    js(
        "instance.dispose(); delete globalThis.instance; document.getElementById('charming-test-root').remove();",
    );

    let number =
        |pixels: &JsValue, key: &str| Reflect::get(pixels, &key.into()).unwrap().as_f64().unwrap();
    assert!(initial_url.starts_with("data:image/png;base64,"));
    assert!(number(&initial, "red") > 0.0 && number(&initial, "green") > 0.0);
    for (dimension, result, calls, restored) in zero_sizes {
        assert!(
            matches!(result, Err(EchartsError::WasmError(_))),
            "zero {dimension}"
        );
        assert_eq!(calls, Some(0.0), "getDataURL called at zero {dimension}");
        let restored = restored.unwrap();
        assert!(restored.starts_with("data:image/png;base64,"));
        let pixels = png_pixels(&restored).await;
        assert!(number(&pixels, "red") > 0.0 && number(&pixels, "green") > 0.0);
    }
    let updated = png_pixels(&updated.unwrap()).await;
    assert!(number(&updated, "green") > number(&initial, "green"));
    assert!(matches!(one_pixel, Err(EchartsError::WasmError(_))));
    let scaled = two_pixels.unwrap();
    assert!(scaled.starts_with("data:image/png;base64,"));
    let pixels = png_pixels(&scaled).await;
    assert_eq!(number(&pixels, "width"), 1.0);
    assert_eq!(number(&pixels, "height"), 150.0);
}
