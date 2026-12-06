# CLI Usage

`validate`, `compose`, `graph`, `search`, `export`, and `stats` accept a
single `.vdl` file or a directory scanned recursively. `compile` accepts a
project directory with `vdl.toml`.

## `vdl validate <file_or_dir>`

Check schema sources and report errors with file/line/column locations. A
single file must contain a schema block. A directory is loaded as one project,
with exactly one schema across all its sources; no build manifest is needed.
Legacy fixed-type documents are no longer supported and must be migrated.

```bash
vdl validate tests/fixtures/schema/runbooks.vdl
vdl validate path/to/project/
```

See [validation.md](validation.md) for the rules.

## `vdl compile <project_dir> [--split-entities]`

A project directory **must** contain `vdl.toml`. Every registered target is
validated and rendered before the first output is written: `[[build.markdown]]`
targets compose one Markdown document per entity root, and optional
`[[build.graph]]` targets write `json`, `dot`, or `index` artifacts for the
whole project (identical bytes to `vdl graph --format`). A missing manifest is
an error; there is no fallback pipeline. See [schema-projects.md](schema-projects.md)
for the manifest shape.

`--split-entities` writes one page per entity under
`out_dir/entities/<package>/<full-entity-id>.md`. Reference fields and
container child lists link to generated pages.

```bash
vdl compile tests/fixtures/project
# → tests/fixtures/project/dist/runbooks/deploy.md
# → tests/fixtures/project/dist/runbooks/recovery.md
# → Compilation complete.
```

```bash
vdl compile path/to/project/ --split-entities
```

## `vdl compose <file_or_dir> --root <entity_id> [--out <file>] [--cites <mode>]`

Render one entity into a complete Markdown document. Without `--out`, the
result is printed to stdout. Composition follows the same project loading
rules as validation and does not require a manifest. See
[composition.md](composition.md) for output shape, cite rendering, and safety.

```bash
vdl compose tests/fixtures/schema/runbooks.vdl --root core-guide
vdl compose path/to/project/ --root deploy --out deploy.md
vdl compose path/to/project/ --root deploy --cites short
```

Composition cycles are reported when rendering the affected root, for example
`vdl compose tests/fixtures/invalid_cycle.vdl --root a`.

## `vdl graph <file_or_dir> [--format json|dot|index] [--root <entity_id>] [--out <file>]`

Emit the project graph: entities become nodes, every reference-field target
becomes a directed edge labeled with the field name. Nothing is hardcoded:
the graph is read entirely from the validated schema, and nodes follow the
loader's declaration order.

- `--format json` (default): a JSON object with `generator`, `nodes`
  (`id`, `type`, optional `label` from the heading field), and `edges`
  (`from`, `to`, `field`). No timestamp is emitted, so equal inputs produce
  equal bytes.
- `--format dot`: a Graphviz `digraph`. Node labels prefer the heading value
  and fall back to the ID; fill colors are assigned per declared type in
  first-seen order.
- `--format index`: a JSON array of search documents (`id`, `type`, optional
  `label`, `content`). `content` gathers the ID, type name, heading, text
  fields, and body; reference values are not included.

`--root <entity_id>` narrows all formats to one entity and its one-hop
neighborhood: the entities it references and the entities referencing it.
`--out` writes to a file (refusing to overwrite any project source, exactly
like `compose --out`); without it the output goes to stdout.

```bash
vdl graph tests/fixtures/schema/runbooks.vdl --format dot
vdl graph path/to/project/ --root core-guide
vdl graph path/to/project/ --format index --out search.json
```

## `vdl export <file_or_dir> [--root <entity_id>] [--out <file>]`

Export the project as structured JSON for consumers that must not need this
compiler or Markdown rendering. The input is loaded exactly like `validate`.
The output is deterministic: entities and types follow declaration order and
no timestamp or machine path is emitted, so equal inputs produce equal bytes.

- `generator`: `{ "name": "vdl", "version": ... }`, identical to the graph
  output's generator block.
- `schema`: the declared types with each field's name, kind (`text`, `body`,
  or `ref` with its `ref_targets`), and flags (`heading`, `compose`,
  `inline`, `cite`, `optional`), plus `compose_targets` and `allowed_values`
  when declared, so downstream can map values without hardcoding names.
