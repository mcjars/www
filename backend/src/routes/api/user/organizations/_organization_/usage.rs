use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

const MIN_START: i64 = 1704067200;
const MAX_POINTS: usize = 1000;

#[derive(Clone, Copy, PartialEq)]
enum Bucket {
    Hour,
    Day,
    Week,
    Month,
}

impl Bucket {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "hour" => Some(Self::Hour),
            "day" => Some(Self::Day),
            "week" => Some(Self::Week),
            "month" => Some(Self::Month),
            _ => None,
        }
    }

    fn for_span(seconds: i64) -> Self {
        match seconds / 86400 {
            0..=3 => Self::Hour,
            4..=180 => Self::Day,
            181..=1095 => Self::Week,
            _ => Self::Month,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Hour => "hour",
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
        }
    }

    fn interval(self) -> &'static str {
        match self {
            Self::Hour => "1 HOUR",
            Self::Day => "1 DAY",
            Self::Week => "1 WEEK",
            Self::Month => "1 MONTH",
        }
    }

    // must match clickhouse toStartOfInterval(.., 'UTC'): weeks start on monday
    fn floor(self, ts: i64) -> i64 {
        match self {
            Self::Hour => ts - ts.rem_euclid(3600),
            Self::Day => ts - ts.rem_euclid(86400),
            Self::Week => {
                let days = ts.div_euclid(86400);
                (days - (days + 3).rem_euclid(7)) * 86400
            }
            Self::Month => {
                let date = jiff::Timestamp::from_second(ts)
                    .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .date()
                    .first_of_month();

                date.to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .map_or(ts, |zoned| zoned.timestamp().as_second())
            }
        }
    }

    fn next(self, ts: i64) -> i64 {
        match self {
            Self::Hour => ts + 3600,
            Self::Day => ts + 86400,
            Self::Week => ts + 604800,
            Self::Month => self.floor(ts + 32 * 86400),
        }
    }
}

