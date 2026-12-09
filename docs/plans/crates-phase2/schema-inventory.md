# Schema inventory: master-codex (input for amendment A)

Read-only inventory of type declarations and type usage in
`F:\voidlight-master-codex`, read 2026-12-06. Purpose: the owner-approved
amendment moves type ownership into per-module schema blocks (amendment A),
so the design needs to know which types exist, who uses them, and where the
hard splits are. Another session may be editing that repository's content;
every number below is the state as read, and `vdl/dist` (the configured
`out_dir`) is excluded everywhere. Every number traces to a command in the
Method section or to a file read directly.

## Types declared in the root schema block

`schema.vdl` holds the only schema block in the repository (`voidlight-soul`):
7 types, 40 field declarations. The 40 `field "` occurrences in the whole
repository are exactly these declarations: entity files use the compact
instance form (`type id {`) and bare field names, with zero `entity "` long
form occurrences, so the line-start greps below have no long-form blind spot.

| Type | Fields (summary) | Ref target types used | Composition |
|---|---|---|---|
| `framework` | `title` (heading), `version`, `based_on`, `grounded_in`, `body`, `opening_axioms`, `includes` | axiom (`based_on`, `opening_axioms`), revelation (`grounded_in`), artifact (`includes`) | `body` compose ["artifact"] |
| `axiom` | `title` (heading), `cites`, `passages`, `includes`, `body` | revelation (`cites`, `passages`), synthesis, analogy, audit_note (`passages`), artifact (`includes`) | none |
| `artifact` | `title` (heading), `cites`, `passages`, `includes`, `body` (optional) | same ref set as `axiom` | none |
| `revelation` | `title` (heading, optional), `source`, `surah`, `locator`, `cites`, `notes`, nine text evidence fields, `body` (optional) | revelation (`cites`), audit_note (`notes`) | none |
| `synthesis` | `cites`, `body` | revelation (`cites`) | none |
| `analogy` | `cites`, `body` | revelation (`cites`) | none |
| `audit_note` | `auditor`, `date`, `body` | none | none |

Field-level unused surface: `revelation.notes` is supplied by zero files
repo-wide, and body include directives (`include <id>`) occur zero times
repo-wide, so the `framework` compose arm has no live use; composition runs
through the `includes` field (module standard update 2026-11-29: human-os
moved composition from body include directives to `includes [...]`).

## Instance matrix (who instantiates which type)

Module = top-level directory. Files = files declaring at least one instance
of the type; instances = declarations found. They differ only where one
passages file bundles several passage entities.

| Type | `axiom/` | `dalil/` | `divine-alignment/` | `human-os/` | `riya-checker/` | `universal-inversion/` | files | instances |
|---|---|---|---|---|---|---|---|---|
| `framework` | 0 | 0 | 1 | 1 | 1 | 1 | 4 | 4 |
| `axiom` | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 1 |
| `artifact` | 13 | 0 | 113 | 38 | 10 | 9 | 183 | 183 |
| `revelation` | 8 | 87 | 27 | 0 | 0 | 5 | 127 | 147 |
| `synthesis` | 13 | 0 | 64 | 0 | 1 | 7 | 85 | 116 |
| `analogy` | 3 | 0 | 21 | 0 | 0 | 5 | 29 | 32 |
| `audit_note` | 1 | 87 | 2 | 0 | 1 | 0 | 91 | 91 |

Notes:

- File accounting closes exactly: artifact 183 + framework 4 + axiom 1 +
  passages sibling files 93 (axiom 13, divine-alignment 71, riya-checker 2,
  universal-inversion 7) + dalil 87 = 368 entity files, plus `schema.vdl` =
  the 369 `.vdl` files found under the repository root.
- dalil: 87 files, each exactly one `revelation` plus one `audit_note` (spot
  check: `dalil/hadith/bukhari/1.vdl` declares `revelation 1` and
  `audit_note sanad-1-2026-11-15`).
- Every `passages` supplier has a sibling `<artifact>.passages.vdl` in the
  same directory (suppliers 13/71/2/7 = sibling files 13/71/2/7 per module).
