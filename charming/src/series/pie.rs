use crate::{
    datatype::{CompositeValue, DataFrame, DataPoint},
    element::{
        AnimationTime, ColorBy, CoordinateSystem, Easing, Emphasis, ItemStyle, Label, LabelLine,
        Select, SelectedMode, Tooltip, UniversalTransition,
    },
};
use charming_macros::CharmingSetters;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq, PartialOrd, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum PieRoseType {
    Radius,
    Area,
}

#[serde_with::apply(
  Option => #[serde(skip_serializing_if = "Option::is_none")],
  Vec => #[serde(default, skip_serializing_if = "Vec::is_empty")]
)]
#[derive(Serialize, Deserialize, CharmingSetters, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Pie {
    geo_id: Option<String>,
    x_axis_index: Option<f64>,
    x_axis_id: Option<String>,
    y_axis_index: Option<f64>,
    y_axis_id: Option<String>,
    coordinate_system_usage: Option<crate::element::CoordinateSystemUsage>,
    coord: Option<crate::datatype::CompositeValue>,
    matrix_index: Option<f64>,
    matrix_id: Option<String>,
    calendar_id: Option<String>,
    #[serde(rename = "type")]
    #[charming_type = "pie"]
    type_: String,
    id: Option<String>,
    name: Option<String>,
    color_by: Option<ColorBy>,
    legend_hover_link: Option<bool>,
    #[serde(rename = "coordinateSystem")]
    coordiate_system: Option<CoordinateSystem>,
    geo_index: Option<f64>,
    calendar_index: Option<f64>,
    selected_mode: Option<SelectedMode>,
    select: Option<Select>,
    selected_offset: Option<f64>,
    universal_transition: Option<UniversalTransition>,
    animation: Option<bool>,
    animation_threshold: Option<f64>,
    animation_duration: Option<AnimationTime>,
    animation_easing: Option<Easing>,
    animation_delay: Option<AnimationTime>,
    animation_duration_update: Option<AnimationTime>,
    animation_easing_update: Option<Easing>,
    animation_delay_update: Option<AnimationTime>,
    clockwise: Option<bool>,
    avoid_label_overlap: Option<bool>,
    start_angle: Option<f64>,
    pad_angle: Option<f64>,
    rose_type: Option<PieRoseType>,
    label: Option<Label>,
    label_line: Option<LabelLine>,
    item_style: Option<ItemStyle>,
    emphasis: Option<Emphasis>,
    center: Option<CompositeValue>,
    radius: Option<CompositeValue>,
    tooltip: Option<Tooltip>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    data: DataFrame,
}
