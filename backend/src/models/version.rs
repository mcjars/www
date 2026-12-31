use super::{
    BaseModel,
    build::{ApiBuildFilterV4, ApiBuildV4, Build},
    r#type::{ServerSoftware, ServerType, V3_TYPES, VersionAxis},
};
use crate::prelude::IteratorExtension;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use sqlx::{Row, prelude::Type};
use utoipa::ToSchema;

#[derive(ToSchema, Serialize, Deserialize, Type)]
#[serde(rename_all = "UPPERCASE")]
#[schema(rename_all = "UPPERCASE")]
#[sqlx(type_name = "version_type", rename_all = "UPPERCASE")]
pub enum VersionType {
    Release,
    Snapshot,
}

#[derive(ToSchema, Serialize, Deserialize)]
pub struct MinifiedVersion {
    pub id: compact_str::CompactString,

    pub r#type: VersionType,
    pub supported: bool,
    pub java: i32,

    pub builds: i64,

    #[serde(serialize_with = "crate::serialize::datetime")]
    pub created: jiff::civil::DateTime,
}

impl MinifiedVersion {
    pub fn into_api_v3(self) -> ApiMinifiedVersionV3 {
        ApiMinifiedVersionV3 {
            id: self.id,
            r#type: self.r#type,
            supported: self.supported,
            java: self.java as u16,
            builds: self.builds as u64,
            created: crate::utils::utc_timestamp(self.created),
        }
    }
}

#[derive(ToSchema, Serialize, Deserialize)]
pub struct MinifiedVersionStats {
    pub r#type: VersionType,
    pub supported: bool,
    pub java: i16,

    #[serde(serialize_with = "crate::serialize::datetime")]
    pub created: jiff::civil::DateTime,
    pub builds: IndexMap<ServerType, i64>,
}

impl MinifiedVersionStats {
    #[inline]
    pub async fn by_id(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        id: &str,
    ) -> Result<Option<Self>, anyhow::Error> {
        cache
            .cached(&format!("version::{id}::stats"), 3600, || async {
                let data = sqlx::query(
                    r#"
                    SELECT
                        builds.type AS type,
                        COUNT(builds.id) AS builds,
                        CASE WHEN minecraft_versions.type <> 'RELEASE' THEN 'SNAPSHOT' ELSE minecraft_versions.type END AS minecraft_version_type,
                        minecraft_versions.created AS minecraft_version_created,
                        minecraft_versions.supported AS minecraft_version_supported,
                        minecraft_versions.java AS minecraft_version_java
                    FROM builds
                    LEFT JOIN minecraft_versions ON minecraft_versions.id = builds.version_id
                    WHERE builds.version_id = $1
                    GROUP BY
                        builds.type,
                        minecraft_versions.type,
                        minecraft_versions.created,
                        minecraft_versions.supported,
                        minecraft_versions.java
                    "#,
                )
                .bind(id)
                .fetch_all(database.read())
                .await?;

                if data.is_empty() {
                    return Ok(None);
                }

                let mut builds = IndexMap::new();
                for r#type in V3_TYPES {
                    builds.insert(
                        r#type,
                        data.iter()
                            .find(|x| x.get::<ServerType, _>("type") == r#type)
                            .map(|x| x.get("builds"))
                            .unwrap_or_default(),
                    );
                }

                Ok::<_, anyhow::Error>(Some(MinifiedVersionStats {
                    r#type: data[0].try_get("minecraft_version_type")?,
                    supported: data[0].try_get("minecraft_version_supported")?,
                    java: data[0].try_get("minecraft_version_java")?,
                    builds,
                    created: data[0]
                        .try_get::<jiff_sqlx::DateTime, _>("minecraft_version_created")?
                        .to_jiff(),
                }))
            })
            .await
    }

    pub fn into_api_v3(self) -> ApiMinifiedVersionStatsV3 {
        ApiMinifiedVersionStatsV3 {
            r#type: self.r#type,
            supported: self.supported,
            java: self.java as u16,
            created: crate::utils::utc_timestamp(self.created),
            builds: self
                .builds
                .into_iter()
                .map(|(k, v)| (k, v as u64))
                .collect(),
        }
    }
}

#[derive(ToSchema, Serialize, Deserialize)]
pub struct Version {
    pub r#type: VersionType,
    pub supported: bool,
    pub java: i16,

