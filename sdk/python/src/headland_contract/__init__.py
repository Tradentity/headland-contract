"""Headland contract v1 types (ARCH-D1, migration M1b).

`models/` is generated from contracts/v1 by scripts/gen-contracts.sh and must not be edited; CI regenerates it
and fails on any difference. The package also ships the schemas and the content_hash vectors it was generated
from (`contract/v1/`), and Headland's platform registers (`registers/`, M2b). Install by tag, never a branch:

    uv add "headland-contract @ git+https://github.com/Tradentity/headland-contract@contract-v1.4.2#subdirectory=sdk/python"
"""

from __future__ import annotations

import hashlib
import json
from importlib import resources
from pathlib import Path
from typing import Any, Iterable

from .models.dataset_schema import DatasetSchema
from .models.lake_manifest import HeadlandLakeManifestV1ContractV1 as LakeManifest
from .models.manifest import LicenceRecord, ManifestV2, Status

CONTRACT_VERSION = "1.4.2"
#: Parquet key-value metadata key carrying "<dataset>@<semver>" in every part (ARCH-D2, M1c).
PARQUET_CONTRACT_KEY = "headland.contract"


def content_hash(pairs: Iterable[tuple[str, str]]) -> str:
    """The content_hash rule: SHA-256 of the UTF-8 bytes of the compact JSON of the [name, sha256] pairs,
    sorted, non-ASCII written raw (json.dumps needs ensure_ascii=False)."""
    items = sorted([str(n), str(h)] for n, h in pairs)
    return hashlib.sha256(
        json.dumps(items, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    ).hexdigest()


class ContractError(ValueError):
    """A document is not valid by the contract (beyond what the generated models check)."""


def _not_dot(what: str, value: str) -> None:
    if value in (".", ".."):
        raise ContractError(f"{what} {value!r} is not a valid id")


# The parse_* functions are the consumer entry points: they validate with the generated models and then apply
# the contract rules the generator does not enforce (`not`), plus one semantic rule: a manifest's
# content_hash matches its files. Same behaviour as the Rust crate's parse_* functions.


def parse_manifest(data: str | bytes) -> ManifestV2:
    m = ManifestV2.model_validate_json(data)
    _not_dot("dataset", m.dataset.root)
    _not_dot("edition", m.edition.root)
    want = content_hash((f"{f.table}/{f.partition}", f.sha256.root) for f in m.files)
    if m.content_hash.root != want:
        raise ContractError(f"content_hash {m.content_hash.root} does not match the files ({want})")
    return m


def parse_status(data: str | bytes) -> Status:
    s = Status.model_validate_json(data)
    _not_dot("dataset", s.dataset.root)
    _not_dot("edition", s.edition.root)
    return s


def parse_lake_manifest(data: str | bytes) -> LakeManifest:
    raw = json.loads(data)
    if isinstance(raw, dict) and "manifest_version" in raw:
        raise ContractError("has manifest_version: not a lake manifest (v1)")
    return LakeManifest.model_validate(raw)


def parse_dataset_schema(data: str | bytes) -> DatasetSchema:
    s = DatasetSchema.model_validate_json(data)
    for t in s.tables:
        for c in t.columns:
            # `if items then type = group` (JSON Schema if/then; the generators do not enforce it)
            if c.items is not None and c.type.value != "group":
                raise ContractError(f"table {t.name}: column {c.name} declares items, so its type must be group")
    return s


_FL_ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"
_FL_CHECK = _FL_ALPHABET + "ILOU_"


def is_valid_field_id(field_id: str) -> bool:
    """Field Lens field id rule (contract/v1/vectors/field-id.json): FL- + 12 Crockford base-32 characters + a
    mod-37 check character (values 32..36 written I L O U _). Same behaviour as the Rust crate."""
    if not field_id.startswith("FL-") or len(field_id) != 16:
        return False
    n = 0
    for ch in field_id[3:15]:
        v = _FL_ALPHABET.find(ch)
        if v < 0:
            return False
        n = n * 32 + v
    return _FL_CHECK[n % 37] == field_id[15]


def contract_schema(name: str) -> dict[str, Any]:
    """A packaged schema by name: manifest, status, lake-manifest or dataset-schema."""
    text = resources.files(__package__).joinpath(f"contract/v1/{name}.schema.json").read_text("utf-8")
    return json.loads(text)


REGISTERS = ("licences", "gdpr")


def register_path(name: str) -> Path:
    """Headland's platform register `licences` or `gdpr` (catalogue/<name>.yaml at this contract tag, M2b): the
    authority for what may be published. Pass it to `headland publish --licence-register` / `--gdpr-register`
    instead of a product's own register."""
    if name not in REGISTERS:
        raise ValueError(f"unknown register {name!r}: one of {REGISTERS}")
    p = resources.files(__package__).joinpath(f"registers/{name}.yaml")
    if not isinstance(p, Path):
        raise RuntimeError(f"headland_contract is not installed as files on disk ({p}); install from a git tag")
    return p


__all__ = [
    "CONTRACT_VERSION",
    "ContractError",
    "PARQUET_CONTRACT_KEY",
    "REGISTERS",
    "DatasetSchema",
    "LakeManifest",
    "LicenceRecord",
    "ManifestV2",
    "Status",
    "content_hash",
    "contract_schema",
    "is_valid_field_id",
    "parse_dataset_schema",
    "parse_lake_manifest",
    "parse_manifest",
    "parse_status",
    "register_path",
]
