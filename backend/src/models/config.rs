use super::r#type::ServerType;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use sqlx::{Row, prelude::Type};
use std::{fmt::Display, sync::LazyLock};
use utoipa::ToSchema;

#[derive(ToSchema, Serialize, Deserialize, Type, Clone, Copy)]
#[serde(rename_all = "UPPERCASE")]
#[schema(rename_all = "UPPERCASE")]
#[sqlx(type_name = "format", rename_all = "UPPERCASE")]
pub enum Format {
    Properties,
    Yaml,
    Conf,
    Toml,
    Json5,
}

impl Display for Format {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Format::Properties => "PROPERTIES",
                Format::Yaml => "YAML",
                Format::Conf => "CONF",
                Format::Toml => "TOML",
                Format::Json5 => "JSON5",
            }
        )
    }
}

pub const V3_CONFIG_FAMILIES: [&str; 21] = [
    "arclight",
    "bungeecord",
    "canvas",
    "divinemc",
    "forge",
    "leaf",
    "leaves",
    "magma",
    "mohist",
    "nanolimbo",
    "neoforge",
    "paper",
    "pluto",
    "pufferfish",
    "purpur",
    "spigot",
    "sponge",
    "vanilla",
    "velocity",
    "waterfall",
    "youer",
];

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ConfigStats {
    pub uuid: uuid::Uuid,

    pub r#type: ServerType,
    pub types: Vec<ServerType>,
    pub format: Format,
    pub location: compact_str::CompactString,

    pub builds: i64,
    pub values: i64,
}

impl ConfigStats {
    pub async fn all(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
    ) -> Result<Vec<ConfigStats>, anyhow::Error> {
        cache
            .cached("config_stats_v3", 3600, || async {
                let rows = sqlx::query(
                    r#"
                    WITH build_data AS (
                        SELECT
                            config_id,
                            SUM(cnt)::bigint AS builds,
                            ARRAY_AGG(type ORDER BY type) AS build_types
                        FROM (
                            SELECT bc.config_id, b.type, COUNT(*) AS cnt
                            FROM build_configs bc
                            JOIN builds b ON bc.build_id = b.id
                            GROUP BY bc.config_id, b.type
                        ) t
                        GROUP BY config_id
                    ),
                    value_counts AS (
                        SELECT config_id, COUNT(*) AS values
                        FROM config_values
                        GROUP BY config_id
                    )
                    SELECT
                        c.uuid,
                        c.type,
                        COALESCE(bd.build_types, ARRAY[]::server_type[]) AS types,
                        c.format,
                        c.location,
                        COALESCE(bd.builds, 0) AS builds,
                        COALESCE(cv.values, 0) AS values
                    FROM configs c
                    LEFT JOIN build_data bd ON bd.config_id = c.id
                    LEFT JOIN value_counts cv ON cv.config_id = c.id
                    WHERE c.family = ANY($1)
                    "#,
                )
                .bind(&V3_CONFIG_FAMILIES[..])
                .fetch_all(database.read())
                .await?;

                let mut stats = Vec::new();

                for row in rows {
                    stats.push(ConfigStats {
                        uuid: row.try_get("uuid")?,
                        r#type: row.try_get("type")?,
                        types: row.try_get("types")?,
                        format: row.try_get("format")?,
                        location: row.try_get("location")?,
                        builds: row.try_get("builds")?,
                        values: row.try_get("values")?,
                    });
                }

                stats.sort_by(|a, b| a.location.cmp(&b.location));

                Ok::<_, anyhow::Error>(stats)
            })
            .await
    }

    pub fn into_api_stats_v3(self) -> ApiConfigStatsV3 {
        ApiConfigStatsV3 {
            uuid: self.uuid,
            r#type: self.r#type,
            types: self.types,
            format: self.format,
            location: self.location,
            builds: self.builds as u64,
            values: self.values as u64,
        }
    }
}