    pub builds: i64,

    #[serde(serialize_with = "crate::serialize::datetime")]
    pub created: jiff::civil::DateTime,
    pub latest: super::build::Build,
}

impl Version {
    /// Resolves a type + version to the field name and value that can be used to query builds for that version.
    ///
    /// e.g. ``resolve("VANILLA", "1.17.1") -> Some(("version_id", "1.17.1"))``
    ///
    /// e.g. ``resolve("PAPER", "latest") -> Some(("version_id", "26.1.1"))``
    pub async fn resolve(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        r#type: ServerType,
        id: &str,
    ) -> Result<Option<(compact_str::CompactString, compact_str::CompactString)>, anyhow::Error>
    {
        cache
            .cached(&format!("version_location::{type}::{id}"), 3600, || async {
                if id == "latest" || id == "latest-snapshot" {
                    if ServerSoftware::from(r#type).version_axis() == VersionAxis::Project {
                        let version_id = sqlx::query_scalar(
                            r#"
                                SELECT project_versions.id
                                FROM project_versions
                                INNER JOIN builds ON builds.project_version_id = project_versions.id
                                WHERE builds.type = $1 AND project_versions.type = $1
                                ORDER BY builds.created DESC
                                LIMIT 1
                                "#,
                        )
                        .bind(r#type)
                        .fetch_optional(database.read())
                        .await?;

                        let Some(version_id) = version_id else {
                            return Ok(None);
                        };

                        return Ok(Some(("project_version_id".into(), version_id)));
                    } else {
                        let version_id = sqlx::query_scalar(
                            r#"
                                SELECT minecraft_versions.id
                                FROM minecraft_versions
                                INNER JOIN builds ON builds.version_id = minecraft_versions.id
                                WHERE builds.type = $1 AND minecraft_versions.type = ANY($2)
                                ORDER BY minecraft_versions.created DESC
                                LIMIT 1
                                "#,
                        )
                        .bind(r#type)
                        .bind(if id == "latest-snapshot" {
                            &[VersionType::Snapshot, VersionType::Release][..]
                        } else {
                            &[VersionType::Release][..]
                        })
                        .fetch_optional(database.read())
                        .await?;

                        let Some(version_id) = version_id else {
                            return Ok(None);
                        };

                        return Ok(Some(("version_id".into(), version_id)));
                    }
                }

                let (minecraft, project) = tokio::join!(
                    sqlx::query(
                        r#"
                            SELECT 1
                            FROM minecraft_versions
                            WHERE id = $1
                            LIMIT 1
                            "#
                    )
                    .bind(id)
                    .fetch_optional(database.read()),
                    sqlx::query(
                        r#"
                            SELECT 1
                            FROM project_versions
                            WHERE
                                id = $1
                                AND type = $2
                            LIMIT 1
                            "#
                    )
                    .bind(id)
                    .bind(r#type)
                    .fetch_optional(database.read()),
                );

                Ok::<_, anyhow::Error>(if project.map(|x| x.is_some()).unwrap_or_default() {
                    Some(("project_version_id".into(), id.into()))
                } else if minecraft.map(|x| x.is_some()).unwrap_or_default() {
                    Some(("version_id".into(), id.into()))
                } else {
                    None
                })
            })
            .await
    }

    /// Loads versions with at least one build, newest first.
    async fn fetch(
        database: &crate::database::Database,
        r#type: ServerType,
        page: i64,
        per_page: i64,
        search: Option<&str>,
    ) -> Result<super::Pagination<(compact_str::CompactString, Self)>, anyhow::Error> {
        let version_axis = ServerSoftware::from(r#type).version_axis();
        let column = version_axis.column();

        let versions = if version_axis == VersionAxis::Project {
            r#"
            SELECT
                builds.project_version_id AS version_name,
                'RELEASE'::version_type AS version_type,
                ROW_NUMBER() OVER (ORDER BY MIN(builds.created) DESC, builds.project_version_id DESC) = 1 AS version_supported,
                COALESCE(
                    MAX((build_artifacts.runtime->>'version')::smallint),
                    CASE WHEN MIN(builds.created) >= '2026-07-01' THEN 25 ELSE 21 END
                )::smallint AS version_java,
                MIN(builds.created) AS version_created
            FROM builds
            LEFT JOIN build_artifacts ON build_artifacts.build_id = builds.id AND build_artifacts.os IS NULL
            WHERE builds.type = $1 AND builds.project_version_id IS NOT NULL
            GROUP BY builds.project_version_id
            "#
        } else {
            r#"
            SELECT
                minecraft_versions.id AS version_name,
                CASE WHEN minecraft_versions.type <> 'RELEASE' THEN 'SNAPSHOT' ELSE minecraft_versions.type END AS version_type,
                minecraft_versions.supported AS version_supported,
                minecraft_versions.java AS version_java,
                minecraft_versions.created AS version_created
            FROM minecraft_versions
            WHERE EXISTS (
                SELECT 1
                FROM builds
                WHERE builds.type = $1 AND builds.version_id = minecraft_versions.id
            )
            "#
        };

        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            r#"
            SELECT
                {},
                x.*,
                y.*
            FROM (
                SELECT versions.*, COUNT(*) OVER() AS version_total
                FROM ({versions}) AS versions
                WHERE $2::text IS NULL OR STRPOS(version_name, $2) > 0
                ORDER BY version_created DESC, version_name DESC
                LIMIT $3 OFFSET $4
            ) AS x
            CROSS JOIN LATERAL (
                SELECT
                    COUNT(*) AS version_builds,
                    (ARRAY_AGG(builds.id ORDER BY builds.sort DESC, builds.id DESC))[1] AS version_latest
                FROM builds
                WHERE builds.type = $1 AND builds.{column} = x.version_name
            ) AS y
            INNER JOIN builds ON builds.id = y.version_latest
            ORDER BY x.version_created DESC, x.version_name DESC
            "#,
            Build::columns_sql(None, None)
        )))
        .bind(r#type)
        .bind(search)
        .bind(per_page)
        .bind((page - 1) * per_page)
        .fetch_all(database.read())
        .await?;

        let total = match rows.first() {
            Some(row) => row.try_get("version_total")?,
            None if page > 1 => {
                sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                    r#"
                    SELECT COUNT(*)
                    FROM ({versions}) AS versions
                    WHERE $2::text IS NULL OR STRPOS(version_name, $2) > 0
                    "#
                )))
                .bind(r#type)
                .bind(search)
                .fetch_one(database.read())
                .await?
            }
            None => 0,
        };

        let data = rows
            .into_iter()
            .map(|row| {
                Ok::<_, anyhow::Error>((
                    row.try_get("version_name")?,
                    Version {
                        r#type: row.try_get("version_type")?,
                        supported: row.try_get("version_supported")?,
                        java: row.try_get("version_java")?,
                        builds: row.try_get("version_builds")?,
                        created: row
                            .try_get::<jiff_sqlx::DateTime, _>("version_created")?
                            .to_jiff(),
                        latest: Build::map(None, &row)?,
                    },
                ))
            })
            .try_collect_vec()?;

        Ok(super::Pagination {
            total,
            per_page,
            page,
            data,
        })
    }

