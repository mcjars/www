use crate::prelude::IteratorExtension;
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize};
use sqlx::{Row, prelude::Type};
use std::{fmt::Display, str::FromStr, sync::OnceLock};
use utoipa::ToSchema;

pub const V1_TYPES: [ServerType; 18] = [
    ServerType::Vanilla,
    ServerType::Paper,
    ServerType::Pufferfish,
    ServerType::Spigot,
    ServerType::Folia,
    ServerType::Purpur,
    ServerType::Waterfall,
    ServerType::Velocity,
    ServerType::Fabric,
    ServerType::Bungeecord,
    ServerType::Quilt,
    ServerType::Forge,
    ServerType::Neoforge,
    ServerType::Mohist,
    ServerType::Arclight,
    ServerType::Sponge,
    ServerType::Leaves,
    ServerType::Canvas,
];

pub const V3_TYPES: [ServerType; 28] = [
    ServerType::Vanilla,
    ServerType::Paper,
    ServerType::Pufferfish,
    ServerType::Spigot,
    ServerType::Folia,
    ServerType::Purpur,
    ServerType::Waterfall,
    ServerType::Velocity,
    ServerType::Fabric,
    ServerType::Bungeecord,
    ServerType::Quilt,
    ServerType::Forge,
    ServerType::Neoforge,
    ServerType::Mohist,
    ServerType::Arclight,
    ServerType::Sponge,
    ServerType::Leaves,
    ServerType::Canvas,
    ServerType::Aspaper,
    ServerType::LegacyFabric,
    ServerType::LoohpLimbo,
    ServerType::Nanolimbo,
    ServerType::Divinemc,
    ServerType::Magma,
    ServerType::Leaf,
    ServerType::VelocityCtd,
    ServerType::Youer,
    ServerType::Pluto,
];

pub const V4_SOFTWARE: [ServerSoftware; 40] = [
    ServerSoftware::Vanilla,
    ServerSoftware::Paper,
    ServerSoftware::Pufferfish,
    ServerSoftware::Spigot,
    ServerSoftware::Folia,
    ServerSoftware::Purpur,
    ServerSoftware::Waterfall,
    ServerSoftware::Velocity,
    ServerSoftware::Fabric,
    ServerSoftware::Bungeecord,
    ServerSoftware::Quilt,
    ServerSoftware::Forge,
    ServerSoftware::Neoforge,
    ServerSoftware::Mohist,
    ServerSoftware::Arclight,
    ServerSoftware::Sponge,
    ServerSoftware::Leaves,
    ServerSoftware::Canvas,
    ServerSoftware::Aspaper,
    ServerSoftware::LegacyFabric,
    ServerSoftware::LoohpLimbo,
    ServerSoftware::Nanolimbo,
    ServerSoftware::Divinemc,
    ServerSoftware::Magma,
    ServerSoftware::Leaf,
    ServerSoftware::VelocityCtd,
    ServerSoftware::Youer,
    ServerSoftware::Pluto,
    ServerSoftware::Bedrock,
    ServerSoftware::Endstone,
    ServerSoftware::Nukkit,
    ServerSoftware::Powernukkit,
    ServerSoftware::Powernukkitx,
    ServerSoftware::Lumi,
    ServerSoftware::Allay,
    ServerSoftware::Pocketmine,
    ServerSoftware::Altay,
    ServerSoftware::Betteraltay,
    ServerSoftware::Geyser,
    ServerSoftware::Waterdogpe,
];

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ServerTypeVersions {
    pub minecraft: i64,
    pub project: i64,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ServerTypeInfo {
    pub name: compact_str::CompactString,
    pub icon: compact_str::CompactString,
    pub color: compact_str::CompactString,
    pub homepage: compact_str::CompactString,
    pub deprecated: bool,
    pub experimental: bool,
    pub description: compact_str::CompactString,

    pub categories: Vec<compact_str::CompactString>,
    pub compatibility: Vec<compact_str::CompactString>,

    pub builds: i64,
    #[schema(inline)]
    pub versions: ServerTypeVersions,
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "ServerSoftwareVersionsV4")]
pub struct ApiServerSoftwareVersionsV4 {
    pub minecraft: u64,
    pub project: u64,
    pub bedrock: u64,
}

#[derive(ToSchema, Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
#[schema(rename_all = "snake_case")]
pub enum ServerSoftwareKind {
    Server,
    ServerBedrock,
    Proxy,
    ProxyBedrock,
    Limbo,
}

#[derive(ToSchema, Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
#[schema(rename_all = "lowercase")]
pub enum ServerSoftwareRuntime {
    Java,
    Native,
    Python,
    Php,
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "ServerSoftwareV4")]
pub struct ApiServerSoftwareV4 {
    pub id: ServerSoftware,

    pub name: compact_str::CompactString,
    pub icon: Vec<compact_str::CompactString>,
    pub color: compact_str::CompactString,
    pub homepage: compact_str::CompactString,
    pub deprecated: bool,
    pub experimental: bool,
    pub kind: ServerSoftwareKind,
    pub runtime: ServerSoftwareRuntime,
    pub description: compact_str::CompactString,

    pub builds: u64,
    #[schema(inline)]
    pub versions: ApiServerSoftwareVersionsV4,
}

