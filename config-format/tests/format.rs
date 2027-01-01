use config_format::{format, parse};
use serde_json::json;

fn text(file: &str, content: &str) -> String {
    format(file, content).unwrap().0
}

fn version(file: &str, content: &str) -> Option<(String, serde_json::Value)> {
    format(file, content).unwrap().1
}

fn nested(open: &str, close: &str, depth: usize) -> String {
    format!("{}{}", open.repeat(depth), close.repeat(depth))
}

// format

#[test]
fn equal_configs_format_identically_and_idempotently() {
    let cases = [
        (
            "a.yml",
            "# header\nb: 1\n\na:\n  y: 2\n  x: 1\n",
            "a:\n  x: 1\n  y: 2\nb: 1\n",
        ),
        (
            "a.json5",
            "// c\n{b: 1, a: {y: 2, x: 1,},}",
            "{\"a\": {\"x\": 1, \"y\": 2}, \"b\": 1}",
        ),
        ("a.properties", "# c\nb=1\n\na=2\n", "a=2\nb=1\n"),
        (
            "a.toml",
            "# c\na = 1\n\n[t]\nb = 2\n",
            "a = 1\n[t]\nb = 2\n",
        ),
    ];

    for (file, left, right) in cases {
        let once = text(file, left);
        assert_eq!(once, text(file, right), "{file}");
        assert_eq!(text(file, &once), once, "{file} not idempotent");
    }
}

#[test]
fn crlf_formats_like_lf() {
    let cases = [
        ("a.yml", "# c\nb: 1\na: x\n"),
        ("a.json5", "// c\n{b: 1,\na: 'x'}\n"),
        ("a.properties", "# c\nb=1\na=x\n"),
        ("a.toml", "# c\nb = 1\na = 'x'\n"),
    ];

    for (file, lf) in cases {
        assert_eq!(
            text(file, &lf.replace('\n', "\r\n")),
            text(file, lf),
            "{file}"
        );
    }
}

#[test]
fn yaml_booleans_are_strict() {
    let out = text("a.yml", "a: yes\nb: no\nc: true\n");
    assert_eq!(
        parse("a.yml", &out).unwrap(),
        Some(json!({"a": "yes", "b": "no", "c": true}))
    );
}

#[test]
fn yaml_masks_seed_dash_keys_at_any_depth() {
    let doc = |n: &str, s: &str| format!("a:\n  b:\n    seed-n: {n}\n    seed-s: \"{s}\"\n");
    assert_eq!(text("a.yml", &doc("1", "x")), text("a.yml", &doc("2", "y")));
    assert!(!text("a.yml", &doc("123456", "secretseed")).contains("secretseed"));

    // only the `seed-` prefix is masked in YAML
    assert_ne!(text("a.yml", "seedx: 1\n"), text("a.yml", "seedx: 2\n"));
}

#[test]
fn worlds_yml_masks_every_world_seed() {
    let doc = "worlds:\n  world:\n    seed: 123\n  nether:\n    seed: abc\n";
    let expected = "worlds:\n  nether:\n    seed: xxx\n  world:\n    seed: xxx\n";

    assert_eq!(text("worlds.yml", doc), expected);
    assert_eq!(text("mohist-config/worlds.yml", doc), expected);
    assert!(text("other.yml", doc).contains("123"));
}

#[test]
fn config_yml_masks_stats_only_when_string() {
    assert_eq!(
        text("config.yml", "stats_uuid: aaa\nstats: bbb\n"),
        text("config.yml", "stats_uuid: ccc\nstats: ddd\n")
    );
    assert_ne!(
        text("config.yml", "stats:\n  x: 1\n"),
        text("config.yml", "stats:\n  x: 2\n")
    );
    assert_ne!(
        text("other.yml", "stats_uuid: aaa\n"),
        text("other.yml", "stats_uuid: ccc\n")
    );
}

#[test]
fn bedrock_configs_mask_generated_server_ids() {
    let id = "0b7e1c52-6a0e-4c8e-9a58-3f1d2c4b5a69";
    let cases = [
        ("config.yml", "metrics-uuid: ID\n"),
        ("config.yml", "metrics:\n  enabled: true\n  uuid: ID\n"),
        (
            "server-settings.yml",
            "bstats-settings:\n  enable: true\n  server-uuid: ID\n",
        ),
        (
            "settings.yml",
            "bstats:\n  enabled: true\n  server-uuid: ID\n",
        ),
    ];

    for (file, doc) in cases {
        let content = doc.replace("ID", id);
        assert_eq!(text(file, &content), doc.replace("ID", "xxx"), "{file}");
        assert_eq!(text("other.yml", &content), content, "{file}");
    }
}

