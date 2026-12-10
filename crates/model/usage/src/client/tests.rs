/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.315492
+ Revised: 	2026/12/10 12:43:17.770516
*/

use std::sync::Mutex;

use network::HttpBody;
use sign_in::AccessToken;

use super::*;

/// Answers each request with the next canned result and records what was asked.
struct FakeHttp {
    answers: Mutex<Vec<Result<Vec<u8>, HttpError>>>,
    asked: Mutex<Vec<(String, String)>>,
}

impl FakeHttp {
    fn new(answers: Vec<Result<Vec<u8>, HttpError>>) -> Arc<Self> {
        Arc::new(Self { answers: Mutex::new(answers), asked: Mutex::new(Vec::new()) })
    }

    fn asked(&self) -> Vec<(String, String)> {
        self.asked.lock().unwrap().clone()
    }
}

impl HttpClient for FakeHttp {
    fn get(&self, url: &str, headers: &[(&str, &str)], _: u64) -> Result<Vec<u8>, HttpError> {
        let header = |wanted: &str| headers.iter().find(|(name, _)| *name == wanted).map(|(_, value)| *value);
        assert_eq!(header("x-app"), Some("cli"), "every request names Claude Code's command line");
        let authorization = header("Authorization");
        self.asked.lock().unwrap().push((url.to_owned(), authorization.unwrap_or_default().to_owned()));
        self.answers.lock().unwrap().remove(0)
    }

    fn open(&self, _: &str, _: &str) -> Result<HttpBody, HttpError> {
        unreachable!("the usage client never streams")
    }
}

/// Hands out the given sign-ins in turn, the last one again once the list runs out.
struct FakeSignIn(Mutex<Vec<Result<SignIn, SignInError>>>);

impl ReadSignIn for FakeSignIn {
    fn read(&self) -> Result<SignIn, SignInError> {
        let mut answers = self.0.lock().unwrap();
        if answers.len() > 1 { answers.remove(0) } else { answers[0].clone() }
    }
}

fn token(text: &str) -> Result<SignIn, SignInError> {
    Ok(SignIn { token: AccessToken::new(text), expires_at: None })
}

fn client(sign_ins: Vec<Result<SignIn, SignInError>>, http: Arc<FakeHttp>) -> AnthropicUsage {
    AnthropicUsage::new("https://api.test", Arc::new(FakeSignIn(Mutex::new(sign_ins))), http)
}

