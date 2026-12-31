use charming::{
    component::{Axis, Title},
    element::AxisType,
    series::Line,
    Chart, Echarts, Renderer, WasmRenderer,
};
use leptos::prelude::*;
use leptos_use::use_interval_fn;
use leptos_use::utils::Pausable;

#[component]
fn App() -> impl IntoView {
    let mounted = RwSignal::new(true);
    view! {
        <button on:click=move |_| mounted.update(|show| *show = !*show)>
            {move || if mounted.get() { "Unmount chart" } else { "Mount chart" }}
        </button>
        <Show when=move || mounted.get()>
            <LiveChart />
        </Show>
    }
}

#[component]
fn LiveChart() -> impl IntoView {
    let data = RwSignal::new(vec![150, 230, 224, 218, 135, 147, 260]);
    // Keep the JavaScript handle on the thread where the component mounted.
    let instance = StoredValue::new_local(None::<Echarts>);

    on_cleanup(move || {
        if let Some(chart) = instance.write_value().take() {
            if let Err(error) = chart.dispose() {
                leptos::logging::error!("Failed to dispose chart: {error}");
            }
        }
    });

    Effect::new(move |_| {
        let local = data.get();

        let chart = Chart::new()
            .title(Title::new().text("Demo: Leptos + Charming"))
            .x_axis(
                Axis::new()
                    .type_(AxisType::Category)
                    .data(vec!["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]),
            )
            .y_axis(Axis::new().type_(AxisType::Value))
            .series(Line::new().data(local));

        let mut current = instance.write_value();
        if let Some(chart_instance) = current.as_ref() {
            chart_instance.update(&chart).unwrap();
        } else {
            *current = Some(
                WasmRenderer::new(600, 400)
                    .renderer(Renderer::Svg)
                    .render("chart", &chart)
                    .unwrap(),
            );
        }
    });

    let Pausable { pause, resume, .. } = use_interval_fn(
        move || {
            data.update(|d| d.rotate_right(1));
        },
        1000,
    );
    view! {
        <div>
            <div id="chart"></div>
            <button on:click=move |_| pause()>"Pause"</button>
            <button on:click=move |_| resume()>"Resume"</button>
        </div>
    }
}

fn main() {
    mount_to_body(|| view! { <App /> })
}
