use super::ProgressiveChunkMode;
use crate::{
    datatype::{CompositeValue, DataFrame, DataPoint, Dimension, StringOrNumber},
    element::{
        AnimationTime, Blur, ColorBy, CoordinateSystem, CoordinateSystemUsage, DimensionEncode,
        Emphasis, ItemStyle, MarkArea, MarkLine, MarkPoint, Select, SelectedMode, Tooltip,
        UniversalTransition,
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
pub struct Candlestick {
    cursor: Option<crate::element::Cursor>,
    x_axis_index: Option<f64>,
    x_axis_id: Option<String>,
    y_axis_index: Option<f64>,
    y_axis_id: Option<String>,
    #[serde(rename = "type")]
    #[charming_type = "candlestick"]
    type_: String,
    id: Option<String>,
    name: Option<String>,
    item_style: Option<ItemStyle>,
    coordinate_system: Option<CoordinateSystem>,
    coordinate_system_usage: Option<CoordinateSystemUsage>,
    coord: Option<CompositeValue>,
    color_by: Option<ColorBy>,
    legend_hover_link: Option<bool>,
    tooltip: Option<Tooltip>,
    bar_width: Option<StringOrNumber>,
    bar_min_width: Option<StringOrNumber>,
    bar_max_width: Option<StringOrNumber>,
    emphasis: Option<Emphasis>,
    blur: Option<Blur>,
    select: Option<Select>,
    selected_mode: Option<SelectedMode>,
    large: Option<bool>,
    large_threshold: Option<f64>,
    progressive: Option<f64>,
    progressive_threshold: Option<f64>,
    progressive_chunk_mode: Option<ProgressiveChunkMode>,
    dimensions: Option<Vec<Dimension>>,
    encode: Option<DimensionEncode>,
    data_group_id: Option<String>,
    mark_point: Option<MarkPoint>,
    mark_line: Option<MarkLine>,
    mark_area: Option<MarkArea>,
    clip: Option<bool>,
    zlevel: Option<f64>,
    z: Option<f64>,
    silent: Option<bool>,
    animation_duration: Option<AnimationTime>,
    animation_easing: Option<String>,
    animation_delay: Option<AnimationTime>,
    universal_transition: Option<UniversalTransition>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    data: DataFrame,
}
