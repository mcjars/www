use std::collections::HashMap;

fn table_header(line: &str) -> Option<&str> {
    let inner = line.strip_prefix('[')?;
    let end = inner.rfind(']')?;

    Some(inner[..end].trim())
}

fn key_of(line: &str) -> Option<&str> {
    let end = line
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')))
        .unwrap_or(line.len());

    if end == 0 || !line[end..].trim_start().starts_with('=') {
        return None;
    }

    Some(&line[..end])
}

/// Forge-style configs repeat keys, which strict TOML rejects; the last occurrence wins.
pub fn parse_lenient(content: &str) -> Result<serde_json::Value, anyhow::Error> {
    let lines: Vec<&str> = content.lines().collect();
    let mut tables = Vec::with_capacity(lines.len());
    let mut last_seen = HashMap::new();
    let mut table = (0, "");

    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if let Some(header) = table_header(trimmed) {
            // every [[array]] header opens a fresh table, so its keys never shadow earlier entries
            table = (if header.starts_with('[') { index } else { 0 }, header);
        } else if let Some(key) = key_of(trimmed) {
            last_seen.insert((table, key), index);
        }

        tables.push(table);
    }

    let mut cleaned = String::with_capacity(content.len());

    for (index, line) in lines.iter().enumerate() {
        let shadowed = key_of(line.trim())
            .is_some_and(|key| last_seen.get(&(tables[index], key)) != Some(&index));

        if !shadowed {
            cleaned.push_str(line);
        }
        cleaned.push('\n');
    }

    Ok(to_json(::toml::Value::Table(::toml::from_str(&cleaned)?)))
}

fn to_json(value: ::toml::Value) -> serde_json::Value {
    match value {
        ::toml::Value::String(s) => serde_json::Value::String(s),
        ::toml::Value::Integer(i) => serde_json::Value::Number(i.into()),
        ::toml::Value::Float(f) => serde_json::Number::from_f64(f)
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null),
        ::toml::Value::Boolean(b) => serde_json::Value::Bool(b),
        ::toml::Value::Datetime(d) => serde_json::Value::String(d.to_string()),
        ::toml::Value::Array(a) => serde_json::Value::Array(a.into_iter().map(to_json).collect()),
        ::toml::Value::Table(t) => {
            serde_json::Value::Object(t.into_iter().map(|(k, v)| (k, to_json(v))).collect())
        }
    }
}