- `framework` instances: `divine-alignment/divine-alignment.vdl`,
  `human-os/human-os.vdl`, `riya-checker/riya-checker.vdl`,
  `universal-inversion/universal-inversion.vdl`.
- human-os instantiates no passage type (0 revelation, synthesis, analogy,
  audit_note) and supplies no `based_on`: its framework uses `grounded_in`
  and `includes` only.
- riya-checker instantiates no revelation: `cites` 0, `grounded_in` 0, and
  its passages files hold 5 synthesis + 1 audit_note (grep over
  `riya-checker/`).

## Ref usage (who supplies which ref field)

Files supplying each field (bare-name form; see Method for the pattern):

| Field | Target type(s) | `axiom` | `dalil` | `divine-alignment` | `human-os` | `riya-checker` | `universal-inversion` |
|---|---|---|---|---|---|---|---|
| `based_on` | axiom | 0 | 0 | 1 | 0 | 1 | 1 |
| `opening_axioms` | axiom | 0 | 0 | 1 | 0 | 0 | 0 |
| `grounded_in` | revelation | 0 | 0 | 0 | 1 | 0 | 1 |
| `includes` | artifact | 2 | 0 | 32 | 8 | 1 | 1 |
| `cites` | revelation | 17 | 0 | 61 | 4 | 0 | 7 |
| `passages` | revelation / synthesis / analogy / audit_note | 13 | 0 | 71 | 0 | 2 | 7 |
| `notes` | audit_note | 0 | 0 | 0 | 0 | 0 | 0 |

Caveat: a `passages` list may mix the four allowed types, so the supplier
count is not a per-type target count. The per-type fact is the instance
matrix above. Spot checks confirm passage items resolve to entities in the
sibling passages file of the same directory (`axiom/axiom-zero/afal-vs-dzat.vdl`
lists `synthesis-lokus-manifestasi`, declared in its sibling passages file;
`divine-alignment/agency-and-qadar/alignment-agent/agency-vs-fatalisme.vdl`
lists `synthesis-spektrum-agency`, same pattern). Quoted full IDs never
appear inside field lists (0 occurrences), so all cross-package references
flow through file-local imports.

## Cross-module edges (dependencies that already exist in content)

`package` prefixes per module (from `package` headers):

| Module | Package prefixes seen |
|---|---|
| `axiom/` | `soul`, `soul.axiom-zero.*` |
| `dalil/` | `soul.revelation.*` (quran, hadith) |
| `divine-alignment/` | `soul`, `soul.alignment.*` |
| `human-os/` | `soul`, `soul.human-os.*` |
| `riya-checker/` | `soul`, `soul.riya-checker.*` |
| `universal-inversion/` | `soul`, `soul.universal-inversion.*` |

Import targets pointing outside the module's own namespace:

- axiom → dalil: `soul.revelation.quran.*` coordinates (dozens; for example
  35.16-17, 30.30, 7.172-173, each imported by the passages files) and
  `soul.revelation.hadith.*` coordinates (for example `bukhari.1`,
  `bukhari.4205`, `muslim.1907`)
- divine-alignment → dalil: many `quran` coordinates (for example 2.102,
  2.286, 39.42, up to 5 imports each) and `hadith` coordinates (12 files,
  38 import lines, for example `bukhari.1` in `boot-sequence-niat`)
- human-os → dalil: 4 `quran` coordinates (for example 55.33, 7.172, 30.30,
  13.28); no hadith imports
- universal-inversion → dalil: several `quran` coordinates (for example
  7.172-173, 53.49, 20.97, 20.88) and `hadith` coordinates (`bukhari.4920`,
  `muslim.2942`)
- riya-checker: no import outside `soul.riya-checker.*`
- dalil: no imports at all

Same-package references without import: `based_on [axiom-zero]` in the
divine-alignment, riya-checker, and universal-inversion frameworks, and
`opening_axioms [axiom-zero]` in divine-alignment (all files declare
`package soul`, and `soul.axiom-zero` resolves inside it).

Build target context: master-codex `vdl.toml` carries 45 `[[build.markdown]]`
targets, none under `soul.revelation` (dalil), consistent with the
optional-target rule in the design doc section 5 (build targets optional,
warning on a target-less module; the old "at least one target" rule is
replaced).