mod get {
    use super::Bucket;
    use crate::{
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiError, GetState, api::user::organizations::_organization_::GetOrganization},
    };
    use axum::http::StatusCode;
    use axum_extra::extract::Query;
    use serde::{Deserialize, Serialize};
    use std::collections::HashMap;
    use utoipa::ToSchema;

    #[derive(Deserialize)]
    pub struct Params {
        start: i64,
        end: i64,
        bucket: Option<compact_str::CompactString>,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[schema(rename_all = "camelCase")]
    struct Totals {
        requests: u64,
        unique_ips: u64,
        errors: u64,
        avg_time: f64,
        user_agents: u64,
        countries: u64,
        downloads: u64,
        bytes: i64,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[schema(rename_all = "camelCase")]
    struct PreviousTotals {
        start: i64,
        end: i64,

        requests: u64,
        unique_ips: u64,
        errors: u64,
        downloads: u64,
        bytes: i64,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[schema(rename_all = "camelCase")]
    struct TimelinePoint {
        time: i64,
        requests: u64,
        unique_ips: u64,
        errors: u64,
        downloads: u64,
        bytes: i64,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[schema(rename_all = "camelCase")]
    struct Breakdown {
        label: String,
        requests: u64,
        unique_ips: u64,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    struct StatusCount {
        status: i16,
        requests: u64,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    struct FileBreakdown {
        label: String,
        requests: u64,
        bytes: i64,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[schema(rename_all = "camelCase")]
    struct Usage {
        start: i64,
        end: i64,
        bucket: compact_str::CompactString,

        #[schema(inline)]
        totals: Totals,
        #[schema(inline)]
        previous: PreviousTotals,
        #[schema(inline)]
        timeline: Vec<TimelinePoint>,

        #[schema(inline)]
        kinds: Vec<Breakdown>,
        #[schema(inline)]
        types: Vec<Breakdown>,
        #[schema(inline)]
        versions: Vec<Breakdown>,
        #[schema(inline)]
        statuses: Vec<StatusCount>,
        #[schema(inline)]
        paths: Vec<Breakdown>,
        #[schema(inline)]
        user_agents: Vec<Breakdown>,
        #[schema(inline)]
        origins: Vec<Breakdown>,
        #[schema(inline)]
        countries: Vec<Breakdown>,
        #[schema(inline)]
        extensions: Vec<FileBreakdown>,
    }

    #[derive(ToSchema, Serialize)]
    struct Response {
        success: bool,

        #[schema(inline)]
        usage: Usage,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
        (status = BAD_REQUEST, body = inline(ApiError)),
    ), params(
        (
            "organization" = i32,
            description = "The organization ID",
            example = 1,
        ),
        (
            "start" = i64, Query,
            description = "The start of the range (unix seconds, inclusive)",
            example = 1765497600,
        ),
        (
            "end" = i64, Query,
            description = "The end of the range (unix seconds, exclusive)",
            example = 1766102400,
        ),
        (
            "bucket" = Option<String>, Query,
            description = "The timeline bucket size (hour, day, week or month), picked from the range when omitted",
            example = "day",
        ),
    ))]
    pub async fn route(
        state: GetState,
        organization: GetOrganization,
        params: Query<Params>,
    ) -> ApiResponseResult {
        let now = jiff::Timestamp::now().as_second();
        let start = params.start.max(super::MIN_START);

        if params.end <= start || params.end > now + 86400 {
            return ApiResponse::error("invalid range")
                .with_status(StatusCode::BAD_REQUEST)
                .ok();
        }

        let bucket = match params.bucket.as_deref() {
            Some(bucket) => match Bucket::parse(bucket) {
                Some(bucket) => bucket,
                None => {
                    return ApiResponse::error("invalid bucket")
                        .with_status(StatusCode::BAD_REQUEST)
                        .ok();
                }
            },
            None => Bucket::for_span(params.end - start),
        };

        let start = bucket.floor(start);
        let end = bucket.next(bucket.floor(params.end - 1));

        let mut buckets = vec![start];
        while let Some(&last) = buckets.last() {
            let next = bucket.next(last);
            if next >= end {
                break;
            }
            if buckets.len() >= super::MAX_POINTS {
                return ApiResponse::error("too many data points, pick a larger bucket")
                    .with_status(StatusCode::BAD_REQUEST)
                    .ok();
            }

            buckets.push(next);
        }

        let usage = state
            .cache
            .cached(
                &format!(
                    "organization::usage::{}::{}::{start}::{end}",
                    organization.id,
                    bucket.name()
                ),
                if end > now { 300 } else { 21600 },
                || async {
                    let effective_end = end.min(now);
                    let previous_start = start - (effective_end - start);
                    let interval = bucket.interval();

                    let range = |from: i64, to: i64| {
                        format!(
                            "organization_id = ? \
                            AND _partition_date >= toDate(toDateTime({from}, 'UTC')) \
                            AND _partition_date <= toDate(toDateTime({to}, 'UTC')) \
                            AND created >= toDateTime({from}, 'UTC') \
                            AND created < toDateTime({to}, 'UTC')"
                        )
                    };
                    let current = range(start, end);
                    let compared = range(previous_start, effective_end);

                    let query = |sql: String| {
                        state
                            .clickhouse
                            .client()
                            .query(&sql)
                            .with_setting("max_execution_time", "30")
                            .bind(organization.id)
                    };

                    let breakdown = |label: &str, extra: &str| {
                        query(format!(
                            r#"
                            SELECT {label} AS label, COUNT(*), uniqExact(ip)
                            FROM requests
                            WHERE {current} {extra}
                            GROUP BY label
                            ORDER BY COUNT(*) DESC
                            LIMIT 15
                            "#
                        ))
                        .fetch_all::<(String, u64, u64)>()
                    };

                    let (
                        totals,
                        file_totals,
                        timeline,
                        file_timeline,
                        kinds,
                        types,
                        versions,
                        statuses,
                        paths,
                        user_agents,
                        origins,
                        countries,
                        extensions,
                    ) = tokio::try_join!(
                        query(format!(
                            r#"
                            WITH created >= toDateTime({start}, 'UTC') AS cur
                            SELECT
                                countIf(cur),
                                uniqExactIf(ip, cur),
                                countIf(cur AND status >= 400),
                                ifNotFinite(avgIf(time, cur), 0),
                                uniqExactIf(user_agent, cur),
                                uniqExactIf(country, cur),
                                countIf(NOT cur),
                                uniqExactIf(ip, NOT cur),
                                countIf(NOT cur AND status >= 400)
                            FROM requests
                            WHERE {compared}
                            "#
                        ))
                        .fetch_one::<(u64, u64, u64, f64, u64, u64, u64, u64, u64)>(),
                        query(format!(
                            r#"
                            WITH created >= toDateTime({start}, 'UTC') AS cur
                            SELECT
                                countIf(cur AND kind = 'file'),
                                sumIf(bytes_sent, cur),
                                countIf(NOT cur AND kind = 'file'),
                                sumIf(bytes_sent, NOT cur)
                            FROM file_requests
                            WHERE {compared}
                            "#
                        ))
                        .fetch_one::<(u64, i64, u64, i64)>(),
                        query(format!(
                            r#"
                            SELECT
                                toUnixTimestamp(toDateTime(toStartOfInterval(created, INTERVAL {interval}, 'UTC'), 'UTC')) AS time,
                                COUNT(*),
                                uniqExact(ip),
                                countIf(status >= 400)
                            FROM requests
                            WHERE {current}
                            GROUP BY time
                            "#
                        ))
                        .fetch_all::<(u32, u64, u64, u64)>(),
                        query(format!(
                            r#"
                            SELECT
                                toUnixTimestamp(toDateTime(toStartOfInterval(created, INTERVAL {interval}, 'UTC'), 'UTC')) AS time,
                                countIf(kind = 'file'),
                                sum(bytes_sent)
                            FROM file_requests
                            WHERE {current}
                            GROUP BY time
                            "#
                        ))
                        .fetch_all::<(u32, u64, i64)>(),
                        breakdown("ifNull(nullIf(JSONExtractString(data, 'type'), ''), 'other')", ""),
                        breakdown(
                            "assumeNotNull(coalesce(nullIf(JSONExtractString(data, 'search', 'type'), ''), nullIf(JSONExtractString(data, 'build', 'type'), '')))",
                            "AND label != ''",
                        ),
                        breakdown(
                            "concat(coalesce(nullIf(JSONExtractString(data, 'search', 'type'), ''), nullIf(JSONExtractString(data, 'build', 'type'), ''), ''), ' ', coalesce(nullIf(JSONExtractString(data, 'search', 'version'), ''), nullIf(JSONExtractString(data, 'build', 'versionId'), ''), nullIf(JSONExtractString(data, 'build', 'projectVersionId'), ''), nullIf(JSONExtractString(data, 'build', 'bedrockVersionId'), ''), ''))",
                            "AND NOT startsWith(label, ' ') AND NOT endsWith(label, ' ')",
                        ),
                        query(format!(
                            r#"
                            SELECT status, COUNT(*)
                            FROM requests
                            WHERE {current}
                            GROUP BY status
                            ORDER BY COUNT(*) DESC
                            "#
                        ))
                        .fetch_all::<(i16, u64)>(),
                        breakdown(
                            r"replaceRegexpAll(replaceRegexpAll(splitByChar('??', path)[1], '/[0-9a-fA-F]{32,128}', '/:hash'), '/[0-9]+(/|$)', '/:id\\1')",
                            "",
                        ),
                        breakdown("toString(user_agent)", ""),
                        breakdown("assumeNotNull(origin)", "AND origin IS NOT NULL"),
                        breakdown("toString(assumeNotNull(country))", "AND country IS NOT NULL"),
                        query(format!(
                            r#"
                            SELECT extension, countIf(kind = 'file'), sum(bytes_sent)
                            FROM file_requests
                            WHERE {current} AND kind = 'file'
                            GROUP BY extension
                            ORDER BY sum(bytes_sent) DESC
                            LIMIT 15
                            "#
                        ))
                        .fetch_all::<(String, u64, i64)>(),
                    )?;

                    let mut points: HashMap<i64, TimelinePoint> = buckets
                        .iter()
                        .map(|&time| {
                            (
                                time,
                                TimelinePoint {
                                    time,
                                    requests: 0,
                                    unique_ips: 0,
                                    errors: 0,
                                    downloads: 0,
                                    bytes: 0,
                                },
                            )
                        })
                        .collect();

                    for (time, requests, unique_ips, errors) in timeline {
                        if let Some(point) = points.get_mut(&(time as i64)) {
                            point.requests = requests;
                            point.unique_ips = unique_ips;
                            point.errors = errors;
                        }
                    }

                    for (time, downloads, bytes) in file_timeline {
                        if let Some(point) = points.get_mut(&(time as i64)) {
                            point.downloads = downloads;
                            point.bytes = bytes;
                        }
                    }

                    let mut timeline: Vec<TimelinePoint> = points.into_values().collect();
                    timeline.sort_by_key(|point| point.time);

                    let top = |rows: Vec<(String, u64, u64)>| {
                        rows.into_iter()
                            .map(|(label, requests, unique_ips)| Breakdown {
                                label,
                                requests,
                                unique_ips,
                            })
                            .collect::<Vec<_>>()
                    };

                    Ok::<_, anyhow::Error>(Usage {
                        start,
                        end,
                        bucket: bucket.name().into(),

                        totals: Totals {
                            requests: totals.0,
                            unique_ips: totals.1,
                            errors: totals.2,
                            avg_time: totals.3,
                            user_agents: totals.4,
                            countries: totals.5,
                            downloads: file_totals.0,
                            bytes: file_totals.1,
                        },
                        previous: PreviousTotals {
                            start: previous_start,
                            end: start,

                            requests: totals.6,
                            unique_ips: totals.7,
                            errors: totals.8,
                            downloads: file_totals.2,
                            bytes: file_totals.3,
                        },
                        timeline,

                        kinds: top(kinds),
                        types: top(types),
                        versions: top(versions),
                        statuses: statuses
                            .into_iter()
                            .map(|(status, requests)| StatusCount { status, requests })
                            .collect(),
                        paths: top(paths),
                        user_agents: top(user_agents),
                        origins: top(origins),
                        countries: top(countries),
                        extensions: extensions
                            .into_iter()
                            .map(|(label, requests, bytes)| FileBreakdown {
                                label,
                                requests,
                                bytes,
                            })
                            .collect(),
                    })
                },
            )
            .await?;

        ApiResponse::new_serialized(Response {
            success: true,
            usage,
        })
        .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .with_state(state.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86400;

    // Bucket::parse
    #[test]
    fn parse_roundtrips_name_and_rejects_others() {
        for bucket in [Bucket::Hour, Bucket::Day, Bucket::Week, Bucket::Month] {
            assert!(Bucket::parse(bucket.name()) == Some(bucket));
        }

        for value in ["", "Hour", "DAY", "year", "days", " week"] {
            assert!(Bucket::parse(value).is_none(), "{value:?}");
        }
    }

    // Bucket::for_span
    #[test]
    fn for_span_cutoffs() {
        for (days, expected) in [
            (0, Bucket::Hour),
            (3, Bucket::Hour),
            (4, Bucket::Day),
            (180, Bucket::Day),
            (181, Bucket::Week),
            (1095, Bucket::Week),
            (1096, Bucket::Month),
        ] {
            assert_eq!(
                Bucket::for_span(days * DAY).name(),
                expected.name(),
                "{days} days"
            );
        }
    }

    // Bucket::floor
    #[test]
    fn floor_matches_clickhouse() {
        let ts = 1797515101;

        assert_eq!(Bucket::Hour.floor(ts), 1797512400);
        assert_eq!(Bucket::Day.floor(ts), 1797465600);
        assert_eq!(Bucket::Week.floor(ts), 1797206400);
        assert_eq!(Bucket::Month.floor(ts), 1796083200);

        for bucket in [Bucket::Hour, Bucket::Day, Bucket::Week, Bucket::Month] {
            let floored = bucket.floor(ts);
            assert!(floored <= ts);
            assert_eq!(bucket.floor(floored), floored, "{}", bucket.name());
        }
    }

    #[test]
    fn floor_boundaries() {
        assert_eq!(Bucket::Week.floor(1797206400), 1797206400);
        assert_eq!(Bucket::Week.floor(1797206399), 1797206400 - 7 * DAY);
        assert_eq!(Bucket::Month.floor(1798761600), 1798761600);
        assert_eq!(Bucket::Month.floor(1798761599), 1796083200);
        assert_eq!(Bucket::Month.floor(1740787199), 1738368000);
        assert_eq!(Bucket::Month.floor(1709208000), 1706745600);
    }

    // Bucket::next
    #[test]
    fn next_steps_one_bucket() {
        assert_eq!(Bucket::Hour.next(1797512400), 1797512400 + 3600);
        assert_eq!(Bucket::Day.next(1797465600), 1797465600 + DAY);
        assert_eq!(Bucket::Week.next(1797206400), 1797811200);

        for (start, expected) in [
            (1706745600, 1709251200),
            (1738368000, 1740787200),
            (1775001600, 1777593600),
            (1767225600, 1769904000),
            (1796083200, 1798761600),
        ] {
            assert_eq!(Bucket::Month.next(start), expected, "{start}");
        }
    }
}
