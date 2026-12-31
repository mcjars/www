use crate::models::{
    artifact::{
        ApiBuildArtifactV4, ApiInstallationStepDownloadV4, ApiInstallationStepV4, ArtifactArch,
        ArtifactOs, ArtifactRuntime,
    },
    build::ApiBuildV4,
    r#type::ServerSoftwareKind,
};
use std::{collections::HashMap, fmt::Write};

const USER_AGENT: &str = "MCJars";

pub struct InstallScript<'a> {
    pub title: String,
    pub artifact: &'a ApiBuildArtifactV4,
    pub start_command: Option<StartCommand>,
    pub check_os: bool,
    pub check_arch: bool,
}

pub struct StartCommand {
    pub env: Vec<(String, String)>,
    pub args: Vec<String>,
}

impl StartCommand {
    pub fn new(build: &ApiBuildV4, artifact: &ApiBuildArtifactV4, memory: u32) -> Option<Self> {
        if let Some(launch) = &artifact.launch {
            return Some(Self {
                env: launch
                    .env
                    .iter()
                    .flatten()
                    .map(|(name, value)| (name.to_string(), value.to_string()))
                    .collect(),
                args: launch.args.iter().map(|arg| arg.to_string()).collect(),
            });
        }

        let ArtifactRuntime::Java(java) = &artifact.runtime else {
            return None;
        };

        let mut args = vec![
            "java".to_string(),
            format!("-Xms{memory}M"),
            format!("-Xmx{memory}M"),
        ];
        args.extend(
            java.recommended_flags
                .iter()
                .flatten()
                .map(|flag| flag.to_string()),
        );
        args.extend(["-jar".to_string(), "server.jar".to_string()]);
        if matches!(build.software.kind(), ServerSoftwareKind::Server) {
            args.push("nogui".to_string());
        }

        Some(Self {
            env: Vec::new(),
            args,
        })
    }

    fn sh(&self) -> String {
        self.env
            .iter()
            .map(|(name, value)| format!("{name}={}", quote_sh_if_needed(value)))
            .chain(self.args.iter().map(|arg| quote_sh_if_needed(arg)))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn batch(&self) -> Vec<String> {
        let escape = |value: &str| value.replace('%', "%%");

        self.env
            .iter()
            .map(|(name, value)| format!("set \"{name}={}\"", escape(value)))
            .chain(std::iter::once(
                self.args
                    .iter()
                    .map(|arg| {
                        if arg.contains([' ', '&', '|', '<', '>', '^', '(', ')']) {
                            format!("\"{}\"", escape(arg))
                        } else {
                            escape(arg)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" "),
            ))
            .collect()
    }
}

pub fn quote_sh(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

fn quote_sh_if_needed(value: &str) -> String {
    if !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_=+:./,@%".contains(c))
    {
        value.to_string()
    } else {
        quote_sh(value)
    }
}

pub fn quote_powershell(value: &str) -> String {
    let mut quoted = String::with_capacity(value.len() + 2);

    quoted.push('\'');
    for c in value.chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{201b}') {
            quoted.push(c);
        }
        quoted.push(c);
    }
    quoted.push('\'');

    quoted
}

fn check_path(path: &str, allow_root: bool) -> Result<&str, anyhow::Error> {
    if path == "." && allow_root {
        return Ok(path);
    }

    if path.contains(['\\', ':'])
        || path.chars().any(|c| c.is_control())
        || path
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == ".." || part.starts_with('-'))
    {
        anyhow::bail!("unsafe path in installation: {path:?}");
    }

    Ok(path)
}

fn parent(path: &str) -> Option<&str> {
    path.rsplit_once('/').map(|(parent, _)| parent)
}

impl InstallScript<'_> {
    fn is_unpacked(&self, file: &str) -> bool {
        self.artifact
            .installation
            .iter()
            .flatten()
            .any(|step| matches!(step, ApiInstallationStepV4::Unzip(unzip) if unzip.file == file))
    }