#[test]
fn usage_is_asked_with_the_sign_in() {
    let http = FakeHttp::new(vec![Ok(br#"{"limits":[{"kind":"session","percent":3}]}"#.to_vec())]);
    let report = client(vec![token("one")], http.clone()).usage().unwrap();
    assert_eq!(report.limits.len(), 1);
    assert_eq!(http.asked(), [("https://api.test/api/oauth/usage?cedar_ember=1".to_owned(), "Bearer one".to_owned())]);
}

#[test]
fn a_refused_sign_in_is_read_again_once() {
    let http = FakeHttp::new(vec![
        Err(HttpError::Status(401)),
        Ok(br#"{"account":{}}"#.to_vec()),
        Ok(br#"{"memberships":[]}"#.to_vec()),
    ]);
    client(vec![token("old"), token("renewed")], http.clone()).account().unwrap();
    let used: Vec<String> = http.asked().into_iter().map(|(_, authorization)| authorization).collect();
    assert_eq!(used, ["Bearer old", "Bearer renewed", "Bearer renewed"]);
}

#[test]
fn a_second_refusal_means_the_sign_in_expired() {
    let http = FakeHttp::new(vec![Err(HttpError::Status(403)), Err(HttpError::Status(401))]);
    assert_eq!(client(vec![token("old")], http.clone()).usage(), Err(UsageError::SignInExpired));
    assert_eq!(http.asked().len(), 2);
}

#[test]
fn a_forbidden_sign_in_is_refused_not_expired() {
    let http = FakeHttp::new(vec![Err(HttpError::Status(401)), Err(HttpError::Status(403))]);
    assert_eq!(client(vec![token("old")], http.clone()).usage(), Err(UsageError::SignInRefused));
    assert_eq!(http.asked().len(), 2);
}

#[test]
fn an_expired_sign_in_is_never_sent() {
    let expired = Ok(SignIn { token: AccessToken::new("t"), expires_at: chrono::DateTime::from_timestamp(1, 0) });
    let http = FakeHttp::new(Vec::new());
    assert_eq!(client(vec![expired], http.clone()).usage(), Err(UsageError::SignInExpired));
    assert!(http.asked().is_empty());
}

#[test]
fn a_missing_sign_in_means_signed_out() {
    let http = FakeHttp::new(Vec::new());
    let missing = Err(SignInError::Missing("x".into()));
    assert_eq!(client(vec![missing], http).usage(), Err(UsageError::SignedOut));
}

#[test]
fn an_unreadable_sign_in_file_has_its_own_error() {
    let unreadable = Err(SignInError::Unreadable("not JSON (line 1, column 2)".to_owned()));
    let http = FakeHttp::new(Vec::new());
    assert_eq!(
        client(vec![unreadable], http).usage(),
        Err(UsageError::SignInUnreadable("not JSON (line 1, column 2)".to_owned()))
    );
}

#[test]
fn failures_are_named_for_the_user() {
    let limited = FakeHttp::new(vec![Err(HttpError::Status(429))]);
    assert_eq!(client(vec![token("t")], limited).usage(), Err(UsageError::RateLimited));
    let down = FakeHttp::new(vec![Err(HttpError::Timeout)]);
    assert_eq!(client(vec![token("t")], down).usage(), Err(UsageError::Unreachable(HttpError::Timeout)));
    let garbage = FakeHttp::new(vec![Ok(b"<html>".to_vec())]);
    assert!(matches!(client(vec![token("t")], garbage).usage(), Err(UsageError::Unreadable(_))));
}

#[test]
fn a_refused_request_means_an_update_is_needed_and_a_server_error_means_it_is_down() {
    let moved = FakeHttp::new(vec![Err(HttpError::Status(404))]);
    assert!(matches!(client(vec![token("t")], moved).usage(), Err(UsageError::Unreadable(_))));
    let down = FakeHttp::new(vec![Err(HttpError::Status(503))]);
    assert_eq!(client(vec![token("t")], down).usage(), Err(UsageError::Unreachable(HttpError::Status(503))));
}

#[test]
fn the_account_carries_the_linked_api_organisation_and_its_balance() {
    let http = FakeHttp::new(vec![Ok(PROFILE.to_vec()), Ok(ACCOUNT.to_vec()), Ok(PREPAID.to_vec())]);
    let org = client(vec![token("t")], http.clone()).account().unwrap().api_org.unwrap();
    assert_eq!(org.name, "Ada's Individual Org");
    assert_eq!(org.balance, Some(Money { minor: 10000, currency: "USD".to_owned(), exponent: 2 }));
    let urls: Vec<String> = http.asked().into_iter().map(|(url, _)| url).collect();
    assert_eq!(
        urls,
        [
            "https://api.test/api/oauth/profile",
            "https://api.test/api/oauth/account",
            "https://api.test/api/oauth/organizations/00000000-0000-4000-8000-000000000002/prepaid/credits",
        ]
    );
}

#[test]
fn without_the_balance_the_linked_organisation_still_shows() {
    let http = FakeHttp::new(vec![Ok(PROFILE.to_vec()), Ok(ACCOUNT.to_vec()), Err(HttpError::Status(404))]);
    let org = client(vec![token("t")], http).account().unwrap().api_org.unwrap();
    assert_eq!((org.name.as_str(), org.balance), ("Ada's Individual Org", None));
}

#[test]
fn without_the_memberships_the_account_still_shows() {
    let http = FakeHttp::new(vec![Ok(PROFILE.to_vec()), Err(HttpError::Status(500))]);
    let account = client(vec![token("t")], http).account().unwrap();
    assert_eq!((account.name.as_deref(), account.api_org), (Some("Ada"), None));
}

#[test]
fn the_client_name_is_claude_codes() {
    assert_eq!(claude_code_user_agent("2.1.337"), "claude-cli/2.1.337 (external, cli)");
}

const PROFILE: &[u8] = include_bytes!("../../tests/fixtures/profile.json");
const ACCOUNT: &[u8] = include_bytes!("../../tests/fixtures/account.json");
const PREPAID: &[u8] = include_bytes!("../../tests/fixtures/prepaid.json");