## Cross-module vs single-module vs unused

| Type | Instantiated in | Ref-target consumers | Verdict |
|---|---|---|---|
| `framework` | 4 modules (divine-alignment, human-os, riya-checker, universal-inversion) | none (no field targets it) | cross-module, instance-only |
| `axiom` | axiom module only (1 instance) | `based_on` + `opening_axioms` (3 modules) | single-module instances, cross-module refs |
| `artifact` | 5 modules (all but dalil) | `includes` (5 modules); compose arm unused | cross-module |
| `revelation` | 4 modules (dalil 87, axiom, divine-alignment, universal-inversion) | `grounded_in`, `cites`, `passages` (4 modules) | cross-module |
| `synthesis` | 4 modules (axiom, divine-alignment, riya-checker, universal-inversion) | `passages` | cross-module |
| `analogy` | 3 modules (axiom, divine-alignment, universal-inversion) | `passages` | cross-module |
| `audit_note` | 4 modules (dalil 87, axiom, divine-alignment, riya-checker) | `notes` (0 suppliers), `passages` | cross-module |

Unused types: none. Unused schema surface is field-level only
(`revelation.notes`; the `framework` compose arm), listed above. This table
is entity-level; under the decided layered type ownership (below) every
content module additionally has framework-contract, the axiom module,
dalil, and vocabulary in its type-level closure, in that order; dalil, as
the base owner, has none of them.

## Type-to-type reference graph (schema.vdl)

V13 runs without instances: `check_type_declarations` rejects a `ref` or
body compose target type that no loaded declaration provides, even when no
entity supplies a value
(`C:\Users\khayren\voidlight\vld-compiler\src\validator\schema.rs:225-240`,
read 2026-12-06). With amendment A (a type is owned by the module that
declares it in its schema block), schema declarations alone create hard
dependency edges between type owners, independent of any entity reference.
The graph, verified by reading `schema.vdl`:

| Type | Refs to (field: targets) |
|---|---|
| `framework` | `axiom` (`based_on`, `opening_axioms`), `revelation` (`grounded_in`), `artifact` (`includes`; `body` compose ["artifact"]) |
| `axiom` | `revelation` (`cites`, `passages`), `synthesis`, `analogy`, `audit_note` (`passages`), `artifact` (`includes`) |
| `artifact` | `revelation` (`cites`, `passages`), `synthesis`, `analogy`, `audit_note` (`passages`), `artifact` (`includes`, self) |
| `revelation` | `revelation` (`cites`, self), `audit_note` (`notes`) |
| `synthesis` | `revelation` (`cites`) |
| `analogy` | `revelation` (`cites`) |
| `audit_note` | none |

## Proposed split: owner decision (2026-12-06), layered option (b)

The first draft of this inventory proposed dalil owning `revelation`, a
shared module owning `framework`, `artifact`, `synthesis`, `analogy`,
`audit_note`, and the axiom module owning `axiom`, with entity-usage edges
implying an acyclic graph rooted at shared. That acyclicity claim is
retracted: it held for entity-usage edges only. Under the draft's ownership,
schema-level edges run both ways: shared holds `framework`, which references
`axiom` and `revelation`, so shared depends on the axiom module and dalil,
while `revelation` (dalil) references `audit_note` (shared), so dalil
depends on shared: a cycle, enforced by V13 on schema declarations alone.

The rejected alternative is recorded for history: **option (a)**, one
vocabulary module holding all seven types (today's `schema.vdl` becoming a
single types-only module per amendment A.1). It would have kept
inter-module edges to entity references only and made "riya-checker needs no
dalil" true at every level. It lost on ownership granularity: the owner
chose finer ownership, so dalil carries its own two types and the middle
vocabulary is separable from framework.

**Owner decision (2026-12-06): option (b), layered ownership.**

| Layer | Owner | Types |
|---|---|---|
| base | dalil module | `revelation`, `audit_note` |
| middle | vocabulary module (owner decision 2026-12-07) | `artifact`, `synthesis`, `analogy` |
| concept | axiom module | `axiom` |
| top | framework-contract module, types-only, above the axiom module (owner decision 2026-12-07) | `framework` |