    fn requirement(&self) -> Option<String> {
        match &self.artifact.runtime {
            ArtifactRuntime::Java(java) => Some(format!("Java {}", java.version)),
            ArtifactRuntime::Python(python) => Some(match &python.min_glibc {
                Some(glibc) => format!("Python {} and glibc {glibc} or newer", python.version),
                None => format!("Python {}", python.version),
            }),
            ArtifactRuntime::Php(php) => Some(format!("PHP {}", php.version)),
            ArtifactRuntime::Native(native) => native
                .min_glibc
                .as_ref()
                .map(|version| format!("glibc {version} or newer")),
        }
    }

    fn done_message(&self) -> String {
        match self.requirement() {
            Some(requirement) => format!("Installed {}, it needs {requirement}", self.title),
            None => format!("Installed {}", self.title),
        }
    }

    pub fn bash(&self) -> Result<String, anyhow::Error> {
        let steps = || self.artifact.installation.iter().flatten();
        let mut script = String::new();

        writeln!(script, "#!/usr/bin/env bash")?;
        writeln!(script, "# {}", self.title.replace(char::is_control, " "))?;
        writeln!(script, "(")?;
        writeln!(script, "set -e")?;
        writeln!(
            script,
            r#"fail() {{ echo "Error: $1" >&2; exit 1; }}
command -v curl >/dev/null || fail 'curl is not installed'"#
        )?;
        if steps().any(|step| matches!(step, ApiInstallationStepV4::Unzip(_))) {
            writeln!(
                script,
                "command -v unzip >/dev/null || fail 'unzip is not installed'"
            )?;
        }
        if steps().any(
            |step| matches!(step, ApiInstallationStepV4::Download(step) if step.sha256.is_some()),
        ) {
            writeln!(
                script,
                r#"if command -v sha256sum >/dev/null; then sha256() {{ sha256sum "$1" | cut -d ' ' -f 1; }}
elif command -v shasum >/dev/null; then sha256() {{ shasum -a 256 "$1" | cut -d ' ' -f 1; }}
else fail 'sha256sum is not installed'; fi"#
            )?;
        }

        if let Some(platform) = &self.artifact.platform {
            if self.check_os {
                let (name, label) = match platform.os {
                    ArtifactOs::Macos => ("Darwin", "macOS"),
                    ArtifactOs::Linux => ("Linux", "Linux"),
                    ArtifactOs::Android => ("Linux", "Android"),
                    ArtifactOs::Windows => anyhow::bail!("bash script for a windows artifact"),
                };
                writeln!(
                    script,
                    r#"[ "$(uname -s)" = {name} ] || fail 'these files only run on {label}, add os= to the URL to install them anyway'"#
                )?;
            }
            if self.check_arch {
                let (names, label) = match platform.arch {
                    ArtifactArch::Amd64 => ("x86_64|amd64", "amd64"),
                    ArtifactArch::Arm64 => ("aarch64|arm64", "arm64"),
                };
                writeln!(
                    script,
                    r#"case "$(uname -m)" in {names}) ;; *) fail 'these files only run on {label}, add arch= to the URL to choose others' ;; esac"#
                )?;
            }
        }

        writeln!(
            script,
            r#"
echo {}
tmp=$(mktemp -d ./.mcjars.XXXXXX)
trap 'kill $(jobs -p) 2>/dev/null || true; rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
download() {{
  curl -fsSL -A {USER_AGENT} --retry 3 --connect-timeout 15 --speed-limit 1000 --speed-time 30 -o "$2" "$1" </dev/null
}}"#,
            quote_sh(&format!("Installing {}", self.title)),
        )?;

        let mut index = 0;
        for stage in &self.artifact.installation {
            let downloads = stage_downloads(stage, &mut index);

            writeln!(script)?;
            for (i, step) in &downloads {
                writeln!(
                    script,
                    "echo {}\ndownload {} \"$tmp/{i}\" & pid{i}=$!",
                    quote_sh(&format!("Downloading {}", step.file)),
                    quote_sh(&step.url),
                )?;
            }
            for (i, step) in &downloads {
                writeln!(
                    script,
                    "wait $pid{i} || fail {}",
                    quote_sh(&format!("could not download {}", step.file)),
                )?;
                if let Some(sha256) = &step.sha256 {
                    writeln!(
                        script,
                        "[ \"$(sha256 \"$tmp/{i}\")\" = {} ] || fail {}",
                        quote_sh(&sha256.to_ascii_lowercase()),
                        quote_sh(&format!("the checksum of {} is wrong", step.file)),
                    )?;
                }
                if self.is_unpacked(&step.file) {
                    writeln!(
                        script,
                        "unzip -tq \"$tmp/{i}\" >/dev/null 2>&1 || fail {}",
                        quote_sh(&format!("{} is damaged", step.file)),
                    )?;
                }
            }

            for step in stage {
                if let ApiInstallationStepV4::Remove(step) = step {
                    let location = check_path(&step.location, false)?;

                    writeln!(script, "rm -rf {}", quote_sh(&format!("./{location}")))?;
                }
            }

            for (i, step) in &downloads {
                let file = check_path(&step.file, false)?;

                if let Some(parent) = parent(file) {
                    writeln!(script, "mkdir -p {}", quote_sh(&format!("./{parent}")))?;
                }
                let file = quote_sh(&format!("./{file}"));
                writeln!(script, "mv -f \"$tmp/{i}\" {file}")?;
                if let Some(mode) = step.mode {
                    writeln!(script, "chmod {:o} {file}", mode & 0o777)?;
                }
            }

            for step in stage {
                if let ApiInstallationStepV4::Unzip(step) = step {
                    let file = check_path(&step.file, false)?;
                    let location = check_path(&step.location, true)?;

                    writeln!(script, "echo {}", quote_sh(&format!("Unpacking {file}")))?;

                    let mut exclude = "";
                    if let Some(files) = &step.keep {
                        exclude = " ${1:+-x} \"$@\"";

                        writeln!(script, "set --")?;
                        for keep in files {
                            let keep = check_path(keep, false)?;

                            writeln!(
                                script,
                                "if [ -e {} ]; then set -- \"$@\" {}; fi",
                                quote_sh(&if location == "." {
                                    format!("./{keep}")
                                } else {
                                    format!("./{location}/{keep}")
                                }),
                                quote_sh(keep),
                            )?;
                        }
                    }

                    // unzip exits with 1 when it only had warnings
                    writeln!(
                        script,
                        "unzip -qo {}{exclude} -d {} </dev/null || [ $? -eq 1 ] || fail {}",
                        quote_sh(&format!("./{file}")),
                        quote_sh(location),
                        quote_sh(&format!("could not unpack {file}")),
                    )?;
                }
            }
        }

        writeln!(script)?;
        if let Some(command) = &self.start_command {
            writeln!(
                script,
                r#"if [ -e start.sh ]; then
  echo 'Kept your existing start.sh'
else
  printf '%s\n' '#!/bin/sh' 'cd "$(dirname "$0")" || exit 1' {} > start.sh
  chmod +x start.sh
  echo 'Created start.sh'
fi"#,
                quote_sh(&command.sh()),
            )?;
        }
        writeln!(script, "echo {}", quote_sh(&self.done_message()))?;
        writeln!(script, ")")?;

        Ok(script)
    }

