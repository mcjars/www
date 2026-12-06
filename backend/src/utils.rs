use axum::http::HeaderMap;
use compact_str::ToCompactString;
use garde::Validate;
use serde::Serialize;
use sha2::Digest;
use std::net::IpAddr;

#[inline]
pub fn cache_key_hash(data: &str) -> String {
    hex::encode(sha2::Sha256::digest(data.as_bytes()))
}

#[inline]
pub fn is_hex(data: &str, length: usize) -> bool {
    data.len() == length && data.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[inline]
pub fn extract_ip(headers: &HeaderMap) -> Option<IpAddr> {
    let ip = headers
        .get("x-real-ip")
        .or_else(|| headers.get("x-forwarded-for"))
        .map(|ip| ip.to_str().unwrap_or_default())
        .unwrap_or_default();

    if ip.is_empty() {
        return None;
    }

    let ip = if ip.contains(',') {
        ip.split(',').next().unwrap_or_default().trim().to_string()
    } else {
        ip.to_string()
    };

    ip.parse().ok()
}

#[inline]
pub fn slice_up_to(s: &str, max_len: usize) -> &str {
    if max_len >= s.len() {
        return s;
    }

    let mut idx = max_len;
    while !s.is_char_boundary(idx) {
        idx -= 1;
    }

    &s[..idx]
}

#[inline]
pub fn utc_now() -> jiff::civil::DateTime {
    jiff::tz::TimeZone::UTC.to_datetime(jiff::Timestamp::now())
}

#[inline]
pub fn utc_timestamp(datetime: jiff::civil::DateTime) -> jiff::Timestamp {
    jiff::tz::TimeZone::UTC
        .to_timestamp(datetime)
        .unwrap_or(if datetime.year() < 0 {
            jiff::Timestamp::MIN
        } else {
            jiff::Timestamp::MAX
        })
}

#[inline]
pub fn escape_html(data: &str) -> String {
    let mut escaped = String::with_capacity(data.len());

    for char in data.chars() {
        match char {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(char),
        }
    }

    escaped
}

#[inline]
pub fn extract_fields<T: Serialize>(data: T, fields: &[impl AsRef<str>]) -> serde_json::Value {
    let data = serde_json::to_value(data).unwrap();
    if fields.is_empty() {
        return data;
    }

    let mut result = serde_json::Map::new();

    if let serde_json::Value::Object(map) = data {
        for (key, value) in map {
            if fields.iter().any(|f| f.as_ref() == key) {
                result.insert(key, value);
            }
        }
    }

    serde_json::Value::Object(result)
}

#[inline]
pub fn validate_data<T: Validate>(data: &T) -> Result<(), Vec<String>>
where
    T::Context: Default,
{
    if let Err(err) = data.validate() {
        let error_messages = flatten_validation_errors(&err);

        return Err(error_messages);
    }

    Ok(())
}

pub fn flatten_validation_errors(errors: &garde::Report) -> Vec<String> {
    let mut messages = Vec::new();

    for (path, error) in errors.iter() {
        let full_name = path.to_compact_string();

        messages.push(format!("{full_name}: {}", error.message()));
    }

    messages
}