    #[inline]
    pub async fn all(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        r#type: ServerType,
    ) -> Result<IndexMap<compact_str::CompactString, Self>, anyhow::Error> {
        cache
            .cached(&format!("versions::{type}"), 1800, || async {
                let versions = Self::fetch(database, r#type, 1, i64::MAX, None).await?;

                Ok::<_, anyhow::Error>(versions.data.into_iter().rev().collect())
            })
            .await
    }

    /// The versions from newest to oldest, unlike [`Self::all`].
    pub async fn all_with_pagination(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        r#type: ServerType,
        page: i64,
        per_page: i64,
        search: Option<&str>,
    ) -> Result<super::Pagination<(compact_str::CompactString, Self)>, anyhow::Error> {
        super::Pagination::cached(
            cache,
            &format!("versions::{type}::{}", search.unwrap_or("")),
            1800,
            page,
            per_page,
            |page, per_page| Self::fetch(database, r#type, page, per_page, search),
        )
        .await
    }

    /// Loads versions with at least one build, newest first.
    async fn fetch_v4(
        database: &crate::database::Database,
        software: ServerSoftware,
        types: &[ApiVersionTypeV4],
        page: i64,
        per_page: i64,
        search: Option<&str>,
    ) -> Result<super::Pagination<ApiVersionV4>, anyhow::Error> {
        let version_axis = software.version_axis();
        let column = version_axis.column();

        let versions = version_axis.versions_sql();

        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            r#"
            SELECT
                {},
                x.*,
                y.*
            FROM (
                SELECT versions.*, COUNT(*) OVER() AS version_total
                FROM ({versions}) AS versions
                WHERE
                    ($2::text IS NULL OR version_name ILIKE '%' || $2 || '%')
                    AND (CARDINALITY($3) = 0 OR version_type = ANY($3))
                ORDER BY version_created DESC, version_name DESC
                LIMIT $4 OFFSET $5
            ) AS x
            CROSS JOIN LATERAL (
                SELECT
                    COUNT(*) AS version_builds,
                    (ARRAY_AGG(builds.id ORDER BY builds.sort DESC, builds.id DESC))[1] AS version_latest
                FROM builds
                WHERE builds.type = $1 AND NOT builds.retracted AND builds.{column} = x.version_name
            ) AS y
            INNER JOIN builds ON builds.id = y.version_latest
            ORDER BY x.version_created DESC, x.version_name DESC
            "#,
            ApiBuildV4::columns_sql(Some("build_"), None)
        )))
        .bind(software)
        .bind(search)
        .bind(types)
        .bind(per_page)
        .bind((page - 1) * per_page)
        .fetch_all(database.read())
        .await?;