    pub fn powershell(&self) -> Result<String, anyhow::Error> {
        let mut script = String::new();
        let mut unpacked = HashMap::new();

        writeln!(script, "# {}", self.title.replace(char::is_control, " "))?;
        writeln!(
            script,
            r#"& {{
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12"#
        )?;
        if self.artifact.platform.is_some() && self.check_os {
            writeln!(
                script,
                "if ($env:OS -ne 'Windows_NT') {{ throw 'These files only run on Windows' }}"
            )?;
        }
        writeln!(
            script,
            r#"
Write-Host {}
$root = (Get-Location).ProviderPath
$tmp = Join-Path $root ('.mcjars.' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp | Out-Null
try {{"#,
            quote_powershell(&format!("Installing {}", self.title)),
        )?;

        let mut index = 0;
        for stage in &self.artifact.installation {
            let downloads = stage_downloads(stage, &mut index);

            for (i, step) in &downloads {
                writeln!(
                    script,
                    "Write-Host {}\nInvoke-WebRequest -UseBasicParsing -UserAgent '{USER_AGENT}' -Uri {} -OutFile (Join-Path $tmp '{i}.zip')",
                    quote_powershell(&format!("Downloading {}", step.file)),
                    quote_powershell(&step.url),
                )?;
                if let Some(sha256) = &step.sha256 {
                    writeln!(
                        script,
                        "if ((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $tmp '{i}.zip')).Hash -ne {}) {{ throw {} }}",
                        quote_powershell(sha256),
                        quote_powershell(&format!("The checksum of {} is wrong", step.file)),
                    )?;
                }
                if self.is_unpacked(&step.file) {
                    writeln!(
                        script,
                        "Write-Host {}\nExpand-Archive -LiteralPath (Join-Path $tmp '{i}.zip') -DestinationPath (Join-Path $tmp '{i}')",
                        quote_powershell(&format!("Unpacking {}", step.file)),
                    )?;
                    unpacked.insert(step.file.as_str(), *i);
                }
            }

            for step in stage {
                if let ApiInstallationStepV4::Remove(step) = step {
                    let path = powershell_path(check_path(&step.location, false)?);

                    writeln!(
                        script,
                        "if (Test-Path -LiteralPath {path}) {{ Remove-Item -Recurse -Force -LiteralPath {path} }}"
                    )?;
                }
            }

            for (i, step) in &downloads {
                let file = check_path(&step.file, false)?;

                if let Some(parent) = parent(file) {
                    writeln!(
                        script,
                        "New-Item -ItemType Directory -Force -Path {} | Out-Null",
                        powershell_path(parent)
                    )?;
                }
                writeln!(
                    script,
                    "Move-Item -Force -LiteralPath (Join-Path $tmp '{i}.zip') -Destination {}",
                    powershell_path(file)
                )?;
            }

            for step in stage {
                if let ApiInstallationStepV4::Unzip(step) = step {
                    let location = check_path(&step.location, true)?;
                    let Some(i) = unpacked.get(step.file.as_str()) else {
                        anyhow::bail!("{:?} is unpacked but never downloaded", step.file);
                    };

                    writeln!(
                        script,
                        "$target = {}\nNew-Item -ItemType Directory -Force -Path $target | Out-Null",
                        powershell_path(location)
                    )?;
                    for keep in step.keep.iter().flatten() {
                        let keep = quote_powershell(check_path(keep, false)?);

                        writeln!(
                            script,
                            "if (Test-Path -LiteralPath (Join-Path $target {keep})) {{ Remove-Item -Recurse -Force -LiteralPath (Join-Path (Join-Path $tmp '{i}') {keep}) -ErrorAction SilentlyContinue }}"
                        )?;
                    }
                    writeln!(
                        script,
                        "Get-ChildItem -Force -LiteralPath (Join-Path $tmp '{i}') | ForEach-Object {{ Copy-Item -Recurse -Force -LiteralPath $_.FullName -Destination $target }}"
                    )?;
                }
            }
        }

        if let Some(command) = &self.start_command {
            let lines = ["@echo off".to_string(), "cd /d \"%~dp0\"".to_string()]
                .into_iter()
                .chain(command.batch())
                .chain(std::iter::once("pause".to_string()))
                .map(|line| quote_powershell(&line))
                .collect::<Vec<_>>()
                .join(", ");

            writeln!(
                script,
                r#"if (Test-Path -LiteralPath (Join-Path $root 'start.bat')) {{
Write-Host 'Kept your existing start.bat'
}} else {{
Set-Content -Encoding ASCII -LiteralPath (Join-Path $root 'start.bat') -Value {lines}
Write-Host 'Created start.bat'
}}"#
            )?;
        }
        writeln!(
            script,
            "Write-Host {}",
            quote_powershell(&self.done_message())
        )?;
        writeln!(
            script,
            "}} finally {{\nRemove-Item -Recurse -Force -LiteralPath $tmp -ErrorAction SilentlyContinue\n}}\n}}"
        )?;

        Ok(script)
    }
}

fn stage_downloads<'a>(
    stage: &'a [ApiInstallationStepV4],
    index: &mut usize,
) -> Vec<(usize, &'a ApiInstallationStepDownloadV4)> {
    stage
        .iter()
        .filter_map(|step| match step {
            ApiInstallationStepV4::Download(step) => {
                *index += 1;

                Some((*index, step))
            }
            _ => None,
        })
        .collect()
}

