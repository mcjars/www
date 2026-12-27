use crate::budget::MAX_NODE_DEPTH;
use std::collections::HashMap;
use toml_parser::{
    ErrorSink, ParseError, Source, Span,
    decoder::Encoding,
    parser::{EventReceiver, parse_document},
};

#[derive(Default)]
struct DepthGuard {
    depth: usize,
    key: usize,
    parents: Vec<usize>,
    exceeded: bool,
}

impl DepthGuard {
    fn header(&mut self) {
        self.depth = 0;
        self.key = 0;
        self.parents.clear();
    }

    fn descend(&mut self, levels: usize) {
        self.depth += self.key + levels;
        self.key = 0;
        self.exceeded |= self.depth > MAX_NODE_DEPTH;
    }

    fn open(&mut self, levels: usize) -> bool {
        self.parents.push(self.depth);
        self.descend(levels);

        !self.exceeded
    }

    fn close(&mut self) {
        self.depth = self.parents.pop().unwrap_or_default();
        self.key = 0;
    }
}

impl EventReceiver for DepthGuard {
    fn std_table_open(&mut self, _span: Span, _error: &mut dyn ErrorSink) {
        self.header();
    }

    fn std_table_close(&mut self, _span: Span, _error: &mut dyn ErrorSink) {
        self.descend(0);
    }

    fn array_table_open(&mut self, _span: Span, _error: &mut dyn ErrorSink) {
        self.header();
    }

    fn array_table_close(&mut self, _span: Span, _error: &mut dyn ErrorSink) {
        self.descend(1);
    }

    fn inline_table_open(&mut self, _span: Span, _error: &mut dyn ErrorSink) -> bool {
        self.open(0)
    }

    fn inline_table_close(&mut self, _span: Span, _error: &mut dyn ErrorSink) {
        self.close();
    }

    fn array_open(&mut self, _span: Span, _error: &mut dyn ErrorSink) -> bool {
        self.open(1)
    }

    fn array_close(&mut self, _span: Span, _error: &mut dyn ErrorSink) {
        self.close();
    }

    fn simple_key(&mut self, _span: Span, _kind: Option<Encoding>, _error: &mut dyn ErrorSink) {
        self.key += 1;
        self.exceeded |= self.depth + self.key > MAX_NODE_DEPTH;
    }

    fn scalar(&mut self, _span: Span, _kind: Option<Encoding>, _error: &mut dyn ErrorSink) {
        self.key = 0;
    }
}

/// Runs before the tree is built, since even dropping a deep one overflows the stack.
fn check_depth(content: &str) -> Result<(), anyhow::Error> {
    let tokens = Source::new(content).lex().into_vec();
    let mut guard = DepthGuard::default();
    let mut error: Option<ParseError> = None;

    parse_document(&tokens, &mut guard, &mut error);

    if guard.exceeded {
        return Err(anyhow::anyhow!("config is nested too deeply"));
    }

    if let Some(error) = error {
        return Err(anyhow::anyhow!("invalid toml: {}", error.description()));
    }

    Ok(())
}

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

    check_depth(&cleaned)?;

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
