use sentry::protocol::{Context, Event};
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

const EVENT_BURST: u64 = 5;
const EVENT_REFILL_INTERVAL: Duration = Duration::from_secs(300);
const MAX_TRACKED_KEYS: usize = 1024;

struct Bucket {
    tokens: u64,
    refilled: Instant,
    dropped: u64,
}

#[derive(Default)]
pub struct EventLimiter {
    buckets: Mutex<HashMap<String, Bucket>>,
}

impl EventLimiter {
    pub fn filter(&self, mut event: Event<'static>) -> Option<Event<'static>> {
        let key = event_key(&event);
        let now = Instant::now();

        let mut buckets = self.buckets.lock().unwrap();
        if buckets.len() >= MAX_TRACKED_KEYS && !buckets.contains_key(&key) {
            buckets.clear();
        }

        let bucket = buckets.entry(key).or_insert(Bucket {
            tokens: EVENT_BURST,
            refilled: now,
            dropped: 0,
        });

        let refills =
            now.duration_since(bucket.refilled).as_secs() / EVENT_REFILL_INTERVAL.as_secs();
        if refills > 0 {
            bucket.tokens = bucket.tokens.saturating_add(refills).min(EVENT_BURST);
            bucket.refilled = now;
        }

        if bucket.tokens == 0 {
            bucket.dropped += 1;

            return None;
        }

        bucket.tokens -= 1;
        if bucket.dropped > 0 {
            event
                .extra
                .insert("rate_limited_events".to_string(), bucket.dropped.into());
            bucket.dropped = 0;
        }

        Some(event)
    }
}

fn event_key(event: &Event<'_>) -> String {
    if let Some(Context::Other(location)) = event.contexts.get("Rust Tracing Location")
        && let (Some(file), Some(line)) = (location.get("file"), location.get("line"))
    {
        return format!("{file}:{line}");
    }

    if let (Some(root), Some(top)) = (
        event.exception.values.first(),
        event.exception.values.last(),
    ) {
        let value = top.value.as_deref().unwrap_or_default();
        let value = value.split(':').next().unwrap_or_default();

        return format!(
            "{}|{}|{}",
            root.ty,
            top.ty,
            crate::utils::slice_up_to(value, 100)
        );
    }

    let message = event.message.as_deref().unwrap_or_default();

    format!(
        "{}|{}",
        event.logger.as_deref().unwrap_or_default(),
        crate::utils::slice_up_to(message, 100)
    )
}
