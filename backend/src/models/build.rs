use super::{
    BaseModel,
    artifact::{ApiBuildArtifactV4, ArtifactArch, ArtifactLibc, ArtifactOs, ArtifactPlatform},
    r#type::{ServerSoftware, ServerType, V3_TYPES, V4_SOFTWARE, VersionAxis},
    version::VersionType,
};
use crate::prelude::IteratorExtension;
use garde::Validate;
use serde::{Deserialize, Serialize};
use sqlx::{Row, postgres::PgRow, prelude::Type};
use std::collections::BTreeMap;
use utoipa::ToSchema;

#[derive(ToSchema, Serialize, Deserialize, Type, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
#[schema(rename_all = "lowercase")]
#[sqlx(type_name = "build_channel", rename_all = "UPPERCASE")]
pub enum BuildChannel {
    Recommended,
    Stable,
    Beta,
    Alpha,
    Experimental,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
#[serde(tag = "type")]
pub enum InstallationStep {
    #[serde(rename = "download")]
    Download(#[schema(inline)] InstallationStepDownload),
    #[serde(rename = "unzip")]
    Unzip(#[schema(inline)] InstallationStepUnzip),
    #[serde(rename = "remove")]
    Remove(#[schema(inline)] InstallationStepRemove),
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct InstallationStepDownload {
    pub url: compact_str::CompactString,
    pub file: compact_str::CompactString,
    pub size: u64,
}
#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct InstallationStepUnzip {
    pub file: compact_str::CompactString,
    pub location: compact_str::CompactString,
}
#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct InstallationStepRemove {
    pub location: compact_str::CompactString,
}

#[derive(ToSchema, Serialize, Deserialize)]
pub struct BuildConfig {
    pub config_uuid: uuid::Uuid,
    pub value_uuid: uuid::Uuid,

    pub location: compact_str::CompactString,
    pub r#type: ServerType,
    pub format: super::config::Format,
    pub value: String,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct Build {
    pub id: i32,
    pub uuid: uuid::Uuid,

    #[serde(rename(serialize = "versionId"), alias = "versionId")]
    #[schema(rename = "versionId", example = "1.17.1")]
    pub version_id: Option<compact_str::CompactString>,
    #[serde(rename(serialize = "projectVersionId"), alias = "projectVersionId")]
    #[schema(rename = "projectVersionId")]
    pub project_version_id: Option<compact_str::CompactString>,

    pub r#type: ServerType,
    pub experimental: bool,

    pub name: compact_str::CompactString,
    #[serde(rename(serialize = "buildNumber"), alias = "buildNumber")]
    #[schema(rename = "buildNumber")]
    pub build_number: i32,
    pub java: Option<i16>,
    #[serde(rename(serialize = "jarUrl"), alias = "jarUrl")]
    #[schema(rename = "jarUrl")]
    pub jar_url: Option<compact_str::CompactString>,
    #[serde(rename(serialize = "jarSize"), alias = "jarSize")]
    #[schema(rename = "jarSize")]
    pub jar_size: Option<i32>,
    #[serde(rename(serialize = "zipUrl"), alias = "zipUrl")]
    #[schema(rename = "zipUrl")]
    pub zip_url: Option<compact_str::CompactString>,
    #[serde(rename(serialize = "zipSize"), alias = "zipSize")]
    #[schema(rename = "zipSize")]
    pub zip_size: Option<i32>,

    pub installation: Vec<Vec<InstallationStep>>,
    pub changes: Vec<compact_str::CompactString>,

    #[serde(serialize_with = "crate::serialize::datetime_option")]
    pub created: Option<jiff::civil::DateTime>,
}

impl BaseModel for Build {
    fn columns(
        prefix: Option<&str>,
        table: Option<&str>,
    ) -> BTreeMap<compact_str::CompactString, compact_str::CompactString> {
        let table = table.unwrap_or("builds");

        BTreeMap::from([
            (
                compact_str::format_compact!("{table}.id"),
                compact_str::format_compact!("{}id", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.uuid"),
                compact_str::format_compact!("{}uuid", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.version_id"),
                compact_str::format_compact!("{}version_id", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.project_version_id"),
                compact_str::format_compact!("{}project_version_id", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.type"),
                compact_str::format_compact!("{}type", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("({table}.channel NOT IN ('STABLE', 'RECOMMENDED'))"),
                compact_str::format_compact!("{}experimental", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.name"),
                compact_str::format_compact!("{}name", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.build_number"),
                compact_str::format_compact!("{}build_number", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!(
                    "NULLIF((SELECT (build_artifacts.runtime->>'version')::smallint FROM build_artifacts WHERE build_artifacts.build_id = {table}.id AND build_artifacts.os IS NULL), (SELECT minecraft_versions.java FROM minecraft_versions WHERE minecraft_versions.id = {table}.version_id))"
                ),
                compact_str::format_compact!("{}java", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.jar_url"),
                compact_str::format_compact!("{}jar_url", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.jar_size"),
                compact_str::format_compact!("{}jar_size", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.zip_url"),
                compact_str::format_compact!("{}zip_url", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.zip_size"),
                compact_str::format_compact!("{}zip_size", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!(
                    "(SELECT build_artifacts.installation FROM build_artifacts WHERE build_artifacts.build_id = {table}.id AND build_artifacts.os IS NULL)"
                ),
                compact_str::format_compact!("{}installation", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.changes"),
                compact_str::format_compact!("{}changes", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.created"),
                compact_str::format_compact!("{}created", prefix.unwrap_or_default()),
            ),
        ])
    }

    fn map(prefix: Option<&str>, row: &PgRow) -> Result<Self, anyhow::Error> {
        let prefix = prefix.unwrap_or_default();

        Ok(Self {
            id: row.try_get(compact_str::format_compact!("{prefix}id").as_str())?,
            uuid: row.try_get(compact_str::format_compact!("{prefix}uuid").as_str())?,
            version_id: row
                .try_get(compact_str::format_compact!("{prefix}version_id").as_str())
                .ok(),
            project_version_id: row
                .try_get(compact_str::format_compact!("{prefix}project_version_id").as_str())
                .ok(),
            r#type: row.try_get(compact_str::format_compact!("{prefix}type").as_str())?,
            experimental: row
                .try_get(compact_str::format_compact!("{prefix}experimental").as_str())?,
            name: row.try_get(compact_str::format_compact!("{prefix}name").as_str())?,
            build_number: row
                .try_get(compact_str::format_compact!("{prefix}build_number").as_str())?,
            java: row.try_get(compact_str::format_compact!("{prefix}java").as_str())?,
            jar_url: row.try_get(compact_str::format_compact!("{prefix}jar_url").as_str())?,
            jar_size: row.try_get(compact_str::format_compact!("{prefix}jar_size").as_str())?,
            zip_url: row.try_get(compact_str::format_compact!("{prefix}zip_url").as_str())?,
            zip_size: row.try_get(compact_str::format_compact!("{prefix}zip_size").as_str())?,
            installation: serde_json::from_value(
                row.try_get(compact_str::format_compact!("{prefix}installation").as_str())?,
            )?,
            changes: serde_json::from_value(
                row.try_get(compact_str::format_compact!("{prefix}changes").as_str())?,
            )?,
            created: row
                .try_get::<Option<jiff_sqlx::DateTime>, _>(
                    compact_str::format_compact!("{prefix}created").as_str(),
                )?
                .map(jiff_sqlx::DateTime::to_jiff),
        })
    }
}

impl Build {
    #[inline]
    pub fn installation_size(&self) -> u64 {
        self.installation
            .iter()
            .flat_map(|step| step.iter())
            .filter_map(|step| match step {
                InstallationStep::Download(step) => Some(step.size),
                _ => None,
            })
            .sum()
    }

    /// Builds the query that resolves a build together with the latest build of its version, `source` is
    /// everything after `FROM` including a `WHERE`, `$2` has to be bound to [`V3_TYPES`].
    ///
    /// e.g. ``lookup_sql("builds WHERE builds.id = $1::int")``
    pub fn lookup_sql(source: &str) -> String {
        format!(
            r#"
            WITH spec_build AS (
                SELECT {}
                FROM {}
                    AND builds.type = ANY($2)
                ORDER BY builds.sort DESC, builds.id DESC
                LIMIT 1
            ),

            filtered_builds AS (
                SELECT b.id, b.sort, b.created
                FROM builds b
                INNER JOIN spec_build sb ON
                    sb.id = b.id
                    OR (b.version_id = COALESCE(sb.version_id, sb.project_version_id) AND sb.type = b.type)
                    OR (b.version_id IS NULL AND b.project_version_id = COALESCE(sb.version_id, sb.project_version_id) AND sb.type = b.type)
                WHERE b.type <> 'ARCLIGHT'
                    OR split_part(sb.project_version_id, '-', -1) = split_part(b.project_version_id, '-', -1)
                    OR split_part(sb.project_version_id, '-', -1) NOT IN ('forge', 'neoforge', 'fabric')
            ),

            build_count AS (
                SELECT
                    (
                        SELECT count(*) FROM builds
                        WHERE version_id = (SELECT COALESCE(version_id, project_version_id) FROM spec_build)
                            AND type = (SELECT type FROM spec_build)
                    ) + (
                        SELECT count(*) FROM builds
                        WHERE version_id IS NULL
                            AND project_version_id = (SELECT COALESCE(version_id, project_version_id) FROM spec_build)
                            AND type = (SELECT type FROM spec_build)
                    ) AS count
            )

            SELECT
                *,
                0 AS build_count,
                now()::timestamp as version2_created,
                'RELEASE'::version_type AS version_type,
                false AS version_supported,
                0 AS version_java,
                now()::timestamp AS version_created
            FROM spec_build

            UNION ALL

            SELECT
                x.*,
                CASE WHEN mv.type <> 'RELEASE' THEN 'SNAPSHOT' ELSE mv.type END AS version_type,
                mv.supported AS version_supported,
                mv.java AS version_java,
                mv.created AS version_created
            FROM (
                SELECT
                    {},
                    (SELECT count FROM build_count) AS build_count,
                    fb.version2_created
                FROM (
                    SELECT id, min(created) OVER () AS version2_created
                    FROM filtered_builds
                    ORDER BY sort DESC, id DESC
                    LIMIT 1
                ) fb
                INNER JOIN builds b ON b.id = fb.id
            ) x
            LEFT JOIN minecraft_versions mv ON mv.id = x.version_id
            "#,
            Self::columns_sql(None, None),
            source,
            Self::columns_sql(None, Some("b"))
        )
    }

    pub async fn by_identifier(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        identifier: &str,
    ) -> Result<Option<(Self, Self, super::version::MinifiedVersion)>, anyhow::Error> {
        let hash = hash_column(identifier);

        if hash.is_none() {
            if let Ok(id) = identifier.parse::<i32>() {
                if id < 1 {
                    return Ok(None);
                }
            } else if identifier.parse::<uuid::Uuid>().is_err() {
                return Ok(None);
            }
        }

        if hash.is_some() && !identifier.chars().all(|char| char.is_ascii_hexdigit()) {
            return Ok(None);
        }

        let identifier = &identifier.to_ascii_lowercase();

        cache.cached(&format!("build::identifier::{identifier}"), 3600, || async {
            let query = sqlx::query(sqlx::AssertSqlSafe(Self::lookup_sql(
                &if let Some(hash) = hash {
                    compact_str::format_compact!("build_hashes INNER JOIN builds ON builds.id = build_hashes.build_id WHERE {hash} = decode($1, 'hex')")
                } else if identifier.parse::<uuid::Uuid>().is_ok() {
                    compact_str::format_compact!("builds WHERE uuid = $1::uuid")
                } else {
                    "builds WHERE builds.id = $1::int".into()
                },
            )))
            .bind(identifier)
            .bind(&V3_TYPES[..])
            .fetch_all(database.read())
            .await?;

            if query.len() != 2 {
                return Ok(None);
            }

            let build = Self::map(None, &query[0])?;
            let fallback = super::version::MinifiedVersion {
                id: query[1]
                    .try_get("version_id")
                    .unwrap_or_else(|_| query[1].get("project_version_id")),
                r#type: query[1].try_get("version_type").unwrap_or(VersionType::Release),
                supported: query[1].try_get("version_supported").unwrap_or(true),
                java: query[1].try_get("version_java").unwrap_or(21),
                builds: query[1].try_get("build_count").unwrap_or(0),
                created: query[1]
                    .try_get::<jiff_sqlx::DateTime, _>("version_created")
                    .or_else(|_| query[1].try_get::<jiff_sqlx::DateTime, _>("version2_created"))
                    .map(jiff_sqlx::DateTime::to_jiff)
                    .unwrap_or(jiff::civil::datetime(1970, 1, 1, 0, 0, 0, 0)),
            };
            let version = super::version::Version::minified(database, cache, &build)
                .await?
                .unwrap_or(fallback);

            Ok::<_, anyhow::Error>(Some((build, Self::map(None, &query[1])?, version)))
        })
        .await
    }

    pub async fn by_build_number(
        database: &crate::database::Database,
        r#type: ServerType,
        version_location: &str,
        version_id: &str,
        build_number: Option<i32>,
    ) -> Result<Option<Self>, anyhow::Error> {
        let data = sqlx::query(sqlx::AssertSqlSafe(format!(
            r#"
            SELECT {}
            FROM builds
            WHERE
                {} = $1
                AND type = $2
                {}
            ORDER BY sort DESC, id DESC
            "#,
            Self::columns_sql(None, None),
            version_location,
            if build_number.is_some() {
                "AND build_number = $3"
            } else {
                ""
            }
        )))
        .bind(version_id)
        .bind(r#type)
        .bind(build_number)
        .fetch_optional(database.read())
        .await?;

        data.map(|row| Self::map(None, &row)).transpose()
    }

    pub async fn configs(
        &self,
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
    ) -> Result<Vec<BuildConfig>, anyhow::Error> {
        cache
            .cached(&format!("build_configs::{}", self.id), 3600, || async {
                let rows = sqlx::query(
                    r#"
                    SELECT
                        config_values.uuid AS value_uuid,
                        configs.uuid AS config_uuid,
                        configs.type AS type,
                        configs.format AS format,
                        configs.location AS location,
                        config_values.value AS value
                    FROM config_values
                    INNER JOIN build_configs ON build_configs.config_value_id = config_values.id
                    INNER JOIN configs ON configs.id = config_values.config_id
                    WHERE build_configs.build_id = $1 AND configs.type = ANY($2)
                    ORDER BY configs.id ASC
                    "#,
                )
                .bind(self.id)
                .bind(&super::config::V3_CONFIG_TYPES[..])
                .fetch_all(database.read())
                .await?;

                let mut configs = Vec::new();

                for row in rows {
                    configs.push(BuildConfig {
                        value_uuid: row.try_get("value_uuid")?,
                        config_uuid: row.try_get("config_uuid")?,
                        location: row.try_get("location")?,
                        r#type: row.try_get("type")?,
                        format: row.try_get("format")?,
                        value: row.try_get("value")?,
                    });
                }

                Ok::<_, sqlx::Error>(configs)
            })
            .await
    }

    pub async fn all_by_version(
        database: &crate::database::Database,
        r#type: ServerType,
        version_location: &str,
        version_id: &str,
    ) -> Result<Vec<Self>, anyhow::Error> {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            r#"
            SELECT {}
            FROM builds
            WHERE
                {} = $1
                AND type = $2
            ORDER BY sort DESC, id DESC
            "#,
            Self::columns_sql(None, None),
            version_location
        )))
        .bind(version_id)
        .bind(r#type)
        .fetch_all(database.read())
        .await?
        .into_iter()
        .map(|row| Self::map(None, &row))
        .try_collect_vec()
    }

    pub async fn all_by_version_with_pagination(
        database: &crate::database::Database,
        r#type: ServerType,
        version_location: &str,
        version_id: &str,
        page: i64,
        per_page: i64,
        search: Option<&str>,
    ) -> Result<crate::models::Pagination<Self>, anyhow::Error> {
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            r#"
            SELECT {}, COUNT(*) OVER() AS total_count
            FROM builds
            WHERE
                {} = $1
                AND type = $2
                AND ($5 IS NULL OR name ILIKE '%' || $5 || '%')
            ORDER BY sort DESC, id DESC
            LIMIT $3 OFFSET $4
            "#,
            Self::columns_sql(None, None),
            version_location
        )))
        .bind(version_id)
        .bind(r#type)
        .bind(per_page)
        .bind((page - 1) * per_page)
        .bind(search)
        .fetch_all(database.read())
        .await?;

        let total = match rows.first() {
            Some(row) => row.try_get("total_count")?,
            None if page > 1 => {
                sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                    r#"
                    SELECT COUNT(*)
                    FROM builds
                    WHERE
                        {} = $1
                        AND type = $2
                        AND ($3::text IS NULL OR name ILIKE '%' || $3 || '%')
                    "#,
                    version_location
                )))
                .bind(version_id)
                .bind(r#type)
                .bind(search)
                .fetch_one(database.read())
                .await?
            }
            None => 0,
        };

        Ok(super::Pagination {
            total,
            per_page,
            page,
            data: rows
                .into_iter()
                .map(|row| Self::map(None, &row))
                .try_collect_vec()?,
        })
    }

    pub fn into_api_v3(self) -> ApiBuildV3 {
        ApiBuildV3 {
            uuid: self.uuid,
            version_id: self.version_id,
            project_version_id: self.project_version_id,
            r#type: self.r#type,
            experimental: self.experimental,
            name: self.name,
            java: self.java.map(|java| java as u16),
            installation: self.installation,
            changes: self.changes,
            created: self.created.map(crate::utils::utc_timestamp),
        }
    }
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "BuildV3")]
pub struct ApiBuildV3 {
    pub uuid: uuid::Uuid,
    pub version_id: Option<compact_str::CompactString>,
    pub project_version_id: Option<compact_str::CompactString>,

    pub r#type: ServerType,
    pub experimental: bool,

    pub name: compact_str::CompactString,
    pub java: Option<u16>,

    pub installation: Vec<Vec<InstallationStep>>,
    pub changes: Vec<compact_str::CompactString>,

    #[serde(serialize_with = "crate::serialize::timestamp_option")]
    pub created: Option<jiff::Timestamp>,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
#[schema(title = "BuildV4")]
pub struct ApiBuildV4 {
    pub uuid: uuid::Uuid,
    pub version_id: Option<compact_str::CompactString>,
    pub project_version_id: Option<compact_str::CompactString>,
    pub bedrock_version_id: Option<compact_str::CompactString>,

    pub software: ServerSoftware,
    pub channel: BuildChannel,

    pub name: compact_str::CompactString,

    pub artifacts: Vec<ApiBuildArtifactV4>,
    pub changes: Vec<compact_str::CompactString>,

    #[serde(serialize_with = "crate::serialize::timestamp_option")]
    pub created: Option<jiff::Timestamp>,
}

impl BaseModel for ApiBuildV4 {
    fn columns(
        prefix: Option<&str>,
        table: Option<&str>,
    ) -> BTreeMap<compact_str::CompactString, compact_str::CompactString> {
        let table = table.unwrap_or("builds");

        BTreeMap::from([
            (
                compact_str::format_compact!("{table}.uuid"),
                compact_str::format_compact!("{}uuid", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.version_id"),
                compact_str::format_compact!("{}version_id", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.project_version_id"),
                compact_str::format_compact!("{}project_version_id", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.bedrock_version_id"),
                compact_str::format_compact!("{}bedrock_version_id", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.type"),
                compact_str::format_compact!("{}type", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.channel"),
                compact_str::format_compact!("{}channel", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.name"),
                compact_str::format_compact!("{}name", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.changes"),
                compact_str::format_compact!("{}changes", prefix.unwrap_or_default()),
            ),
            (
                compact_str::format_compact!("{table}.created"),
                compact_str::format_compact!("{}created", prefix.unwrap_or_default()),
            ),
            (
                ApiBuildArtifactV4::aggregate_sql(table),
                compact_str::format_compact!("{}artifacts", prefix.unwrap_or_default()),
            ),
        ])
    }

    fn map(prefix: Option<&str>, row: &PgRow) -> Result<Self, anyhow::Error> {
        let prefix = prefix.unwrap_or_default();

        Ok(Self {
            uuid: row.try_get(compact_str::format_compact!("{prefix}uuid").as_str())?,
            version_id: row.try_get(compact_str::format_compact!("{prefix}version_id").as_str())?,
            project_version_id: row
                .try_get(compact_str::format_compact!("{prefix}project_version_id").as_str())?,
            bedrock_version_id: row
                .try_get(compact_str::format_compact!("{prefix}bedrock_version_id").as_str())?,
            software: row.try_get(compact_str::format_compact!("{prefix}type").as_str())?,
            channel: row.try_get(compact_str::format_compact!("{prefix}channel").as_str())?,
            name: row.try_get(compact_str::format_compact!("{prefix}name").as_str())?,
            artifacts: serde_json::from_value(
                row.try_get(compact_str::format_compact!("{prefix}artifacts").as_str())?,
            )?,
            changes: serde_json::from_value(
                row.try_get(compact_str::format_compact!("{prefix}changes").as_str())?,
            )?,
            created: row
                .try_get::<Option<jiff_sqlx::DateTime>, _>(
                    compact_str::format_compact!("{prefix}created").as_str(),
                )?
                .map(|created| crate::utils::utc_timestamp(created.to_jiff())),
        })
    }
}

impl ApiBuildV4 {
    pub async fn all_by_version_with_pagination(
        database: &crate::database::Database,
        software: ServerSoftware,
        version_id: &str,
        filter: &ApiBuildFilterV4,
        page: i64,
        per_page: i64,
        search: Option<&str>,
    ) -> Result<super::Pagination<Self>, anyhow::Error> {
        let version_column = software.version_axis().column();

        let rows = filter
            .bind(
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    r#"
                    SELECT {}, COUNT(*) OVER() AS total_count
                    FROM builds
                    WHERE
                        {}
                        AND builds.{version_column} = $7
                        AND ($8::text IS NULL OR builds.name ILIKE '%' || $8 || '%')
                    ORDER BY builds.sort DESC, builds.id DESC
                    LIMIT $9 OFFSET $10
                    "#,
                    Self::columns_sql(None, None),
                    ApiBuildFilterV4::SQL,
                ))),
                software,
            )
            .bind(version_id)
            .bind(search)
            .bind(per_page)
            .bind((page - 1) * per_page)
            .fetch_all(database.read())
            .await?;

        let total = match rows.first() {
            Some(row) => row.try_get("total_count")?,
            None if page > 1 => filter
                .bind(
                    sqlx::query(sqlx::AssertSqlSafe(format!(
                        r#"
                        SELECT COUNT(*) AS total_count
                        FROM builds
                        WHERE
                            {}
                            AND builds.{version_column} = $7
                            AND ($8::text IS NULL OR builds.name ILIKE '%' || $8 || '%')
                        "#,
                        ApiBuildFilterV4::SQL,
                    ))),
                    software,
                )
                .bind(version_id)
                .bind(search)
                .fetch_one(database.read())
                .await?
                .try_get("total_count")?,
            None => 0,
        };

        Ok(super::Pagination {
            total,
            per_page,
            page,
            data: rows
                .into_iter()
                .map(|row| Self::map(None, &row).map(|build| filter.apply(build)))
                .try_collect_vec()?,
        })
    }

    pub async fn latest_by_version(
        database: &crate::database::Database,
        software: ServerSoftware,
        version_id: &str,
        filter: &ApiBuildFilterV4,
    ) -> Result<Option<Self>, anyhow::Error> {
        let version_column = software.version_axis().column();

        let row = filter
            .bind(
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    r#"
                    SELECT {}
                    FROM builds
                    WHERE
                        {}
                        AND builds.{version_column} = $7
                    ORDER BY builds.sort DESC, builds.id DESC
                    LIMIT 1
                    "#,
                    Self::columns_sql(None, None),
                    ApiBuildFilterV4::SQL,
                ))),
                software,
            )
            .bind(version_id)
            .fetch_optional(database.read())
            .await?;

        row.map(|row| Self::map(None, &row).map(|build| filter.apply(build)))
            .transpose()
    }

    /// Finds a build by its uuid or the hash of one of its files, also when it is retracted.
    ///
    /// A hash leaves only the artifact that it belongs to.
    pub async fn by_identifier(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        identifier: &str,
    ) -> Result<Option<Self>, anyhow::Error> {
        let identifier = &identifier.to_ascii_lowercase();

        if let Some(column) = hash_column(identifier) {
            if !identifier.chars().all(|char| char.is_ascii_hexdigit()) {
                return Ok(None);
            }

            return cache
                .cached(&format!("build::{identifier}::v4"), 900, || async {
                    let row = sqlx::query(sqlx::AssertSqlSafe(format!(
                        r#"
                        SELECT
                            {},
                            CASE WHEN build_hashes.artifact_id IS NOT NULL THEN (
                                SELECT COUNT(*)
                                FROM build_artifacts
                                WHERE
                                    build_artifacts.build_id = builds.id
                                    AND build_artifacts.id < build_hashes.artifact_id
                            ) END AS artifact_index
                        FROM build_hashes
                        INNER JOIN builds ON builds.id = build_hashes.build_id
                        WHERE build_hashes.{column} = DECODE($1, 'hex') AND builds.type = ANY($2)
                        ORDER BY builds.retracted, builds.sort DESC, builds.id DESC
                        LIMIT 1
                        "#,
                        Self::columns_sql(None, None),
                    )))
                    .bind(identifier)
                    .bind(&V4_SOFTWARE[..])
                    .fetch_optional(database.read())
                    .await?;

                    let Some(row) = row else {
                        return Ok(None);
                    };

                    let mut build = Self::map(None, &row)?;
                    if let Some(index) = row.try_get::<Option<i64>, _>("artifact_index")? {
                        build.artifacts = vec![build.artifacts.swap_remove(index as usize)];
                    }

                    Ok::<_, anyhow::Error>(Some(build))
                })
                .await;
        }

        let Ok(uuid) = identifier.parse::<uuid::Uuid>() else {
            return Ok(None);
        };

        cache
            .cached(&format!("build::{uuid}::v4"), 900, || async {
                let row = sqlx::query(sqlx::AssertSqlSafe(format!(
                    r#"
                    SELECT {}
                    FROM builds
                    WHERE builds.uuid = $1 AND builds.type = ANY($2)
                    "#,
                    Self::columns_sql(None, None),
                )))
                .bind(uuid)
                .bind(&V4_SOFTWARE[..])
                .fetch_optional(database.read())
                .await?;

                row.map(|row| Self::map(None, &row)).transpose()
            })
            .await
    }

    /// What the request statistics store about a lookup of this build.
    pub fn lookup_data(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "lookup",
            "build": {
                "type": self.software.type_name(),
                "versionId": self.version_id,
                "projectVersionId": self.project_version_id,
                "bedrockVersionId": self.bedrock_version_id,
            }
        })
    }

    pub fn version(&self) -> Option<&str> {
        match self.software.version_axis() {
            VersionAxis::Minecraft => self.version_id.as_deref(),
            VersionAxis::Project => self.project_version_id.as_deref(),
            VersionAxis::Bedrock => self.bedrock_version_id.as_deref(),
        }
    }

    /// The newest build of the same version and variant.
    pub async fn latest(
        &self,
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
    ) -> Result<Option<Self>, anyhow::Error> {
        cache
            .cached(
                &format!("build::{}::latest::v4", self.uuid),
                900,
                || async {
                    let version_column = self.software.version_axis().column();

                    let row = sqlx::query(sqlx::AssertSqlSafe(format!(
                        r#"
                        SELECT {}
                        FROM builds
                        WHERE
                            builds.type = $1
                            AND NOT builds.retracted
                            AND builds.{version_column} = $2
                            AND builds.variant IS NOT DISTINCT FROM (SELECT b.variant FROM builds b WHERE b.uuid = $3)
                        ORDER BY builds.sort DESC, builds.id DESC
                        LIMIT 1
                        "#,
                        Self::columns_sql(None, None),
                    )))
                    .bind(self.software)
                    .bind(self.version())
                    .bind(self.uuid)
                    .fetch_optional(database.read())
                    .await?;

                    row.map(|row| Self::map(None, &row)).transpose()
                },
            )
            .await
    }

    pub async fn configs(
        &self,
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
    ) -> Result<Vec<ApiBuildConfigV4>, anyhow::Error> {
        cache
            .cached(
                &format!("build_configs::{}::v4", self.uuid),
                3600,
                || async {
                    let rows = sqlx::query(
                        r#"
                        SELECT
                            config_values.uuid AS value_uuid,
                            configs.uuid AS config_uuid,
                            configs.type AS type,
                            configs.format AS format,
                            configs.location AS location,
                            config_values.value AS value
                        FROM builds
                        INNER JOIN build_configs ON build_configs.build_id = builds.id
                        INNER JOIN config_values ON config_values.id = build_configs.config_value_id
                        INNER JOIN configs ON configs.id = config_values.config_id
                        WHERE builds.uuid = $1 AND configs.type = ANY($2)
                        ORDER BY configs.id ASC
                        "#,
                    )
                    .bind(self.uuid)
                    .bind(&V4_SOFTWARE[..])
                    .fetch_all(database.read())
                    .await?;

                    rows.into_iter()
                        .map(|row| {
                            Ok::<_, anyhow::Error>(ApiBuildConfigV4 {
                                value_uuid: row.try_get("value_uuid")?,
                                config_uuid: row.try_get("config_uuid")?,
                                location: row.try_get("location")?,
                                software: row.try_get("type")?,
                                format: row.try_get("format")?,
                                value: row.try_get("value")?,
                            })
                        })
                        .try_collect_vec()
                },
            )
            .await
    }
}

/// The column of `build_hashes` that the hash belongs to, by its length.
fn hash_column(hash: &str) -> Option<&'static str> {
    match hash.len() {
        32 => Some("md5"),
        40 => Some("sha1"),
        56 => Some("sha224"),
        64 => Some("sha256"),
        96 => Some("sha384"),
        128 => Some("sha512"),
        _ => None,
    }
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "BuildConfigV4")]
pub struct ApiBuildConfigV4 {
    pub config_uuid: uuid::Uuid,
    pub value_uuid: uuid::Uuid,

    pub location: compact_str::CompactString,
    pub software: ServerSoftware,
    pub format: super::config::ApiFormatV4,
    pub value: String,
}

#[derive(ToSchema, Validate, Deserialize)]
pub struct ApiBuildFilterV4 {
    #[garde(skip)]
    #[serde(default)]
    pub channel: Vec<BuildChannel>,

    #[garde(skip)]
    pub os: Option<ArtifactOs>,
    #[garde(skip)]
    pub arch: Option<ArtifactArch>,
    #[garde(custom(requires(self.os == Some(ArtifactOs::Linux), "os=linux")))]
    pub libc: Option<ArtifactLibc>,
    #[garde(
        range(min = 1, max = 4),
        custom(requires(self.arch == Some(ArtifactArch::Amd64), "arch=amd64"))
    )]
    pub cpu_level: Option<i16>,
}

fn requires<T>(
    satisfied: bool,
    requirement: &str,
) -> impl FnOnce(&Option<T>, &()) -> garde::Result {
    move |value, _| {
        if value.is_some() && !satisfied {
            return Err(garde::Error::new(format!("requires {requirement}")));
        }

        Ok(())
    }
}

impl ApiBuildFilterV4 {
    /// The conditions on `builds`, they use the parameters `$1` to `$6` which [`Self::bind`] sets.
    pub const SQL: &str = r#"
        builds.type = $1
        AND NOT builds.retracted
        AND (CARDINALITY($2) = 0 OR builds.channel = ANY($2))
        AND (
            ($3 IS NULL AND $4 IS NULL)
            OR EXISTS (
                SELECT 1
                FROM build_artifacts
                WHERE
                    build_artifacts.build_id = builds.id
                    AND (build_artifacts.os IS NULL OR $3 IS NULL OR build_artifacts.os = $3)
                    AND (build_artifacts.arch IS NULL OR $4 IS NULL OR build_artifacts.arch = $4)
                    AND (build_artifacts.libc IS NULL OR $5 IS NULL OR build_artifacts.libc = $5)
                    AND (build_artifacts.cpu_level IS NULL OR $6 IS NULL OR build_artifacts.cpu_level <= $6)
            )
        )
    "#;

    pub fn bind<'q>(
        &'q self,
        query: sqlx::query::Query<'q, sqlx::Postgres, sqlx::postgres::PgArguments>,
        software: ServerSoftware,
    ) -> sqlx::query::Query<'q, sqlx::Postgres, sqlx::postgres::PgArguments> {
        query
            .bind(software)
            .bind(&self.channel)
            .bind(self.os)
            .bind(self.arch)
            .bind(self.libc)
            .bind(self.cpu_level)
    }

    pub fn cache_key(&self) -> Result<String, serde_json::Error> {
        let mut channel = self.channel.clone();
        channel.sort_unstable_by_key(|channel| *channel as u8);
        channel.dedup();

        serde_json::to_string(&(channel, self.os, self.arch, self.libc, self.cpu_level))
    }

    fn matches(&self, platform: &ArtifactPlatform) -> bool {
        self.os.is_none_or(|os| platform.os == os)
            && self.arch.is_none_or(|arch| platform.arch == arch)
            && self
                .libc
                .is_none_or(|libc| platform.libc.is_none_or(|other| other == libc))
            && self
                .cpu_level
                .is_none_or(|level| platform.cpu_level.is_none_or(|other| other <= level))
    }

    /// The artifact that makes the most of `cpu_level`, or that runs on the most CPUs without it.
    pub fn best_artifact<'a>(
        &self,
        artifacts: &'a [ApiBuildArtifactV4],
    ) -> Option<&'a ApiBuildArtifactV4> {
        artifacts
            .iter()
            .filter(|artifact| {
                artifact
                    .platform
                    .as_ref()
                    .is_none_or(|platform| self.matches(platform))
            })
            .min_by_key(|artifact| {
                let level = artifact
                    .platform
                    .as_ref()
                    .and_then(|platform| platform.cpu_level)
                    .unwrap_or(1);

                if self.cpu_level.is_some() {
                    -level
                } else {
                    level
                }
            })
    }

    fn apply(&self, mut build: ApiBuildV4) -> ApiBuildV4 {
        build.artifacts.retain(|artifact| {
            artifact
                .platform
                .as_ref()
                .is_none_or(|platform| self.matches(platform))
        });

        build
    }
}