        let total = match rows.first() {
            Some(row) => row.try_get("version_total")?,
            None if page > 1 => {
                sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                    r#"
                    SELECT COUNT(*)
                    FROM ({versions}) AS versions
                    WHERE
                        ($2::text IS NULL OR version_name ILIKE '%' || $2 || '%')
                        AND (CARDINALITY($3) = 0 OR version_type = ANY($3))
                    "#
                )))
                .bind(software)
                .bind(search)
                .bind(types)
                .fetch_one(database.read())
                .await?
            }
            None => 0,
        };

        let data = rows
            .into_iter()
            .map(|row| {
                let version = ApiVersionInfoV4::map(&row)?;

                Ok::<_, anyhow::Error>(ApiVersionV4 {
                    id: version.id,
                    r#type: version.r#type,
                    supported: version.supported,
                    protocol: version.protocol,
                    builds: version.builds,
                    created: version.created,
                    latest: ApiBuildV4::map(Some("build_"), &row)?,
                })
            })
            .try_collect_vec()?;

        Ok(super::Pagination {
            total,
            per_page,
            page,
            data,
        })
    }

    pub async fn by_id_v4(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        software: ServerSoftware,
        id: &str,
    ) -> Result<Option<ApiVersionInfoV4>, anyhow::Error> {
        let version_axis = software.version_axis();

        cache
            .cached(&format!("version::{software}::{id}::v4"), 900, || async {
                let row = sqlx::query(sqlx::AssertSqlSafe(format!(
                    r#"
                    SELECT
                        versions.*,
                        (
                            SELECT COUNT(*)
                            FROM builds
                            WHERE builds.type = $1 AND NOT builds.retracted AND builds.{} = $2
                        ) AS version_builds
                    FROM ({}) AS versions
                    WHERE version_name = $2
                    "#,
                    version_axis.column(),
                    version_axis.versions_sql(),
                )))
                .bind(software)
                .bind(id)
                .fetch_optional(database.read())
                .await?;

                row.map(|row| ApiVersionInfoV4::map(&row)).transpose()
            })
            .await
    }

    pub async fn all_v4(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        software: ServerSoftware,
    ) -> Result<Vec<ApiVersionV4>, anyhow::Error> {
        cache
            .cached(&format!("versions::{software}::v4"), 1800, || async {
                let versions = Self::fetch_v4(database, software, &[], 1, i64::MAX, None).await?;

                Ok::<_, anyhow::Error>(versions.data)
            })
            .await
    }

    pub async fn all_v4_with_pagination(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        software: ServerSoftware,
        filter: &ApiVersionFilterV4,
        page: i64,
        per_page: i64,
        search: Option<&str>,
    ) -> Result<super::Pagination<ApiVersionV4>, anyhow::Error> {
        super::Pagination::cached(
            cache,
            &format!(
                "versions::{software}::{}::{}",
                filter.cache_key()?,
                search.unwrap_or("")
            ),
            1800,
            page,
            per_page,
            |page, per_page| {
                Self::fetch_v4(database, software, &filter.r#type, page, per_page, search)
            },
        )
        .await
    }

    pub fn find_v4(
        versions: Vec<ApiVersionV4>,
        software: ServerSoftware,
        id: &str,
    ) -> Option<ApiVersionV4> {
        let mut versions = versions.into_iter();

        match (id, software.version_axis()) {
            ("latest" | "latest-snapshot", VersionAxis::Project) => {
                versions.max_by_key(|version| version.latest.created)
            }
            ("latest", _) => versions.find(|version| version.r#type == ApiVersionTypeV4::Release),
            ("latest-snapshot", _) => versions.find(|version| {
                matches!(
                    version.r#type,
                    ApiVersionTypeV4::Release | ApiVersionTypeV4::Snapshot
                )
            }),
            _ => versions.find(|version| version.id == id),
        }
    }

    /// Resolves a version or alias to the id of an existing version.
    ///
    /// The aliases pick the newest version that has a build matching the filter.
    pub async fn resolve_v4(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        software: ServerSoftware,
        id: &str,
        filter: &ApiBuildFilterV4,
    ) -> Result<Option<compact_str::CompactString>, anyhow::Error> {
        let version_axis = software.version_axis();
        let column = version_axis.column();

        if id != "latest" && id != "latest-snapshot" {
            return cache
                .cached(&format!("version_id::{software}::{id}"), 900, || async {
                    let exists: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                        r#"
                        SELECT EXISTS (
                            SELECT 1
                            FROM builds
                            WHERE type = $1 AND {column} = $2 AND NOT retracted
                        )
                        "#
                    )))
                    .bind(software)
                    .bind(id)
                    .fetch_one(database.read())
                    .await?;

                    Ok::<_, anyhow::Error>(exists.then(|| id.into()))
                })
                .await;
        }

        cache
            .cached(
                &format!("version_alias::{software}::{id}::{}", filter.cache_key()?),
                900,
                || async {
                    let query = if version_axis == VersionAxis::Project {
                        format!(
                            r#"
                            SELECT builds.{column} AS id
                            FROM builds
                            WHERE {} AND builds.{column} IS NOT NULL
                            ORDER BY builds.created DESC
                            LIMIT 1
                            "#,
                            ApiBuildFilterV4::SQL,
                        )
                    } else {
                        let table = version_axis.table();

                        format!(
                            r#"
                            SELECT {table}.id
                            FROM {table}
                            WHERE
                                {table}.type IN ({})
                                AND EXISTS (
                                    SELECT 1
                                    FROM builds
                                    WHERE builds.{column} = {table}.id AND {}
                                )
                            ORDER BY {table}.created DESC, {table}.id DESC
                            LIMIT 1
                            "#,
                            if id == "latest" {
                                "'RELEASE'"
                            } else {
                                "'RELEASE', 'SNAPSHOT'"
                            },
                            ApiBuildFilterV4::SQL,
                        )
                    };

                    let row = filter
                        .bind(sqlx::query(sqlx::AssertSqlSafe(query)), software)
                        .fetch_optional(database.read())
                        .await?;

                    Ok::<_, anyhow::Error>(row.map(|row| row.try_get("id")).transpose()?)
                },
            )
            .await
    }

    pub async fn minified(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        build: &Build,
    ) -> Result<Option<MinifiedVersion>, anyhow::Error> {
        let id = match ServerSoftware::from(build.r#type).version_axis() {
            VersionAxis::Project => build.project_version_id.as_ref(),
            VersionAxis::Minecraft => build.version_id.as_ref(),
            VersionAxis::Bedrock => None,
        };

        let Some(id) = id else {
            return Ok(None);
        };

        let mut versions = Self::all(database, cache, build.r#type).await?;

        Ok(versions.swap_remove(id).map(|version| MinifiedVersion {
            id: id.clone(),
            r#type: version.r#type,
            supported: version.supported,
            java: build.java.unwrap_or(version.java) as i32,
            builds: version.builds,
            created: version.created,
        }))
    }

    pub fn into_api_version_v3(self, id: compact_str::CompactString) -> ApiVersionV3 {
        ApiVersionV3 {
            id,
            r#type: self.r#type,
            supported: self.supported,
            java: self.java as u16,
            builds: self.builds as u64,
            created: crate::utils::utc_timestamp(self.created),
            latest: self.latest.into_api_v3(),
        }
    }
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "MinifiedVersionV3")]
pub struct ApiMinifiedVersionV3 {
    pub id: compact_str::CompactString,

