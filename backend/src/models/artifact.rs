use super::{BaseModel, build::InstallationStep};
use crate::prelude::IteratorExtension;
use serde::{Deserialize, Serialize};
use sqlx::{Row, postgres::PgRow, prelude::Type};
use std::collections::BTreeMap;
use utoipa::ToSchema;

#[derive(ToSchema, Serialize, Deserialize, Type, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "UPPERCASE")]
#[schema(rename_all = "UPPERCASE")]
#[sqlx(type_name = "artifact_os", rename_all = "UPPERCASE")]
pub enum ArtifactOs {
    Linux,
    Windows,
    Macos,
    Android,
}

#[derive(ToSchema, Serialize, Deserialize, Type, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "UPPERCASE")]
#[schema(rename_all = "UPPERCASE")]
#[sqlx(type_name = "artifact_arch", rename_all = "UPPERCASE")]
pub enum ArtifactArch {
    Amd64,
    Arm64,
}

#[derive(ToSchema, Serialize, Deserialize, Type, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "UPPERCASE")]
#[schema(rename_all = "UPPERCASE")]
#[sqlx(type_name = "artifact_libc", rename_all = "UPPERCASE")]
pub enum ArtifactLibc {
    Glibc,
    Musl,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ArtifactPlatform {
    pub os: ArtifactOs,
    pub arch: ArtifactArch,
    pub libc: Option<ArtifactLibc>,
    pub cpu_level: Option<i16>,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
#[serde(tag = "type")]
pub enum ArtifactRuntime {
    #[serde(rename = "java")]
    Java(#[schema(inline)] ArtifactRuntimeJava),
    #[serde(rename = "native")]
    Native(#[schema(inline)] ArtifactRuntimeNative),
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ArtifactRuntimeJava {
    pub version: Option<i16>,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ArtifactRuntimeNative {
    pub min_glibc: Option<compact_str::CompactString>,
    pub required_libs: Option<Vec<compact_str::CompactString>>,
    pub needs_network: Option<bool>,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ArtifactLaunch {
    pub args: Vec<compact_str::CompactString>,
    pub env: Option<BTreeMap<compact_str::CompactString, compact_str::CompactString>>,
    pub verified: bool,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct BuildArtifact {
    pub id: i32,
    pub build_id: i32,

    pub platform: Option<ArtifactPlatform>,
    pub redistributable: bool,

    pub installation: Vec<Vec<InstallationStep>>,
    pub launch: Option<ArtifactLaunch>,
    pub runtime: ArtifactRuntime,
}

impl BaseModel for BuildArtifact {
    fn columns(
        prefix: Option<&str>,
        table: Option<&str>,
    ) -> BTreeMap<compact_str::CompactString, compact_str::CompactString> {
        let table = table.unwrap_or("build_artifacts");

        BTreeMap::from([
            (
                compact_str::format_compact!("{table}.id"),
                compact_str::format_compact!("{}id", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.build_id"),
                compact_str::format_compact!("{}build_id", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.os"),
                compact_str::format_compact!("{}os", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.arch"),
                compact_str::format_compact!("{}arch", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.libc"),
                compact_str::format_compact!("{}libc", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.cpu_level"),
                compact_str::format_compact!("{}cpu_level", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.redistributable"),
                compact_str::format_compact!("{}redistributable", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.installation"),
                compact_str::format_compact!("{}installation", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.launch"),
                compact_str::format_compact!("{}launch", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.runtime"),
                compact_str::format_compact!("{}runtime", prefix.unwrap_or_default()),
            ),
        ])
    }

    fn map(prefix: Option<&str>, row: &PgRow) -> Result<Self, anyhow::Error> {
        let prefix = prefix.unwrap_or_default();

        Ok(Self {
            id: row.try_get(compact_str::format_compact!("{prefix}id").as_str())?,
            build_id: row.try_get(compact_str::format_compact!("{prefix}build_id").as_str())?,
            platform: match row.try_get(compact_str::format_compact!("{prefix}os").as_str())? {
                Some(os) => Some(ArtifactPlatform {
                    os,
                    arch: row.try_get(compact_str::format_compact!("{prefix}arch").as_str())?,
                    libc: row.try_get(compact_str::format_compact!("{prefix}libc").as_str())?,
                    cpu_level: row
                        .try_get(compact_str::format_compact!("{prefix}cpu_level").as_str())?,
                }),
                None => None,
            },
            redistributable: row
                .try_get(compact_str::format_compact!("{prefix}redistributable").as_str())?,
            installation: serde_json::from_value(
                row.try_get(compact_str::format_compact!("{prefix}installation").as_str())?,
            )?,
            launch: row
                .try_get::<Option<serde_json::Value>, _>(
                    compact_str::format_compact!("{prefix}launch").as_str(),
                )?
                .map(serde_json::from_value)
                .transpose()?,
            runtime: serde_json::from_value(
                row.try_get(compact_str::format_compact!("{prefix}runtime").as_str())?,
            )?,
        })
    }
}

impl BuildArtifact {
    pub async fn all_by_build(
        database: &crate::database::Database,
        build_id: i32,
    ) -> Result<Vec<Self>, anyhow::Error> {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            r#"
            SELECT {}
            FROM build_artifacts
            WHERE build_artifacts.build_id = $1
            ORDER BY build_artifacts.id ASC
            "#,
            Self::columns_sql(None, None)
        )))
        .bind(build_id)
        .fetch_all(database.read())
        .await?
        .into_iter()
        .map(|row| Self::map(None, &row))
        .try_collect_vec()
    }
}
