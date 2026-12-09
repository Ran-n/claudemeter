/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.110940
+ Revised: 	2026/12/09 17:10:24.110940
*/

//! Nothing personal may reach a captured screen: every state the driver returns is searched,
//! keys and values at any depth, for the account name and the profile folder's name.

use serde_json::Value;

/// The words that would identify the person running the tests.
pub fn personal_words() -> Vec<String> {
    let profile = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_default();
    let folder = profile.rsplit(['\\', '/']).next().unwrap_or_default().to_owned();
    let account = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default();
    let mut words: Vec<String> =
        [account, folder].into_iter().filter(|word| word.len() >= 2).map(|word| word.to_lowercase()).collect();
    words.dedup();
    words
}

/// The first personal word found, as a whole token (a name inside a longer word doesn't count).
pub fn find_personal(value: &Value, words: &[String]) -> Option<String> {
    match value {
        Value::String(text) => in_text(text, words),
        Value::Array(items) => items.iter().find_map(|item| find_personal(item, words)),
        Value::Object(map) => {
            map.iter().find_map(|(key, value)| in_text(key, words).or_else(|| find_personal(value, words)))
        }
        _ => None,
    }
}

fn in_text(text: &str, words: &[String]) -> Option<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '.' || c == '_' || c == '-'))
        .map(str::to_lowercase)
        .find(|token| words.contains(token))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn finds_a_name_as_a_path_component_at_any_depth() {
        let words = vec!["alex".to_owned()];
        assert_eq!(find_personal(&json!({"a":[{"b":"C:\\Users\\Alex\\AppData"}]}), &words), Some("alex".to_owned()));
        assert_eq!(find_personal(&json!({"/home/alex": 1}), &words), Some("alex".to_owned()));
        assert_eq!(find_personal(&json!({"a":"Alexander's cards"}), &words), None);
        assert_eq!(find_personal(&json!({"a":"C:\\Users\\Public\\x"}), &words), None);
    }
}
