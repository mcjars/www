use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod post {
    use crate::{
        models::{
            BaseModel,
            build::Build,
            config::Format,
            r#type::{ServerType, V3_TYPES},
            version::{MinifiedVersion, Version, VersionType},
        },
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiError, GetData, GetState},
    };
    use axum::{extract::Query, http::StatusCode};
    use indexmap::IndexMap;
    use serde::{Deserialize, Serialize};
    use serde_json::json;
    use sqlx::Row;
    use utoipa::ToSchema;

    #[derive(ToSchema, Deserialize)]
    pub struct Params {
        #[serde(default)]
        fields: String,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    pub struct Hash {
        primary: Option<bool>,
        sha1: Option<String>,
        sha224: Option<String>,
        sha256: Option<String>,
        sha384: Option<String>,
        sha512: Option<String>,
        md5: Option<String>,
    }

    impl Hash {
        #[inline]
        pub fn has_any(&self) -> bool {
            self.sha1.is_some()
                || self.sha224.is_some()
                || self.sha256.is_some()
                || self.sha384.is_some()
                || self.sha512.is_some()
                || self.md5.is_some()
        }

        #[inline]
        pub fn normalize(&mut self) -> bool {
            for (hash, length) in [
                (&mut self.sha1, 40),
                (&mut self.sha224, 56),
                (&mut self.sha256, 64),
                (&mut self.sha384, 96),
                (&mut self.sha512, 128),
                (&mut self.md5, 32),
            ] {
                let Some(hash) = hash else {
                    continue;
                };

                if !crate::utils::is_hex(hash, length) {
                    return false;
                }

                hash.make_ascii_lowercase();
            }

            true
        }
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[schema(rename_all = "camelCase")]
    pub struct BuildSearch {
        id: Option<u32>,
        uuid: Option<uuid::Uuid>,
        r#type: Option<ServerType>,
        version_id: Option<String>,
        project_version_id: Option<String>,
        name: Option<String>,
        build_number: Option<u32>,
        experimental: Option<bool>,
        jar_url: Option<String>,
        jar_size: Option<u32>,
        zip_url: Option<String>,
        zip_size: Option<u32>,

        #[schema(inline)]
        hash: Option<Hash>,
    }

    impl BuildSearch {
        #[inline]
        pub fn has_any(&self) -> bool {
            self.id.is_some()
                || self.uuid.is_some()
                || self.r#type.is_some()
                || self.version_id.is_some()
                || self.project_version_id.is_some()
                || self.name.is_some()
                || self.build_number.is_some()
                || self.experimental.is_some()
                || self.jar_url.is_some()
                || self.jar_size.is_some()
                || self.zip_url.is_some()
                || self.zip_size.is_some()
                || self.hash.as_ref().map(|h| h.has_any()).unwrap_or(false)
        }

        #[inline]
        pub fn normalize(&mut self) -> bool {
            if [self.id, self.build_number, self.jar_size, self.zip_size]
                .into_iter()
                .flatten()
                .any(|value| i32::try_from(value).is_err())
            {
                return false;
            }

            self.hash.as_mut().map(Hash::normalize).unwrap_or(true)
        }
    }

    #[derive(ToSchema, Deserialize)]
    #[serde(untagged)]
    pub enum Payload {
        One(#[schema(inline)] Box<BuildSearch>),
        Many(#[schema(inline)] Vec<BuildSearch>),
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct ConfigValue {
        uuid: uuid::Uuid,
        config_uuid: uuid::Uuid,
        r#type: ServerType,
        format: Format,
        value: String,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    struct BuildResult {
        build: Build,
        latest: Build,
        version: MinifiedVersion,

        #[schema(inline)]
        configs: IndexMap<String, ConfigValue>,
    }

    #[derive(ToSchema, Serialize)]
    struct ResponseOne {
        success: bool,
        build: Build,
        latest: Build,
        version: MinifiedVersion,

        #[schema(inline)]
        configs: IndexMap<String, ConfigValue>,
    }

    #[derive(ToSchema, Serialize)]
    struct ResponseMany {
        success: bool,

        #[schema(inline)]
        builds: Vec<Option<BuildResult>>,
    }

    #[utoipa::path(post, path = "/", responses(
        (status = OK, body = inline(ResponseOne)),
        (status = MULTI_STATUS, body = inline(ResponseMany)),
        (status = PAYLOAD_TOO_LARGE, body = inline(ApiError)),
        (status = NOT_FOUND, body = inline(ApiError)),
    ), request_body = inline(Payload))]
    pub async fn route(
        state: GetState,
        request_data: GetData,
        params: Query<Params>,
        crate::Payload(data): crate::Payload<Payload>,
    ) -> ApiResponseResult {
        let fields = params
            .fields
            .split(',')
            .filter(|f| !f.is_empty())
            .collect::<Vec<_>>();

        match data {
            Payload::One(search) => {
                if let Some(result) = lookup_build(&state.database, &state.cache, *search).await? {
                    *request_data.lock().unwrap() = json!({
                        "type": "lookup",
                        "build": {
                            "id": result.build.id,
                            "type": result.build.r#type,
                            "versionId": result.build.version_id,
                            "projectVersionId": result.build.project_version_id,
                            "buildNumber": result.build.build_number,
                            "java": result.version.java,
                        }
                    });

                    ApiResponse::new_serialized(json!({
                        "success": true,
                        "build": crate::utils::extract_fields(result.build, &fields),
                        "latest": crate::utils::extract_fields(result.latest, &fields),
                        "version": result.version,
                        "configs": result.configs,
                    }))
                    .ok()
                } else {
                    ApiResponse::error("build not found")
                        .with_status(StatusCode::NOT_FOUND)
                        .ok()
                }
            }
            Payload::Many(searches) => {
                if searches.len() > 10 {
                    return ApiResponse::error("you can only search for up to 10 builds at a time")
                        .with_status(StatusCode::PAYLOAD_TOO_LARGE)
                        .ok();
                }

                let mut results = Vec::with_capacity(searches.len());
                for search in searches {
                    results.push(lookup_build(&state.database, &state.cache, search));
                }

                let results = futures_util::future::try_join_all(results).await?;

                if let Some(result) = results.iter().flatten().next() {
                    *request_data.lock().unwrap() = json!({
                        "type": "lookup",
                        "build": {
                            "id": result.build.id,
                            "type": result.build.r#type,
                            "versionId": result.build.version_id,
                            "projectVersionId": result.build.project_version_id,
                            "buildNumber": result.build.build_number,
                            "java": result.version.java,
                        }
                    });
                }

                ApiResponse::new_serialized(json!({
                    "success": true,
                    "builds": results.into_iter().map(|r| {
                        r.map(|result| {
                            json!({
                                "build": crate::utils::extract_fields(result.build, &fields),
                                "latest": crate::utils::extract_fields(result.latest, &fields),
                                "version": result.version,
                                "configs": result.configs,
                            })
                        })
                    }).collect::<Vec<_>>()
                }))
                .ok()
            }
        }
    }

    #[inline]
    async fn lookup_build(
        database: &crate::database::Database,
        cache: &crate::cache::Cache,
        mut search: BuildSearch,
    ) -> Result<Option<BuildResult>, anyhow::Error> {
        if !search.has_any() || !search.normalize() {
            return Ok(None);
        }

        cache
            .cached(
                &format!(
                    "build::search::{}",
                    crate::utils::cache_key_hash(&serde_json::to_string(&search)?)
                ),
                3600,
                || async {
                    let mut where_clause: Vec<String> = Vec::new();
                    let mut data: Vec<serde_json::Value> = Vec::new();

                    if let Some(id) = search.id {
                        where_clause.push(format!("builds.id = ($1->>{})::int", data.len()));
                        data.push(serde_json::to_value(id)?);
                    }
                    if let Some(uuid) = search.uuid {
                        where_clause.push(format!("builds.uuid = ($1->>{})::uuid", data.len()));
                        data.push(serde_json::to_value(uuid)?);
                    }
                    if let Some(r#type) = search.r#type {
                        where_clause
                            .push(format!("builds.type = ($1->>{})::server_type", data.len()));
                        data.push(serde_json::to_value(r#type)?);
                    }
                    if let Some(version_id) = &search.version_id {
                        where_clause.push(format!("builds.version_id = $1->>{}", data.len()));
                        data.push(serde_json::to_value(version_id)?);
                    }
                    if let Some(project_version_id) = &search.project_version_id {
                        where_clause
                            .push(format!("builds.project_version_id = $1->>{}", data.len()));
                        data.push(serde_json::to_value(project_version_id)?);
                    }
                    if let Some(name) = &search.name {
                        where_clause.push(format!("builds.name = $1->>{}", data.len()));
                        data.push(serde_json::to_value(name)?);
                    }
                    if let Some(build_number) = search.build_number {
                        where_clause
                            .push(format!("builds.build_number = ($1->>{})::int", data.len()));
                        data.push(serde_json::to_value(build_number)?);
                    }
                    if let Some(experimental) = search.experimental {
                        where_clause.push(format!(
                            "(builds.channel NOT IN ('STABLE', 'RECOMMENDED')) = ($1->>{})::bool",
                            data.len()
                        ));
                        data.push(serde_json::to_value(experimental)?);
                    }
                    if let Some(jar_url) = &search.jar_url {
                        where_clause.push(format!("builds.jar_url = $1->>{}", data.len()));
                        data.push(serde_json::to_value(jar_url)?);
                    }
                    if let Some(jar_size) = search.jar_size {
                        where_clause.push(format!("builds.jar_size = ($1->>{})::int", data.len()));
                        data.push(serde_json::to_value(jar_size)?);
                    }
                    if let Some(zip_url) = &search.zip_url {
                        where_clause.push(format!("builds.zip_url = $1->>{}", data.len()));
                        data.push(serde_json::to_value(zip_url)?);
                    }
                    if let Some(zip_size) = search.zip_size {
                        where_clause.push(format!("builds.zip_size = ($1->>{})::int", data.len()));
                        data.push(serde_json::to_value(zip_size)?);
                    }
                    if let Some(hash) = &search.hash
                        && hash.has_any()
                    {
                        if let Some(primary) = hash.primary {
                            where_clause.push(format!(
                                "build_hashes.primary = ($1->>{})::bool",
                                data.len()
                            ));
                            data.push(serde_json::to_value(primary)?);
                        }
                        if let Some(sha1) = &hash.sha1 {
                            where_clause.push(format!(
                                "build_hashes.sha1 = decode($1->>{}, 'hex')",
                                data.len()
                            ));
                            data.push(serde_json::to_value(sha1)?);
                        }
                        if let Some(sha224) = &hash.sha224 {
                            where_clause.push(format!(
                                "build_hashes.sha224 = decode($1->>{}, 'hex')",
                                data.len()
                            ));
                            data.push(serde_json::to_value(sha224)?);
                        }
                        if let Some(sha256) = &hash.sha256 {
                            where_clause.push(format!(
                                "build_hashes.sha256 = decode($1->>{}, 'hex')",
                                data.len()
                            ));
                            data.push(serde_json::to_value(sha256)?);
                        }
                        if let Some(sha384) = &hash.sha384 {
                            where_clause.push(format!(
                                "build_hashes.sha384 = decode($1->>{}, 'hex')",
                                data.len()
                            ));
                            data.push(serde_json::to_value(sha384)?);
                        }
                        if let Some(sha512) = &hash.sha512 {
                            where_clause.push(format!(
                                "build_hashes.sha512 = decode($1->>{}, 'hex')",
                                data.len()
                            ));
                            data.push(serde_json::to_value(sha512)?);
                        }
                        if let Some(md5) = &hash.md5 {
                            where_clause.push(format!(
                                "build_hashes.md5 = decode($1->>{}, 'hex')",
                                data.len()
                            ));
                            data.push(serde_json::to_value(md5)?);
                        }
                    }

                    let query = sqlx::query(sqlx::AssertSqlSafe(Build::lookup_sql(&format!(
                        "{} WHERE {}",
                        if search.hash.as_ref().map(|h| h.has_any()).unwrap_or(false) {
                            "build_hashes INNER JOIN builds ON builds.id = build_hashes.build_id"
                        } else {
                            "builds"
                        },
                        where_clause.join(" AND "),
                    ))))
                    .bind(serde_json::to_value(data)?)
                    .bind(&V3_TYPES[..])
                    .fetch_all(database.read())
                    .await?;

                    if query.len() != 2 {
                        return Ok(None);
                    }

                    let mut configs = IndexMap::new();
                    for row in sqlx::query(
                        r#"
                SELECT
                    config_values.uuid AS uuid,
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
                    .bind(query[0].try_get::<i32, _>("id")?)
                    .bind(&crate::models::config::V3_CONFIG_TYPES[..])
                    .fetch_all(database.read())
                    .await?
                    {
                        let uuid = row.try_get("uuid")?;
                        let config_uuid = row.try_get("config_uuid")?;
                        let r#type = row.try_get("type")?;
                        let format = row.try_get("format")?;
                        let value = row.try_get("value")?;

                        configs.insert(
                            row.get("location"),
                            ConfigValue {
                                uuid,
                                config_uuid,
                                r#type,
                                format,
                                value,
                            },
                        );
                    }

                    let build = Build::map(None, &query[0])?;
                    let fallback = MinifiedVersion {
                        id: query[1]
                            .try_get("version_id")
                            .unwrap_or_else(|_| query[1].get("project_version_id")),
                        r#type: query[1]
                            .try_get("version_type")
                            .unwrap_or(VersionType::Release),
                        supported: query[1].try_get("version_supported").unwrap_or(true),
                        java: query[1].try_get("version_java").unwrap_or(21),
                        builds: query[1].try_get("build_count").unwrap_or(0),
                        created: query[1]
                            .try_get::<jiff_sqlx::DateTime, _>("version_created")
                            .or_else(|_| {
                                query[1].try_get::<jiff_sqlx::DateTime, _>("version2_created")
                            })
                            .map(jiff_sqlx::DateTime::to_jiff)
                            .unwrap_or(jiff::civil::datetime(1970, 1, 1, 0, 0, 0, 0)),
                    };
                    let version = Version::minified(database, cache, &build)
                        .await?
                        .unwrap_or(fallback);

                    Ok::<_, anyhow::Error>(Some(BuildResult {
                        build,
                        latest: Build::map(None, &query[1])?,
                        version,
                        configs,
                    }))
                },
            )
            .await
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(post::route))
        .with_state(state.clone())
}
