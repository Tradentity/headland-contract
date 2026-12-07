"""The Python package agrees with contracts/v1 (ARCH-D1, M1b): packaged schemas equal the repo's; every valid
example parses with the generated models and round-trips; every invalid example is refused (except the rules
in SCHEMA_ONLY, which only a JSON Schema validator checks); the content_hash vectors reproduce.

    uv run --project sdk/python --with pytest pytest sdk/python/tests
"""

import json
import pathlib
import tomllib

import pytest
from pydantic import BaseModel, ValidationError

import headland_contract as hc

REPO = pathlib.Path(__file__).resolve().parents[3]
V1 = REPO / "contracts" / "v1"
MODELS: dict[str, type[BaseModel]] = {
    "manifest": hc.ManifestV2,
    "status": hc.Status,
    "lake-manifest": hc.LakeManifest,
    "dataset-schema": hc.DatasetSchema,
}
PARSE = {
    "manifest": hc.parse_manifest,
    "status": hc.parse_status,
    "lake-manifest": hc.parse_lake_manifest,
    "dataset-schema": hc.parse_dataset_schema,
}
# Invalid examples parse_* accepts (only a JSON Schema validator refuses them). Empty: keep it that way.
SCHEMA_ONLY: dict[str, str] = {}


def examples(d: str) -> list[pathlib.Path]:
    return sorted((V1 / "examples" / d).glob("*.json"))


def model_for(p: pathlib.Path) -> type[BaseModel]:
    return MODELS[p.name.split("--", 1)[0]]


@pytest.mark.parametrize("name", ["manifest", "status", "lake-manifest", "dataset-schema"])
def test_packaged_schema_is_the_repo_schema(name: str) -> None:
    assert hc.contract_schema(name) == json.loads((V1 / f"{name}.schema.json").read_text()), (
        "run scripts/gen-contracts.sh"
    )


@pytest.mark.parametrize("p", examples("valid"), ids=lambda p: p.name)
def test_valid_examples_parse_and_round_trip(p: pathlib.Path) -> None:
    raw = json.loads(p.read_text())
    m = PARSE[p.name.split("--", 1)[0]](p.read_text())
    # serialises under the contract's field names (schema, not schema_) by default
    dumped = json.loads(m.model_dump_json(exclude_unset=True))
    assert set(dumped) == set(raw), set(dumped) ^ set(raw)
    assert model_for(p).model_validate(dumped) == m


@pytest.mark.parametrize("p", examples("invalid"), ids=lambda p: p.name)
def test_invalid_examples_are_refused(p: pathlib.Path) -> None:
    if p.name in SCHEMA_ONLY:
        return
    with pytest.raises((ValidationError, hc.ContractError)):
        PARSE[p.name.split("--", 1)[0]](p.read_text())


def test_content_hash_vectors() -> None:
    doc = json.loads((V1 / "vectors" / "content-hash.json").read_text())
    for v in doc["vectors"]:
        assert hc.content_hash(tuple(x) for x in v["pairs"]) == v["expected"], v["name"]
    packaged = json.loads(
        (pathlib.Path(hc.__file__).parent / "contract" / "v1" / "vectors" / "content-hash.json").read_text()
    )
    assert packaged == doc


def test_versions_agree() -> None:
    py = tomllib.loads((REPO / "sdk" / "python" / "pyproject.toml").read_text())["project"]["version"]
    assert hc.CONTRACT_VERSION == py == (REPO / "contracts" / "VERSION").read_text().strip()


def test_field_id_vectors() -> None:
    doc = json.loads((V1 / "vectors" / "field-id.json").read_text())
    assert all(hc.is_valid_field_id(v) for v in doc["valid"])
    for v in doc["invalid"]:
        assert not hc.is_valid_field_id(v["id"]), v
    packaged = json.loads(
        (pathlib.Path(hc.__file__).parent / "contract" / "v1" / "vectors" / "field-id.json").read_text()
    )
    assert packaged == doc


def test_packaged_registers_equal_the_catalogue():
    """M2b: the package ships Headland's platform registers, byte for byte."""
    for name in hc.REGISTERS:
        p = hc.register_path(name)
        assert p.read_bytes() == (REPO / "catalogue" / f"{name}.yaml").read_bytes(), name


def test_an_unknown_register_is_refused():
    with pytest.raises(ValueError, match="unknown register"):
        hc.register_path("crop_groups")
