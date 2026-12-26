use serde::{Deserialize, Deserializer, Serialize};
use serde_with::{DeserializeAs, DisplayFromStr, FromInto, PickFirst};
use std::str::FromStr;

#[derive(Serialize, Debug, PartialEq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum SelectedMode {
    Single,
    Multiple,
    Series,
    #[serde(untagged)]
    Bool(bool),
}

impl From<bool> for SelectedMode {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl FromStr for SelectedMode {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "single" => Ok(Self::Single),
            "multiple" => Ok(Self::Multiple),
            "series" => Ok(Self::Series),
            _ => Err("expected single, multiple, or series"),
        }
    }
}

impl<'de> Deserialize<'de> for SelectedMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        PickFirst::<(FromInto<bool>, DisplayFromStr)>::deserialize_as(deserializer)
    }
}
