use charming_macros::CharmingSetters;
use serde::{Deserialize, Serialize};

use crate::{
    datatype::{CompositeValue, DataFrame, DataPoint},
    element::{
        AnimationTime, BackgroundStyle, ColorBy, CoordinateSystem, Easing, Emphasis, ItemStyle,
        Label, MarkLine, Sampling, Select, SelectedMode, Tooltip, UniversalTransition,
    },
};

/// A bar series.
///
/// `silent(true)` disables pointer interaction for this series. Use
/// `RenderOpts::silent` to control update-related event notifications.
///
/// Within the same `zlevel`, use `z` to control drawing order. Higher `z`
/// values are drawn on top. With Canvas rendering, distinct `zlevel` values
/// can allocate additional canvases.
#[serde_with::apply(
  Option => #[serde(skip_serializing_if = "Option::is_none")],
  Vec => #[serde(default, skip_serializing_if = "Vec::is_empty")]
)]
#[derive(Serialize, Deserialize, CharmingSetters, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Bar {
    stack_order: Option<crate::element::StackOrder>,
    polar_id: Option<String>,
    x_axis_id: Option<String>,
    y_axis_id: Option<String>,
    #[serde(rename = "type")]
    #[charming_type = "bar"]
    type_: String,
    id: Option<String>,
    color_by: Option<ColorBy>,
    name: Option<String>,
    legend_hover_link: Option<bool>,
    selected_mode: Option<SelectedMode>,
    select: Option<Select>,
    universal_transition: Option<UniversalTransition>,
    animation: Option<bool>,
    animation_threshold: Option<f64>,
    animation_duration: Option<AnimationTime>,
    animation_easing: Option<Easing>,
    animation_delay: Option<AnimationTime>,
    animation_duration_update: Option<AnimationTime>,
    animation_easing_update: Option<Easing>,
    animation_delay_update: Option<AnimationTime>,
    coordinate_system: Option<CoordinateSystem>,
    x_axis_index: Option<f64>,
    y_axis_index: Option<f64>,
    polar_index: Option<f64>,
    round_cap: Option<bool>,
    realtime_sort: Option<bool>,
    show_background: Option<bool>,
    background_style: Option<BackgroundStyle>,
    label: Option<Label>,
    item_style: Option<ItemStyle>,
    emphasis: Option<Emphasis>,
    mark_line: Option<MarkLine>,
    stack: Option<String>,
    sampling: Option<Sampling>,
    bar_width: Option<CompositeValue>,
    bar_gap: Option<CompositeValue>,
    tooltip: Option<Tooltip>,
    silent: Option<bool>,
    z: Option<f64>,
    zlevel: Option<f64>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    data: DataFrame,
}