**Owner decision (2026-12-07): option (ii).** A separate types-only module
above the axiom module owns `framework`; both names are decided:
`vocabulary` for the middle module, `framework-contract` for the top
module. Option (i) is recorded as the
rejected alternative: fusing `framework` into the axiom module's existing
schema block (a module holds at most one schema block, so it would have
been an edit of that block) would have saved a module, but it would have
mixed layers: a major bump of module axiom, active content, would have
reached every framework module. For human-os that reach would be type-only
today (it references no axiom entity yet, its `based_on` being the
confirmed content follow-up); riya-checker does reference an axiom entity
(`based_on [axiom-zero]`). The owner's concept definition (a framework is
the unity layer above separate inquiries) points the same way.

Implied module dependency graph under the decided option (b) with the
decided framework owner (option ii). The edges are exactly the manifest
edges written during the migration: the root type edge, plus the
entity-level edges written in step 1 and retargeted by the atomic swaps in
steps 2 and 4. They are not the full statement of type needs: in v1 a
module's validation closure may hold more than its direct edges, because
transitive availability is allowed (owner 2026-12-07, section 4 of the
design doc):

```
dalil                (root: owns revelation + audit_note; depends on none)
vocabulary           -> dalil
axiom module         -> dalil, vocabulary
framework-contract   -> dalil, vocabulary, axiom module
divine-alignment     -> framework-contract, axiom module, dalil
human-os             -> framework-contract, dalil
riya-checker         -> framework-contract, axiom module
universal-inversion  -> framework-contract, axiom module, dalil
```

Edges the migration does not write, listed separately so the graph stays
direct-edges only: `vocabulary` is reached transitively through
framework-contract, so no content manifest carries a direct vocabulary
edge; and the human-os edge to the axiom module is the expected one (owner
confirmation, 2026-12-06) that today's content does not supply (no
`based_on` yet), so it is not written until the content fixes itself.

Acyclic with the framework owner chosen: every edge points upward in the
type layering, and the entity-usage edges (axiom module, dalil) already fit
it. The human-os edge to the axiom module is an expected edge, not yet
present in today's content: the owner confirmed (2026-12-06) that human-os
is meant to be axiom-based, but its files do not supply `based_on` yet;
that is a content follow-up in master-codex, not a design cost.

Consequences of (b), stated as paid:

- Validation order follows the graph: dalil, middle, axiom module, framework
  owner, then the content modules.
- Every framework module depends on dalil and the axiom owner; the type
  declarations are the minimum reason for those dependencies, not the only
  one (riya-checker also references an axiom entity directly through
  `based_on [axiom-zero]`). For riya-checker, which references an axiom entity
  (`based_on [axiom-zero]`) but no revelation entities anywhere, the axiom
  edge is entity-level while the dalil edge is a pure type-level cost; the
  entity-level statement "riya-checker needs no dalil" is corrected: true
  at the entity level, false at the type level. For human-os the axiom
  edge is a design confirmation (owner, 2026-12-06), not a cost; the
  missing `based_on` is the content follow-up above.
- Every module manifest declares dependencies so that its closure holds
  every type its content needs, directly or transitively (forced direct
  declaration is rejected; owner 2026-12-07); the portability test (A.4)
  uses exactly that same declared set.
