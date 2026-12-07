"""Copy a JSON Schema without if/then/else, for cargo-typify (which cannot express them).

The conditions stay in contracts/v1 (JSON Schema validators enforce them) and are enforced in both contract
packages by their parse_* entry points.

    python3 -I strip_conditionals.py <in.schema.json> <out.schema.json>
"""

import json
import sys


def strip(x):
    if isinstance(x, dict):
        return {k: strip(v) for k, v in x.items() if k not in ("if", "then", "else")}
    if isinstance(x, list):
        return [strip(v) for v in x]
    return x


with open(sys.argv[1]) as f:
    doc = json.load(f)
with open(sys.argv[2], "w") as f:
    json.dump(strip(doc), f, indent=2)
