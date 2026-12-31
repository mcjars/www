use crate::{
    models::{
        config::ApiFormatV4,
        r#type::{ServerSoftware, V4_SOFTWARE},
    },
    prelude::IteratorExtension,
};
use sha2::Digest;
use sqlx::Row;
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::Mutex;

const INDEX_TTL: Duration = Duration::from_secs(3600);
const MAX_MATCHES: usize = 3;
const MIN_SIMILARITY: f64 = 0.35;

fn hash(value: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);

    hasher.finish()
}

/// The settings of a config as sorted hashes of their path and value.
#[derive(PartialEq, Eq, Hash)]
pub struct ConfigSettings(Vec<(u64, u64)>);

impl ConfigSettings {
    pub fn from_json(value: &serde_json::Value) -> Self {
        let mut settings = Vec::new();
        if value.as_object().is_some_and(|map| !map.is_empty()) {
            Self::flatten(value, 0, &mut settings);
        }

        Self::new(settings)
    }

    /// Reads the settings line by line, this is not a full HOCON parser.
    pub fn from_hocon(content: &str) -> Self {
        let mut settings = Vec::new();
        let mut path = vec![0];

        for line in content.lines() {
            let line = line.trim().trim_end_matches(',');
            let parent = path.last().copied().unwrap_or_default();

            if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
                continue;
            } else if let Some(key) = line.strip_suffix(['{', '[']) {
                let key = key.trim_end().trim_end_matches(['=', ':']);
                path.push(hash((parent, key.trim().trim_matches('"'))));
            } else if line.starts_with(['}', ']']) {
                path.pop();
            } else {
                let (key, value) = line
                    .strip_prefix('"')
                    .and_then(|line| line.split_once('"'))
                    .or_else(|| line.split_once(['=', ':']))
                    .unwrap_or((line, ""));
                let value = value.trim_start_matches([' ', '=', ':']).trim_end();

                settings.push((hash((parent, key.trim())), hash(value.trim_matches('"'))));
            }
        }

        Self::new(settings)
    }

    fn new(mut settings: Vec<(u64, u64)>) -> Self {
        settings.sort_unstable();
        settings.dedup_by_key(|(key, _)| *key);

        Self(settings)
    }

    fn flatten(value: &serde_json::Value, path: u64, settings: &mut Vec<(u64, u64)>) {
        match value {
            serde_json::Value::Object(map) if !map.is_empty() => {
                for (key, value) in map {
                    Self::flatten(value, hash((path, key)), settings);
                }
            }
            serde_json::Value::Array(items) if items.iter().any(|item| item.is_object()) => {
                for (index, item) in items.iter().enumerate() {
                    Self::flatten(item, hash((path, index)), settings);
                }
            }
            // the database stores 1.0 as 1
            serde_json::Value::Number(number) => {
                settings.push((path, hash(number.as_f64().map(|number| number.to_bits()))))
            }
            _ => settings.push((path, hash(value.to_string()))),
        }
    }

    /// How alike two configs are from 0 to 1, having the same settings counts as much as their values.
    pub fn similarity(&self, other: &Self) -> f64 {
        let (a, b) = (&self.0, &other.0);
        if a.is_empty() || b.is_empty() {
            return 0.0;
        }

        let (mut i, mut j) = (0, 0);
        let (mut shared, mut equal) = (0, 0);

        while i < a.len() && j < b.len() {
            match a[i].0.cmp(&b[j].0) {
                Ordering::Less => i += 1,
                Ordering::Greater => j += 1,
                Ordering::Equal => {
                    shared += 1;
                    equal += usize::from(a[i].1 == b[j].1);
                    i += 1;
                    j += 1;
                }
            }
        }

        (shared + equal) as f64 / (2 * (a.len() + b.len() - shared)) as f64
    }
}

pub struct KnownConfig {
    pub id: i32,
    pub uuid: uuid::Uuid,

    pub software: ServerSoftware,
    pub format: ApiFormatV4,
    pub location: compact_str::CompactString,
}

impl KnownConfig {
    /// Loads the configs of all software that a file with this name or path can be.
    pub async fn by_file(
        database: &crate::database::Database,
        file: &str,
    ) -> Result<Vec<Self>, anyhow::Error> {
        let rows = sqlx::query(
            r#"
            SELECT configs.id, configs.uuid, configs.type, configs.format, configs.location
            FROM configs
            WHERE
                configs.type = ANY($1)
                AND (
                    RIGHT('/' || configs.location, LENGTH($2) + 1) = '/' || $2
                    OR RIGHT('/' || $2, LENGTH(configs.location) + 1) = '/' || configs.location
                )
            ORDER BY ARRAY_POSITION($1, configs.type), configs.id
            "#,
        )
        .bind(&V4_SOFTWARE[..])
        .bind(file)
        .fetch_all(database.read())
        .await?;

        rows.into_iter()
            .map(|row| {
                Ok::<_, anyhow::Error>(Self {
                    id: row.try_get("id")?,
                    uuid: row.try_get("uuid")?,
                    software: row.try_get("type")?,
                    format: row.try_get("format")?,
                    location: row.try_get("location")?,
                })
            })
            .try_collect_vec()
    }
}

