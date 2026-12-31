use super::r#type::{ServerSoftware, ServerType, V4_SOFTWARE};
use crate::prelude::IteratorExtension;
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

pub const V3_MAX_CONFIG_SIZE: usize = 128 * 1024;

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

#[derive(ToSchema, Serialize, Deserialize, Type, Clone, Copy)]
#[serde(rename_all = "lowercase")]
#[schema(title = "ConfigFormatV4", rename_all = "lowercase")]
#[sqlx(type_name = "format", rename_all = "UPPERCASE")]
pub enum ApiFormatV4 {
    Properties,
    Yaml,
    Conf,
    Toml,
    Json5,
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "ConfigStatsV4")]
pub struct ApiConfigStatsV4 {
    pub uuid: uuid::Uuid,

    pub software: ServerSoftware,
    pub used_by: Vec<ServerSoftware>,
    pub format: ApiFormatV4,
    pub location: compact_str::CompactString,

    pub builds: u64,
    pub values: u64,
}

impl ApiConfigStatsV4 {
    pub async fn all(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
    ) -> Result<Vec<Self>, anyhow::Error> {
        cache
            .cached("config_stats::v4", 3600, || async {
                let rows = sqlx::query(
                    r#"
                    WITH build_data AS (
                        SELECT
                            config_id,
                            SUM(builds)::bigint AS builds,
                            ARRAY_AGG(type ORDER BY ARRAY_POSITION($1, type)) AS used_by
                        FROM (
                            SELECT build_configs.config_id, builds.type, COUNT(*) AS builds
                            FROM build_configs
                            INNER JOIN builds ON builds.id = build_configs.build_id
                            WHERE builds.type = ANY($1) AND NOT builds.retracted
                            GROUP BY build_configs.config_id, builds.type
                        ) AS x
                        GROUP BY config_id
                    ),
                    value_data AS (
                        SELECT config_id, COUNT(*) AS values
                        FROM config_values
                        GROUP BY config_id
                    )
                    SELECT
                        configs.uuid,
                        configs.type,
                        COALESCE(build_data.used_by, '{}') AS used_by,
                        configs.format,
                        configs.location,
                        COALESCE(build_data.builds, 0) AS builds,
                        COALESCE(value_data.values, 0) AS values
                    FROM configs
                    LEFT JOIN build_data ON build_data.config_id = configs.id
                    LEFT JOIN value_data ON value_data.config_id = configs.id
                    WHERE configs.type = ANY($1)
                    ORDER BY configs.location COLLATE "C", ARRAY_POSITION($1, configs.type)
                    "#,
                )
                .bind(&V4_SOFTWARE[..])
                .fetch_all(database.read())
                .await?;

                rows.into_iter()
                    .map(|row| {
                        Ok::<_, anyhow::Error>(Self {
                            uuid: row.try_get("uuid")?,
                            software: row.try_get("type")?,
                            used_by: row.try_get("used_by")?,
                            format: row.try_get("format")?,
                            location: row.try_get("location")?,
                            builds: row.try_get::<i64, _>("builds")? as u64,
                            values: row.try_get::<i64, _>("values")? as u64,
                        })
                    })
                    .try_collect_vec()
            })
            .await
    }
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "ConfigUsageV4")]
pub struct ApiConfigUsageV4 {
    pub software: ServerSoftware,
    pub versions: Vec<compact_str::CompactString>,
    pub builds: u64,
}

#[derive(ToSchema, Serialize)]
#[schema(title = "ConfigMatchV4")]
pub struct ApiConfigMatchV4 {
    pub config_uuid: uuid::Uuid,
    pub value_uuid: uuid::Uuid,

    pub location: compact_str::CompactString,
    pub software: ServerSoftware,
    pub format: ApiFormatV4,
    pub value: String,

    pub similarity: f64,
    pub found_in: Vec<ApiConfigUsageV4>,
}

impl ApiConfigMatchV4 {
    pub async fn load(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        found: crate::configs::ConfigMatch,
    ) -> Result<Self, anyhow::Error> {
        let (value, found_in) = cache
            .cached(
                &format!("config_value::{}::v4", found.value_uuid),
                3600,
                || async {
                    let value: String =
                        sqlx::query_scalar("SELECT value FROM config_values WHERE uuid = $1")
                            .bind(found.value_uuid)
                            .fetch_one(database.read())
                            .await?;

                    let rows = sqlx::query(
                        r#"
                        SELECT
                            type,
                            ARRAY_AGG(version ORDER BY version_created DESC, version DESC) AS versions,
                            SUM(builds)::bigint AS builds
                        FROM (
                            SELECT
                                builds.type,
                                COALESCE(builds.version_id, builds.bedrock_version_id, builds.project_version_id) AS version,
                                COALESCE(minecraft_versions.created, bedrock_versions.created, MIN(builds.created)) AS version_created,
                                COUNT(*) AS builds
                            FROM config_values
                            INNER JOIN build_configs ON build_configs.config_value_id = config_values.id
                            INNER JOIN builds ON builds.id = build_configs.build_id
                            LEFT JOIN minecraft_versions ON minecraft_versions.id = builds.version_id
                            LEFT JOIN bedrock_versions ON bedrock_versions.id = builds.bedrock_version_id
                            WHERE config_values.uuid = ANY($1) AND builds.type = ANY($2) AND NOT builds.retracted
                            GROUP BY builds.type, version, minecraft_versions.created, bedrock_versions.created
                        ) AS x
                        GROUP BY type
                        ORDER BY ARRAY_POSITION($2, type)
                        "#,
                    )
                    .bind(&found.value_uuids)
                    .bind(&V4_SOFTWARE[..])
                    .fetch_all(database.read())
                    .await?;

                    let found_in = rows
                        .into_iter()
                        .map(|row| {
                            Ok::<_, anyhow::Error>(ApiConfigUsageV4 {
                                software: row.try_get("type")?,
                                versions: row.try_get("versions")?,
                                builds: row.try_get::<i64, _>("builds")? as u64,
                            })
                        })
                        .try_collect_vec()?;

                    Ok::<_, anyhow::Error>((value, found_in))
                },
            )
            .await?;

        Ok(Self {
            config_uuid: found.config.uuid,
            value_uuid: found.value_uuid,
            location: found.config.location.clone(),
            software: found.config.software,
            format: found.config.format,
            value,
            similarity: (found.similarity * 10000.0).round() / 10000.0,
            found_in,
        })
    }
}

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
