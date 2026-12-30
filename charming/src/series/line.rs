use crate::{
    datatype::{DataFrame, DataPoint},
    element::{
        AnimationTime, AreaStyle, CoordinateSystem, DimensionEncode, Easing, Emphasis, ItemStyle,
        Label, LineStyle, MarkArea, MarkLine, MarkPoint, Sampling, Select, SelectedMode, Step,
        Symbol, SymbolSize, Tooltip, UniversalTransition, smoothness::Smoothness,
    },
};
use charming_macros::CharmingSetters;
use serde::{Deserialize, Serialize};

#[serde_with::apply(
  Option => #[serde(skip_serializing_if = "Option::is_none")],
  Vec => #[serde(default, skip_serializing_if = "Vec::is_empty")]
)]
#[derive(Serialize, Deserialize, CharmingSetters, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    trigger_event: Option<LineTriggerEvent>,
    stack_order: Option<crate::element::StackOrder>,
    polar_index: Option<f64>,
    polar_id: Option<String>,
    x_axis_id: Option<String>,
    y_axis_id: Option<String>,
    #[serde(rename = "type")]
    #[charming_type = "line"]
    type_: String,
    id: Option<String>,
    name: Option<String>,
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
    symbol: Option<Symbol>,
    symbol_size: Option<SymbolSize>,
    show_symbol: Option<bool>,
    stack: Option<String>,
    sampling: Option<Sampling>,
    label: Option<Label>,
    line_style: Option<LineStyle>,
    area_style: Option<AreaStyle>,
    item_style: Option<ItemStyle>,
    emphasis: Option<Emphasis>,
    smooth: Option<Smoothness>,
    step: Option<Step>,
    connect_nulls: Option<bool>,
    mark_point: Option<MarkPoint>,
    mark_line: Option<MarkLine>,
    mark_area: Option<MarkArea>,
    dataset_id: Option<String>,
    encode: Option<DimensionEncode>,
    x_axis_index: Option<f64>,
    y_axis_index: Option<f64>,
    tooltip: Option<Tooltip>,
    silent: Option<bool>,
    z: Option<i32>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    data: DataFrame,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum LineEventTarget {
    Line,
    Area,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Copy)]
#[serde(untagged)]
pub enum LineTriggerEvent {
    Bool(bool),
    Target(LineEventTarget),
}

impl From<bool> for LineTriggerEvent {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}
impl From<LineEventTarget> for LineTriggerEvent {
    fn from(value: LineEventTarget) -> Self {
        Self::Target(value)
    }
}
