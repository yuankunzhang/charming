use super::JsFunction;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(untagged)]
pub enum SymbolRotate {
    Number(f64),
    Function(JsFunction),
}

impl From<i64> for SymbolRotate {
    fn from(value: i64) -> Self {
        Self::Number(value as f64)
    }
}

impl From<f64> for SymbolRotate {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<JsFunction> for SymbolRotate {
    fn from(value: JsFunction) -> Self {
        Self::Function(value)
    }
}
