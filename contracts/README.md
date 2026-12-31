# Headland contracts

The source of truth for every format Headland shares with other products (ARCH-D1, migration M1; tracking #22).
Consumers do not copy these definitions: they use types generated from them (M1b) and pin a contract tag.

```
contracts/
  v1/
    manifest.schema.json        edition manifest v2 (+ Status, LicenceRecord, InputRef, FileEntry, ...)
    status.schema.json          status.json (refers to manifest.schema.json#/$defs/Status)
    lake-manifest.schema.json   publisher-lake manifest v1 (raw/<source>/<edition>/manifest.json)
    dataset-schema.schema.json  the per-dataset schema.json format
    examples/valid/<schema>--<what>.json     must validate (real Headland output where possible)
    examples/invalid/<schema>--<why>.json    must be refused
    vectors/content-hash.json   the content_hash rule and test vectors every language must reproduce
  datasets/<name>/<version>/schema.json      registered dataset contracts (charter H1), e.g. crop-inputs 1.0.0
```

## Rules

- **Versioned twice.** The format family is versioned by directory (`v1`); each dataset contract by semver
  (minor: a nullable column added; major: anything else, needs Guy's approval and runs side by side with the
  previous major for one release; readers refuse an unknown major). `crop-inputs` 1.0.0 is canonical (ARCH-D2).
- **Contract first.** A format change lands here first, with examples and, for a hash rule, vectors; then
  Headland's code; then the producers; then the consumers (charter P8).
- **Protected.** `contracts/` is in the Architecture lane: changes need Guy's one-word "Approved".
- **Compatibility checks.** In this repo's CI, before a tag exists:
  - `tests/contract/check_contracts.py` (Python, pinned `jsonschema`): schemas valid; valid examples validate,
    invalid ones are refused; dataset contracts validate and sit at `<name>/<version>`; every version is a legal
    successor of the one before it in its major; names are unique; vectors reproduce. The successor rule also exists
    in Headland's Rust: `vectors/successor.json` keeps the two the same.

  In Headland's CI (`Tradentity/headland`), when it pins a tag:
  - `tests/contracts.rs` (Rust): Headland's own types parse and round-trip every valid example, reproduce every
    vector, refuse the structural invalid examples, and pass every dataset contract through the schema gate.
  - `tests/crop_inputs_compat.rs` (Rust): every registered version is a legal successor of the one before it in
    its major (`DatasetSchema::check_successor_of`), and readers of each take the other (`check_reads`); for
    `crop-inputs` 1.0.0 and 1.0.1 this is also run on Parquet parts. A patch may change only `method` text.
- **content_hash** is hashed over raw UTF-8 JSON (non-ASCII not escaped). In Python that means
  `json.dumps(..., separators=(",", ":"), ensure_ascii=False)`; the vectors include a non-ASCII name to catch it.

## Generated types (M1b)

| | Rust | Python |
|---|---|---|
| Package | `crates/headland-contract` | `sdk/python` (`headland_contract`) |
| Generator (pinned) | cargo-typify 0.8.0 | datamodel-code-generator 0.91.0 (`scripts/contract-gen/requirements.lock`), `--formatters builtin` |
| Install | `headland-contract = { git = "https://github.com/Tradentity/headland-contract", tag = "contract-v1.7.0" }` | `uv add "headland-contract @ git+https://github.com/Tradentity/headland-contract@contract-v1.7.0#subdirectory=sdk/python"` |
| Entry points | `parse_manifest`, `parse_status`, `parse_lake_manifest`, `parse_dataset_schema`, `content_hash` | same names |
| Platform registers (1.3.0, M2b) | `registers::{LICENCES, GDPR}` | `register_path("licences" \| "gdpr")` |

- `scripts/gen-contracts.sh` regenerates both; `--check` (CI job `contracts`) fails on any drift.
- Use the `parse_*` functions, not raw deserialisation. They add the rules the generators do not enforce
  (cargo-typify: `const`, `minItems`, `not`; pydantic: `not`) and check that a manifest's `content_hash`
  matches its files. Both languages refuse every invalid example, with no exceptions.
- Python models serialise under the contract's field names (`schema`, not `schema_`) by default.
- `contracts/VERSION` is the package version (crate, Python package and `CONTRACT_VERSION` must equal it). A
  change to it on `main` makes CI tag `contract-v<VERSION>` (`.github/workflows/contract-tag.yml`).
- This repo is public (MIT): consumers fetch it without credentials.

## Parquet stamp (M1c)

Every part of an edition carries `headland.contract = <dataset>@<semver>` in its footer key-value metadata, equal
to the edition's `schema.json`. Headland's `publish` and `verify` enforce it (`docs/publish-input.md`); readers
check the major. Producers set it when writing (Field Lens for `crop-inputs`, M1d).

## Added in contract 1.1.0 (M3)

- `vectors/field-id.json`: the Field Lens field-id rule (`FL-` + 12 Crockford base-32 + mod-37 check, URL-safe
  `I L O U _` for 32..36), with valid ids minted by Field Lens's own code and invalid ones tagged with the reason.
  `is_valid_field_id` in both packages. Minting stays in Field Lens until M4.
- `datasets/crop_code/1.0.0`: one row per CROME land-use code; RPA's label and land-cover block, Headland's
  curated `crop_group` (`catalogue/crop_groups.yaml`). Built by `tools/crop-code` from the RPA lookups in a `crome`
  raw lake edition.

## Added in contract 1.7.0 (`defra_cereal_osr`, engineering#48)

- `datasets/defra_cereal_osr/1.0.0`: Defra's area, yield and production for wheat, barley, oats and oilseed rape,
  for England and its 8 survey regions, by harvest year. Source `defra-cereal-osr-production` (OGL v3.0),
  **produced by Headland** from one release file, named by its sha256 in the manifest.
  - `production`, key `(region_id, crop, harvest_year)`; `regions`, key `region_id`, with ONS codes.
- **Precision:** values are those stored in the source cells, not the rounded figures shown (a displayed 8.1 t/ha can
  be 8.0757...). They are survey estimates: judge small differences against `*_ci95_*`, published for the latest
  harvest only.
- **Revisions:** Defra revises earlier years, so each release is a new edition. Compare results only on one edition.
- **Regional oilseed rape, 2008-2022, is partly estimated:** Defra apportioned England's spring-sown area and production to
  the regions. England's own figures are not affected.
- Not included: the UK, Wales, Scotland and Northern Ireland rows (outside the source's acceptance), straw, and
  oilseed rape before 2008.
- Rules the producer checks: every region and crop has a row for every year it covers; the regions' production adds
  up to England's (within 0.01%), and winter plus spring barley to `barley`; `production_t` is close to `area_ha` x `yield_t_ha`. The last
  is a warning, not a refusal: England oilseed rape differs by 1.5% in 2013 and 0.2% in 2012 in the source itself.

## Added in contract 1.6.0 (`field_season`, engineering#12, headland#27)

- `datasets/field_season/1.0.0`: the field-season spine, **produced by Headland only** from one `fields` edition
  (named in the manifest's `inputs`). Shape as accepted on headland#27 (25 Nov): two tables, nothing copied from
  `fields` (consumers join `field_geom_history` on `(field_id, geom_version)`).
  - `field_season`, key `(field_id, geom_version, season)`, column `status`: `active` (exactly one per field and
    season), `superseded` (an older geometry kept for lineage), `retired` (the field does not exist that season).
  - `seasons`, key `season`: season y runs **1 Aug of y-1 to 31 Aug of y**, so consecutive seasons overlap in
    August on purpose; windows do not partition the year.
- Rules (headland#27, adopted as written): past seasons use the current geometry; a better geometry makes a new
  `geom_version`, active in every season, and the old rows `superseded`. Season-level products (predictions,
  labels, yields) key on `(field_id, geom_version, season)`, never a bare `field_id`.
- `year_column: season` (harvest years). The `fields` licences have empty `held_years` today; if one gains
  them, its `years` must list harvest years covering every season published.
- First edition: seasons 2016-2027 (Guy, 18 Dec). Phase 1 `fields` has one version per field, so every row is
  `active`.
- Invariants are typed in Headland (as for `fields`): exactly one `active` per `(field_id, season)` unless every row for that field and season is `retired` (then none); every
  `(field_id, geom_version)` is in the input `fields` edition; every season in `seasons` has rows and no other
  does; `seasons` is contiguous and each window follows the rule.

## Changed in contract 1.5.1 (`fields`, engineering#48)

- `fields` **1.0.1** (method text only, C-120 patch; 1.0.0 kept): `field_parcel.is_primary` is **exactly one
  primary field per parcel** (the field holding the parcel point, else the largest `parcel_share`), as in FM2.
  1.0.0 said "at most one per field", which the real seed source breaks: in
  `crop-inputs@20261126T094620`, 200,751 fields are primary for several parcels, and every one of the 2,686,103
  parcels has exactly one primary field. Headland's `check_invariants` now refuses a parcel with no or several primary fields (for both versions; no `fields` edition exists).
  `crop-inputs` 1.0.1 has the same ambiguous wording ("the field's primary parcel"); its data follows the
  per-parcel rule.

## Added in contract 1.5.0 (`fields`, engineering#48, headland#84)

- `datasets/fields/1.0.0`: the national field registry, **produced by Headland only** (engineering#48 Q1). Five
  tables: `fields` (active fields), `field_geom_history` (every version with its outline; validity by edition, not
  real-world dates), `field_changes`, `field_alias` (retired FL- ids only), `field_parcel` (as crop-inputs 1.0.1).
  The rest of the contract is typed in `src/fields.rs`: value sets, invariants (`check_invariants`,
  `check_geometry`, `check_schema`) and the manifest notes `fields_notes` (coverage by nation and layer, history
  gaps, seed source; `publish.json` field of the same name, required for a `fields` edition, refused elsewhere).
- `vectors/geom-fingerprint.json`: Headland's geometry fingerprint `hl-geomfp-v1` (Q8: no GEOS): 2D WKB, round
  each coordinate to 0.01 m (half away from zero), SHA-256 over a fixed integer encoding, written `hl1:<hex>`.
  Reproduced in Rust (`headland::fields::geom_fingerprint`) and independently in Python (`check_contracts.py`).
- Phase 1 seeds 1.0.0 from `crop-inputs@20261126T094620` with every id, `geom_version` and parcel link
  identical; fingerprints are computed with the new rule (they are not FM2's md5). The 53 fields at version 2
  start their history at version 2 (`fields_notes.history_gaps`).
- **Enforced by `publish`** for dataset `fields`: the schema equals a registered version (`fields::REGISTERED`);
  `fields_notes` are present and valid; audience `public`; licence records with attribution for `fiboa-uk`
  (UKFields, CC BY 4.0) and `rpa-parcel-points` (RPA, OGL v3); the history guard (`fieldguard`).
- **Library checks** (publish reads no rows): `check_invariants`, `check_geometry` (including `geom_hash` equal to
  the outline's fingerprint) and `check_notes_against` (coverage counts and history gaps equal the rows). The seed
  builder runs them before publishing; the A6 tests run them offline, and `headland fields-check`
  runs them once on each published edition.
- `fields` is keyed `field_id` (active fields only), where crop-inputs `fields` is keyed `(field_id,
  geom_version)`: same columns, but a reader that relies on the key must take versions from `field_geom_history`.
- Not checked: topological validity (self-intersection) of outlines, which needs GEOS.

## Rolling out a format feature (Architect, 2026-11-25)

A dataset may use a schema-format feature (for example `items` or `date`, contract 1.2.0) **only once every one of
its consumers pins a contract package and binary that support it**: older readers refuse the unknown field or
dtype. Order: the format lands here, consumers bump their pins, then the producer starts using it.

JSON files under `contracts/` keep their formatting and characters when edited (no re-dumping; non-ASCII stays
as written, not `\u` escapes), so diffs show only the real change.
