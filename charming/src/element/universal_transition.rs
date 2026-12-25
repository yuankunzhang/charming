use super::JsFunction;
use serde::{Deserialize, Serialize};
use serde_with::DeserializeFromStr;
use std::str::FromStr;

#[serde_with::skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(untagged, rename_all_fields = "camelCase")]
pub enum UniversalTransition {
    Bool(bool),
    Options {
        enabled: Option<bool>,
        series_key: Option<SeriesKey>,
        divide_shape: Option<DivideShape>,
        delay: Option<JsFunction>,
    },
}

impl From<bool> for UniversalTransition {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(untagged)]
pub enum SeriesKey {
    String(String),
    Array(Vec<String>),
}

#[derive(Serialize, DeserializeFromStr, Debug, PartialEq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum DivideShape {
    Clone,
    Split,
}

impl FromStr for DivideShape {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "clone" => Ok(Self::Clone),
            "split" => Ok(Self::Split),
            _ => Err("expected clone or split"),
        }
    }
}