- Content migration peels types off today's root `schema.vdl` from the
  bottom layer up (controller decision, 2026-12-06): each step moves only
  types whose references point entirely at layers already further down, so
  no step ever leaves a type pointing at an owner that is not a declared
  dependency. Step 0: this is a plan for after the amendment-era compiler
  exists; today's loader rejects two schema blocks (F1), so none of it can
  run against the current compiler. The green-at-every-step claim is
  reasoning from the written rules, untested until that compiler exists.
  Manifest edges follow the controller's direction of 2026-12-07, as
  corrected the same day: the four content manifests are written in step 1
  and stay pointing at the root for the whole migration; dalil gets its
  manifest in step 1 with an edge to the root, because it has no schema
  block of its own yet, and step 2 removes that edge at the same moment
  the root adds dalil as a dependency; the axiom module gets its manifest
  in step 1 with an edge to the root, and step 4 removes that edge,
     replacing it with edges to dalil and vocabulary at the same
  moment the root adds the axiom module as a dependency. The manifests
  also carry the entity-level edges that exist in today's content,
  verified 2026-12-07 by re-running the import and bare-reference greps of
  the Method section: the axiom module depends on dalil
  (`soul.revelation.*` imports in 17 files), divine-alignment depends on
  dalil and the axiom module (61 revelation-import files;
  `based_on`/`opening_axioms [axiom-zero]`), human-os depends on dalil
  (5 files), universal-inversion depends on dalil and the axiom module
  (8 files; `based_on [axiom-zero]`), and riya-checker depends on the
  axiom module only (`based_on [axiom-zero]`; zero revelation imports).
  1. Turn the root into a temporary types-only module owning all seven
     types, with a manifest (A.1); write the four content manifests, each
     declaring a dependency on the root plus the entity-level edges from
     the list above; write the axiom module's manifest with a dependency
     on the root and on dalil (its `soul.revelation.*` imports); write
     dalil's manifest with a dependency on the root (dalil has no schema
     block of its own yet, so its entities need the root's types in their
     closure to pass V1). No declaration moves.
  2. Move `revelation` + `audit_note` into a dalil schema block. This step
     edits two manifests at once, atomically: dalil's manifest drops its
     edge to the root and declares no dependencies (the two types reference
     only each other, so dalil is self-contained), and the root's manifest
     adds dalil. The root module now owns five types (`framework`, `axiom`,
     `artifact`, `synthesis`, `analogy`). The entity-level edges into
     dalil survive the move unchanged: the imported `soul.revelation.*`
     targets now live in dalil, so they still resolve there. The
     atomicity mirrors step 4 and is load-bearing: keeping the
     dalil-to-root edge while the root declares dalil would form a cycle,
     and dropping that edge before the root declares dalil would leave the
     root's closure without `revelation`, failing its five remaining
     declarations on V13 because `revelation` and `audit_note` have moved.
  3. Move `artifact` + `synthesis` + `analogy` into `vocabulary/schema.vdl`
     (new top-level directory `vocabulary/`, created complete within the
     step: sources, schema block, and a manifest declaring dalil; the
     three types reference only dalil's types and each other); the root
     module now owns two types (`framework`, `axiom`) and its manifest
     adds vocabulary. No entity-level edge changes in this step.
  4. Move `axiom` into the axiom module's schema block. This step edits two
     manifests at once, atomically: the axiom module's manifest drops its
     type-level edge to the root and adds dalil + vocabulary (its
     entity-level edge to dalil stays), and the root's manifest adds the
     axiom module. The root module now owns one type (`framework`). The
     atomicity is load-bearing: keeping the axiom-to-root edge while the
     root declares the axiom module would form a cycle, and dropping that
     edge before the root declares the axiom module would leave the root's
     closure without the `axiom` type, failing its `framework` declaration
     on V13. Every entity-level edge from step 1 survives to the end:
     revelation imports resolve in dalil from step 2 on, and
     `axiom-zero` bare references resolve in the axiom module from this
     step on.
  5. The root module is exactly the framework owner, framework-contract
     (decided 2026-12-07: option ii); the migration is done. The rejected
     option (i) would instead have fused `framework` into the axiom
     module's existing schema block and deleted the root module.
  Where the temporary root module lives on disk (controller direction,
  2026-12-07): a module is a top-level directory, so the root module lives
  in its own top-level directory `framework-contract/` (name decided
  2026-12-07), with `schema.vdl` inside it. The underlying rule (module
  discovery stops at module boundaries and the workspace root itself is
  not a module) belongs to the compiler and is written in design section
  4; discovery therefore never pulls another module's sources into a
  closure.
  The four content manifests are written once (step 1) and stay pointing at
  the root for the whole migration: the root's declared dependencies keep
  every content closure complete by transitivity. No final repoint step is
  planned for v1: the owner rejected direct-declaration strictness on
  2026-12-07, so transitive references are allowed and the content
  manifests stay as written (design section 4). The
  workspace ends with eight modules (dalil, vocabulary, axiom,
  framework-contract, and the four content modules), two of them
  types-only: `vocabulary` and `framework-contract`.
  Checked against the written rules per step: the seven types are declared
  exactly once at the end of every step; every closure a rule runs on has
  at least one schema block; every import target and every bare reference
  resolves inside each module's closure at every step
  (`src/project/loader.rs:213-216` errors on an import target that is not
  found, `:239` on a bare reference with no candidates): step 1 resolves
  revelation imports through the dalil edge and `axiom-zero` bare
  references through the axiom edge, and steps 2 and 4 keep those
  resolutions working while the entities move, because the entity edges
  survive the moves; no manifest edge ever points upward, so no cycle
  forms (the atomic edits in steps 2 and 4 are what keep the dalil and
  axiom edges from cycling with the root); and every directory holding
  `.vdl` sources is covered by a module from step 1 onward, with step 3
  adding one new top-level directory (`vocabulary/`) created complete
  within the step, so the coverage claim holds from the moment the
  directory exists and there is no unvalidated window.

## Hard cases

1. `revelation` has a double life: registry entries in dalil (coordinate IDs)
   and local evidence passages in axiom (12 instances), divine-alignment
   (32), universal-inversion (16). Under the decided layered ownership those
   three modules depend on dalil; they already import dalil coordinates, so
   the entity-level edge is not new. The alternative, a separate passage
   evidence type, is a content migration and belongs to the content
   standard, not the compiler. Related content question: whether the local
   revelation passages duplicate dalil text that the coordinate convention
   says to cite, not copy.
2. The composition vocabulary (`framework` instantiated by four modules,
   `artifact` by five) forces every content module to depend on the middle
   module and framework-contract for type declarations; those two owners
   are load-bearing for the whole workspace. Amendment A.2 (schema block
   optional per module, types-only blocks allowed) is what makes such
   owners expressible at all.
3. dalil is dependency-free under the decided layered ownership: it owns
   both `revelation` and `audit_note`, the only types its files
   instantiate. This corrects the first draft, where `audit_note` sat in a
   shared module and dalil would have depended on it.
4. riya-checker needs no dalil at the entity level (no revelation reference
   anywhere), but at the type level it depends on dalil like every module:
   its artifacts' passages name `audit_note`- and `synthesis`-typed
   passages, and under the layered ownership `audit_note` is dalil-owned
   while `synthesis` (middle) itself references dalil's `revelation`.
   Entity-level dependency sets still differ per module (riya-checker has
   no dalil entity edge), but type-level dependency sets are uniform for
   all content modules.
5. Dead schema surface (`notes`, the `framework` compose arm): keeping or
   dropping it is a content standard decision. The compiler stays
   domain-agnostic either way; the guard test
   `tests/schema_test.rs::renaming_types_needs_no_rust_change` in the
   compiler repository must keep passing whatever the content decides.
6. human-os supplies no `based_on` yet: the owner confirmed (2026-12-06)
   that human-os is meant to be axiom-based, so today's shape is a content
   gap, recorded as follow-up for the master-codex content standard, not a
   design cost. Until the content fixes it, the human-os to axiom edge
   exists only at the type level.

## Open questions for the owner (from this inventory)

All six compiler decision points are decided (owner, 2026-12-07; design
sections 1-6). What remains open here is content-standard only:

1. Dead surface: keep or drop `revelation.notes` and the `framework` compose
   arm (content standard).
2. Local revelation passages in axiom, divine-alignment, universal-inversion
   versus dalil citations: duplication check (content standard).

## Content follow-up (owner-confirmed, not a question)

Human-os does not supply `based_on` yet; the owner confirmed (2026-12-06)
that human-os is meant to be axiom-based. The fix goes through the content
standard, not the compiler; until then the human-os to axiom edge exists
only at the type level.

## Method (commands and reads, all read-only)

Run from `F:\voidlight-master-codex` in Git Bash, 2026-12-06. `--exclude-dir=dist`
guards against `vdl/dist`; the find commands use `-not -path './vdl/*'`.

1. File counts: `find . -name '*.vdl' -not -path './vdl/*' | wc -l` → 369;
   per top-level entry: same find piped to
   `sed 's|^\./||' | awk -F/ '{print $1}' | sort | uniq -c` → axiom 27,
   dalil 87, divine-alignment 185, human-os 39, riya-checker 13,
   universal-inversion 17, schema.vdl 1.
2. Schema block locations:
   `grep -rlE '^[[:space:]]*schema[[:space:]]+"' --include='*.vdl' --exclude-dir=dist .`
   → `./schema.vdl` only.
3. Long-form usage: `grep -rn 'entity "' --include='*.vdl' --exclude-dir=dist .`
   → 0; `grep -rn 'field "' --include='*.vdl' --exclude-dir=dist .` → 40,
   and `grep -c 'field "' schema.vdl` → 40, so all 40 are schema
   declarations.
4. Instance matrix, per type T and module M (files and matches):
   `grep -rlE "^[[:space:]]*${T}[[:space:]]+[^[:space:]\"{]+[[:space:]]*\{" --include='*.vdl' "$M"`
   and the same with `-rh` for match counts. files = matches for every
   single-instance-per-file type (framework, axiom, artifact, and dalil
   columns); passages types exceed files where passages files bundle
   entities.
5. Ref supplies, per field F and module M:
   `grep -rlE "^[[:space:]]*${F}[[:space:]]*\[" --include='*.vdl' "$M"`
   (files) and `-rh` (matches). Valid ref values are always bracket lists
   (value shape rule), so the `[` anchor is exact.
6. Include directives:
   `grep -rE "^[[:space:]]*include[[:space:]]+[^[:space:]]" --include='*.vdl' --exclude-dir=dist .`
   → 0 files, 0 matches.
7. Passages sibling files: `find "$M" -name '*.passages.vdl' | wc -l` per
   module → 13, 0, 71, 0, 2, 7.
8. Packages and imports per module:
   `grep -rhE '^[[:space:]]*package[[:space:]]' --include='*.vdl' "$M" | sed 's/package //' | sort -u`
   and `grep -rhE '^[[:space:]]*import[[:space:]]' --include='*.vdl' "$M" | sed 's/import //;s/ as .*//' | sort | uniq -c | sort -rn`.
   Revelation import prefixes per module (counts are import lines, not
   files):
   `grep -rhoE 'import soul\.revelation\.[a-z]+' --include='*.vdl' "$M" | sort | uniq -c`
   → axiom quran 26, hadith 4; divine-alignment quran 130, hadith 38;
   human-os quran 5; universal-inversion quran 27, hadith 2. Hadith file
   counts: `grep -rl "soul.revelation.hadith" --include='*.vdl' "$M" | wc -l`
   → axiom 2 files (4 import lines), divine-alignment 12 files,
   universal-inversion 2 files, human-os 0.
9. Quoted full IDs in field lists:
   `grep -rnE '(based_on|grounded_in|opening_axioms|includes|cites|passages)[[:space:]]*(\[[[:space:]]*)?"soul\.' --include='*.vdl' --exclude-dir=dist .`
   → 0.
10. `based_on` occurrences:
    `grep -rn 'based_on' --include='*.vdl' --exclude-dir=dist .` → schema.vdl
    declaration + the three framework files listed above.
11. Build targets: `grep -c '\[\[build.markdown\]\]' vdl.toml` → 45;
    `grep -c 'root = "soul.revelation' vdl.toml` → 0.
12. Spot checks (files read directly): `schema.vdl` (all 7 types, 40 fields,
    and the type-to-type reference graph),
    `axiom/axiom-zero/axiom-zero.vdl` (compact form, `package soul`),
    `axiom/axiom-zero/afal-vs-dzat.vdl` + `afal-vs-dzat.passages.vdl`
    (passages mix prose and synthesis/revelation refs resolved in the
    sibling), `divine-alignment/divine-alignment.vdl` (framework head:
    `based_on`, `opening_axioms`, `includes`, `body`),
    `divine-alignment/agency-and-qadar/alignment-agent/agency-vs-fatalisme.vdl`
    + sibling passages file, `dalil/hadith/bukhari/1.vdl` (revelation +
    audit_note), `vdl.toml` (target counts only).

Schema field-to-target mapping (the "Target type(s)" column above) is read
from `schema.vdl` directly, not derived from greps.