- `entities`: one entry per entity in declaration order: `id`, `type`,
  optional `package` and `imports` (spelled as written), and `fields` as an
  object of supplied values in authored order. Every value is tagged with its
  kind: `text`, `body` (raw Markdown; braced compose bodies also carry the
  resolved `includes` of their active directives), `refs` (ordered target
  IDs), or `inline` (an ordered list of `ref` and `prose` items).

`--root <entity_id>` narrows the export to one entity and everything its
composition renders: the recursive closure through `compose` fields and
braced-body include directives. Ordinary references keep their targets as
IDs without pulling those targets in. This differs from `graph --root`,
which takes a one-hop neighborhood in both directions. Unknown roots are
reported like `graph --root`. `--out` reuses the guarded write shared with
`compose` and `graph`; without it the output goes to stdout.

```bash
vdl export tests/fixtures/schema/runbooks.vdl
vdl export path/to/project/ --root core-guide --out core-guide.json
```

## `vdl search <query> <file_or_dir>`

Search entity content for a case-insensitive substring. Matches cover entity
IDs, type names, heading labels, text fields, and body content. One line is
printed per matching entity in declaration order:

```
core-guide | Runbook | Core Guide
```

With no matches the command reports `No entities matching '<query>'.` and
still exits successfully.

```bash
vdl search deploy path/to/project/
```

## `vdl rename <old-id> <new-id> <file_or_dir> [--write]`

Rename a chain of entity IDs across a project's sources: `<new-id>` replaces
`<old-id>` and every ID under it (prefix match at dot boundaries), so one
command moves a container and all of its descendants together. Only the
chain head's declaration is rewritten; descendants keep their declaration
spelling and pick up their new IDs from the rewritten `package` headers.
The rewrite also covers reference values, `include <id>` directives in
braced bodies, and `import` targets pointing into the chain; aliases and
references through an alias stay untouched. A descendant whose declaration
is spelled as a full ID would keep the old ID no matter what else is
rewritten, so that rename is refused.

Reference spellings are preserved: quoted stays quoted, dotted stays dotted,
and a bare reference whose local name does not change is left as written —
its resolution is verified against the simulated post-rename model. When a
bare reference would resolve to something else after the rename, the command
refuses with the file, line, and a suggestion (add an explicit import or use
the quoted full ID). Every mapped ID must land on free space: a collision
with an entity outside the chain (case-insensitive) refuses the rename.

Only the head entity's own file is renamed by basename, when it is named
`<old-local>.vdl`. Every folder named `<old-local>` anywhere under the
project root (hidden folders included — the scan sees what source discovery
sees) moves to the new local name, and sources inside a moving folder ride
along. Every edit is spliced in memory, then each rewritten file is lexed
and parsed before the first write; cross-file checks run in the simulated
post-rename model, and the reloaded project is validated again after the
write. A failed source write names the files that were already written. If
a move fails partway through, the error lists the moves that already
happened, the failed one, and the ones not attempted; there is no automatic
rollback. Without `--write` the command prints the planned
edits (import lines as whole statements), path moves, the ID mapping table
(old -> new per entity ID), per-category edit totals, and sorted-source
order shifts — and changes nothing. With `--write`, every planned
destination is verified to exist before the project is reloaded, and the
reloaded project must keep its entity count and its new head ID, carry no
old IDs, and folders still carrying the old local name are reported as
warnings.

```bash
vdl rename soul.alignment.foundation soul.alignment.core path/to/project/
vdl rename soul.alignment.foundation.attack-vectors soul.alignment.foundation.attack-surface path/to/project/ --write
```

## `vdl stats <file_or_dir> [--json]`

Report field population and reference health. For every declared type: the
entity count and, per field, how many entities supply it (`supplied/total`)
with its kind and required/optional marker, so gaps on optional fields stand
out. The report also lists entities no reference field points at, in
declaration order; roots that reference others but are never referenced
themselves appear here by design, next to forgotten ones. `--json` emits the
same report as a JSON object.

```bash
vdl stats path/to/project/
vdl stats path/to/project/ --json
```
