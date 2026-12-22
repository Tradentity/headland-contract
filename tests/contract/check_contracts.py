"""Contract v1 compatibility check (ARCH-D1, migration M1a). Run with the pinned validator:

    uv run --no-project --with jsonschema==4.23.0 python tests/contract/check_contracts.py

- every schema in contracts/v1 is a valid JSON Schema (draft 2020-12);
- every example in examples/valid validates against the schema named by its prefix
  (<schema>--<what>.json -> <schema>.schema.json), and every example in examples/invalid is refused;
- every registered dataset contract (contracts/datasets/<name>/<version>/schema.json) validates against
  dataset-schema, and its directory name equals its name and version;
- every registered version is a legal successor of the one before it in its major (`successor_problems`; Headland's
  `DatasetSchema::check_successor_of` is the same rule), and the rule reproduces every successor vector;
- no registered contract repeats a table name, or a column name within a table;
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


def semver(v: str) -> tuple[int, ...]:
    return tuple(int(x) for x in v.split("."))


def _column(c: dict) -> dict:
    """A column without its `method` text, defaults filled in: what no minor or patch may change."""
    d = {"nullable": False, "source_columns": [], **c}
    d.pop("method", None)
    return d


def _frame(t: dict) -> dict:
    """A table without its columns, defaults filled in."""
    d = {"dropped": [], "year_independent": False, **t}
    d.pop("columns")
    return d


def successor_problems(prev: dict, new: dict) -> list[str]:
    """Why `new` may not follow `prev` within one major (empty = legal). A patch changes only `method` text; a minor
    also appends nullable, publishable columns; anything else is a major."""
    why = []
    if new["name"] != prev["name"]:
        why.append(f"name {new['name']} is not {prev['name']}")
    p, n = semver(prev["version"]), semver(new["version"])
    if p[0] != n[0]:
        why.append("changes the major: not a successor within one major")
    elif n <= p:
        why.append(f"{new['version']} is not higher than {prev['version']}")
    names = [t["name"] for t in prev["tables"]]
    if [t["name"] for t in new["tables"]] != names:
        why.append(f"tables {[t['name'] for t in new['tables']]} differ from {names}")
    by_name = {t["name"]: t for t in new["tables"]}
    for pt in prev["tables"]:
        nt = by_name.get(pt["name"])
        if nt is None:
            continue
        if _frame(nt) != _frame(pt):
            why.append(f"table {pt['name']}: key, year rules or dropped list changed")
        for i, pc in enumerate(pt["columns"]):
            nc = nt["columns"][i] if i < len(nt["columns"]) else None
            if nc is None or nc["name"] != pc["name"]:
                why.append(f"table {pt['name']}: column {pc['name']} is not kept at position {i}")
            elif _column(nc) != _column(pc):
                why.append(f"table {pt['name']}: column {pc['name']} changed beyond its method text")
        added = nt["columns"][len(pt["columns"]) :]
        for nc in added:
            if not nc.get("nullable", False):
                why.append(f"table {pt['name']}: added column {nc['name']} is not nullable")
            if nc.get("gdpr_class") not in ("none", "business"):
                why.append(f"table {pt['name']}: added column {nc['name']} is not publishable (gdpr_class)")
        if added and n[1] <= p[1]:
            why.append(f"table {pt['name']}: a patch may change only method text; an added column needs a minor")
    return why


def duplicate_names(doc: dict) -> list[str]:
    """Table names, and column names within a table, must be unique: readers look both up by name."""
    lists = [("table", [t["name"] for t in doc["tables"]])]
    lists += [(f"table {t['name']}: column", [c["name"] for c in t["columns"]]) for t in doc["tables"]]
    return [f"{what} {n} appears twice" for what, names in lists for n in sorted({n for n in names if names.count(n) > 1})]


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

    sv = load(V1 / "vectors" / "successor.json")
    for c in sv["legal"]:
        for w in successor_problems(sv["prev"], c["new"]):
            fails.append(f"successor vector {c['what']}: refused: {w}")
    for c in sv["refused"]:
        why = successor_problems(sv["prev"], c["new"])
        if not any(c["reason"] in w for w in why):
            fails.append(f"successor vector {c['what']}: expected {c['reason']!r} in {why}")
    if len(sv["legal"]) < 5 or len(sv["refused"]) < 21:
        fails.append("successor needs at least 5 legal and 21 refused vectors")
    twice = json.loads(json.dumps(sv["prev"]))
    twice["tables"][0]["columns"].append(twice["tables"][0]["columns"][0])
    twice["tables"].append(twice["tables"][0])
    if duplicate_names(sv["prev"]) or len(duplicate_names(twice)) != 3:
        fails.append("duplicate_names does not tell a good contract from one with repeated names")

    by_dataset: dict[str, list[pathlib.Path]] = {}
    for p in datasets:
        by_dataset.setdefault(p.parent.parent.name, []).append(p)
    pairs = 0
    if not fails:  # the rule reads documents the checks above found valid
        for name, paths in by_dataset.items():
            docs = sorted((load(p) for p in paths), key=lambda d: semver(d["version"]))
            for d in docs:
                fails += [f"{name} {d['version']}: {w}" for w in duplicate_names(d)]
            for prev, new in zip(docs, docs[1:]):
                if semver(prev["version"])[0] != semver(new["version"])[0]:
                    continue  # a new major runs side by side
                pairs += 1
                for w in successor_problems(prev, new):
                    fails.append(f"{name} {prev['version']} -> {new['version']}: {w}")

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
        f"{len(datasets)} dataset contracts ({pairs} successor pairs), {len(vec)} hash vectors, "
        f"{len(sv['legal'])}+{len(sv['refused'])} successor vectors, "
        f"{len(fp['valid'])}+{len(fp['invalid'])} fingerprint vectors: {'FAILED' if fails else 'ok'}"
    )
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
