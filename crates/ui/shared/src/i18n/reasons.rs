/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:55:47.627087
+ Revised: 	2026/12/10 10:04:41.159507
*/

//! Translated reasons for a failed network request, shared by the usage tabs and the updater, so a
//! Spanish sentence never carries the network layer's English text.

use network::HttpError;
use settings::Language;

use super::{Text, tr, tr_with};

/// The reason in `language`, short enough to sit inside a sentence: "the request timed out".
pub fn http_reason(language: Language, error: &HttpError) -> String {
    match error {
        HttpError::Timeout => tr(language, Text::ReasonTimeout).to_owned(),
        HttpError::HostNotFound => tr(language, Text::ReasonHostNotFound).to_owned(),
        HttpError::ConnectionFailed => tr(language, Text::ReasonConnectionFailed).to_owned(),
        HttpError::TooLarge => tr(language, Text::ReasonTooLarge).to_owned(),
        HttpError::NotHttps => tr(language, Text::ReasonNotHttps).to_owned(),
        HttpError::Tls => tr(language, Text::ReasonTls).to_owned(),
        HttpError::Status(code) => tr_with(language, Text::ReasonStatus, &[&code.to_string()]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reason_is_translated() {
        assert_eq!(http_reason(Language::English, &HttpError::Timeout), "the request timed out");
        assert_ne!(http_reason(Language::Spanish, &HttpError::Timeout), "the request timed out");
        assert!(http_reason(Language::Spanish, &HttpError::Status(503)).contains("503"));
    }
}
