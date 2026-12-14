//! Retry policy: which failures are retried, and how long to wait between attempts.

use reqwest::{header::HeaderMap, Method, StatusCode};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::Duration;

/// Controls retries of failed HTTP requests.
#[derive(Debug, Clone)]
pub struct RetryPolicy {
    /// Retries after the first attempt (0 disables retries).
    pub max_retries: u32,
    /// Delay before the first retry; doubles on each further retry.
    pub base_delay: Duration,
    /// Upper bound for the computed backoff delay.
    pub max_delay: Duration,
    /// A `Retry-After` longer than this is not waited for: the error is
    /// returned instead so the caller can decide.
    pub max_retry_after: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            base_delay: Duration::from_millis(500),
            max_delay: Duration::from_secs(8),
            max_retry_after: Duration::from_secs(60),
        }
    }
}

/// Methods that are safe to repeat when the outcome of a request is unknown.
pub fn is_idempotent(method: &Method) -> bool {
    matches!(
        *method,
        Method::GET | Method::HEAD | Method::OPTIONS | Method::PUT | Method::DELETE
    )
}

/// Whether a response with `status` should be retried for `method`.
///
/// 429 means the request was not processed, so it is retried for every
/// method. 502/503/504 may arrive after the upstream acted on the request, so
/// they are retried only for idempotent methods (never for POST/PATCH).
pub fn should_retry_status(method: &Method, status: StatusCode) -> bool {
    match status.as_u16() {
        429 => true,
        502..=504 => is_idempotent(method),
        _ => false,
    }
}

/// Whether a transport error should be retried for `method`.
///
/// Connection failures (the request never reached the server) are retried
/// for every method; timeouts and other mid-request failures only for
/// idempotent methods.
pub fn should_retry_error(method: &Method, err: &reqwest::Error) -> bool {
    if err.is_connect() {
        return true;
    }
    (err.is_timeout() || err.is_request()) && is_idempotent(method)
}

/// Parse a `Retry-After` header: either delta-seconds or an HTTP date.
pub fn parse_retry_after(headers: &HeaderMap) -> Option<u64> {
    let value = headers
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim();
    if let Ok(secs) = value.parse::<u64>() {
        return Some(secs);
    }
    let when = chrono::DateTime::parse_from_rfc2822(value).ok()?;
    let delta = when.timestamp() - chrono::Utc::now().timestamp();
    Some(delta.max(0) as u64)
}

impl RetryPolicy {
    /// Policy that never retries.
    pub fn none() -> Self {
        Self {
            max_retries: 0,
            ..Self::default()
        }
    }

    /// How long to wait before retry number `attempt` (0-based), or `None` to
    /// give up. `retry_after` (seconds) from the server takes precedence over
    /// the exponential backoff.
    pub fn delay(&self, attempt: u32, retry_after: Option<u64>) -> Option<Duration> {
        if attempt >= self.max_retries {
            return None;
        }
        if let Some(secs) = retry_after {
            let wait = Duration::from_secs(secs);
            return (wait <= self.max_retry_after).then_some(wait);
        }
        let exp = self
            .base_delay
            .saturating_mul(2u32.saturating_pow(attempt))
            .min(self.max_delay);
        // "Equal jitter": half fixed, half random, so concurrent clients spread out.
        let half = exp / 2;
        Some(half + jitter(half))
    }
}

/// A pseudo-random duration in `[0, max]`.
fn jitter(max: Duration) -> Duration {
    let nanos = max.as_nanos() as u64;
    if nanos == 0 {
        return Duration::ZERO;
    }
    let random = RandomState::new().build_hasher().finish();
    Duration::from_nanos(random % (nanos + 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::{HeaderValue, RETRY_AFTER};

    #[test]
    fn retryable_statuses_respect_idempotency() {
        assert!(should_retry_status(
            &Method::GET,
            StatusCode::TOO_MANY_REQUESTS
        ));
        assert!(should_retry_status(
            &Method::POST,
            StatusCode::TOO_MANY_REQUESTS
        ));
        assert!(should_retry_status(&Method::GET, StatusCode::BAD_GATEWAY));
        assert!(should_retry_status(
            &Method::DELETE,
            StatusCode::SERVICE_UNAVAILABLE
        ));
        assert!(!should_retry_status(
            &Method::POST,
            StatusCode::SERVICE_UNAVAILABLE
        ));
        assert!(!should_retry_status(
            &Method::PATCH,
            StatusCode::GATEWAY_TIMEOUT
        ));
        assert!(!should_retry_status(
            &Method::GET,
            StatusCode::INTERNAL_SERVER_ERROR
        ));
        assert!(!should_retry_status(&Method::GET, StatusCode::NOT_FOUND));
    }

    #[test]
    fn backoff_grows_and_is_capped() {
        let policy = RetryPolicy {
            max_retries: 10,
            base_delay: Duration::from_millis(100),
            max_delay: Duration::from_millis(400),
            max_retry_after: Duration::from_secs(5),
        };
        for attempt in 0..10 {
            let d = policy.delay(attempt, None).unwrap();
            let cap =
                Duration::from_millis(100 * 2u64.pow(attempt)).min(Duration::from_millis(400));
            assert!(d >= cap / 2 && d <= cap, "attempt {attempt}: {d:?}");
        }
        assert_eq!(policy.delay(10, None), None);
    }

    #[test]
    fn retry_after_is_honoured_up_to_the_cap() {
        let policy = RetryPolicy {
            max_retry_after: Duration::from_secs(5),
            ..RetryPolicy::default()
        };
        assert_eq!(policy.delay(0, Some(2)), Some(Duration::from_secs(2)));
        assert_eq!(policy.delay(0, Some(30)), None);
        assert_eq!(RetryPolicy::none().delay(0, Some(1)), None);
    }

    #[test]
    fn parses_retry_after_forms() {
        let mut headers = HeaderMap::new();
        assert_eq!(parse_retry_after(&headers), None);
        headers.insert(RETRY_AFTER, HeaderValue::from_static("12"));
        assert_eq!(parse_retry_after(&headers), Some(12));
        headers.insert(
            RETRY_AFTER,
            HeaderValue::from_static("Wed, 21 Oct 2015 07:28:00 GMT"),
        );
        assert_eq!(parse_retry_after(&headers), Some(0));
        headers.insert(RETRY_AFTER, HeaderValue::from_static("soon"));
        assert_eq!(parse_retry_after(&headers), None);
    }
}
