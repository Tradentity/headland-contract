"""Contract v1 compatibility check (ARCH-D1, migration M1a). Run with the pinned validator:

    uv run --no-project --with jsonschema==4.23.0 python tests/contract/check_contracts.py

- every schema in contracts/v1 is a valid JSON Schema (draft 2020-12);
- every example in examples/valid validates against the schema named by its prefix
  (<schema>--<what>.json -> <schema>.schema.json), and every example in examples/invalid is refused;
- every registered dataset contract (contracts/datasets/<name>/<version>/schema.json) validates against
  dataset-schema, and its directory name equals its name and version;
- every content_hash vector reproduces (UTF-8, non-ASCII raw: json.dumps needs ensure_ascii=False).
Exit 1 on any failure, with every failure listed.
"""

import hashlib
import json
import pathlib
import sys

import jsonschema
from referencing import Registry, Resource

ROOT = pathlib.Path(__file__).resolve().parents[2] / "contracts"
V1 = ROOT / "v1"


def load(p: pathlib.Path):
    return json.loads(p.read_text(encoding="utf-8"))


def content_hash(pairs) -> str:
    items = sorted([str(n), str(h)] for n, h in pairs)
    return hashlib.sha256(
        json.dumps(items, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    ).hexdigest()


def main() -> int:
    fails: list[str] = []
    schemas = {p.name.removesuffix(".schema.json"): load(p) for p in sorted(V1.glob("*.schema.json"))}
    if not schemas:
        fails.append("no schemas found")
    registry = Registry().with_resources(
        (s["$id"], Resource.from_contents(s)) for s in schemas.values() if "$id" in s
    )
    validators = {}
    for name, s in schemas.items():
        try:
            jsonschema.Draft202012Validator.check_schema(s)
            validators[name] = jsonschema.Draft202012Validator(s, registry=registry)
        except jsonschema.SchemaError as e:
            fails.append(f"{name}.schema.json is not a valid schema: {e.message}")

    def check(path: pathlib.Path, want_valid: bool) -> None:
        kind = path.name.split("--", 1)[0]
        v = validators.get(kind)
        if v is None:
            fails.append(f"{path.relative_to(ROOT)}: no schema {kind}.schema.json")
            return
        errs = list(v.iter_errors(load(path)))
        if want_valid and errs:
            fails.append(f"{path.relative_to(ROOT)}: should validate: {errs[0].message}")
        if not want_valid and not errs:
            fails.append(f"{path.relative_to(ROOT)}: should be refused but validates")

    valid = sorted((V1 / "examples" / "valid").glob("*.json"))
    invalid = sorted((V1 / "examples" / "invalid").glob("*.json"))
    for p in valid:
        check(p, True)
    for p in invalid:
        check(p, False)
    covered = {p.name.split("--", 1)[0] for p in valid} & {p.name.split("--", 1)[0] for p in invalid}
    for name in schemas:
        if name not in covered:
            fails.append(f"{name}: needs at least one valid and one invalid example")

    datasets = sorted(ROOT.glob("datasets/*/*/schema.json"))
    for p in datasets:
        doc = load(p)
        if "dataset-schema" in validators:
            errs = list(validators["dataset-schema"].iter_errors(doc))
            if errs:
                fails.append(f"{p.relative_to(ROOT)}: {errs[0].message}")
        if (doc.get("name"), doc.get("version")) != (p.parent.parent.name, p.parent.name):
            fails.append(f"{p.relative_to(ROOT)}: name/version {doc.get('name')}@{doc.get('version')} != path")

    vec = load(V1 / "vectors" / "content-hash.json")["vectors"]
    for v in vec:
        got = content_hash(v["pairs"])
        if got != v["expected"]:
            fails.append(f"content_hash vector {v['name']}: {got} != {v['expected']}")
    # the trap the vectors exist for: default json.dumps escapes non-ASCII and gives another hash
    na = next((v for v in vec if any(ord(c) > 127 for n, _ in v["pairs"] for c in n)), None)
    if na is None:
        fails.append("vectors need a non-ASCII name")
    else:
        escaped = hashlib.sha256(
            json.dumps(sorted(list(p) for p in na["pairs"]), separators=(",", ":")).encode()
        ).hexdigest()
        if escaped == na["expected"]:
            fails.append("non-ASCII vector does not distinguish raw UTF-8 from \\u escapes")

    for f in fails:
        print("FAIL", f)
    print(
        f"contracts v1: {len(schemas)} schemas, {len(valid)} valid and {len(invalid)} invalid examples, "
        f"{len(datasets)} dataset contracts, {len(vec)} hash vectors: {'FAILED' if fails else 'ok'}"
    )
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
