mod budget;
mod toml;

const MAX_NODES: usize = 100_000;

fn check_budget<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<(), D::Error> {
    let nodes = std::cell::Cell::new(MAX_NODES);

    serde::de::DeserializeSeed::deserialize(budget::NodeBudget::new(&nodes), deserializer)
}

fn yaml_options() -> serde_saphyr::Options {
    serde_saphyr::options! {
        budget: serde_saphyr::budget! {
            max_nodes: MAX_NODES,
        },
        strict_booleans: true,
    }
}

fn yaml_serializer_options() -> serde_saphyr::SerializerOptions {
    serde_saphyr::ser_options! {
        folded_wrap_chars: usize::MAX,
    }
}

fn parse_yaml(content: &str) -> Result<serde_json::Value, anyhow::Error> {
    if content.trim().is_empty() {
        return Ok(serde_json::Value::Null);
    }

    Ok(serde_saphyr::from_str_with_options(
        content,
        yaml_options(),
    )?)
}

fn parse_json5(content: &str) -> Result<serde_json::Value, anyhow::Error> {
    check_budget(&mut json5::Deserializer::from_str(content))?;

    Ok(json5::from_str(content)?)
}

fn mask() -> serde_json::Value {
    serde_json::Value::String("xxx".to_string())
}

pub fn format(
    file: &str,
    content: &str,
) -> Result<(String, Option<(String, serde_json::Value)>), anyhow::Error> {
    let mut value = String::new();
    let mut key_value = None;

    for line in content.trim().lines() {
        if line.trim_start().starts_with('#') || line.trim().is_empty() {
            continue;
        }

        value.push_str(line);
        value.push('\n');
    }

    if file.ends_with(".properties") {
        let mut data = value.lines().collect::<Vec<&str>>();
        data.sort();

        for line in data.iter_mut() {
            if line.starts_with("management-server-secret=") {
                *line = "management-server-secret=xxx";
            } else if line
                .strip_prefix("rcon.password=")
                .is_some_and(|password| !password.is_empty())
            {
                *line = "rcon.password=xxx";
            }
        }

        value = data.join("\n");
    } else if file.ends_with(".yml") || file.ends_with(".yaml") {
        let mut parsed = parse_yaml(&value)?;

        match file {
            "config.yml" => {
                if let Some(stats_uuid) = parsed.get_mut("stats_uuid")
                    && stats_uuid.is_string()
                {
                    *stats_uuid = mask();
                }

                if let Some(stats) = parsed.get_mut("stats")
                    && stats.is_string()
                {
                    *stats = mask();
                }

                if let Some(metrics_uuid) = parsed.get_mut("metrics-uuid")
                    && metrics_uuid.is_string()
                {
                    *metrics_uuid = mask();
                }

                if let Some(uuid) = parsed.pointer_mut("/metrics/uuid")
                    && uuid.is_string()
                {
                    *uuid = mask();
                }
            }
            "server-settings.yml" => {
                if let Some(server_uuid) = parsed.pointer_mut("/bstats-settings/server-uuid")
                    && server_uuid.is_string()
                {
                    *server_uuid = mask();
                }
            }
            "settings.yml" => {
                if let Some(password) = parsed.pointer_mut("/network/rcon/password")
                    && password
                        .as_str()
                        .is_none_or(|password| !password.is_empty())
                {
                    *password = mask();
                }

                if let Some(server_uuid) = parsed.pointer_mut("/bstats/server-uuid")
                    && server_uuid.is_string()
                {
                    *server_uuid = mask();
                }
            }
            "leaves.yml" => {
                if let Some(server_id) = parsed.get_mut("server-id")
                    && server_id.is_string()
                {
                    *server_id = mask();
                }
            }
            "mohist-config/worlds.yml" | "worlds.yml" => {
                if let Some(serde_json::Value::Object(worlds)) = parsed.get_mut("worlds") {
                    for world in worlds.values_mut() {
                        if let Some(seed) = world.get_mut("seed") {
                            *seed = mask();
                        }
                    }
                }
            }
            _ => {}
        }

        if file != "pufferfish.yml" {
            for key in [
                "config-version",
                "version",
                "_version",
                "config-version-do-not-modify",
            ] {
                if let Some(version) = parsed.get(key) {
                    key_value = Some((key.to_string(), version.clone()));
                    break;
                }
            }
        }

        process_keys_recursively(&mut parsed, None, "seed-");
        if !parsed.is_null() {
            value = serde_saphyr::to_string_with_options(&parsed, yaml_serializer_options())?;
        }
    } else if file.ends_with(".json") || file.ends_with(".json5") {
        let mut parsed = parse_json5(&value)?;

        process_keys_recursively(&mut parsed, None, "seed");
        value = serde_json::to_string_pretty(&parsed)?;
    } else if file.ends_with(".toml") {
        let parsed = toml::parse_lenient(&value)?;

        if let Some(version) = parsed.get("config-version")
            && (version.is_string() || version.is_number())
        {
            key_value = Some(("config-version".to_string(), version.clone()));
        }
    }

    if file == "velocity.toml" {
        for line in value.lines() {
            if line.starts_with("forwarding-secret =") {
                value = value.replace(line, r#"forwarding-secret = "xxx""#);
                break;
            }
        }
    }

    Ok((value, key_value))
}

/// Parses a config into JSON, `None` when the format is not supported.
pub fn parse(file: &str, content: &str) -> Result<Option<serde_json::Value>, anyhow::Error> {
    if file.ends_with(".properties") {
        let mut map = serde_json::Map::new();

        for line in content.trim().lines() {
            if line.trim_start().starts_with('#') || line.trim().is_empty() {
                continue;
            }

            let (key, value) = line.split_once('=').unwrap_or((line, ""));
            map.insert(
                key.trim().to_string(),
                serde_json::Value::String(value.trim().to_string()),
            );
        }

        Ok(Some(serde_json::Value::Object(map)))
    } else if file.ends_with(".yml") || file.ends_with(".yaml") {
        parse_yaml(content).map(Some)
    } else if file.ends_with(".json") || file.ends_with(".json5") {
        parse_json5(content).map(Some)
    } else if file.ends_with(".toml") {
        toml::parse_lenient(content).map(Some)
    } else {
        Ok(None)
    }
}

fn process_keys_recursively(value: &mut serde_json::Value, key: Option<&str>, seed_prefix: &str) {
    match value {
        serde_json::Value::Object(map) => {
            let mut entries: Vec<(String, serde_json::Value)> =
                std::mem::take(map).into_iter().collect();

            entries.sort_by(|(k1, _), (k2, _)| k1.cmp(k2));

            for (k, v) in entries.iter_mut() {
                process_keys_recursively(v, Some(k), seed_prefix);
            }

            *map = serde_json::Map::from_iter(entries);
        }
        serde_json::Value::Array(seq) => {
            for item in seq.iter_mut() {
                process_keys_recursively(item, None, seed_prefix);
            }
        }
        serde_json::Value::String(_) | serde_json::Value::Number(_) => {
            if let Some(key) = key
                && key.starts_with(seed_prefix)
            {
                *value = mask();
            }
        }
        _ => {}
    }
}
