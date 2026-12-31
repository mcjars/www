use super::{
    build::InstallationStepRemove,
    r#type::{ServerSoftwareKind, V4_SOFTWARE},
};
use serde::{Deserialize, Serialize};
use sqlx::prelude::Type;
use std::collections::BTreeMap;
use utoipa::ToSchema;

#[derive(ToSchema, Serialize, Deserialize, Type, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
#[schema(rename_all = "lowercase")]
#[sqlx(type_name = "artifact_os", rename_all = "UPPERCASE")]
pub enum ArtifactOs {
    Linux,
    Windows,
    Macos,
    Android,
}

#[derive(ToSchema, Serialize, Deserialize, Type, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
#[schema(rename_all = "lowercase")]
#[sqlx(type_name = "artifact_arch", rename_all = "UPPERCASE")]
pub enum ArtifactArch {
    Amd64,
    Arm64,
}

#[derive(ToSchema, Serialize, Deserialize, Type, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
#[schema(rename_all = "lowercase")]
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
    #[serde(rename = "python")]
    Python(#[schema(inline)] ArtifactRuntimePython),
    #[serde(rename = "php")]
    Php(#[schema(inline)] ArtifactRuntimePhp),
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ArtifactRuntimeJava {
    pub version: u16,
    pub recommended_flags: Option<Vec<compact_str::CompactString>>,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ArtifactRuntimeNative {
    pub min_glibc: Option<compact_str::CompactString>,
    pub required_libs: Option<Vec<compact_str::CompactString>>,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ArtifactRuntimePython {
    pub version: compact_str::CompactString,
    pub min_glibc: Option<compact_str::CompactString>,
    pub required_libs: Option<Vec<compact_str::CompactString>>,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ArtifactRuntimePhp {
    pub version: compact_str::CompactString,
    pub required_extensions:
        Option<BTreeMap<compact_str::CompactString, compact_str::CompactString>>,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ArtifactLaunch {
    pub args: Vec<compact_str::CompactString>,
    pub env: Option<BTreeMap<compact_str::CompactString, compact_str::CompactString>>,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
#[serde(tag = "type")]
#[schema(title = "InstallationStepV4")]
pub enum ApiInstallationStepV4 {
    #[serde(rename = "download")]
    Download(#[schema(inline)] ApiInstallationStepDownloadV4),
    #[serde(rename = "unzip")]
    Unzip(#[schema(inline)] ApiInstallationStepUnzipV4),
    #[serde(rename = "remove")]
    Remove(#[schema(inline)] InstallationStepRemove),
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ApiInstallationStepDownloadV4 {
    pub url: compact_str::CompactString,
    pub file: compact_str::CompactString,
    pub size: u64,
    pub sha256: Option<compact_str::CompactString>,
    pub mode: Option<u32>,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct ApiInstallationStepUnzipV4 {
    pub file: compact_str::CompactString,
    pub location: compact_str::CompactString,
    pub keep: Option<Vec<compact_str::CompactString>>,
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
#[schema(title = "BuildArtifactV4")]
pub struct ApiBuildArtifactV4 {
    #[schema(inline)]
    pub platform: Option<ArtifactPlatform>,
    #[schema(inline)]
    pub runtime: ArtifactRuntime,
    #[schema(inline)]
    pub launch: Option<ArtifactLaunch>,
    pub eula_required: bool,

    pub installation: Vec<Vec<ApiInstallationStepV4>>,
}

impl ApiBuildArtifactV4 {
    pub fn aggregate_sql(builds_table: &str) -> compact_str::CompactString {
        let eula_types = V4_SOFTWARE
            .iter()
            .filter(|software| matches!(software.kind(), ServerSoftwareKind::Server))
            .map(|software| software.type_name())
            .collect::<Vec<_>>()
            .join(",");

        compact_str::format_compact!(
            r#"(
                SELECT COALESCE(JSONB_AGG(JSONB_BUILD_OBJECT(
                    'platform', CASE WHEN build_artifacts.os IS NOT NULL THEN JSONB_BUILD_OBJECT(
                        'os', LOWER(build_artifacts.os::text),
                        'arch', LOWER(build_artifacts.arch::text),
                        'libc', LOWER(build_artifacts.libc::text),
                        'cpu_level', build_artifacts.cpu_level
                    ) END,
                    'runtime', CASE WHEN build_artifacts.runtime->>'type' = 'java' THEN JSONB_BUILD_OBJECT(
                        'type', 'java',
                        'version', COALESCE(
                            (build_artifacts.runtime->>'version')::smallint,
                            (SELECT minecraft_versions.java FROM minecraft_versions WHERE minecraft_versions.id = {builds_table}.version_id),
                            CASE WHEN {builds_table}.created >= '2026-07-01' THEN 25 ELSE 21 END
                        ),
                        'recommended_flags', (
                            SELECT recommended_java_flags.flags
                            FROM recommended_java_flags
                            WHERE
                                recommended_java_flags.type = {builds_table}.type
                                AND (
                                    recommended_java_flags.version_id = {builds_table}.version_id
                                    OR recommended_java_flags.project_version_id = {builds_table}.project_version_id
                                )
                            LIMIT 1
                        )
                    ) ELSE build_artifacts.runtime END,
                    'launch', build_artifacts.launch,
                    'eula_required', {builds_table}.type = ANY('{{{eula_types}}}'::server_type[]) AND COALESCE((
                        SELECT
                            minecraft_versions.created >= '2014-07-10 14:28:48'
                            OR minecraft_versions.id IN ('1.7.10-pre2', '1.7.10-pre3', '1.7.10-pre4')
                            OR (minecraft_versions.id = '1.7.10' AND {builds_table}.type <> 'PAPER')
                        FROM minecraft_versions
                        WHERE minecraft_versions.id = {builds_table}.version_id
                    ), false),
                    'installation', build_artifacts.installation
                ) ORDER BY build_artifacts.id), '[]')
                FROM build_artifacts
                WHERE build_artifacts.build_id = {builds_table}.id
            )"#
        )
    }
}
