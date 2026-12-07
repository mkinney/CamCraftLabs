//! Rate limits per user and per server: a sliding window kept in memory (nothing stored).
//! Original design; the clock is passed in so that tests control time.

use std::collections::HashMap;
use std::sync::Mutex;

/// Allows `max` calls per key in any `window` seconds.
pub struct Limiter {
    max: usize,
    window: u64,
    seen: Mutex<HashMap<String, Vec<u64>>>,
}

impl Limiter {
    pub fn new(max: usize, window: u64) -> Self {
        Self {
            max,
            window,
            seen: Mutex::new(HashMap::new()),
        }
    }

    /// Says whether a call at `now` would be allowed, without recording it.
    pub fn would_allow(&self, key: &str, now: u64) -> bool {
        let Ok(map) = self.seen.lock() else {
            return false;
        };
        map.get(key)
            .is_none_or(|v| v.iter().filter(|t| now < **t + self.window).count() < self.max)
    }

    /// Records a call at `now` (seconds) and says whether it is allowed. A refused call
    /// is not recorded, so waiting always frees a slot.
    pub fn allow(&self, key: &str, now: u64) -> bool {
        let Ok(mut map) = self.seen.lock() else {
            return false;
        };
        map.retain(|_, v| v.last().is_some_and(|t| now < t + self.window));
        let v = map.entry(key.to_string()).or_default();
        v.retain(|t| now < t + self.window);
        if v.len() >= self.max {
            return false;
        }
        v.push(now);
        true
    }
}
