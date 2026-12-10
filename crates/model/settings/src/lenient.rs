/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:49:28.386205
+ Revised: 	2026/12/10 08:01:58.533590
*/

//! Lenient settings fields: a value this version doesn't understand costs only its own field.

use serde::{Deserialize, Deserializer};

/// Deserializes one settings field. A value this version doesn't know (an enum name a newer
/// version wrote, say) becomes the field's default with a warning, instead of failing the whole
/// file and resetting every setting. Used with `#[serde(deserialize_with = ...)]`.
pub fn or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(T::deserialize(value).unwrap_or_else(|error| {
        tracing::warn!(target: "claudemeter::settings", %error, "an unknown setting value was replaced by its default");
        T::default()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Default, PartialEq, Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum Colour {
        #[default]
        Red,
        Blue,
    }

    #[derive(Debug, PartialEq, Deserialize)]
    struct Holder {
        #[serde(deserialize_with = "or_default")]
        colour: Colour,
    }

    #[test]
    fn a_known_value_is_read() {
        let holder: Holder = serde_json::from_str(r#"{"colour":"blue"}"#).unwrap();
        assert_eq!(holder.colour, Colour::Blue);
    }

    #[test]
    fn an_unknown_value_becomes_the_default() {
        let holder: Holder = serde_json::from_str(r#"{"colour":"green"}"#).unwrap();
        assert_eq!(holder.colour, Colour::Red);
    }

    #[test]
    fn a_value_of_the_wrong_shape_becomes_the_default() {
        let holder: Holder = serde_json::from_str(r#"{"colour":42}"#).unwrap();
        assert_eq!(holder.colour, Colour::Red);
    }
}