    pub r#type: VersionType,
    pub supported: bool,
    pub java: u16,

    pub builds: u64,

    #[serde(serialize_with = "crate::serialize::timestamp")]
    pub created: jiff::Timestamp,
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "MinifiedVersionStatsV3")]
pub struct ApiMinifiedVersionStatsV3 {
    pub r#type: VersionType,
    pub supported: bool,
    pub java: u16,

    #[serde(serialize_with = "crate::serialize::timestamp")]
    pub created: jiff::Timestamp,
    pub builds: IndexMap<ServerType, u64>,
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "VersionV3")]
pub struct ApiVersionV3 {
    pub id: compact_str::CompactString,

    pub r#type: VersionType,
    pub supported: bool,
    pub java: u16,

    pub builds: u64,

    #[serde(serialize_with = "crate::serialize::timestamp")]
    pub created: jiff::Timestamp,
    pub latest: super::build::ApiBuildV3,
}

#[derive(ToSchema, Serialize, Deserialize, Type, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
#[schema(title = "VersionTypeV4", rename_all = "lowercase")]
#[sqlx(type_name = "version_type", rename_all = "UPPERCASE")]
pub enum ApiVersionTypeV4 {
    Release,
    Snapshot,
    Beta,
    Alpha,
}

#[derive(ToSchema, Deserialize)]
pub struct ApiVersionFilterV4 {
    #[serde(default)]
    pub r#type: Vec<ApiVersionTypeV4>,
}

