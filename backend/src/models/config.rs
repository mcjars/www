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

pub const V3_CONFIG_TYPES: [ServerType; 21] = [
    ServerType::Arclight,
    ServerType::Bungeecord,
    ServerType::Canvas,
    ServerType::Divinemc,
    ServerType::Forge,
    ServerType::Leaf,
    ServerType::Leaves,
    ServerType::Magma,
    ServerType::Mohist,
    ServerType::Nanolimbo,
    ServerType::Neoforge,
    ServerType::Paper,
    ServerType::Pluto,
    ServerType::Pufferfish,
    ServerType::Purpur,
    ServerType::Spigot,
    ServerType::Sponge,
    ServerType::Vanilla,
    ServerType::Velocity,
    ServerType::Waterfall,
    ServerType::Youer,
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
                    WHERE c.type = ANY($1)
                    "#,
                )
                .bind(&V3_CONFIG_TYPES[..])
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