#[derive(ToSchema, Type, PartialEq, Eq, Hash, Clone, Copy)]
#[schema(rename_all = "SCREAMING_SNAKE_CASE")]
#[sqlx(type_name = "server_type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ServerType {
    Vanilla,
    Paper,
    Pufferfish,
    Spigot,
    Folia,
    Purpur,
    Waterfall,
    Velocity,
    Fabric,
    Bungeecord,
    Quilt,
    Forge,
    Neoforge,
    Mohist,
    Arclight,
    Sponge,
    Leaves,
    Canvas,
    Aspaper,
    LegacyFabric,
    LoohpLimbo,
    Nanolimbo,
    Divinemc,
    Magma,
    Leaf,
    VelocityCtd,
    Youer,
    Pluto,
}

impl FromStr for ServerType {
    type Err = crate::response::DisplayError<'static>;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().replace(" ", "_").as_str() {
            "VANILLA" => Ok(ServerType::Vanilla),
            "PAPER" => Ok(ServerType::Paper),
            "PUFFERFISH" => Ok(ServerType::Pufferfish),
            "SPIGOT" => Ok(ServerType::Spigot),
            "FOLIA" => Ok(ServerType::Folia),
            "PURPUR" => Ok(ServerType::Purpur),
            "WATERFALL" => Ok(ServerType::Waterfall),
            "VELOCITY" => Ok(ServerType::Velocity),
            "FABRIC" => Ok(ServerType::Fabric),
            "BUNGEECORD" => Ok(ServerType::Bungeecord),
            "QUILT" => Ok(ServerType::Quilt),
            "FORGE" => Ok(ServerType::Forge),
            "NEOFORGE" => Ok(ServerType::Neoforge),
            "MOHIST" => Ok(ServerType::Mohist),
            "ARCLIGHT" => Ok(ServerType::Arclight),
            "SPONGE" => Ok(ServerType::Sponge),
            "LEAVES" => Ok(ServerType::Leaves),
            "CANVAS" => Ok(ServerType::Canvas),
            "ASPAPER" => Ok(ServerType::Aspaper),
            "LEGACYFABRIC" => Ok(ServerType::LegacyFabric),
            "LEGACY-FABRIC" => Ok(ServerType::LegacyFabric),
            "LEGACY_FABRIC" => Ok(ServerType::LegacyFabric),
            "LOOHPLIMBO" => Ok(ServerType::LoohpLimbo),
            "LOOHP-LIMBO" => Ok(ServerType::LoohpLimbo),
            "LOOHP_LIMBO" => Ok(ServerType::LoohpLimbo),
            "NANOLIMBO" => Ok(ServerType::Nanolimbo),
            "NANO_LIMBO" => Ok(ServerType::Nanolimbo),
            "DIVINEMC" => Ok(ServerType::Divinemc),
            "DIVINE_MC" => Ok(ServerType::Divinemc),
            "MAGMA" => Ok(ServerType::Magma),
            "LEAF" => Ok(ServerType::Leaf),
            "VELOCITYCTD" => Ok(ServerType::VelocityCtd),
            "VELOCITY-CTD" => Ok(ServerType::VelocityCtd),
            "VELOCITY_CTD" => Ok(ServerType::VelocityCtd),
            "YOUER" => Ok(ServerType::Youer),
            "PLUTO" => Ok(ServerType::Pluto),
            _ => Err(ServerType::unknown(s)),
        }
    }
}

impl<'de> Deserialize<'de> for ServerType {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        FromStr::from_str(&s).map_err(serde::de::Error::custom)
    }
}

impl Serialize for ServerType {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl Display for ServerType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            serde_json::to_value(self).unwrap().as_str().unwrap()
        )
    }
}

#[derive(ToSchema, Serialize, Type, PartialEq, Eq, Hash, Clone, Copy)]
#[serde(rename_all = "snake_case")]
#[schema(rename_all = "snake_case")]
#[sqlx(type_name = "server_type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ServerSoftware {
    Vanilla,
    Paper,
    Pufferfish,
    Spigot,
    Folia,
    Purpur,
    Waterfall,
    Velocity,
    Fabric,
    Bungeecord,
    Quilt,
    Forge,
    Neoforge,
    Mohist,
    Arclight,
    Sponge,
    Leaves,
    Canvas,
    Aspaper,
    LegacyFabric,
    LoohpLimbo,
    Nanolimbo,
    Divinemc,
    Magma,
    Leaf,
    VelocityCtd,
    Youer,
    Pluto,
    Bedrock,
    Powernukkitx,
    Pocketmine,
    Nukkit,
    Powernukkit,
    Endstone,
    Allay,
    Lumi,
    Betteraltay,
    Altay,
    Geyser,
    Waterdogpe,
}

