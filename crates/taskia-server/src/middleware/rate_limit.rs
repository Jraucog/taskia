use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{Request, State};
use axum::http::header;
use axum::middleware::Next;
use axum::response::Response;
use sha2::{Digest, Sha256};

use crate::auth::jwt::verify_token;
use crate::error::AppError;

const MAX_TRACKED_BUCKETS: usize = 10_000;

#[derive(Debug, Clone)]
pub struct RateLimiter {
    buckets: Arc<Mutex<HashMap<String, Vec<Instant>>>>,
    anon_limit: u32,
    auth_limit: u32,
    jwt_secret: String,
    window: Duration,
}

impl RateLimiter {
    #[must_use]
    pub fn new(anon_limit: u32, auth_limit: u32, jwt_secret: String) -> Self {
        Self {
            buckets: Arc::new(Mutex::new(HashMap::new())),
            anon_limit,
            auth_limit,
            jwt_secret,
            window: Duration::from_secs(60),
        }
    }

    /// Checks whether a request key is within the sliding-window rate limit, pruning stale entries.
    #[must_use]
    pub fn allow(&self, key: &str, is_authenticated: bool) -> bool {
        let limit = if is_authenticated {
            self.auth_limit
        } else {
            self.anon_limit
        } as usize;

        let now = Instant::now();
        let Ok(mut guard) = self.buckets.lock() else {
            return true;
        };

        if guard.len() >= MAX_TRACKED_BUCKETS {
            guard.retain(|_, timestamps| {
                timestamps.retain(|ts| now.duration_since(*ts) < self.window);
                !timestamps.is_empty()
            });
            if guard.len() >= MAX_TRACKED_BUCKETS {
                return false;
            }
        }

        let entries = guard.entry(key.to_owned()).or_default();
        entries.retain(|ts| now.duration_since(*ts) < self.window);
        if entries.len() >= limit {
            return false;
        }
        entries.push(now);
        true
    }
}

fn sha256_hex(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

/// Axum middleware enforcing per-key sliding-window rate limits using cryptographically verified JWT user IDs.
pub async fn rate_limit_middleware(
    State(limiter): State<RateLimiter>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let verified_user_id = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|raw| {
            raw.strip_prefix("Bearer ")
                .or_else(|| raw.strip_prefix("bearer "))
        })
        .map(str::trim)
        .and_then(|tok| verify_token(tok, "access", &limiter.jwt_secret).ok())
        .map(|claims| claims.user_id);

    let (key, is_auth) = if let Some(uid) = verified_user_id {
        (format!("auth:{uid}"), true)
    } else {
        let ip = request
            .headers()
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|raw| raw.split(',').next())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("local");
        (format!("anon:{}", sha256_hex(ip)), false)
    };

    if !limiter.allow(&key, is_auth) {
        return Err(AppError::TooManyRequests);
    }

    Ok(next.run(request).await)
}