impl ApiVersionFilterV4 {
    fn cache_key(&self) -> Result<String, serde_json::Error> {
        let mut r#type = self.r#type.clone();
        r#type.sort_unstable_by_key(|r#type| *r#type as u8);
        r#type.dedup();

        serde_json::to_string(&r#type)
    }
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "MinifiedVersionV4")]
pub struct ApiMinifiedVersionV4 {
    #[schema(example = "1.17.1")]
    pub id: compact_str::CompactString,

    pub r#type: ApiVersionTypeV4,
    pub supported: bool,
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "VersionInfoV4")]
pub struct ApiVersionInfoV4 {
    #[schema(example = "1.17.1")]
    pub id: compact_str::CompactString,

    pub r#type: ApiVersionTypeV4,
    pub supported: bool,
    pub protocol: Option<u32>,

    pub builds: u64,

    #[serde(serialize_with = "crate::serialize::timestamp")]
    pub created: jiff::Timestamp,
}

impl ApiVersionInfoV4 {
    fn map(row: &sqlx::postgres::PgRow) -> Result<Self, anyhow::Error> {
        Ok(Self {
            id: row.try_get("version_name")?,
            r#type: row.try_get("version_type")?,
            supported: row.try_get("version_supported")?,
            protocol: row
                .try_get::<Option<i32>, _>("version_protocol")?
                .map(|protocol| protocol as u32),
            builds: row.try_get::<i64, _>("version_builds")? as u64,
            created: crate::utils::utc_timestamp(
                row.try_get::<jiff_sqlx::DateTime, _>("version_created")?
                    .to_jiff(),
            ),
        })
    }
}

#[derive(ToSchema, Serialize, Deserialize)]
#[schema(title = "VersionV4")]
pub struct ApiVersionV4 {
    #[schema(example = "1.17.1")]
    pub id: compact_str::CompactString,

    pub r#type: ApiVersionTypeV4,
    pub supported: bool,
    pub protocol: Option<u32>,

    pub builds: u64,

    #[serde(serialize_with = "crate::serialize::timestamp")]
    pub created: jiff::Timestamp,
    pub latest: ApiBuildV4,
}

impl ApiVersionV4 {
    pub fn into_json(self, fields: &[compact_str::CompactString]) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "type": self.r#type,
            "supported": self.supported,
            "protocol": self.protocol,
            "builds": self.builds,
            "created": self.created,
            "latest": crate::utils::extract_fields(self.latest, fields),
        })
    }
}