#[test]
fn settings_yml_masks_rcon_password_of_any_type_only_when_set() {
    let doc = |password: &str| {
        format!("network:\n  rcon:\n    enabled: true\n    password: {password}\n")
    };

    for password in ["hunter2", "123456", "\"123456\"", "12.5", "true"] {
        assert_eq!(
            text("settings.yml", &doc(password)),
            doc("xxx"),
            "{password}"
        );
    }
    assert_eq!(
        parse("settings.yml", &text("settings.yml", &doc("\"\""))).unwrap(),
        Some(json!({"network": {"rcon": {"enabled": true, "password": ""}}}))
    );
}

#[test]
fn bedrock_configs_without_masked_keys_are_unchanged() {
    let cases = [
        ("config.yml", "metrics: true\n"),
        ("config.yml", "metrics:\n  enabled: true\n"),
        ("server-settings.yml", "bstats-settings: true\n"),
        ("server-settings.yml", "bstats-settings:\n  enable: true\n"),
        ("settings.yml", "bstats: true\nnetwork: true\n"),
        ("settings.yml", "network:\n  rcon: true\n"),
        ("settings.yml", "network:\n  rcon:\n    enabled: true\n"),
    ];

    for (file, doc) in cases {
        assert_eq!(text(file, doc), doc, "{file}");
    }
}

#[test]
fn yaml_version_key_precedence() {
    assert_eq!(
        version("a.yml", "version: 2\nconfig-version: 5\n_version: 1\n"),
        Some(("config-version".into(), json!(5)))
    );
    assert_eq!(
        version("a.yml", "config-version-do-not-modify: 3\n_version: 1\n"),
        Some(("_version".into(), json!(1)))
    );
    assert_eq!(version("a.yml", "other: 1\n"), None);
    assert_eq!(version("pufferfish.yml", "config-version: 5\n"), None);
}

#[test]
fn yaml_long_strings_are_not_wrapped() {
    let long = "word ".repeat(80).trim_end().to_string();
    let out = text("a.yml", &format!("a: \"{long}\"\n"));
    assert!(out.lines().any(|l| l.contains(&long)), "{out}");
}

#[test]
fn empty_yaml_is_null() {
    assert_eq!(text("a.yml", ""), "");
    assert_eq!(text("a.yml", "# only comments\n\n"), "");
    assert_eq!(parse("a.yml", "").unwrap(), Some(json!(null)));
}

#[test]
fn json5_masks_seed_prefixed_keys() {
    assert_eq!(
        text("a.json", "{seed: 1, seedling: 'abc'}"),
        text("a.json", "{seed: 2, seedling: 'def'}")
    );
    assert_ne!(
        text("a.json", "{notseed: 1}"),
        text("a.json", "{notseed: 2}")
    );
}

#[test]
fn properties_masks_management_secret() {
    let out = text(
        "server.properties",
        "management-server-secret=hunter2\na=1\n",
    );
    assert!(!out.contains("hunter2"));
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        ["a=1", "management-server-secret=xxx"]
    );
}

#[test]
fn properties_masks_rcon_password_only_when_set() {
    let out = text(
        "server.properties",
        "management-server-secret=hunter2\nrcon.password=hunter3\n",
    );
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        ["management-server-secret=xxx", "rcon.password=xxx"]
    );
    assert_eq!(
        text("server.properties", "rcon.password=\n").trim_end(),
        "rcon.password="
    );
}

#[test]
fn toml_duplicate_keys_are_accepted() {
    assert!(format("a.toml", "a = 1\na = 2\n").is_ok());
    assert!(format("a.toml", "[t]\na = 1\na = 'x'\n").is_ok());
}

#[test]
fn toml_config_version_is_top_level_only() {
    assert_eq!(
        version("a.toml", "config-version = \"2.7\"\n"),
        Some(("config-version".into(), json!("2.7")))
    );
    assert_eq!(
        version("a.toml", "config-version = 3\n"),
        Some(("config-version".into(), json!(3)))
    );
    assert_eq!(version("a.toml", "[t]\nconfig-version = 3\n"), None);
}

