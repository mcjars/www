use clickhouse::query::RowCursor;
use jiff_sqlx::ToSqlx;
use serde::Deserialize;
use std::sync::Arc;

pub struct Clickhouse {
    client: clickhouse::Client,
}

impl Clickhouse {
    pub async fn new(env: Arc<crate::env::Env>, database: Arc<crate::database::Database>) -> Self {
        let start = std::time::Instant::now();

        let instance = Self {
            client: clickhouse::Client::default()
                .with_url(&env.clickhouse_url)
                .with_database(&env.clickhouse_database)
                .with_user(&env.clickhouse_username)
                .with_password(&env.clickhouse_password),
        };

        let version: String = instance
            .client
            .query("SELECT version()")
            .fetch_one()
            .await
            .unwrap();

        tracing::info!(
            "clickhouse connected (clickhouse@{}, {}ms)",
            version,
            start.elapsed().as_millis()
        );

        if env.clickhouse_refresh {
            let client = instance.client.clone();
            tokio::spawn(async move {
                loop {
                    tokio::time::sleep(std::time::Duration::from_mins(30)).await;

                    let run_global = async || -> Result<(), anyhow::Error> {
                        let start = std::time::Instant::now();

                        #[derive(Deserialize, clickhouse::Row)]
                        struct GlobalStatsRow {
                            request_type: Option<String>,
                            search_type: Option<String>,
                            search_version: Option<String>,
                            build_type: Option<String>,
                            build_version_id: Option<String>,
                            build_project_version_id: Option<String>,
                            total_requests: u64,
                            unique_ips: u64,
                        }

                        let mut global_stats: RowCursor<GlobalStatsRow> = client
                            .query(
                                r#"
                                SELECT
                                    JSONExtractString(data, 'type') AS request_type,
                                    JSONExtractString(data, 'search', 'type') AS search_type,
                                    JSONExtractString(data, 'search', 'version') AS search_version,
                                    JSONExtractString(data, 'build', 'type') AS build_type,
                                    JSONExtractString(data, 'build', 'versionId') AS build_version_id,
                                    JSONExtractString(data, 'build', 'projectVersionId') AS build_project_version_id,
                                    count(*) AS total_requests,
                                    uniqExact(ip) AS unique_ips
                                FROM requests
                                WHERE
                                    status = 200
                                    AND data IS NOT NULL
                                    AND path NOT LIKE '%tracking=nostats%'
                                GROUP BY
                                    request_type,
                                    search_type,
                                    search_version,
                                    build_type,
                                    build_version_id,
                                    build_project_version_id
                                "#
                            )
                            .fetch()?;

                        let flush_buffer =
                            async |buffer: &[GlobalStatsRow]| -> Result<(), anyhow::Error> {
                                if buffer.is_empty() {
                                    return Ok(());
                                }

                                let request_types: Vec<Option<&str>> =
                                    buffer.iter().map(|r| r.request_type.as_deref()).collect();
                                let search_types: Vec<Option<&str>> =
                                    buffer.iter().map(|r| r.search_type.as_deref()).collect();
                                let search_versions: Vec<Option<&str>> =
                                    buffer.iter().map(|r| r.search_version.as_deref()).collect();
                                let build_types: Vec<Option<&str>> =
                                    buffer.iter().map(|r| r.build_type.as_deref()).collect();
                                let build_version_ids: Vec<Option<&str>> = buffer
                                    .iter()
                                    .map(|r| r.build_version_id.as_deref())
                                    .collect();
                                let build_project_version_ids: Vec<Option<&str>> = buffer
                                    .iter()
                                    .map(|r| r.build_project_version_id.as_deref())
                                    .collect();
                                let total_requests: Vec<i64> =
                                    buffer.iter().map(|r| r.total_requests as i64).collect();
                                let unique_ips: Vec<i64> =
                                    buffer.iter().map(|r| r.unique_ips as i64).collect();

                                sqlx::query(
                                    r#"
                                    WITH input AS (
                                        SELECT * FROM UNNEST(
                                            $1::text[],
                                            $2::text[],
                                            $3::text[],
                                            $4::text[],
                                            $5::text[],
                                            $6::text[],
                                            $7::bigint[],
                                            $8::bigint[]
                                        ) AS input(request_type, search_type, search_version, build_type, build_version_id, build_project_version_id, total_requests, unique_ips)
                                    )
                                    INSERT INTO ch_request_stats (
                                        request_type, search_type, search_version, build_type, build_version_id, build_project_version_id, 
                                        total_requests, unique_ips
                                    )
                                    SELECT input.* FROM input
                                    LEFT JOIN ch_request_stats
                                        ON ch_request_stats.request_type = input.request_type
                                        AND ch_request_stats.search_type = input.search_type
                                        AND ch_request_stats.search_version = input.search_version
                                        AND ch_request_stats.build_type = input.build_type
                                        AND ch_request_stats.build_version_id = input.build_version_id
                                        AND ch_request_stats.build_project_version_id = input.build_project_version_id
                                    WHERE ch_request_stats.request_type IS NULL
                                        OR (ch_request_stats.total_requests, ch_request_stats.unique_ips) IS DISTINCT FROM (input.total_requests, input.unique_ips)
                                    ON CONFLICT (request_type, search_type, search_version, build_type, build_version_id, build_project_version_id)
                                    DO UPDATE SET
                                        total_requests = EXCLUDED.total_requests,
                                        unique_ips = EXCLUDED.unique_ips
                                    "#,
                                )
                                .bind(&request_types)
                                .bind(&search_types)
                                .bind(&search_versions)
                                .bind(&build_types)
                                .bind(&build_version_ids)
                                .bind(&build_project_version_ids)
                                .bind(&total_requests)
                                .bind(&unique_ips)
                                .execute(database.write())
                                .await?;

                                Ok(())
                            };

                        let mut row_buffer = Vec::new();
                        row_buffer.reserve_exact(2048);
                        while let Some(row) = global_stats.next().await? {
                            if row_buffer.len() < 2048 {
                                row_buffer.push(row);
                            } else {
                                flush_buffer(&row_buffer).await?;
                                row_buffer.clear();
                                row_buffer.push(row);
                            }
                        }
                        flush_buffer(&row_buffer).await?;

                        tracing::info!(
                            "clickhouse global stats refreshed in {}ms",
                            start.elapsed().as_millis()
                        );

                        Ok(())
                    };

                    if let Err(err) = run_global().await {
                        tracing::error!("failed to refresh global clickhouse stats: {:?}", err);
                        sentry_anyhow::capture_anyhow(&err);
                    }

                    let run_daily = async || -> Result<(), anyhow::Error> {
                        let start = std::time::Instant::now();

                        #[derive(Deserialize, clickhouse::Row)]
                        struct DailyStatsRow {
                            request_type: Option<String>,
                            search_type: Option<String>,
                            search_version: Option<String>,
                            build_type: Option<String>,
                            build_version_id: Option<String>,
                            build_project_version_id: Option<String>,
                            #[serde(deserialize_with = "row_serde::deserialize_date")]
                            date_only: jiff::civil::Date,
                            day: u8,
                            total_requests: u64,
                            unique_ips: u64,
                        }

                        let mut global_stats: RowCursor<DailyStatsRow> = client
                            .query(
                                r#"
                                SELECT
                                    JSONExtractString(data, 'type') AS request_type,
                                    JSONExtractString(data, 'search', 'type') AS search_type,
                                    JSONExtractString(data, 'search', 'version') AS search_version,
                                    JSONExtractString(data, 'build', 'type') AS build_type,
                                    JSONExtractString(data, 'build', 'versionId') AS build_version_id,
                                    JSONExtractString(data, 'build', 'projectVersionId') AS build_project_version_id,
                                    toDate(created) AS date_only,
                                    toDayOfMonth(created) AS day,
                                    count(*) AS total_requests,
                                    uniqExact(ip) AS unique_ips
                                FROM requests
                                WHERE
                                    _partition_date >= toDate(now() - INTERVAL 7 DAY)
                                    AND status = 200
                                    AND data IS NOT NULL
                                    AND path NOT LIKE '%tracking=nostats%'
                                GROUP BY
                                    request_type,
                                    search_type,
                                    search_version,
                                    build_type,
                                    build_version_id,
                                    build_project_version_id,
                                    date_only,
                                    day
                                "#
                            )
                            .fetch()?;

                        let flush_buffer =
                            async |buffer: &[DailyStatsRow]| -> Result<(), anyhow::Error> {
                                if buffer.is_empty() {
                                    return Ok(());
                                }

                                let request_types: Vec<Option<&str>> =
                                    buffer.iter().map(|r| r.request_type.as_deref()).collect();
                                let search_types: Vec<Option<&str>> =
                                    buffer.iter().map(|r| r.search_type.as_deref()).collect();
                                let search_versions: Vec<Option<&str>> =
                                    buffer.iter().map(|r| r.search_version.as_deref()).collect();
                                let build_types: Vec<Option<&str>> =
                                    buffer.iter().map(|r| r.build_type.as_deref()).collect();
                                let build_version_ids: Vec<Option<&str>> = buffer
                                    .iter()
                                    .map(|r| r.build_version_id.as_deref())
                                    .collect();
                                let build_project_version_ids: Vec<Option<&str>> = buffer
                                    .iter()
                                    .map(|r| r.build_project_version_id.as_deref())
                                    .collect();
                                let date_only: Vec<jiff_sqlx::Date> =
                                    buffer.iter().map(|r| r.date_only.to_sqlx()).collect();
                                let day: Vec<i16> = buffer.iter().map(|r| r.day as i16).collect();
                                let total_requests: Vec<i64> =
                                    buffer.iter().map(|r| r.total_requests as i64).collect();
                                let unique_ips: Vec<i64> =
                                    buffer.iter().map(|r| r.unique_ips as i64).collect();

                                sqlx::query(
                                    r#"
                                    WITH input AS (
                                        SELECT * FROM UNNEST(
                                            $1::text[],
                                            $2::text[],
                                            $3::text[],
                                            $4::text[],
                                            $5::text[],
                                            $6::text[],
                                            $7::date[],
                                            $8::smallint[],
                                            $9::bigint[],
                                            $10::bigint[]
                                        ) AS input(request_type, search_type, search_version, build_type, build_version_id, build_project_version_id, date_only, day, total_requests, unique_ips)
                                    )
                                    INSERT INTO ch_request_stats_daily (
                                        request_type, search_type, search_version, build_type, build_version_id, build_project_version_id, 
                                        date_only, day, 
                                        total_requests, unique_ips
                                    )
                                    SELECT input.* FROM input
                                    LEFT JOIN ch_request_stats_daily
                                        ON ch_request_stats_daily.request_type = input.request_type
                                        AND ch_request_stats_daily.search_type = input.search_type
                                        AND ch_request_stats_daily.search_version = input.search_version
                                        AND ch_request_stats_daily.build_type = input.build_type
                                        AND ch_request_stats_daily.build_version_id = input.build_version_id
                                        AND ch_request_stats_daily.build_project_version_id = input.build_project_version_id
                                        AND ch_request_stats_daily.date_only = input.date_only
                                    WHERE ch_request_stats_daily.request_type IS NULL
                                        OR (ch_request_stats_daily.total_requests, ch_request_stats_daily.unique_ips) IS DISTINCT FROM (input.total_requests, input.unique_ips)
                                    ON CONFLICT (request_type, search_type, search_version, build_type, build_version_id, build_project_version_id, date_only)
                                    DO UPDATE SET
                                        total_requests = EXCLUDED.total_requests,
                                        unique_ips = EXCLUDED.unique_ips
                                    "#,
                                )
                                .bind(&request_types)
                                .bind(&search_types)
                                .bind(&search_versions)
                                .bind(&build_types)
                                .bind(&build_version_ids)
                                .bind(&build_project_version_ids)
                                .bind(&date_only)
                                .bind(&day)
                                .bind(&total_requests)
                                .bind(&unique_ips)
                                .execute(database.write())
                                .await?;

                                Ok(())
                            };

                        let mut row_buffer = Vec::new();
                        row_buffer.reserve_exact(2048);
                        while let Some(row) = global_stats.next().await? {
                            if row_buffer.len() < 2048 {
                                row_buffer.push(row);
                            } else {
                                flush_buffer(&row_buffer).await?;
                                row_buffer.clear();
                                row_buffer.push(row);
                            }
                        }
                        flush_buffer(&row_buffer).await?;

                        tracing::info!(
                            "clickhouse daily stats refreshed in {}ms",
                            start.elapsed().as_millis()
                        );

                        Ok(())
                    };

                    if let Err(err) = run_daily().await {
                        tracing::error!("failed to refresh daily clickhouse stats: {:?}", err);
                        sentry_anyhow::capture_anyhow(&err);
                    }

                    let run_files = async || -> Result<(), anyhow::Error> {
                        let start = std::time::Instant::now();

                        #[derive(Deserialize, clickhouse::Row)]
                        struct FileStatsRow {
                            root: String,
                            path: String,
                            kind: String,
                            extension: String,
                            total_requests: u64,
                            unique_ips: u64,
                            total_bytes: i64,
                        }

                        let mut file_stats: RowCursor<FileStatsRow> = client
                            .query(
                                r#"
                                SELECT
                                    root,
                                    path,
                                    toString(kind) AS kind,
                                    extension,
                                    count(*) AS total_requests,
                                    uniqExact(ip) AS unique_ips,
                                    sum(bytes_sent) AS total_bytes
                                FROM file_requests
                                WHERE status = 200
                                GROUP BY
                                    root,
                                    path,
                                    kind,
                                    extension
                                "#,
                            )
                            .fetch()?;

                        let flush_buffer =
                            async |buffer: &[FileStatsRow]| -> Result<(), anyhow::Error> {
                                if buffer.is_empty() {
                                    return Ok(());
                                }

                                let roots: Vec<&str> =
                                    buffer.iter().map(|r| r.root.as_str()).collect();
                                let paths: Vec<&str> =
                                    buffer.iter().map(|r| r.path.as_str()).collect();
                                let kinds: Vec<&str> =
                                    buffer.iter().map(|r| r.kind.as_str()).collect();
                                let extensions: Vec<&str> =
                                    buffer.iter().map(|r| r.extension.as_str()).collect();
                                let total_requests: Vec<i64> =
                                    buffer.iter().map(|r| r.total_requests as i64).collect();
                                let unique_ips: Vec<i64> =
                                    buffer.iter().map(|r| r.unique_ips as i64).collect();
                                let total_bytes: Vec<i64> =
                                    buffer.iter().map(|r| r.total_bytes).collect();

                                sqlx::query(
                                    r#"
                                    WITH input AS (
                                        SELECT * FROM UNNEST(
                                            $1::text[],
                                            $2::text[],
                                            $3::text[],
                                            $4::text[],
                                            $5::bigint[],
                                            $6::bigint[],
                                            $7::bigint[]
                                        ) AS input(root, path, kind, extension, total_requests, unique_ips, total_bytes)
                                    )
                                    INSERT INTO ch_file_stats (
                                        root, path, kind, extension,
                                        total_requests, unique_ips, total_bytes
                                    )
                                    SELECT input.* FROM input
                                    LEFT JOIN ch_file_stats
                                        ON ch_file_stats.root = input.root
                                        AND ch_file_stats.path = input.path
                                        AND ch_file_stats.kind = input.kind
                                        AND ch_file_stats.extension = input.extension
                                    WHERE ch_file_stats.root IS NULL
                                        OR (ch_file_stats.total_requests, ch_file_stats.unique_ips, ch_file_stats.total_bytes) IS DISTINCT FROM (input.total_requests, input.unique_ips, input.total_bytes)
                                    ON CONFLICT (root, path, kind, extension)
                                    DO UPDATE SET
                                        total_requests = EXCLUDED.total_requests,
                                        unique_ips = EXCLUDED.unique_ips,
                                        total_bytes = EXCLUDED.total_bytes
                                    "#,
                                )
                                .bind(&roots)
                                .bind(&paths)
                                .bind(&kinds)
                                .bind(&extensions)
                                .bind(&total_requests)
                                .bind(&unique_ips)
                                .bind(&total_bytes)
                                .execute(database.write())
                                .await?;

                                Ok(())
                            };

                        let mut row_buffer = Vec::new();
                        row_buffer.reserve_exact(2048);
                        while let Some(row) = file_stats.next().await? {
                            if row_buffer.len() < 2048 {
                                row_buffer.push(row);
                            } else {
                                flush_buffer(&row_buffer).await?;
                                row_buffer.clear();
                                row_buffer.push(row);
                            }
                        }
                        flush_buffer(&row_buffer).await?;

                        tracing::info!(
                            "clickhouse file stats refreshed in {}ms",
                            start.elapsed().as_millis()
                        );

                        Ok(())
                    };

                    if let Err(err) = run_files().await {
                        tracing::error!("failed to refresh clickhouse file stats: {:?}", err);
                        sentry_anyhow::capture_anyhow(&err);
                    }

                    let run_files_daily = async || -> Result<(), anyhow::Error> {
                        let start = std::time::Instant::now();

                        #[derive(Deserialize, clickhouse::Row)]
                        struct FileStatsDailyRow {
                            root: String,
                            path: String,
                            kind: String,
                            extension: String,
                            #[serde(deserialize_with = "row_serde::deserialize_date")]
                            date_only: jiff::civil::Date,
                            day: u8,
                            total_requests: u64,
                            unique_ips: u64,
                            total_bytes: i64,
                        }

                        let mut file_stats: RowCursor<FileStatsDailyRow> = client
                            .query(
                                r#"
                                SELECT
                                    root,
                                    path,
                                    toString(kind) AS kind,
                                    extension,
                                    toDate(created) AS date_only,
                                    toDayOfMonth(created) AS day,
                                    count(*) AS total_requests,
                                    uniqExact(ip) AS unique_ips,
                                    sum(bytes_sent) AS total_bytes
                                FROM file_requests
                                WHERE
                                    _partition_date >= toDate(now() - INTERVAL 7 DAY)
                                    AND status = 200
                                GROUP BY
                                    root,
                                    path,
                                    kind,
                                    extension,
                                    date_only,
                                    day
                                "#,
                            )
                            .fetch()?;

                        let flush_buffer =
                            async |buffer: &[FileStatsDailyRow]| -> Result<(), anyhow::Error> {
                                if buffer.is_empty() {
                                    return Ok(());
                                }

                                let roots: Vec<&str> =
                                    buffer.iter().map(|r| r.root.as_str()).collect();
                                let paths: Vec<&str> =
                                    buffer.iter().map(|r| r.path.as_str()).collect();
                                let kinds: Vec<&str> =
                                    buffer.iter().map(|r| r.kind.as_str()).collect();
                                let extensions: Vec<&str> =
                                    buffer.iter().map(|r| r.extension.as_str()).collect();
                                let date_only: Vec<jiff_sqlx::Date> =
                                    buffer.iter().map(|r| r.date_only.to_sqlx()).collect();
                                let day: Vec<i16> = buffer.iter().map(|r| r.day as i16).collect();
                                let total_requests: Vec<i64> =
                                    buffer.iter().map(|r| r.total_requests as i64).collect();
                                let unique_ips: Vec<i64> =
                                    buffer.iter().map(|r| r.unique_ips as i64).collect();
                                let total_bytes: Vec<i64> =
                                    buffer.iter().map(|r| r.total_bytes).collect();

                                sqlx::query(
                                    r#"
                                    WITH input AS (
                                        SELECT * FROM UNNEST(
                                            $1::text[],
                                            $2::text[],
                                            $3::text[],
                                            $4::text[],
                                            $5::date[],
                                            $6::smallint[],
                                            $7::bigint[],
                                            $8::bigint[],
                                            $9::bigint[]
                                        ) AS input(root, path, kind, extension, date_only, day, total_requests, unique_ips, total_bytes)
                                    )
                                    INSERT INTO ch_file_stats_daily (
                                        root, path, kind, extension,
                                        date_only, day,
                                        total_requests, unique_ips, total_bytes
                                    )
                                    SELECT input.* FROM input
                                    LEFT JOIN ch_file_stats_daily
                                        ON ch_file_stats_daily.root = input.root
                                        AND ch_file_stats_daily.path = input.path
                                        AND ch_file_stats_daily.kind = input.kind
                                        AND ch_file_stats_daily.extension = input.extension
                                        AND ch_file_stats_daily.date_only = input.date_only
                                    WHERE ch_file_stats_daily.root IS NULL
                                        OR (ch_file_stats_daily.total_requests, ch_file_stats_daily.unique_ips, ch_file_stats_daily.total_bytes) IS DISTINCT FROM (input.total_requests, input.unique_ips, input.total_bytes)
                                    ON CONFLICT (root, path, kind, extension, date_only)
                                    DO UPDATE SET
                                        total_requests = EXCLUDED.total_requests,
                                        unique_ips = EXCLUDED.unique_ips,
                                        total_bytes = EXCLUDED.total_bytes
                                    "#,
                                )
                                .bind(&roots)
                                .bind(&paths)
                                .bind(&kinds)
                                .bind(&extensions)
                                .bind(&date_only)
                                .bind(&day)
                                .bind(&total_requests)
                                .bind(&unique_ips)
                                .bind(&total_bytes)
                                .execute(database.write())
                                .await?;

                                Ok(())
                            };

                        let mut row_buffer = Vec::new();
                        row_buffer.reserve_exact(2048);
                        while let Some(row) = file_stats.next().await? {
                            if row_buffer.len() < 2048 {
                                row_buffer.push(row);
                            } else {
                                flush_buffer(&row_buffer).await?;
                                row_buffer.clear();
                                row_buffer.push(row);
                            }
                        }
                        flush_buffer(&row_buffer).await?;

                        tracing::info!(
                            "clickhouse daily file stats refreshed in {}ms",
                            start.elapsed().as_millis()
                        );

                        Ok(())
                    };

                    if let Err(err) = run_files_daily().await {
                        tracing::error!("failed to refresh daily clickhouse file stats: {:?}", err);
                        sentry_anyhow::capture_anyhow(&err);
                    }
                }
            });
        }

        instance
    }

    #[inline]
    pub fn client(&self) -> &clickhouse::Client {
        &self.client
    }
}

pub mod row_serde {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize_datetime64_millis<S: Serializer>(
        value: &jiff::Timestamp,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(value.as_millisecond())
    }

    pub fn deserialize_date<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<jiff::civil::Date, D::Error> {
        let days = u16::deserialize(deserializer)?;

        jiff::civil::date(1970, 1, 1)
            .checked_add(jiff::Span::new().days(days))
            .map_err(D::Error::custom)
    }
}
