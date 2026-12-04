//! In-process token-bucket rate limiter (no Redis, ADR-0005). Limits are per instance,
//! which is enough to blunt credential stuffing against `/auth/login`.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

pub struct RateLimiter {
    capacity: f64,
    refill_per_sec: f64,
    buckets: Mutex<HashMap<String, (f64, Instant)>>,
}

impl RateLimiter {
    pub fn per_minute(limit: u32) -> Self {
        let capacity = f64::from(limit.max(1));
        Self {
            capacity,
            refill_per_sec: capacity / 60.0,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// Takes one token for `key`; returns false when the bucket is empty.
    pub fn check(&self, key: &str) -> bool {
        self.check_at(key, Instant::now())
    }

    fn check_at(&self, key: &str, now: Instant) -> bool {
        let mut buckets = self.buckets.lock().unwrap_or_else(|p| p.into_inner());
        if buckets.len() > 10_000 {
            // Bound memory: drop buckets that have fully refilled.
            let cap = self.capacity;
            let rate = self.refill_per_sec;
            buckets.retain(|_, (tokens, at)| {
                *tokens + now.duration_since(*at).as_secs_f64() * rate < cap
            });
        }
        let (tokens, at) = buckets
            .entry(key.to_string())
            .or_insert((self.capacity, now));
        let refilled = (*tokens + now.duration_since(*at).as_secs_f64() * self.refill_per_sec)
            .min(self.capacity);
        *at = now;
        if refilled >= 1.0 {
            *tokens = refilled - 1.0;
            true
        } else {
            *tokens = refilled;
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn blocks_after_capacity_and_refills() {
        let rl = RateLimiter::per_minute(3);
        let t0 = Instant::now();
        assert!(rl.check_at("ip", t0));
        assert!(rl.check_at("ip", t0));
        assert!(rl.check_at("ip", t0));
        assert!(!rl.check_at("ip", t0));
        // Other keys are independent.
        assert!(rl.check_at("other", t0));
        // 20 s later one token (3/min) has refilled.
        assert!(rl.check_at("ip", t0 + Duration::from_secs(21)));
        assert!(!rl.check_at("ip", t0 + Duration::from_secs(21)));
    }
}