#[test]
fn velocity_toml_masks_forwarding_secret() {
    let out = text(
        "velocity.toml",
        "forwarding-secret = \"hunter2\"\nbind = \"0.0.0.0\"\n",
    );
    assert!(out.contains("forwarding-secret = \"xxx\""));
    assert!(!out.contains("hunter2"));

    assert!(text("other.toml", "forwarding-secret = \"hunter2\"\n").contains("hunter2"));
}

#[test]
fn invalid_input_is_rejected() {
    assert!(format("a.yml", "a: [1, 2\n").is_err());
    assert!(format("a.json5", "{a: }").is_err());
    assert!(format("a.toml", "a = \n").is_err());
}

#[test]
fn deep_json5_is_rejected() {
    let doc = nested("[", "]", 200);
    assert!(format("a.json5", &doc).is_err());
    assert!(parse("a.json5", &doc).is_err());

    // well under the 128 limit must still be accepted
    assert!(format("a.json5", &nested("[", "]", 100)).is_ok());
}

#[test]
fn deep_yaml_is_rejected() {
    let doc = format!("a: {}\n", nested("[", "]", 200));
    assert!(format("a.yml", &doc).is_err());
    assert!(parse("a.yml", &doc).is_err());

    assert!(format("a.yml", &format!("a: {}\n", nested("[", "]", 60))).is_ok());
}

#[test]
fn deep_toml_is_rejected() {
    let doc = format!("a = {}\n", nested("[", "]", 200));
    assert!(format("a.toml", &doc).is_err());
    assert!(parse("a.toml", &doc).is_err());
}

#[test]
fn deep_toml_dotted_keys_in_inline_tables_are_rejected() {
    let doc = |segments: usize, depth: usize| {
        let open = format!("{{{}=", vec!["a"; segments].join("."));
        format!("v={}1{}\n", open.repeat(depth), "}".repeat(depth))
    };

    for (segments, depth) in [(79, 79), (70, 2)] {
        let doc = doc(segments, depth);
        assert!(format("a.toml", &doc).is_err());
        assert!(parse("a.toml", &doc).is_err());
    }

    assert!(format("a.toml", &doc(70, 1)).is_ok());
    assert!(parse("a.toml", &doc(70, 1)).is_ok());
}

#[test]
fn deep_toml_behind_mismatched_brackets_is_rejected() {
    let key = vec!["a"; 80].join(".");
    let levels: String = (1..=46)
        .map(|depth| {
            let open = "[".repeat(81 - depth);
            let close = "]".repeat(80 - depth);

            format!("x={open}{{]}}{close},{key}={{")
        })
        .collect();
    let doc = format!("v={{{levels}");

    assert!(format("a.toml", &doc).is_err());
    assert!(parse("a.toml", &doc).is_err());
}

#[test]
fn node_count_limit_is_enforced() {
    let items = vec!["1"; 100_001].join(",");
    assert!(format("a.json5", &format!("[{items}]")).is_err());
    assert!(format("a.yml", &format!("a: [{items}]\n")).is_err());
}

// parse

#[test]
fn parse_properties_flat_map() {
    assert_eq!(
        parse("a.properties", "# c\n a = b=c \nflag\nk=1\nk=2\n").unwrap(),
        Some(json!({"a": "b=c", "flag": "", "k": "2"}))
    );
}

#[test]
fn parse_toml_lenient_scopes() {
    assert_eq!(
        parse(
            "a.toml",
            "a = 1\na = 2\n[x]\nk = 1\n[y]\nk = 2\n[[e]]\nn = 1\nn = 3\n[[e]]\nn = 2\n"
        )
        .unwrap(),
        Some(json!({
            "a": 2,
            "x": {"k": 1},
            "y": {"k": 2},
            "e": [{"n": 3}, {"n": 2}],
        }))
    );
}

#[test]
fn parse_toml_special_values() {
    let parsed = parse("a.toml", "d = 1979-05-27T07:32:00Z\nn = nan\ni = inf\n")
        .unwrap()
        .unwrap();
    assert!(parsed["d"].as_str().unwrap().starts_with("1979-05-27"));
    assert_eq!(parsed["n"], json!(null));
    assert_eq!(parsed["i"], json!(null));
}

#[test]
fn parse_unsupported_is_none() {
    assert_eq!(parse("a.conf", "a = 1\n").unwrap(), None);
}