struct IndexedValue {
    uuid: uuid::Uuid,
    sha256: String,
    newest: Option<jiff::civil::DateTime>,
}

#[derive(Default)]
struct IndexedConfig {
    known: HashSet<u64>,
    values: HashMap<ConfigSettings, Vec<IndexedValue>>,
}

pub struct ConfigMatch {
    pub config: Arc<KnownConfig>,
    pub value_uuid: uuid::Uuid,
    /// All values with the same settings, including `value_uuid`.
    pub value_uuids: Vec<uuid::Uuid>,
    pub similarity: f64,
}

type CachedConfig = Arc<Mutex<Option<(Instant, Arc<IndexedConfig>)>>>;

pub struct ConfigIndex {
    configs: Mutex<HashMap<i32, CachedConfig>>,

    database: Arc<crate::database::Database>,
}

impl ConfigIndex {
    pub fn new(database: Arc<crate::database::Database>) -> Self {
        Self {
            configs: Mutex::new(HashMap::new()),
            database,
        }
    }

    async fn indexed(&self, config: &KnownConfig) -> Result<Arc<IndexedConfig>, anyhow::Error> {
        let cached = self
            .configs
            .lock()
            .await
            .entry(config.id)
            .or_default()
            .clone();
        let mut cached = cached.lock().await;

        if let Some((loaded, indexed)) = &*cached
            && loaded.elapsed() < INDEX_TTL
        {
            return Ok(indexed.clone());
        }

        let conf = matches!(config.format, ApiFormatV4::Conf);
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            r#"
            SELECT config_values.uuid, config_values.sha256, config_values.{} AS content, x.newest
            FROM config_values
            INNER JOIN (
                SELECT build_configs.config_value_id, MAX(builds.created) AS newest
                FROM build_configs
                INNER JOIN builds ON builds.id = build_configs.build_id
                WHERE build_configs.config_id = $1 AND NOT builds.retracted
                GROUP BY build_configs.config_value_id
            ) AS x ON x.config_value_id = config_values.id
            "#,
            if conf { "value" } else { "parsed" }
        )))
        .bind(config.id)
        .fetch_all(self.database.read())
        .await?;

        let indexed = tokio::task::spawn_blocking(move || {
            let mut indexed = IndexedConfig::default();

            for row in rows {
                let settings = if conf {
                    ConfigSettings::from_hocon(row.try_get("content")?)
                } else {
                    ConfigSettings::from_json(&row.try_get("content")?)
                };

                indexed.known.extend(settings.0.iter().map(|(key, _)| key));
                indexed
                    .values
                    .entry(settings)
                    .or_default()
                    .push(IndexedValue {
                        uuid: row.try_get("uuid")?,
                        sha256: row.try_get("sha256")?,
                        newest: row
                            .try_get::<Option<jiff_sqlx::DateTime>, _>("newest")?
                            .map(jiff_sqlx::DateTime::to_jiff),
                    });
            }

            Ok::<_, anyhow::Error>(indexed)
        })
        .await??;

        let indexed = Arc::new(indexed);
        *cached = Some((Instant::now(), indexed.clone()));

        Ok(indexed)
    }

    pub async fn identify(
        &self,
        configs: Vec<KnownConfig>,
        content: &str,
        mut settings: ConfigSettings,
    ) -> Result<Vec<ConfigMatch>, anyhow::Error> {
        let indexed =
            futures_util::future::try_join_all(configs.iter().map(|config| self.indexed(config)))
                .await?;

        settings
            .0
            .retain(|(key, _)| indexed.iter().any(|config| config.known.contains(key)));

        let sha256 = hex::encode(sha2::Sha256::digest(content));

        let mut matches = Vec::new();
        for (config, indexed) in configs.into_iter().zip(&indexed) {
            let config = Arc::new(config);

            for (known, values) in &indexed.values {
                let similarity = settings.similarity(known);
                if similarity < MIN_SIMILARITY {
                    continue;
                }

                let rank = |value: &IndexedValue| (value.sha256 == sha256, value.newest);
                let Some(value) = values.iter().max_by_key(|value| rank(value)) else {
                    continue;
                };

                matches.push((
                    rank(value),
                    ConfigMatch {
                        config: config.clone(),
                        value_uuid: value.uuid,
                        value_uuids: values.iter().map(|value| value.uuid).collect(),
                        similarity,
                    },
                ));
            }
        }

        matches.sort_by(|(rank_a, a), (rank_b, b)| {
            b.similarity
                .total_cmp(&a.similarity)
                .then_with(|| rank_b.cmp(rank_a))
        });
        matches.truncate(MAX_MATCHES);

        Ok(matches.into_iter().map(|(_, found)| found).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json_similarity(a: &serde_json::Value, b: &serde_json::Value) -> f64 {
        ConfigSettings::from_json(a).similarity(&ConfigSettings::from_json(b))
    }

    fn hocon_similarity(a: &str, b: &str) -> f64 {
        ConfigSettings::from_hocon(a).similarity(&ConfigSettings::from_hocon(b))
    }

    // ConfigSettings::similarity
    #[test]
    fn identical_settings_score_one_regardless_of_order_and_number_type() {
        let a = serde_json::json!({ "port": 1, "world": { "name": "a", "pvp": true } });
        let b = serde_json::json!({ "world": { "pvp": true, "name": "a" }, "port": 1.0 });

        assert_eq!(json_similarity(&a, &b), 1.0);
    }

    #[test]
    fn more_differences_score_lower_but_shared_keys_still_count() {
        let base = serde_json::json!({ "a": 1, "b": "x", "c": true });
        let one_changed = serde_json::json!({ "a": 2, "b": "x", "c": true });
        let all_changed = serde_json::json!({ "a": 2, "b": "y", "c": false });
        let subset = serde_json::json!({ "a": 1 });

        let one = json_similarity(&base, &one_changed);
        let all = json_similarity(&base, &all_changed);

        assert!(one < 1.0);
        assert!(all < one);
        assert!(all > 0.0);

        for other in [&one_changed, &all_changed, &subset] {
            let difference = json_similarity(&base, other) - json_similarity(other, &base);
            assert!(difference.abs() < f64::EPSILON);
        }
    }

    #[test]
    fn disjoint_empty_and_scalar_configs_score_zero() {
        let a = serde_json::json!({ "a": 1 });
        let b = serde_json::json!({ "b": 2 });

        assert_eq!(json_similarity(&a, &b), 0.0);
        assert_eq!(hocon_similarity("", ""), 0.0);

        for empty in [
            serde_json::json!({}),
            serde_json::json!(null),
            serde_json::json!("text"),
        ] {
            assert_eq!(json_similarity(&empty, &empty), 0.0);
            assert_eq!(json_similarity(&empty, &a), 0.0);
        }
    }

    // ConfigSettings::from_json
    #[test]
    fn object_arrays_compare_per_field_and_plain_lists_as_a_whole() {
        let base = serde_json::json!({ "servers": [{ "name": "a", "port": 1, "motd": "x" }] });
        let one_field = serde_json::json!({ "servers": [{ "name": "a", "port": 2, "motd": "x" }] });
        let all_fields =
            serde_json::json!({ "servers": [{ "name": "b", "port": 2, "motd": "y" }] });

        let one = json_similarity(&base, &one_field);
        assert!(one < 1.0);
        assert!(one > json_similarity(&base, &all_fields));

        let list = serde_json::json!({ "port": 1, "worlds": ["a", "b", "c"] });
        let one_item = serde_json::json!({ "port": 1, "worlds": ["a", "b", "z"] });
        let all_items = serde_json::json!({ "port": 1, "worlds": ["x", "y", "z"] });

        let one = json_similarity(&list, &one_item);
        assert!(one < 1.0);
        assert_eq!(one, json_similarity(&list, &all_items));
    }

    // ConfigSettings::from_hocon
    #[test]
    fn hocon_ignores_order_comments_indentation_and_separator_style() {
        let a = "port = 1\nworld {\n    name = a\n    pvp = true\n}";
        let b = "# header\nworld {\npvp: true\n  // note\n\tname: a\n}\n\nport: 1\n";

        assert_eq!(hocon_similarity(a, b), 1.0);
    }

    #[test]
    fn hocon_distinguishes_blocks_and_multi_line_list_items() {
        assert_eq!(
            hocon_similarity("a {\n  limit = 1\n}", "b {\n  limit = 1\n}"),
            0.0
        );

        let list = "port = 1\nworlds = [\n  \"a\",\n  \"b\"\n]";
        let changed = "port = 1\nworlds = [\n  \"a\",\n  \"c\"\n]";

        assert_eq!(hocon_similarity(list, list), 1.0);
        assert!(hocon_similarity(list, changed) < 1.0);
    }

    #[test]
    fn malformed_hocon_never_panics_and_keeps_settings_after_stray_braces() {
        assert_eq!(hocon_similarity("}\n}\nport = 1", "port = 1"), 1.0);

        for content in [
            "a {\nb {\nport = 1",
            "{\n=\n:\n= :",
            "]\n[\n\"",
            "a = [\nb {",
        ] {
            let score = hocon_similarity(content, content);
            assert!((0.0..=1.0).contains(&score));
        }
    }
}
