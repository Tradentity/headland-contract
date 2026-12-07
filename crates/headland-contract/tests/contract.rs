//! The generated types agree with contracts/v1: every valid example parses and round-trips, every invalid
//! example is refused (except the rules listed in SCHEMA_ONLY, which only a JSON Schema validator checks),
//! and the content_hash vectors reproduce.

use headland_contract::{
    DatasetSchema, LakeManifest, ManifestV2, Status, content_hash, parse_dataset_schema,
    parse_lake_manifest, parse_manifest, parse_status,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Invalid examples the parse_* functions accept (only a JSON Schema validator refuses them). Empty: the
/// parse_* functions enforce every rule the generator misses. Keep it that way.
const SCHEMA_ONLY: &[(&str, &str)] = &[];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/v1")
}

fn files(dir: &str) -> Vec<PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(root().join("examples").join(dir))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    v.sort();
    v
}

fn kind(p: &Path) -> String {
    let n = p.file_name().unwrap().to_string_lossy().to_string();
    n.split("--").next().unwrap().to_string()
}

fn parse<T: DeserializeOwned + serde::Serialize>(
    b: &[u8],
    entry: impl Fn(&[u8]) -> Result<T, headland_contract::ContractError>,
) -> Result<Value, String> {
    let t: T = entry(b).map_err(|e| e.to_string())?;
    // round trip: serialise and parse again; the value must be stable
    let v = serde_json::to_value(&t).map_err(|e| e.to_string())?;
    let t2: T = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
    let v2 = serde_json::to_value(&t2).map_err(|e| e.to_string())?;
    if v != v2 {
        return Err("round trip changed the value".into());
    }
    Ok(v)
}

fn check(p: &Path) -> Result<Value, String> {
    let b = std::fs::read(p).unwrap();
    match kind(p).as_str() {
        "manifest" => parse::<ManifestV2>(&b, parse_manifest),
        "status" => parse::<Status>(&b, parse_status),
        "lake-manifest" => parse::<LakeManifest>(&b, parse_lake_manifest),
        "dataset-schema" => parse::<DatasetSchema>(&b, parse_dataset_schema),
        k => panic!("{}: no generated type for {k}", p.display()),
    }
}

#[test]
fn valid_examples_parse_and_round_trip() {
    let v = files("valid");
    assert!(v.len() >= 5);
    for p in v {
        check(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    }
}

#[test]
fn invalid_examples_are_refused() {
    let v = files("invalid");
    assert!(v.len() >= 15);
    let mut wrong = Vec::new();
    for p in v {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let schema_only = SCHEMA_ONLY.iter().any(|(n, _)| *n == name);
        match (check(&p), schema_only) {
            (Ok(_), false) => wrong.push(format!("{name}: accepted, should be refused")),
            (Err(_), true) => {
                wrong.push(format!("{name}: now refused, remove it from SCHEMA_ONLY"))
            }
            _ => {}
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn content_hash_vectors_reproduce() {
    let doc: Value =
        serde_json::from_slice(&std::fs::read(root().join("vectors/content-hash.json")).unwrap())
            .unwrap();
    for v in doc["vectors"].as_array().unwrap() {
        let pairs = v["pairs"].as_array().unwrap().iter().map(|p| {
            (
                p[0].as_str().unwrap().to_string(),
                p[1].as_str().unwrap().to_string(),
            )
        });
        assert_eq!(
            content_hash(pairs),
            v["expected"].as_str().unwrap(),
            "vector {}",
            v["name"]
        );
    }
}

#[test]
fn manifest_examples_hash_to_their_content_hash() {
    for p in files("valid").into_iter().filter(|p| kind(p) == "manifest") {
        let m: ManifestV2 = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        let v = serde_json::to_value(&m).unwrap();
        let pairs = v["files"].as_array().unwrap().iter().map(|f| {
            (
                format!(
                    "{}/{}",
                    f["table"].as_str().unwrap(),
                    f["partition"].as_str().unwrap()
                ),
                f["sha256"].as_str().unwrap().to_string(),
            )
        });
        assert_eq!(
            content_hash(pairs),
            v["content_hash"].as_str().unwrap(),
            "{}",
            p.display()
        );
    }
}

#[test]
fn versions_agree() {
    let file = std::fs::read_to_string(root().join("../VERSION")).unwrap();
    assert_eq!(
        file.trim(),
        headland_contract::CONTRACT_VERSION,
        "contracts/VERSION vs crate version"
    );
    let py = std::fs::read_to_string(root().join("../../sdk/python/pyproject.toml")).unwrap();
    assert!(
        py.contains(&format!(
            "version = \"{}\"",
            headland_contract::CONTRACT_VERSION
        )),
        "sdk/python/pyproject.toml version vs crate version"
    );
}

#[test]
fn field_id_vectors() {
    let doc: Value =
        serde_json::from_slice(&std::fs::read(root().join("vectors/field-id.json")).unwrap())
            .unwrap();
    for v in doc["valid"].as_array().unwrap() {
        assert!(
            headland_contract::is_valid_field_id(v.as_str().unwrap()),
            "{v} should be valid"
        );
    }
    for v in doc["invalid"].as_array().unwrap() {
        assert!(
            !headland_contract::is_valid_field_id(v["id"].as_str().unwrap()),
            "{} ({})",
            v["id"],
            v["why"]
        );
    }
}