fn powershell_path(path: &str) -> String {
    format!("(Join-Path $root {})", quote_powershell(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::build::ApiBuildFilterV4;
    use serde_json::{Value, json};
    use std::{
        fs::{self, File},
        path::{Path, PathBuf},
        process::Command,
    };

    const HOSTILE: &str = r#"-n $(touch pwned) `touch pwned` ${HOME} 'a' "b" \ * ; & | # ! ~ é"#;
    const NEW_SHA256: &str = "11507a0e2f5e69d5dfa40a62a1bd7b6ee57e6bcd85c67c9b8431b36fff21c437";

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!("mcjars-script-{}", uuid::Uuid::new_v4()));
            fs::create_dir_all(root.join("server/libraries")).unwrap();
            fs::create_dir_all(root.join("tmp")).unwrap();
            fs::write(root.join("server/libraries/old.jar"), "old").unwrap();
            fs::write(root.join("source.jar"), "new").unwrap();

            Self(root)
        }

        fn server(&self) -> PathBuf {
            self.0.join("server")
        }

        fn replace_libraries(&self, source: &str, sha256: &str) -> ApiBuildArtifactV4 {
            artifact(json!({ "installation": [[
                { "type": "remove", "location": "libraries" },
                {
                    "type": "download",
                    "url": format!("file://{}", self.0.join(source).display()),
                    "file": "libraries/new.jar",
                    "size": 3,
                    "sha256": sha256,
                },
            ]] }))
        }

        fn install(&self, script: &InstallScript) -> bool {
            let path = self.0.join("install.sh");
            fs::write(&path, script.bash().unwrap()).unwrap();

            Command::new("bash")
                .current_dir(self.server())
                .env("TMPDIR", self.0.join("tmp"))
                .stdin(File::open(path).unwrap())
                .output()
                .unwrap()
                .status
                .success()
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn entries(path: &Path) -> Vec<String> {
        let mut names = fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>();
        names.sort();

        names
    }

    fn artifact(fields: Value) -> ApiBuildArtifactV4 {
        let mut value = json!({
            "runtime": { "type": "native" },
            "eula_required": false,
            "installation": [[
                { "type": "download", "url": "https://example.com/server.jar", "file": "server.jar", "size": 3 },
            ]],
        });
        for (key, field) in fields.as_object().unwrap() {
            value[key] = field.clone();
        }

        serde_json::from_value(value).unwrap()
    }

    fn script(artifact: &ApiBuildArtifactV4) -> InstallScript<'_> {
        InstallScript {
            title: "Paper 1.21.4".to_string(),
            artifact,
            start_command: None,
            check_os: false,
            check_arch: false,
        }
    }

    fn start_command(software: &str, artifact: ApiBuildArtifactV4) -> Option<StartCommand> {
        let build: ApiBuildV4 = serde_json::from_value(json!({
            "uuid": uuid::Uuid::new_v4(),
            "software": software,
            "channel": "stable",
            "name": "#1",
            "artifacts": [],
            "changes": [],
        }))
        .unwrap();

        StartCommand::new(&build, &artifact, 2500)
    }

    fn java_artifact() -> ApiBuildArtifactV4 {
        artifact(json!({
            "runtime": { "type": "java", "version": 21, "recommended_flags": ["-XX:+UseZGC"] },
        }))
    }

    fn best_cpu_level(filter: Value, artifacts: &[ApiBuildArtifactV4]) -> Option<Option<i16>> {
        let filter: ApiBuildFilterV4 = serde_json::from_value(filter).unwrap();

        filter
            .best_artifact(artifacts)
            .map(|artifact| artifact.platform.as_ref().and_then(|p| p.cpu_level))
    }

    // quote_sh
    #[test]
    fn shell_quoting_survives_a_round_trip_through_bash() {
        for text in ["", "plain", HOSTILE, "a\nb\n", "''", "\\'"] {
            let output = Command::new("bash")
                .arg("-c")
                .arg(format!("printf '<%s>' {}", quote_sh(text)))
                .output()
                .unwrap();

            assert_eq!(
                String::from_utf8(output.stdout).unwrap(),
                format!("<{text}>")
            );
        }
    }

    // quote_powershell
    #[test]
    fn powershell_quoting_doubles_every_kind_of_single_quote() {
        assert_eq!(quote_powershell("$(x) `n \"y\""), "'$(x) `n \"y\"'");
        assert_eq!(
            quote_powershell("'\u{2018}\u{2019}\u{201A}\u{201B}"),
            "'''\u{2018}\u{2018}\u{2019}\u{2019}\u{201A}\u{201A}\u{201B}\u{201B}'"
        );
    }

    // InstallScript
    fn renders([file, location, keep, remove]: [&str; 4]) -> [bool; 2] {
        let artifact = artifact(json!({ "installation": [
            [
                { "type": "download", "url": "https://example.com/a", "file": file, "size": 3 },
                { "type": "download", "url": "https://example.com/b", "file": "b.zip", "size": 3 },
            ],
            [{ "type": "unzip", "file": "b.zip", "location": location, "keep": [keep] }],
            [{ "type": "remove", "location": remove }],
        ] }));
        let script = script(&artifact);

        [script.bash().is_ok(), script.powershell().is_ok()]
    }

    const SAFE_PATHS: [&str; 4] = ["libs/server.jar", "data", "config/a.yml", "old"];

    #[test]
    fn unsafe_paths_are_rejected_in_every_step() {
        assert_eq!(renders(SAFE_PATHS), [true, true]);

        for path in [
            "",
            "..",
            "../a",
            "a/../../b",
            "/etc/a",
            "a\\b",
            "C:a",
            "-rf",
            "a\nb",
            "a\0b",
        ] {
            for step in 0..SAFE_PATHS.len() {
                let mut paths = SAFE_PATHS;
                paths[step] = path;

                assert_eq!(renders(paths), [false, false], "{path:?} in {paths:?}");
            }
        }
    }

    #[test]
    fn the_server_folder_itself_is_only_allowed_as_unzip_location() {
        for (step, allowed) in [false, true, false, false].into_iter().enumerate() {
            let mut paths = SAFE_PATHS;
            paths[step] = ".";

            assert_eq!(renders(paths), [allowed, allowed], "{paths:?}");
        }
    }

    #[test]
    fn a_failed_stage_leaves_the_existing_folder_alone() {
        for (source, sha256) in [
            ("missing.jar", NEW_SHA256),
            ("source.jar", "0".repeat(64).as_str()),
        ] {
            let sandbox = Sandbox::new();
            let artifact = sandbox.replace_libraries(source, sha256);

            assert!(!sandbox.install(&script(&artifact)), "{source}");
            assert_eq!(entries(&sandbox.server()), ["libraries"]);
            assert_eq!(entries(&sandbox.server().join("libraries")), ["old.jar"]);
            assert!(entries(&sandbox.0.join("tmp")).is_empty());
        }
    }

    #[test]
    fn a_good_stage_replaces_the_existing_folder() {
        let sandbox = Sandbox::new();
        let artifact = sandbox.replace_libraries("source.jar", NEW_SHA256);

        assert!(sandbox.install(&script(&artifact)));
        assert_eq!(entries(&sandbox.server()), ["libraries"]);
        assert_eq!(entries(&sandbox.server().join("libraries")), ["new.jar"]);
        assert!(entries(&sandbox.0.join("tmp")).is_empty());
    }

    #[test]
    fn build_text_is_never_executed() {
        let sandbox = Sandbox::new();
        let artifact = sandbox.replace_libraries("source.jar", NEW_SHA256);
        let mut script = script(&artifact);
        script.title = format!("{HOSTILE}\ntouch pwned\n");
        script.start_command = Some(StartCommand {
            env: vec![("TEXT".to_string(), HOSTILE.to_string())],
            args: ["sh", "-c", r#"printf '%s|%s' "$TEXT" "$1""#, "sh", HOSTILE]
                .map(String::from)
                .to_vec(),
        });

        assert!(sandbox.install(&script));

        let output = Command::new("bash")
            .arg("start.sh")
            .current_dir(sandbox.server())
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            format!("{HOSTILE}|{HOSTILE}")
        );
        assert_eq!(entries(&sandbox.server()), ["libraries", "start.sh"]);
    }

    #[test]
    fn an_existing_start_script_is_kept() {
        let sandbox = Sandbox::new();
        let artifact = sandbox.replace_libraries("source.jar", NEW_SHA256);
        let mut script = script(&artifact);
        script.start_command = Some(StartCommand {
            env: vec![],
            args: vec!["true".to_string()],
        });
        let start = sandbox.server().join("start.sh");
        fs::write(&start, "mine").unwrap();

        assert!(sandbox.install(&script));
        assert_eq!(fs::read_to_string(start).unwrap(), "mine");
    }

    // StartCommand::new
    #[test]
    fn java_options_precede_the_jar_and_only_servers_get_nogui() {
        for (software, program_args) in [("paper", vec!["nogui"]), ("velocity", vec![])] {
            let args = start_command(software, java_artifact()).unwrap().args;
            let jar = args.iter().position(|arg| arg == "-jar").unwrap();

            assert!(args[..jar].iter().any(|arg| arg == "-Xmx2500M"), "{args:?}");
            assert!(args[..jar].iter().any(|arg| arg == "-XX:+UseZGC"));
            assert_eq!(args[jar + 1], "server.jar");
            assert_eq!(args[jar + 2..], program_args);
        }
    }

    #[test]
    fn an_explicit_launch_wins_and_native_without_one_has_no_start_command() {
        let launch = json!({ "args": ["./server", "--port", "1"], "env": { "A": "b" } });
        let command = start_command("paper", artifact(json!({ "launch": launch }))).unwrap();

        assert_eq!(command.args, ["./server", "--port", "1"]);
        assert_eq!(command.env, [("A".to_string(), "b".to_string())]);
        assert!(start_command("paper", artifact(json!({}))).is_none());
    }

    // ApiBuildFilterV4::best_artifact
    #[test]
    fn the_highest_cpu_level_the_machine_supports_wins() {
        let artifacts = [2, 4, 1, 3].map(|level| {
            artifact(json!({ "platform": { "os": "linux", "arch": "amd64", "cpu_level": level } }))
        });
        let best = |level: Option<i16>, artifacts: &[_]| {
            best_cpu_level(
                json!({ "os": "linux", "arch": "amd64", "cpu_level": level }),
                artifacts,
            )
        };

        assert_eq!(best(Some(3), &artifacts), Some(Some(3)));
        assert_eq!(best(None, &artifacts), Some(Some(1)));
        assert_eq!(best(Some(3), &artifacts[1..2]), None);
    }

    #[test]
    fn only_artifacts_for_the_platform_or_without_one_fit() {
        let linux = json!({ "os": "linux", "arch": "amd64", "libc": "musl" });
        for platform in [
            json!({ "os": "windows", "arch": "amd64" }),
            json!({ "os": "linux", "arch": "arm64", "libc": "musl" }),
            json!({ "os": "linux", "arch": "amd64", "libc": "glibc" }),
        ] {
            let artifacts = [artifact(json!({ "platform": platform }))];

            assert_eq!(best_cpu_level(linux.clone(), &artifacts), None);
            assert_eq!(best_cpu_level(platform, &artifacts), Some(None));
        }

        assert_eq!(best_cpu_level(linux, &[artifact(json!({}))]), Some(None));
    }
}