#[derive(ToSchema, Serialize, Clone)]
pub struct Config {
    pub r#type: ServerType,
    pub format: Format,
    pub aliases: &'static [&'static str],
}

impl Config {
    #[inline]
    pub fn by_alias(alias: &str) -> Option<&Config> {
        CONFIGS
            .values()
            .find(|config| config.aliases.contains(&alias))
    }

    #[inline]
    fn check_budget<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<(), D::Error> {
        const MAX_NODES: usize = 100_000;

        let nodes = std::cell::Cell::new(MAX_NODES);

        serde::de::DeserializeSeed::deserialize(
            crate::deserialize::NodeBudget::new(&nodes),
            deserializer,
        )
    }

    pub fn format(
        file: &str,
        content: &str,
    ) -> Result<(String, Option<(String, serde_norway::Value)>), anyhow::Error> {
        let mut value = String::new();
        let mut key_value = None;

        for line in content.trim().lines() {
            if line.trim_start().starts_with('#') || line.trim().is_empty() {
                continue;
            }

            value.push_str(line);
            value.push('\n');
        }

        if file.ends_with(".properties") {
            let mut data = value.lines().collect::<Vec<&str>>();
            data.sort();

            for line in data.iter_mut() {
                if line.starts_with("management-server-secret=") {
                    *line = "management-server-secret=xxx";
                    break;
                }
            }

            value = data.join("\n");
        } else if file.ends_with(".yml") || file.ends_with(".yaml") {
            Self::check_budget(serde_norway::Deserializer::from_str(&value))?;

            let mut parsed: serde_norway::Value = serde_norway::from_str(&value)?;

            match file {
                "config.yml" => {
                    if let Some(stats_uuid) = parsed.get_mut("stats_uuid")
                        && stats_uuid.is_string()
                    {
                        *stats_uuid = serde_norway::Value::String("xxx".to_string());
                    }

                    if let Some(stats) = parsed.get_mut("stats")
                        && stats.is_string()
                    {
                        *stats = serde_norway::Value::String("xxx".to_string());
                    }
                }
                "leaves.yml" => {
                    if let Some(server_id) = parsed.get_mut("server-id")
                        && server_id.is_string()
                    {
                        *server_id = serde_norway::Value::String("xxx".to_string());
                    }
                }
                "mohist-config/worlds.yml" | "worlds.yml" => {
                    if let Some(serde_norway::Value::Mapping(worlds)) = parsed.get_mut("worlds") {
                        for world in worlds.values_mut() {
                            if let Some(seed) = world.get_mut("seed") {
                                *seed = serde_norway::Value::String("xxx".to_string());
                            }
                        }
                    }
                }
                _ => {}
            }

            if file != "pufferfish.yml" && key_value.is_none() {
                if let Some(version) = parsed.get("config-version") {
                    key_value = Some(("config-version".to_string(), version.clone()));
                } else if let Some(version) = parsed.get("version") {
                    key_value = Some(("version".to_string(), version.clone()));
                } else if let Some(version) = parsed.get("_version") {
                    key_value = Some(("_version".to_string(), version.clone()));
                } else if let Some(version) = parsed.get("config-version-do-not-modify") {
                    key_value = Some(("config-version-do-not-modify".to_string(), version.clone()));
                }
            }

            Self::process_yaml_keys_recursively(&mut parsed, None);
            value = serde_norway::to_string(&parsed).unwrap();
        } else if file.ends_with(".json") || file.ends_with(".json5") {
            Self::check_budget(&mut json5::Deserializer::from_str(&value))?;

            let mut parsed: serde_json::Value = json5::from_str(&value)?;

            Self::process_json_keys_recursively(&mut parsed, None);
            value = serde_json::to_string_pretty(&parsed).unwrap();
        } else if file.ends_with(".toml") && key_value.is_none() {
            let parsed: toml::Value = toml::from_str(&value)?;

            if let Some(version) = parsed.get("config-version") {
                let value = match version {
                    toml::Value::String(s) => Some(serde_norway::Value::String(s.clone())),
                    toml::Value::Integer(i) => Some(serde_norway::Value::Number((*i).into())),
                    toml::Value::Float(f) => {
                        Some(serde_norway::Value::Number(serde_norway::Number::from(*f)))
                    }
                    _ => None,
                };

                if let Some(value) = value {
                    key_value = Some(("config-version".to_string(), value));
                }
            }
        }

        if file == "velocity.toml" {
            for line in value.lines() {
                if line.starts_with("forwarding-secret =") {
                    value = value.replace(line, r#"forwarding-secret = "xxx""#);
                    break;
                }
            }
        }

        Ok((value, key_value))
    }

    pub fn process_yaml_keys_recursively(
        value: &mut serde_norway::Value,
        key: Option<&serde_norway::Value>,
    ) {
        match value {
            serde_norway::Value::Mapping(map) => {
                let mut entries: Vec<(serde_norway::Value, serde_norway::Value)> =
                    std::mem::take(map).into_iter().collect();

                entries.sort_by(|(k1, _), (k2, _)| {
                    let k1_str = match k1 {
                        serde_norway::Value::String(s) => s.clone(),
                        _ => serde_norway::to_string(k1).unwrap_or_default(),
                    };

                    let k2_str = match k2 {
                        serde_norway::Value::String(s) => s.clone(),
                        _ => serde_norway::to_string(k2).unwrap_or_default(),
                    };

                    k1_str.cmp(&k2_str)
                });

                for (k, v) in entries.iter_mut() {
                    Self::process_yaml_keys_recursively(v, Some(k));
                }

                *map = serde_norway::Mapping::from_iter(entries);
            }
            serde_norway::Value::Sequence(seq) => {
                for item in seq.iter_mut() {
                    Self::process_yaml_keys_recursively(item, None);
                }
            }
            serde_norway::Value::String(s) => {
                if let Some(key) = key.and_then(|k| k.as_str())
                    && key.starts_with("seed-")
                {
                    *s = "xxx".to_string();
                }
            }
            serde_norway::Value::Number(_) => {
                if let Some(key) = key.and_then(|k| k.as_str())
                    && key.starts_with("seed-")
                {
                    *value = serde_norway::Value::String("xxx".to_string());
                }
            }
            _ => {}
        }
    }

    pub fn process_json_keys_recursively(value: &mut serde_json::Value, key: Option<&String>) {
        match value {
            serde_json::Value::Object(map) => {
                let mut entries: Vec<(String, serde_json::Value)> =
                    std::mem::take(map).into_iter().collect();

                entries.sort_by(|(k1, _), (k2, _)| k1.cmp(k2));

                for (k, v) in entries.iter_mut() {
                    Self::process_json_keys_recursively(v, Some(k));
                }

                *map = serde_json::Map::from_iter(entries);
            }
            serde_json::Value::Array(seq) => {
                for item in seq.iter_mut() {
                    Self::process_json_keys_recursively(item, None);
                }
            }
            serde_json::Value::String(s) => {
                if let Some(key) = key
                    && key.starts_with("seed")
                {
                    *s = "xxx".to_string();
                }
            }
            serde_json::Value::Number(_) => {
                if let Some(key) = key
                    && key.starts_with("seed")
                {
                    *value = serde_json::Value::String("xxx".to_string());
                }
            }
            _ => {}
        }
    }
}

pub static CONFIGS: LazyLock<IndexMap<&'static str, Config>> = LazyLock::new(|| {
    IndexMap::from([
        (
            "server.properties",
            Config {
                r#type: ServerType::Vanilla,
                format: Format::Properties,
                aliases: &["server.properties"],
            },
        ),
        (
            "spigot.yml",
            Config {
                r#type: ServerType::Spigot,
                format: Format::Yaml,
                aliases: &["spigot.yml"],
            },
        ),
        (
            "bukkit.yml",
            Config {
                r#type: ServerType::Spigot,
                format: Format::Yaml,
                aliases: &["bukkit.yml"],
            },
        ),
        (
            "paper.yml",
            Config {
                r#type: ServerType::Paper,
                format: Format::Yaml,
                aliases: &["paper.yml"],
            },
        ),
        (
            "config/paper-global.yml",
            Config {
                r#type: ServerType::Paper,
                format: Format::Yaml,
                aliases: &["config/paper-global.yml", "paper-global.yml"],
            },
        ),
        (
            "config/paper-world-defaults.yml",
            Config {
                r#type: ServerType::Paper,
                format: Format::Yaml,
                aliases: &[
                    "config/paper-world-defaults.yml",
                    "paper-world-defaults.yml",
                ],
            },
        ),
        (
            "pufferfish.yml",
            Config {
                r#type: ServerType::Pufferfish,
                format: Format::Yaml,
                aliases: &["pufferfish.yml"],
            },
        ),
        (
            "purpur.yml",
            Config {
                r#type: ServerType::Purpur,
                format: Format::Yaml,
                aliases: &["purpur.yml"],
            },
        ),
        (
            "leaves.yml",
            Config {
                r#type: ServerType::Leaves,
                format: Format::Yaml,
                aliases: &["leaves.yml"],
            },
        ),
        (
            "canvas.yml",
            Config {
                r#type: ServerType::Canvas,
                format: Format::Yaml,
                aliases: &["canvas.yml"],
            },
        ),
        (
            "config/canvas-server.json5",
            Config {
                r#type: ServerType::Canvas,
                format: Format::Json5,
                aliases: &["config/canvas-server.json5", "canvas-server.json5"],
            },
        ),
        (
            "config/canvas-server.yml",
            Config {
                r#type: ServerType::Canvas,
                format: Format::Yaml,
                aliases: &["config/canvas-server.yml", "canvas-server.yml"],
            },
        ),
        (
            "config/canvas-worlds.yml",
            Config {
                r#type: ServerType::Canvas,
                format: Format::Yaml,
                aliases: &["config/canvas-worlds.yml", "canvas-worlds.yml"],
            },
        ),
        (
            "divinemc.yml",
            Config {
                r#type: ServerType::Divinemc,
                format: Format::Yaml,
                aliases: &["divinemc.yml"],
            },
        ),
        (
            "config/sponge/global.conf",
            Config {
                r#type: ServerType::Sponge,
                format: Format::Conf,
                aliases: &["config/sponge/global.conf", "global.conf"],
            },
        ),
        (
            "config/sponge/sponge.conf",
            Config {
                r#type: ServerType::Sponge,
                format: Format::Conf,
                aliases: &["config/sponge/sponge.conf", "sponge.conf"],
            },
        ),
        (
            "config/sponge/tracker.conf",
            Config {
                r#type: ServerType::Sponge,
                format: Format::Conf,
                aliases: &["config/sponge/tracker.conf", "tracker.conf"],
            },
        ),
        (
            "arclight.conf",
            Config {
                r#type: ServerType::Arclight,
                format: Format::Conf,
                aliases: &["arclight.conf"],
            },
        ),
        (
            "config/fml.toml",
            Config {
                r#type: ServerType::Forge,
                format: Format::Toml,
                aliases: &["config/fml.toml", "fml.toml"],
            },
        ),
        (
            "config/forge-common.toml",
            Config {
                r#type: ServerType::Forge,
                format: Format::Toml,
                aliases: &["config/forge-common.toml", "forge-common.toml"],
            },
        ),
        (
            "config/neoforge-server.toml",
            Config {
                r#type: ServerType::Neoforge,
                format: Format::Toml,
                aliases: &["config/neoforge-server.toml", "neoforge-server.toml"],
            },
        ),
        (
            "config/neoforge-common.toml",
            Config {
                r#type: ServerType::Neoforge,
                format: Format::Toml,
                aliases: &["config/neoforge-common.toml", "neoforge-common.toml"],
            },
        ),
        (
            "config/neoforge-synced.toml",
            Config {
                r#type: ServerType::Neoforge,
                format: Format::Toml,
                aliases: &["config/neoforge-synced.toml", "neoforge-synced.toml"],
            },
        ),
        (
            "config/neoforge-local.toml",
            Config {
                r#type: ServerType::Neoforge,
                format: Format::Toml,
                aliases: &["config/neoforge-local.toml", "neoforge-local.toml"],
            },
        ),
        (
            "mohist-config/mohist.yml",
            Config {
                r#type: ServerType::Mohist,
                format: Format::Yaml,
                aliases: &["mohist-config/mohist.yml", "mohist.yml"],
            },
        ),
        (
            "mohist-config/worlds.yml",
            Config {
                r#type: ServerType::Mohist,
                format: Format::Yaml,
                aliases: &["mohist-config/worlds.yml", "worlds.yml"],
            },
        ),
        (
            "mohist-config/items.yml",
            Config {
                r#type: ServerType::Mohist,
                format: Format::Yaml,
                aliases: &["mohist-config/items.yml", "items.yml"],
            },
        ),
        (
            "youer-config/youer.yml",
            Config {
                r#type: ServerType::Youer,
                format: Format::Yaml,
                aliases: &["youer-config/youer.yml", "youer.yml"],
            },
        ),
        (
            "youer-config/database.yml",
            Config {
                r#type: ServerType::Youer,
                format: Format::Yaml,
                aliases: &["youer-config/database.yml", "database.yml"],
            },
        ),
        (
            "youer-config/commands.yml",
            Config {
                r#type: ServerType::Youer,
                format: Format::Yaml,
                aliases: &["youer-config/commands.yml", "commands.yml"],
            },
        ),
        (
            "velocity.toml",
            Config {
                r#type: ServerType::Velocity,
                format: Format::Toml,
                aliases: &["velocity.toml"],
            },
        ),
        (
            "config.yml",
            Config {
                r#type: ServerType::Bungeecord,
                format: Format::Yaml,
                aliases: &["config.yml"],
            },
        ),
        (
            "waterfall.yml",
            Config {
                r#type: ServerType::Waterfall,
                format: Format::Yaml,
                aliases: &["waterfall.yml"],
            },
        ),
        (
            "settings.yml",
            Config {
                r#type: ServerType::Nanolimbo,
                format: Format::Yaml,
                aliases: &["settings.yml"],
            },
        ),
        (
            "magma.yml",
            Config {
                r#type: ServerType::Magma,
                format: Format::Yaml,
                aliases: &["magma.yml"],
            },
        ),
        (
            "config/leaf-global.yml",
            Config {
                r#type: ServerType::Leaf,
                format: Format::Yaml,
                aliases: &["config/leaf-global.yml", "leaf-global.yml"],
            },
        ),
        (
            "config/gale-global.yml",
            Config {
                r#type: ServerType::Leaf,
                format: Format::Yaml,
                aliases: &["config/gale-global.yml", "gale-global.yml"],
            },
        ),
        (
            "config/gale-world-defaults.yml",
            Config {
                r#type: ServerType::Leaf,
                format: Format::Yaml,
                aliases: &["config/gale-world-defaults.yml", "gale-world-defaults.yml"],
            },
        ),
        (
            "pluto.yml",
            Config {
                r#type: ServerType::Pluto,
                format: Format::Yaml,
                aliases: &["pluto.yml"],
            },
        ),
    ])
});

#[derive(ToSchema, Serialize)]
#[schema(title = "ConfigStatsV3")]
pub struct ApiConfigStatsV3 {
    pub uuid: uuid::Uuid,

    pub r#type: ServerType,
    pub types: Vec<ServerType>,
    pub format: Format,
    pub location: compact_str::CompactString,

    pub builds: u64,
    pub values: u64,
}