impl From<ServerType> for ServerSoftware {
    #[inline]
    fn from(r#type: ServerType) -> Self {
        match r#type {
            ServerType::Vanilla => ServerSoftware::Vanilla,
            ServerType::Paper => ServerSoftware::Paper,
            ServerType::Pufferfish => ServerSoftware::Pufferfish,
            ServerType::Spigot => ServerSoftware::Spigot,
            ServerType::Folia => ServerSoftware::Folia,
            ServerType::Purpur => ServerSoftware::Purpur,
            ServerType::Waterfall => ServerSoftware::Waterfall,
            ServerType::Velocity => ServerSoftware::Velocity,
            ServerType::Fabric => ServerSoftware::Fabric,
            ServerType::Bungeecord => ServerSoftware::Bungeecord,
            ServerType::Quilt => ServerSoftware::Quilt,
            ServerType::Forge => ServerSoftware::Forge,
            ServerType::Neoforge => ServerSoftware::Neoforge,
            ServerType::Mohist => ServerSoftware::Mohist,
            ServerType::Arclight => ServerSoftware::Arclight,
            ServerType::Sponge => ServerSoftware::Sponge,
            ServerType::Leaves => ServerSoftware::Leaves,
            ServerType::Canvas => ServerSoftware::Canvas,
            ServerType::Aspaper => ServerSoftware::Aspaper,
            ServerType::LegacyFabric => ServerSoftware::LegacyFabric,
            ServerType::LoohpLimbo => ServerSoftware::LoohpLimbo,
            ServerType::Nanolimbo => ServerSoftware::Nanolimbo,
            ServerType::Divinemc => ServerSoftware::Divinemc,
            ServerType::Magma => ServerSoftware::Magma,
            ServerType::Leaf => ServerSoftware::Leaf,
            ServerType::VelocityCtd => ServerSoftware::VelocityCtd,
            ServerType::Youer => ServerSoftware::Youer,
            ServerType::Pluto => ServerSoftware::Pluto,
        }
    }
}

impl FromStr for ServerSoftware {
    type Err = crate::response::DisplayError<'static>;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "bedrock" => Ok(ServerSoftware::Bedrock),
            "powernukkitx" => Ok(ServerSoftware::Powernukkitx),
            "pocketmine" => Ok(ServerSoftware::Pocketmine),
            "nukkit" => Ok(ServerSoftware::Nukkit),
            "powernukkit" => Ok(ServerSoftware::Powernukkit),
            "endstone" => Ok(ServerSoftware::Endstone),
            "allay" => Ok(ServerSoftware::Allay),
            "lumi" => Ok(ServerSoftware::Lumi),
            "betteraltay" => Ok(ServerSoftware::Betteraltay),
            "altay" => Ok(ServerSoftware::Altay),
            "geyser" => Ok(ServerSoftware::Geyser),
            "waterdogpe" => Ok(ServerSoftware::Waterdogpe),
            _ => ServerType::from_str(s).map(Self::from),
        }
    }
}

impl<'de> Deserialize<'de> for ServerSoftware {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        FromStr::from_str(&s).map_err(serde::de::Error::custom)
    }
}

impl Display for ServerSoftware {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            serde_json::to_value(self).unwrap().as_str().unwrap()
        )
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum VersionAxis {
    Minecraft,
    Project,
    Bedrock,
}

impl VersionAxis {
    #[inline]
    pub const fn table(self) -> &'static str {
        match self {
            VersionAxis::Minecraft => "minecraft_versions",
            VersionAxis::Project => "project_versions",
            VersionAxis::Bedrock => "bedrock_versions",
        }
    }

    #[inline]
    pub const fn column(self) -> &'static str {
        match self {
            VersionAxis::Minecraft => "version_id",
            VersionAxis::Project => "project_version_id",
            VersionAxis::Bedrock => "bedrock_version_id",
        }
    }

    /// The versions that have a build of the software in `$1`.
    pub const fn versions_sql(self) -> &'static str {
        match self {
            VersionAxis::Minecraft => {
                r#"
                SELECT
                    minecraft_versions.id AS version_name,
                    minecraft_versions.type AS version_type,
                    minecraft_versions.supported AS version_supported,
                    NULL::integer AS version_protocol,
                    minecraft_versions.created AS version_created
                FROM minecraft_versions
                WHERE EXISTS (
                    SELECT 1
                    FROM builds
                    WHERE builds.type = $1 AND NOT builds.retracted AND builds.version_id = minecraft_versions.id
                )
                "#
            }
            VersionAxis::Project => {
                r#"
                SELECT
                    builds.project_version_id AS version_name,
                    'RELEASE'::version_type AS version_type,
                    ROW_NUMBER() OVER (ORDER BY MIN(builds.created) DESC, builds.project_version_id DESC) = 1 AS version_supported,
                    NULL::integer AS version_protocol,
                    MIN(builds.created) AS version_created
                FROM builds
                WHERE builds.type = $1 AND NOT builds.retracted AND builds.project_version_id IS NOT NULL
                GROUP BY builds.project_version_id
                "#
            }
            VersionAxis::Bedrock => {
                r#"
                SELECT
                    bedrock_versions.id AS version_name,
                    bedrock_versions.type AS version_type,
                    ROW_NUMBER() OVER (PARTITION BY bedrock_versions.type ORDER BY bedrock_versions.created DESC, bedrock_versions.id DESC) = 1 AS version_supported,
                    bedrock_versions.protocol AS version_protocol,
                    bedrock_versions.created AS version_created
                FROM bedrock_versions
                WHERE EXISTS (
                    SELECT 1
                    FROM builds
                    WHERE builds.type = $1 AND NOT builds.retracted AND builds.bedrock_version_id = bedrock_versions.id
                )
                "#
            }
        }
    }
}

impl ServerType {
    #[inline]
    pub fn unknown(r#type: &str) -> crate::response::DisplayError<'static> {
        crate::response::DisplayError::new(format!("Unknown server type: `{type}`"))
            .with_status(axum::http::StatusCode::BAD_REQUEST)
    }

