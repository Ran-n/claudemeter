/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.471370
+ Revised: 	2026/12/10 10:04:37.388076
*/

//! Every word on screen, in every supported language.
//!
//! The table in [`texts`] gives each text all its translations on one line, so a
//! language can't be missing a text: the build fails instead.

use settings::Language;

macro_rules! texts {
    ($($key:ident => $english:literal, $spanish:literal;)*) => {
        /// A text shown on screen; [`tr`] gives it in a language.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Text { $($key,)* }

        impl Text {
            pub const ALL: &'static [Text] = &[$(Text::$key,)*];

            pub(crate) fn in_language(self, language: settings::Language) -> &'static str {
                match (self, language) {
                    $(
                        (Text::$key, settings::Language::English) => $english,
                        (Text::$key, settings::Language::Spanish) => $spanish,
                    )*
                }
            }
        }
    };
}

mod texts;

mod reasons;

pub use reasons::http_reason;
pub use texts::Text;

/// The text in the given language.
pub fn tr(language: Language, text: Text) -> &'static str {
    text.in_language(language)
}

/// The text with each `{}` replaced by the next argument, in order.
pub fn tr_with(language: Language, text: Text, arguments: &[&str]) -> String {
    let mut parts = tr(language, text).split("{}");
    let mut result = parts.next().unwrap_or_default().to_owned();
    for (part, argument) in parts.zip(arguments.iter().chain(std::iter::repeat(&""))) {
        result.push_str(argument);
        result.push_str(part);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_placeholders_in_order() {
        assert_eq!(tr_with(Language::English, Text::CreditsUsed, &["1", "2"]), "1 of 2 this month");
        assert_eq!(tr_with(Language::Spanish, Text::CreditsUsed, &["1", "2"]), "1 de 2 este mes");
    }

    #[test]
    fn a_single_reset_left_reads_in_the_singular() {
        assert_eq!(tr_with(Language::Spanish, Text::ResetsLeftOne, &["1"]), "Queda 1 de 1");
        assert_eq!(tr_with(Language::Spanish, Text::ResetsLeft, &["2", "2"]), "Quedan 2 de 2");
    }

    #[test]
    fn stopping_a_skip_names_the_version_in_full_in_spanish() {
        assert_eq!(
            tr_with(Language::Spanish, Text::UpdateStopSkipping, &["1.2.0"]),
            "Dejar de saltar la versión 1.2.0"
        );
    }

    #[test]
    fn every_text_has_every_language_and_the_same_placeholders() {
        for &text in Text::ALL {
            let english = tr(Language::English, text);
            for language in Language::ALL {
                let translated = tr(language, text);
                assert!(!translated.trim().is_empty(), "{text:?} is empty in {language:?}");
                assert_eq!(translated.matches("{}").count(), english.matches("{}").count(), "{text:?} in {language:?}");
            }
        }
    }
}
