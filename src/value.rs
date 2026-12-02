use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value as Json;

/// A number or text, such as a Live Activity value or a widget metric value.
///
/// Text keeps its formatting, such as `"$1,240"` or `"99.90%"`. Numbers and strings convert into
/// it, so you can pass them directly.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// A whole number.
    Integer(i64),
    /// A decimal number. Infinity and NaN are refused when the request is sent.
    Float(f64),
    /// Text, shown as it is.
    Text(String),
}

/// A value in [Metadata](https://activitysmith.com/docs/metadata): text, a number, or a boolean.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum MetadataValue {
    /// A whole number.
    Integer(i64),
    /// A decimal number. Infinity and NaN are refused when the request is sent.
    Float(f64),
    /// Text.
    Text(String),
    /// `true` or `false`.
    Bool(bool),
}

fn float<S: Serializer>(value: f64, serializer: S) -> Result<S::Ok, S::Error> {
    if value.is_finite() {
        serializer.serialize_f64(value)
    } else {
        Err(S::Error::custom("numbers must be finite"))
    }
}

/// Refuses infinity and NaN, which JSON would otherwise turn into `null`.
pub(crate) fn optional_float<S: Serializer>(
    value: &Option<f64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(value) => float(*value, serializer),
        None => serializer.serialize_none(),
    }
}

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Integer(value) => serializer.serialize_i64(*value),
            Self::Float(value) => float(*value, serializer),
            Self::Text(value) => serializer.serialize_str(value),
        }
    }
}

impl Serialize for MetadataValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Integer(value) => serializer.serialize_i64(*value),
            Self::Float(value) => float(*value, serializer),
            Self::Text(value) => serializer.serialize_str(value),
            Self::Bool(value) => serializer.serialize_bool(*value),
        }
    }
}

// Not `#[serde(untagged)]`: it fails on numbers when another crate turns on `serde_json`'s
// `arbitrary_precision` feature, which `laravel-rust` does.
impl<'de> Deserialize<'de> for MetadataValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Json::deserialize(deserializer)? {
            Json::String(value) => Ok(Self::Text(value)),
            Json::Bool(value) => Ok(Self::Bool(value)),
            Json::Number(value) => match (value.as_i64(), value.as_f64()) {
                (Some(value), _) => Ok(Self::Integer(value)),
                (None, Some(value)) => Ok(Self::Float(value)),
                (None, None) => Err(D::Error::custom("the number is out of range")),
            },
            _ => Err(D::Error::custom("expected text, a number, or a boolean")),
        }
    }
}

impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match MetadataValue::deserialize(deserializer)? {
            MetadataValue::Integer(value) => Ok(Self::Integer(value)),
            MetadataValue::Float(value) => Ok(Self::Float(value)),
            MetadataValue::Text(value) => Ok(Self::Text(value)),
            MetadataValue::Bool(_) => Err(D::Error::custom("expected text or a number")),
        }
    }
}

/// Implements `From` for every type that converts into a number or text.
macro_rules! from_scalars {
    ($target:ty, $wrap:expr) => {
        $crate::value::from_scalars!(@each $target, $wrap,
            i8 => |v| Integer(v.into()), i16 => |v| Integer(v.into()),
            i32 => |v| Integer(v.into()), i64 => |v| Integer(v),
            u8 => |v| Integer(v.into()), u16 => |v| Integer(v.into()),
            u32 => |v| Integer(v.into()),
            u64 => |v| i64::try_from(v).map_or(Float(v as f64), Integer),
            usize => |v| i64::try_from(v).map_or(Float(v as f64), Integer),
            // Through text, so that `62.1_f32` stays `62.1` instead of `62.099998474121094`.
            f32 => |v| Float(v.to_string().parse().unwrap_or(f64::from(v))),
            f64 => |v| Float(v),
            &str => |v| Text(v.to_owned()), String => |v| Text(v),
            &String => |v| Text(v.clone()),
        );
    };
    (@each $target:ty, $wrap:expr, $($from:ty => |$v:ident| $value:expr,)*) => {
        $(impl From<$from> for $target {
            #[allow(clippy::cast_precision_loss)]
            fn from($v: $from) -> Self {
                #[allow(unused_imports)]
                use $crate::Value::{Float, Integer, Text};
                let wrap: fn($crate::Value) -> Self = $wrap;
                wrap($value)
            }
        })*
    };
}
pub(crate) use from_scalars;

from_scalars!(Value, |value| value);
from_scalars!(MetadataValue, MetadataValue::from);

impl From<Value> for MetadataValue {
    fn from(value: Value) -> Self {
        match value {
            Value::Integer(value) => Self::Integer(value),
            Value::Float(value) => Self::Float(value),
            Value::Text(value) => Self::Text(value),
        }
    }
}

impl From<bool> for MetadataValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_text_keep_their_form() {
        let json = |value: Value| serde_json::to_string(&value).unwrap();

        assert_eq!(json(42.into()), "42");
        assert_eq!(json(99.9.into()), "99.9");
        assert_eq!(json(62.1_f32.into()), "62.1");
        assert_eq!(json("$1,240.00".into()), r#""$1,240.00""#);
        assert_eq!(json(7_usize.into()), "7");
    }

    #[test]
    fn values_survive_a_round_trip() {
        for value in [
            MetadataValue::Integer(-3),
            MetadataValue::Float(0.5),
            MetadataValue::Text("3".into()),
            MetadataValue::Bool(true),
        ] {
            let json = serde_json::to_string(&value).unwrap();
            assert_eq!(serde_json::from_str::<MetadataValue>(&json).unwrap(), value);
        }
        assert!(serde_json::from_str::<MetadataValue>("null").is_err());
        assert!(serde_json::from_str::<Value>("true").is_err());
    }

    #[test]
    fn infinity_and_nan_are_refused() {
        assert!(serde_json::to_string(&Value::from(f64::NAN)).is_err());
        assert!(serde_json::to_string(&MetadataValue::from(f64::INFINITY)).is_err());
    }
}