    #[inline]
    pub fn as_str(self) -> &'static str {
        match self {
            ServerType::Vanilla => "VANILLA",
            ServerType::Paper => "PAPER",
            ServerType::Pufferfish => "PUFFERFISH",
            ServerType::Spigot => "SPIGOT",
            ServerType::Folia => "FOLIA",
            ServerType::Purpur => "PURPUR",
            ServerType::Waterfall => "WATERFALL",
            ServerType::Velocity => "VELOCITY",
            ServerType::Fabric => "FABRIC",
            ServerType::Bungeecord => "BUNGEECORD",
            ServerType::Quilt => "QUILT",
            ServerType::Forge => "FORGE",
            ServerType::Neoforge => "NEOFORGE",
            ServerType::Mohist => "MOHIST",
            ServerType::Arclight => "ARCLIGHT",
            ServerType::Sponge => "SPONGE",
            ServerType::Leaves => "LEAVES",
            ServerType::Canvas => "CANVAS",
            ServerType::Aspaper => "ASPAPER",
            ServerType::LegacyFabric => "LEGACY_FABRIC",
            ServerType::LoohpLimbo => "LOOHP_LIMBO",
            ServerType::Nanolimbo => "NANOLIMBO",
            ServerType::Divinemc => "DIVINEMC",
            ServerType::Magma => "MAGMA",
            ServerType::Leaf => "LEAF",
            ServerType::VelocityCtd => "VELOCITY_CTD",
            ServerType::Youer => "YOUER",
            ServerType::Pluto => "PLUTO",
        }
    }

    #[inline]
    pub async fn all(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        env: &crate::env::Env,
    ) -> Result<IndexMap<ServerType, ServerTypeInfo>, anyhow::Error> {
        cache
            .cached("types::all", 1800, || async {
                let data = sqlx::query(
                    r#"
                    SELECT
                        builds.type AS type,
                        COUNT(*) AS builds,
                        COUNT(DISTINCT version_id) AS versions_minecraft,
                        COUNT(DISTINCT project_version_id) AS versions_project
                    FROM builds
                    WHERE builds.type = ANY($1)
                    GROUP BY type
                    "#,
                )
                .bind(&V3_TYPES[..])
                .fetch_all(database.read())
                .await?;

                let mut types = IndexMap::new();
                for row in data {
                    let r#type: ServerType = row.try_get("type")?;

                    types.insert(
                        r#type,
                        ServerTypeInfo {
                            builds: row.try_get("builds")?,
                            versions: ServerTypeVersions {
                                minecraft: row.try_get("versions_minecraft")?,
                                project: row.try_get("versions_project")?,
                            },
                            ..r#type.infos(env).clone()
                        },
                    );
                }

                Ok::<_, anyhow::Error>(types)
            })
            .await
    }

    #[inline]
    pub fn extract<'a>(
        data: &'a IndexMap<ServerType, ServerTypeInfo>,
        types: &[ServerType],
    ) -> IndexMap<ServerType, &'a ServerTypeInfo> {
        let mut result = IndexMap::new();

        for r#type in types {
            if let Some(info) = data.get(r#type) {
                result.insert(*r#type, info);
            }
        }

        result
    }

    #[inline]
    pub fn infos(self, env: &crate::env::Env) -> &'static ServerTypeInfo {
        ServerSoftware::from(self).infos(env)
    }
}

impl ServerSoftware {
    #[inline]
    pub const fn version_axis(self) -> VersionAxis {
        match self {
            ServerSoftware::Velocity
            | ServerSoftware::Nanolimbo
            | ServerSoftware::VelocityCtd
            | ServerSoftware::Geyser
            | ServerSoftware::Waterdogpe => VersionAxis::Project,
            ServerSoftware::Bedrock
            | ServerSoftware::Powernukkitx
            | ServerSoftware::Pocketmine
            | ServerSoftware::Nukkit
            | ServerSoftware::Powernukkit
            | ServerSoftware::Endstone
            | ServerSoftware::Allay
            | ServerSoftware::Lumi
            | ServerSoftware::Betteraltay
            | ServerSoftware::Altay => VersionAxis::Bedrock,
            _ => VersionAxis::Minecraft,
        }
    }

    #[inline]
    pub const fn kind(self) -> ServerSoftwareKind {
        match self {
            ServerSoftware::Waterfall
            | ServerSoftware::Velocity
            | ServerSoftware::Bungeecord
            | ServerSoftware::VelocityCtd => ServerSoftwareKind::Proxy,
            ServerSoftware::Geyser | ServerSoftware::Waterdogpe => ServerSoftwareKind::ProxyBedrock,
            ServerSoftware::LoohpLimbo | ServerSoftware::Nanolimbo => ServerSoftwareKind::Limbo,
            ServerSoftware::Bedrock
            | ServerSoftware::Powernukkitx
            | ServerSoftware::Pocketmine
            | ServerSoftware::Nukkit
            | ServerSoftware::Powernukkit
            | ServerSoftware::Endstone
            | ServerSoftware::Allay
            | ServerSoftware::Lumi
            | ServerSoftware::Betteraltay
            | ServerSoftware::Altay => ServerSoftwareKind::ServerBedrock,
            _ => ServerSoftwareKind::Server,
        }
    }

    #[inline]
    pub const fn runtime(self) -> ServerSoftwareRuntime {
        match self {
            ServerSoftware::Bedrock => ServerSoftwareRuntime::Native,
            ServerSoftware::Pocketmine | ServerSoftware::Betteraltay | ServerSoftware::Altay => {
                ServerSoftwareRuntime::Php
            }
            ServerSoftware::Endstone => ServerSoftwareRuntime::Python,
            _ => ServerSoftwareRuntime::Java,
        }
    }

