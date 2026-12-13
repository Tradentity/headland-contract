"""Contract v1 compatibility check (ARCH-D1, migration M1a). Run with the pinned validator:

    uv run --no-project --with jsonschema==4.23.0 python tests/contract/check_contracts.py

- every schema in contracts/v1 is a valid JSON Schema (draft 2020-12);
- every example in examples/valid validates against the schema named by its prefix
  (<schema>--<what>.json -> <schema>.schema.json), and every example in examples/invalid is refused;
- every registered dataset contract (contracts/datasets/<name>/<version>/schema.json) validates against
  dataset-schema, and its directory name equals its name and version;
- every content_hash vector reproduces (UTF-8, non-ASCII raw: json.dumps needs ensure_ascii=False);
- every geometry fingerprint vector (hl-geomfp-v1, contract fields 1.0.0) reproduces, and every invalid one is
  refused, by this independent implementation (stdlib only).
Exit 1 on any failure, with every failure listed.
"""

import hashlib
import json
import math
import pathlib
import struct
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


def _round_away(v: float) -> int:
    """round_half_away_from_zero(v * 100), the product in IEEE-754 double (Python's round() is banker's)."""
    if not math.isfinite(v):
        raise ValueError(f"coordinate {v} is not finite")
    a = abs(v * 100.0)
    if a > 2e15:  # far beyond any coordinate; keeps floor exact (|a| < 2**52)
        raise ValueError(f"coordinate {v} is out of range")
    r = math.floor(a)
    if a - r >= 0.5:
        r += 1
    if r > 1e15:  # the same test as Rust: on the rounded value
        raise ValueError(f"coordinate {v} is out of range")
    return int(r) if v >= 0 else -int(r)


def geom_fingerprint(wkb: bytes) -> str:
    """hl-geomfp-v1 (contracts/v1/vectors/geom-fingerprint.json; Rust: src/fields.rs geom_fingerprint)."""
    at = 0

    def take(n: int) -> bytes:
        nonlocal at
        if at + n > len(wkb):
            raise ValueError("truncated")
        b = wkb[at : at + n]
        at += n
        return b

    def order() -> str:
        o = take(1)[0]
        if o not in (0, 1):
            raise ValueError(f"byte order {o}")
        return "<" if o == 1 else ">"

    def u32(e: str) -> int:
        return struct.unpack(e + "I", take(4))[0]

    def polygon(e: str):
        rings = []
        for _ in range(u32(e)):
            rings.append([struct.unpack(e + "dd", take(16)) for _ in range(u32(e))])
        return rings

    e = order()
    t = u32(e)
    if t == 3:
        polys = [polygon(e)]
    elif t == 6:
        polys = []
        for _ in range(u32(e)):
            ie = order()
            if u32(ie) != 3:
                raise ValueError("member is not a Polygon")
            polys.append(polygon(ie))
    else:
        raise ValueError(f"type {t}")
    if at != len(wkb):
        raise ValueError("trailing bytes")
    if not polys:
        raise ValueError("empty")
    h = hashlib.sha256(b"hl-geomfp-v1")
    h.update(struct.pack("<I", len(polys)))
    for rings in polys:
        if not rings:
            raise ValueError("polygon with no rings")
        h.update(struct.pack("<I", len(rings)))
        for ring in rings:
            if len(ring) < 4:
                raise ValueError("ring under 4 points")
            pts = [(_round_away(x), _round_away(y)) for x, y in ring]
            if pts[0] != pts[-1]:
                raise ValueError("ring not closed")
            h.update(struct.pack("<I", len(pts)))
            for x, y in pts:
                h.update(struct.pack("<qq", x, y))
    return "hl1:" + h.hexdigest()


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

    fp = load(V1 / "vectors" / "geom-fingerprint.json")
    for v in fp["valid"]:
        try:
            got = geom_fingerprint(bytes.fromhex(v["wkb"]))
        except ValueError as e:
            got = f"refused ({e})"
        if got != v["expected"]:
            fails.append(f"geom fingerprint vector {v['name']}: {got} != {v['expected']}")
    for v in fp["invalid"]:
        try:
            geom_fingerprint(bytes.fromhex(v["wkb"]))
            fails.append(f"geom fingerprint invalid vector {v['why']}: accepted")
        except ValueError:
            pass
    if len(fp["valid"]) < 8 or len(fp["invalid"]) < 8:
        fails.append("geom fingerprint needs at least 8 valid and 8 invalid vectors")

    for f in fails:
        print("FAIL", f)
    print(
        f"contracts v1: {len(schemas)} schemas, {len(valid)} valid and {len(invalid)} invalid examples, "
        f"{len(datasets)} dataset contracts, {len(vec)} hash vectors, "
        f"{len(fp['valid'])}+{len(fp['invalid'])} fingerprint vectors: {'FAILED' if fails else 'ok'}"
    )
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
