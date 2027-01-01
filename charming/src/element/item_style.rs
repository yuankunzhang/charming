use super::{BorderCap, BorderJoin, border_type::BorderType, color::Color};
use crate::component::DecalItem;
use charming_macros::CharmingSetters;
use serde::{Deserialize, Deserializer, Serialize};

// ECharts 6.1 assigns `dirty` to the decal object, which throws on the string
// "none". Continue omitting that value when reading an existing chart.
fn deserialize_decal<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Box<DecalItem>>, D::Error> {
    #[derive(Deserialize)]
    enum Decal {
        #[serde(rename = "none")]
        Disabled,
        #[serde(untagged)]
        Pattern(Box<DecalItem>),
    }

    Ok(match Option::<Decal>::deserialize(deserializer)? {
        Some(Decal::Pattern(pattern)) => Some(pattern),
        Some(Decal::Disabled) | None => None,
    })
}

#[serde_with::apply(
  Option => #[serde(skip_serializing_if = "Option::is_none")],
  Vec => #[serde(default, skip_serializing_if = "Vec::is_empty")]
)]
#[derive(Serialize, Deserialize, CharmingSetters, Debug, PartialEq, PartialOrd, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ItemStyle {
    area_color: Option<Color>,
    color: Option<Color>,
    color0: Option<Color>,
    border_color: Option<Color>,
    border_color0: Option<Color>,
    border_color_doji: Option<Color>,
    border_width: Option<f64>,
    border_radius: Option<crate::datatype::CompositeValue>,
    border_type: Option<BorderType>,
    border_dash_offset: Option<f64>,
    border_cap: Option<BorderCap>,
    border_join: Option<BorderJoin>,
    border_miter_limit: Option<f64>,
    opacity: Option<f64>,
    shadow_color: Option<Color>,
    shadow_blur: Option<f64>,
    shadow_offset_x: Option<f64>,
    shadow_offset_y: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_decal")]
    decal: Option<Box<DecalItem>>,
}

impl From<Color> for ItemStyle {
    fn from(color: Color) -> Self {
        Self::new().color(color)
    }
}