    /// The name that the database and the request statistics know the software by.
    #[inline]
    pub fn type_name(self) -> String {
        self.to_string().to_uppercase()
    }

    #[inline]
    pub async fn all(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        env: &crate::env::Env,
    ) -> Result<Vec<ApiServerSoftwareV4>, anyhow::Error> {
        cache
            .cached("types::all::v4", 1800, || async {
                let data = sqlx::query(
                    r#"
                    SELECT
                        builds.type AS type,
                        COUNT(*) AS builds,
                        COUNT(DISTINCT version_id) AS versions_minecraft,
                        COUNT(DISTINCT project_version_id) AS versions_project,
                        COUNT(DISTINCT bedrock_version_id) AS versions_bedrock
                    FROM builds
                    WHERE builds.type = ANY($1) AND NOT builds.retracted
                    GROUP BY type
                    ORDER BY ARRAY_POSITION($1, builds.type)
                    "#,
                )
                .bind(&V4_SOFTWARE[..])
                .fetch_all(database.read())
                .await?;

                data.into_iter()
                    .map(|row| {
                        let software: ServerSoftware = row.try_get("type")?;
                        let infos = software.infos(env);

                        Ok::<_, anyhow::Error>(ApiServerSoftwareV4 {
                            id: software,
                            name: infos.name.clone(),
                            icon: ["avif", "webp", "png"]
                                .map(|extension| {
                                    compact_str::format_compact!(
                                        "{}/icons/{}.{extension}",
                                        env.s3_url,
                                        software
                                    )
                                })
                                .into(),
                            color: infos.color.clone(),
                            homepage: infos.homepage.clone(),
                            deprecated: infos.deprecated,
                            experimental: infos.experimental,
                            kind: software.kind(),
                            runtime: software.runtime(),
                            description: infos.description.clone(),
                            builds: row.try_get::<i64, _>("builds")? as u64,
                            versions: ApiServerSoftwareVersionsV4 {
                                minecraft: row.try_get::<i64, _>("versions_minecraft")? as u64,
                                project: row.try_get::<i64, _>("versions_project")? as u64,
                                bedrock: row.try_get::<i64, _>("versions_bedrock")? as u64,
                            },
                        })
                    })
                    .try_collect_vec()
            })
            .await
    }

    #[inline]
    pub fn infos(self, env: &crate::env::Env) -> &'static ServerTypeInfo {
        TYPE_INFOS
            .get_or_init(|| default_type_infos(env))
            .get(&self)
            .unwrap()
    }
}

static TYPE_INFOS: OnceLock<IndexMap<ServerSoftware, ServerTypeInfo>> = OnceLock::new();

fn default_type_infos(env: &crate::env::Env) -> IndexMap<ServerSoftware, ServerTypeInfo> {
    IndexMap::from([
        (
            ServerSoftware::Vanilla,
            ServerTypeInfo {
                name: "Vanilla".into(),
                icon: compact_str::format_compact!("{}/icons/vanilla.png", env.s3_url),
                color: "#3B2A22".into(),
                homepage: "https://www.minecraft.net/en-us/download/server".into(),
                deprecated: false,
                experimental: false,
                description: "The official Minecraft server software.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Paper,
            ServerTypeInfo {
                name: "Paper".into(),
                icon: compact_str::format_compact!("{}/icons/paper.png", env.s3_url),
                color: "#444444".into(),
                homepage: "https://papermc.io/software/paper".into(),
                deprecated: false,
                experimental: false,
                description: "Paper is a Minecraft game server based on Spigot, designed to greatly improve performance and offer more advanced features and API.".into(),
                categories: vec!["plugins".into()],
                compatibility: vec!["paper".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Pufferfish,
            ServerTypeInfo {
                name: "Pufferfish".into(),
                icon: compact_str::format_compact!("{}/icons/pufferfish.png", env.s3_url),
                color: "#FFA647".into(),
                homepage: "https://pufferfish.host/downloads".into(),
                deprecated: true,
                experimental: false,
                description: "A fork of Paper that aims to be even more performant.".into(),
                categories: vec!["plugins".into()],
                compatibility: vec!["paper".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Spigot,
            ServerTypeInfo {
                name: "Spigot".into(),
                icon: compact_str::format_compact!("{}/icons/spigot.png", env.s3_url),
                color: "#F7CF0D".into(),
                homepage: "https://www.spigotmc.org".into(),
                deprecated: false,
                experimental: false,
                description: "A high performance fork of the Bukkit Minecraft Server.".into(),
                categories: vec!["plugins".into()],
                compatibility: vec!["spigot".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Folia,
            ServerTypeInfo {
                name: "Folia".into(),
                icon: compact_str::format_compact!("{}/icons/folia.png", env.s3_url),
                color: "#3CC5D2".into(),
                homepage: "https://papermc.io/software/folia".into(),
                deprecated: false,
                experimental: false,
                description: "Folia is a fork of Paper that adds regionized multithreading to the server.".into(),
                categories: vec!["plugins".into()],
                compatibility: vec!["folia".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Purpur,
            ServerTypeInfo {
                name: "Purpur".into(),
                icon: compact_str::format_compact!("{}/icons/purpur.png", env.s3_url),
                color: "#C92BFF".into(),
                homepage: "https://purpurmc.org".into(),
                deprecated: false,
                experimental: false,
                description: "Purpur is a drop-in replacement for Paper servers designed for configurability, new fun and exciting gameplay features.".into(),
                categories: vec!["plugins".into()],
                compatibility: vec!["paper".into(), "purpur".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Waterfall,
            ServerTypeInfo {
                name: "Waterfall".into(),
                icon: compact_str::format_compact!("{}/icons/waterfall.png", env.s3_url),
                color: "#193CB2".into(),
                homepage: "https://papermc.io/software/waterfall".into(),
                deprecated: true,
                experimental: false,
                description: "Waterfall is the BungeeCord fork that aims to improve performance and stability.".into(),
                categories: vec!["plugins".into(), "proxy".into()],
                compatibility: vec!["bungeecord".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Velocity,
            ServerTypeInfo {
                name: "Velocity".into(),
                icon: compact_str::format_compact!("{}/icons/velocity.png", env.s3_url),
                color: "#1BBAE0".into(),
                homepage: "https://papermc.io/software/velocity".into(),
                deprecated: false,
                experimental: false,
                description: "A modern, high performance, extensible Minecraft proxy server.".into(),
                categories: vec!["plugins".into(), "proxy".into()],
                compatibility: vec!["velocity".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Fabric,
            ServerTypeInfo {
                name: "Fabric".into(),
                icon: compact_str::format_compact!("{}/icons/fabric.png", env.s3_url),
                color: "#C6BBA5".into(),
                homepage: "https://fabricmc.net".into(),
                deprecated: false,
                experimental: false,
                description: "A lightweight and modular Minecraft server software.".into(),
                categories: vec!["modded".into()],
                compatibility: vec!["fabric".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Bungeecord,
            ServerTypeInfo {
                name: "BungeeCord".into(),
                icon: compact_str::format_compact!("{}/icons/bungeecord.png", env.s3_url),
                color: "#D4B451".into(),
                homepage: "https://www.spigotmc.org/wiki/bungeecord-installation".into(),
                deprecated: false,
                experimental: false,
                description: "A proxy server software for Minecraft.".into(),
                categories: vec!["plugins".into(), "proxy".into()],
                compatibility: vec!["bungeecord".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Quilt,
            ServerTypeInfo {
                name: "Quilt".into(),
                icon: compact_str::format_compact!("{}/icons/quilt.png", env.s3_url),
                color: "#9722FF".into(),
                homepage: "https://quiltmc.org".into(),
                deprecated: false,
                experimental: true,
                description: "The Quilt project is an open-source, community-driven modding toolchain designed for Minecraft.".into(),
                categories: vec!["modded".into()],
                compatibility: vec!["fabric".into(), "quilt".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Forge,
            ServerTypeInfo {
                name: "Forge".into(),
                icon: compact_str::format_compact!("{}/icons/forge.png", env.s3_url),
                color: "#DFA86A".into(),
                homepage: "https://files.minecraftforge.net/net/minecraftforge/forge".into(),
                deprecated: false,
                experimental: false,
                description: "The original Minecraft modding platform.".into(),
                categories: vec!["modded".into()],
                compatibility: vec!["forge".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Neoforge,
            ServerTypeInfo {
                name: "NeoForge".into(),
                icon: compact_str::format_compact!("{}/icons/neoforge.png", env.s3_url),
                color: "#D7742F".into(),
                homepage: "https://neoforged.net".into(),
                deprecated: false,
                experimental: false,
                description: "NeoForge is a free, open-source, community-oriented modding API for Minecraft.".into(),
                categories: vec!["modded".into()],
                compatibility: vec!["neoforge".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Mohist,
            ServerTypeInfo {
                name: "Mohist".into(),
                icon: compact_str::format_compact!("{}/icons/mohist.png", env.s3_url),
                color: "#2A3294".into(),
                homepage: "https://mohistmc.com/software/mohist".into(),
                deprecated: false,
                experimental: false,
                description: "A variation of Forge/NeoForge that allows loading Spigot plugins next to mods.".into(),
                categories: vec!["modded".into(), "plugins".into()],
                compatibility: vec!["forge".into(), "neoforge".into(), "spigot".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Arclight,
            ServerTypeInfo {
                name: "Arclight".into(),
                icon: compact_str::format_compact!("{}/icons/arclight.png", env.s3_url),
                color: "#F4FDE5".into(),
                homepage: "https://github.com/IzzelAliz/Arclight".into(),
                deprecated: false,
                experimental: false,
                description: "A Bukkit server implementation utilizing Mixins for modding support.".into(),
                categories: vec!["modded".into(), "plugins".into()],
                compatibility: vec!["fabric".into(), "spigot".into(), "paper".into(), "forge".into(), "neoforge".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Sponge,
            ServerTypeInfo {
                name: "Sponge".into(),
                icon: compact_str::format_compact!("{}/icons/sponge.png", env.s3_url),
                color: "#F7CF0D".into(),
                homepage: "https://www.spongepowered.org".into(),
                deprecated: false,
                experimental: false,
                description: "A modding platform for Minecraft.".into(),
                categories: vec!["modded".into()],
                compatibility: vec!["sponge".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Leaves,
            ServerTypeInfo {
                name: "Leaves".into(),
                icon: compact_str::format_compact!("{}/icons/leaves.png", env.s3_url),
                color: "#40794F".into(),
                homepage: "https://leavesmc.org/software/leaves".into(),
                deprecated: false,
                experimental: false,
                description: "Leaves is a Minecraft game server based on Paper, aimed at repairing broken vanilla properties.".into(),
                categories: vec!["plugins".into()],
                compatibility: vec!["paper".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Canvas,
            ServerTypeInfo {
                name: "Canvas".into(),
                icon: compact_str::format_compact!("{}/icons/canvas.png", env.s3_url),
                color: "#3D11AE".into(),
                homepage: "https://canvasmc.io".into(),
                deprecated: false,
                experimental: false,
                description: "A fork of Folia that aims to be more performant and have better APIs.".into(),
                categories: vec!["plugins".into()],
                compatibility: vec!["folia".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Aspaper,
            ServerTypeInfo {
                name: "ASPaper".into(),
                icon: compact_str::format_compact!("{}/icons/aspaper.png", env.s3_url),
                color: "#FF821C".into(),
                homepage: "https://github.com/InfernalSuite/AdvancedSlimePaper".into(),
                deprecated: false,
                experimental: false,
                description: "Advanced Slime Paper is a fork of Paper implementing the Slime Region Format developed by Hypixel.".into(),
                categories: vec!["plugins".into()],
                compatibility: vec!["paper".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::LegacyFabric,
            ServerTypeInfo {
                name: "Legacy Fabric".into(),
                icon: compact_str::format_compact!("{}/icons/legacy_fabric.png", env.s3_url),
                color: "#4903AA".into(),
                homepage: "https://legacyfabric.net".into(),
                deprecated: false,
                experimental: false,
                description: "Legacy Fabric is a project based on the Fabric Project, with the main priority to keep parity with upstream for older versions.".into(),
                categories: vec!["modded".into()],
                compatibility: vec!["fabric".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::LoohpLimbo,
            ServerTypeInfo {
                name: "LooHP Limbo".into(),
                icon: compact_str::format_compact!("{}/icons/loohp_limbo.png", env.s3_url),
                color: "#93ACFF".into(),
                homepage: "https://github.com/LOOHP/Limbo".into(),
                deprecated: false,
                experimental: false,
                description: "Standalone Limbo Minecraft Server.".into(),
                categories: vec!["limbo".into()],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Nanolimbo,
            ServerTypeInfo {
                name: "NanoLimbo".into(),
                icon: compact_str::format_compact!("{}/icons/nanolimbo.png", env.s3_url),
                color: "#AEAEAE".into(),
                homepage: "https://github.com/Nan1t/NanoLimbo".into(),
                deprecated: false,
                experimental: false,
                description: "A lightweight Limbo Minecraft Server, written in Java with Netty. Maximum simplicity with a minimum number of sent and processed packets.".into(),
                categories: vec!["limbo".into()],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Divinemc,
            ServerTypeInfo {
                name: "DivineMC".into(),
                icon: compact_str::format_compact!("{}/icons/divinemc.png", env.s3_url),
                color: "#F3D9A4".into(),
                homepage: "https://bxteam.org/downloads/divinemc".into(),
                deprecated: false,
                experimental: false,
                description: "DivineMC is a multi-functional fork of Purpur, which focuses on the flexibility of your server and its optimization.".into(),
                categories: vec!["plugins".into()],
                compatibility: vec!["paper".into(), "purpur".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Magma,
            ServerTypeInfo {
                name: "Magma".into(),
                icon: compact_str::format_compact!("{}/icons/magma.png", env.s3_url),
                color: "#FE974E".into(),
                homepage: "https://magmafoundation.org".into(),
                deprecated: true,
                experimental: false,
                description: "Magma is the ultimate Minecraft server software that combines the power of NeoForge mods and Bukkit plugins in one experience.".into(),
                categories: vec!["plugins".into(), "modded".into()],
                compatibility: vec!["spigot".into(), "neoforge".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Leaf,
            ServerTypeInfo {
                name: "Leaf".into(),
                icon: compact_str::format_compact!("{}/icons/leaf.png", env.s3_url),
                color: "#65BE75".into(),
                homepage: "https://www.leafmc.one".into(),
                deprecated: false,
                experimental: false,
                description: "A Paper fork aimed to find balance between performance, vanilla and stability.".into(),
                categories: vec!["plugins".into()],
                compatibility: vec!["paper".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::VelocityCtd,
            ServerTypeInfo {
                name: "Velocity-CTD".into(),
                icon: compact_str::format_compact!("{}/icons/velocity_ctd.png", env.s3_url),
                color: "#054EC4".into(),
                homepage: "https://github.com/GemstoneGG/Velocity-CTD".into(),
                deprecated: false,
                experimental: false,
                description: "A fork of Velocity with various optimizations, commands, and more!".into(),
                categories: vec!["plugins".into(), "proxy".into()],
                compatibility: vec!["velocity".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Youer,
            ServerTypeInfo {
                name: "Youer".into(),
                icon: compact_str::format_compact!("{}/icons/youer.png", env.s3_url),
                color: "#2A3294".into(),
                homepage: "https://mohistmc.com/software/youer".into(),
                deprecated: false,
                experimental: false,
                description: "A NeoForge hybrid server implementing the Paper/Purpur API, allowing plugins to be loaded next to mods.".into(),
                categories: vec!["modded".into(), "plugins".into()],
                compatibility: vec!["neoforge".into(), "paper".into(), "purpur".into(), "spigot".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Pluto,
            ServerTypeInfo {
                name: "Pluto".into(),
                icon: compact_str::format_compact!("{}/icons/pluto.png", env.s3_url),
                color: "#D2642D".into(),
                homepage: "https://github.com/Yive/Pluto".into(),
                deprecated: false,
                experimental: false,
                description: "Fork of Pufferfish/Paper with some optimisation and feature patches.".into(),
                categories: vec!["plugins".into()],
                compatibility: vec!["paper".into()],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Bedrock,
            ServerTypeInfo {
                name: "Bedrock".into(),
                icon: compact_str::format_compact!("{}/icons/bedrock.png", env.s3_url),
                color: "#909090".into(),
                homepage: "https://www.minecraft.net/en-us/download/server/bedrock".into(),
                deprecated: false,
                experimental: false,
                description: "The official Minecraft: Bedrock Edition server software.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Powernukkitx,
            ServerTypeInfo {
                name: "PowerNukkitX".into(),
                icon: compact_str::format_compact!("{}/icons/powernukkitx.png", env.s3_url),
                color: "#5865F2".into(),
                homepage: "https://powernukkitx.org".into(),
                deprecated: false,
                experimental: false,
                description: "A Minecraft: Bedrock Edition server written in Java with vanilla features and a plugin API.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Pocketmine,
            ServerTypeInfo {
                name: "PocketMine-MP".into(),
                icon: compact_str::format_compact!("{}/icons/pocketmine.png", env.s3_url),
                color: "#E8A33D".into(),
                homepage: "https://axolotl-pm.org".into(),
                deprecated: false,
                experimental: false,
                description: "A Minecraft: Bedrock Edition server written in PHP with a plugin API, builds after 5.44.3 come from the Axolotl-PM fork.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Nukkit,
            ServerTypeInfo {
                name: "Nukkit".into(),
                icon: compact_str::format_compact!("{}/icons/nukkit.png", env.s3_url),
                color: "#D0142D".into(),
                homepage: "https://github.com/CloudburstMC/Nukkit".into(),
                deprecated: false,
                experimental: false,
                description: "A Minecraft: Bedrock Edition server written in Java with a plugin API.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Powernukkit,
            ServerTypeInfo {
                name: "PowerNukkit".into(),
                icon: compact_str::format_compact!("{}/icons/powernukkit.png", env.s3_url),
                color: "#3FA0F5".into(),
                homepage: "https://github.com/PowerNukkit/PowerNukkit".into(),
                deprecated: true,
                experimental: false,
                description: "Fork of Nukkit with more vanilla features, builds before 1.5.2.1-PN are vulnerable to Log4Shell.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Endstone,
            ServerTypeInfo {
                name: "Endstone".into(),
                icon: compact_str::format_compact!("{}/icons/endstone.png", env.s3_url),
                color: "#DDDFA5".into(),
                homepage: "https://endstone.dev".into(),
                deprecated: false,
                experimental: false,
                description: "Plugin API for the official Minecraft: Bedrock Edition server with support for Python and C++ plugins.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Allay,
            ServerTypeInfo {
                name: "Allay".into(),
                icon: compact_str::format_compact!("{}/icons/allay.png", env.s3_url),
                color: "#5B8DEF".into(),
                homepage: "https://docs.allaymc.org".into(),
                deprecated: false,
                experimental: false,
                description: "A Minecraft: Bedrock Edition server written in Java with a plugin API. Each build supports several game versions and is listed under the newest one.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Lumi,
            ServerTypeInfo {
                name: "Lumi".into(),
                icon: compact_str::format_compact!("{}/icons/lumi.png", env.s3_url),
                color: "#A070FF".into(),
                homepage: "https://docs.lumi.su".into(),
                deprecated: false,
                experimental: false,
                description: "Fork of Nukkit-MOT for Minecraft: Bedrock Edition with more vanilla features and support for many game versions.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Betteraltay,
            ServerTypeInfo {
                name: "BetterAltay".into(),
                icon: compact_str::format_compact!("{}/icons/betteraltay.png", env.s3_url),
                color: "#C8924A".into(),
                homepage: "https://github.com/BetterAltayBedrock/BetterAltay".into(),
                deprecated: false,
                experimental: false,
                description: "Fork of PocketMine-MP 3 for current Minecraft: Bedrock Edition versions with more vanilla features.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Altay,
            ServerTypeInfo {
                name: "Altay".into(),
                icon: compact_str::format_compact!("{}/icons/altay.png", env.s3_url),
                color: "#55555F".into(),
                homepage: "https://github.com/altayofficial/Altay".into(),
                deprecated: false,
                experimental: false,
                description: "Fork of PocketMine-MP 5 for Minecraft: Bedrock Edition.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Geyser,
            ServerTypeInfo {
                name: "Geyser".into(),
                icon: compact_str::format_compact!("{}/icons/geyser.png", env.s3_url),
                color: "#2BA8E0".into(),
                homepage: "https://geysermc.org".into(),
                deprecated: false,
                experimental: false,
                description: "Standalone proxy that lets Minecraft: Bedrock Edition players join Java Edition servers.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
        (
            ServerSoftware::Waterdogpe,
            ServerTypeInfo {
                name: "WaterdogPE".into(),
                icon: compact_str::format_compact!("{}/icons/waterdogpe.png", env.s3_url),
                color: "#0A9BFF".into(),
                homepage: "https://github.com/WaterdogPE/WaterdogPE".into(),
                deprecated: false,
                experimental: false,
                description: "Proxy that connects multiple Minecraft: Bedrock Edition servers.".into(),
                categories: vec![],
                compatibility: vec![],
                builds: 0,
                versions: ServerTypeVersions {
                    minecraft: 0,
                    project: 0,
                },
            },
        ),
    ])
}
