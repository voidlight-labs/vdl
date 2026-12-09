# Crates Phase 2: Design Decision Record

**Status:** design decision record. Decided by the owner: the amendment
direction A-D (2026-12-06), the layered type ownership, the framework owner
(option ii) with module names `vocabulary` and `framework-contract`
(2026-12-06 and 2026-12-07, content convention section), and all six
decision points (2026-12-07, sections 1-6). The sections below keep their
original option analysis; rejected options are recorded as alternatives
with their reasons.
**Date:** 2026-12-06, revised 2026-12-07 (controller review corrections of
2026-12-07 applied; Re-review 5 in
`docs/plans/crates-phase2/echo-review-amend1.md`)
**Basis:** plan `docs/plans/crates-phase2/plan.md`; compiler state at
`feature/rename-v3` commit `726a87b` (Arc 1 rename v3, referenced as
read-only); master-codex content read 2026-12-06; this document revised the
same day for the approved amendment. The schema usage inventory feeding
section 4 and the content convention is
`docs/plans/crates-phase2/schema-inventory.md`.
**Scope:** design only. No compiler behavior changes in this arc.

## Summary

Phase 2 makes VDL modules behave like crates: a manifest per module carrying
governance metadata (name, version, dependencies), an entity-ID namespace that
is a public API contract with semantic versioning, dependency resolution that
loads modules in topological order and validates the growing union with the
existing validator, and build targets owned at the level that makes sense.
This record works through the six decision points from the plan, each with
named options, trade-offs in both directions, and a recommendation justified
on three tiers (performance, maintainability, context fit). All six decision
points are now decided by the owner (2026-12-07), alongside the amendment
direction A-D (2026-12-06), the layered type ownership and framework owner
(2026-12-06 and 2026-12-07), and the module names `vocabulary` and
`framework-contract`; they are recorded in Decided inputs, sections 1-6,
and the content convention. The record closes with the content convention
for type ownership,
the list of decisions taken from the owner, the remaining open items
(content-standard decisions and a few sub-questions), and the impact on the next
arc.

## Decided inputs (not reopened here)

- **Amendment A-D (owner-approved 2026-12-06), binding for this document.**
  (A) The compiler stays domain-agnostic: a type is owned by the module that
  declares it in its schema block; a schema block may hold types without
  entities and may be omitted by an entity-only module; assembly is a union
  with exactly one owner per type, where a duplicate type declaration is an
  error naming both modules; portability means one module plus its declared
  dependencies load in a foreign repository with no other files; and the
  module machinery must keep the guard test
  `tests/schema_test.rs::renaming_types_needs_no_rust_change` passing. The
  old exactly-one-schema-block-per-project rule becomes optional per module,
  at least one per loaded dependency chain. (B) Modules are validated in
  topological dependency order with already-validated modules kept loaded,
  so the validator runs intact over the union of a module and its
  dependencies, like today's single-project load; no verdict is ever
  suspended for a cross-module name. (C) v1 has no version resolver and no
  requirement grammar: requirements match the versions of the modules in the
  workspace exactly; compatible-range (caret) defaults stay recorded as
  future design, motivated by the decided input rename = major, and are not
  v1 behavior. (D) The shared vocabulary lives in modules whose names are
  content-standard decisions, not compiler rules. This amendment refines the
  crate direction below: ordered loading replaces the two-phase wording that
  the vault input carries; that wording stays as history.
- **Type ownership across content modules (owner decisions, 2026-12-06 and
  2026-12-07):** layered split: dalil owns `revelation` and `audit_note`;
  the module `vocabulary` owns `artifact`, `synthesis`, `analogy`; the axiom
  module owns type `axiom`; and type `framework` is owned by the module
  `framework-contract`, a separate types-only module above the axiom module
  (option ii). Owner clarification 2026-12-06: human-os is meant to be
  axiom-based; its missing `based_on` is a content follow-up, not a design
  cost. Recorded here because it fixes the dependency edges the compiler
  machinery will face; the compiler stays domain-agnostic.
- **Concept definition of `framework` (owner input, approved 2026-12-06):**
  a framework is one unified body of inquiry forming a single core idea
  (for example the Divine Alignment Framework), composed of separate
  inquiries that merge into it. Consequences that follow: axioms are
  inquiries; the framework is the unity layer above the inquiries;
  `framework.includes` holds artifacts and `framework.based_on` holds
  axioms exactly per that definition. The framework owner's choice followed
  it on 2026-12-07 (option ii), and the two module names were decided the
  same day: `vocabulary` and `framework-contract` (content convention
  section).
- Modules are crate-like (decided direction, recorded before this arc): a
  manifest per module is the home of governance metadata as a direction,
  while the manifest's concrete shape is decision 1, decided 2026-12-07;
  the ID namespace is a public API contract; rename = major bump;
  non-canonical modules cannot become dependencies
  (vault `F:\voidlight-codex\labs\projects\vdl\memory\crates-modules-phase2.md`).
- Module standard: a module is a top-level directory owning its entities, its
  passages, and at least one build target; passages co-locate with their
  artifact; moving a folder does not move IDs
  (vault `F:\voidlight-codex\labs\projects\vdl\memory\module-standard.md`,
  master-codex `F:\voidlight-master-codex\.agents\skills\voidlight-vdl\SKILL.md`,
  read 2026-12-06; SKILL.md carries this standard as narrative, and some of
  its internal path references are stale against the current on-disk layout,
  so every later citation of it inherits this caveat;
  the same standard's update records dalil as a registry-type module without
  composition, "pola beda memang by design", while the checked-in
  `vdl.toml` carries no target for it, so the "at least one build target"
  rule of the old standard already has a lived exception in the repository;
  that old rule is replaced by the decided design (section 5, controller
  change A: build targets optional, warning on a target-less module).
- Prefix-closure rename (`vdl rename OLD NEW`) is the mechanical path for ID
  migrations (`src/rename.rs`, Arc 1, commit `726a87b`).

## Facts this record relies on

Compiler behavior, with sources:

| # | Fact | Source |
|---|------|--------|
| F1 | Exactly one `schema` block per project: several blocks report every location involved; zero blocks reports the project itself without a location list | `src/project/loader.rs` (`load_schema_project`: multi-block location list; missing-schema error) |
| F2 | A module directory is not a compilable project today: a directory without any `schema` block fails with "no schema block found" | `src/project/loader.rs` (missing-schema error) |
| F3 | Packages are declared per file (`package` header); an entity declared with a bare local name gets the full ID `<package>.<name>` | `docs/architecture.md` (Schema documents); `src/parser/schema.rs` fragments |
| F4 | Imports are file-local (`import prefix.*`, `import full.id as alias`) and resolve after all project entities load; unknown targets are errors | `src/project/loader.rs` (`resolve_import_references`) |
| F5 | Bare-name resolution precedence: explicit alias, then the file's own package, then wildcard imports; a bare name alone only resolves when the file declares no package | `src/model/mod.rs` (`resolve_short_name`) |
| F6 | Entity IDs are project-global; file names and folders never affect IDs; discovery is recursive and name-blind | `src/project/loader.rs` (`discover_vdl_files`, module doc) |
| F7 | `vdl.toml`: required `[build].out_dir`, at least one `[[build.markdown]]`; optional `[[build.graph]]` (`json|dot|index`) and `[[build.toc]]`; per-target `cites` (`none|link|short`), `number_headings`, `cite_links`; unknown keys rejected; paths normalized, escaping or absolute paths rejected | `src/project/manifest.rs` (`load_manifest`, `relative_path`, `MANIFEST_EXAMPLE`) |
| F8 | Build is plan-then-write: every target's destination is checked (inside `out_dir`, symlink-safe, not a `.vdl`, no source/manifest alias, no target collision) and all content renders in memory before the first write | `src/project/build.rs` (`build_project_with_options`, `plan_destination`, write loop) |
| F9 | `cite_links` computes relative links between Markdown targets registered in the same manifest, keyed by target root; the map is consumed only in `Link` cite mode (`Short` and `None` ignore it) | `src/project/build.rs` (cite_links map over `manifest.markdown`, keyed by `root`); `src/codegen/compose.rs` (`cite_target`: link lookup only in the `CiteMode::Link` branch); `src/project/manifest.rs` (`MarkdownTarget.cite_links` doc: "in `link` cite mode") |
| F10 | `[[build.graph]]` artifacts always render the whole project (no root filter in the manifest) | `src/project/manifest.rs` (module doc); `AGENTS.md` (Known Limitations) |
| F11 | Composition validates the schema, resolves the root, renders frontmatter (`id`, `type`, text fields, non-composed refs), expands compose fields and body `include` directives; cycles and more than six heading levels are errors | `src/codegen/compose.rs` (`compose_with_options`, cycle/depth errors) |
| F12 | Cite modes: `none` (default), `link` (target ID), `short` (target heading text, falling back to ID) | `src/codegen/compose.rs` (`CiteMode`) |
| F13 | Export maps the validated document onto a deterministic JSON shape; `--root` narrows to the recursive composition closure; equal inputs produce equal bytes | `src/export/mod.rs` (`build_export`, `build_export_rooted`), `src/export/json.rs` (`to_json`) |
| F14 | Rename is prefix-closure over dot-boundary prefixes: declaration, references, body includes, `package` headers, `import` targets, and path moves in one validated plan; validated in memory before the first write; no rollback | `src/rename.rs` (module doc, `RenamePlan`, `EditKind`) |
| F15 | Validation collects all errors (`collect_schema_errors`); duplicate entity IDs name both declarations (V2) | `src/validator/schema.rs` |
| F16 | `compile` requires the manifest; `validate`, `compose`, `graph`, `search`, `export` accept a project directory without one | `src/project/build.rs` (`missing_manifest_error`); `AGENTS.md` CLI section |
| F17 | No cross-project references today: every referenced ID must be declared in the same project; import targets resolve only against project entity IDs | `AGENTS.md` Known Limitations; `src/project/loader.rs` (`resolve_import_references`) |
| F18 | The project-facing parser accepts a file with zero schema blocks (entity-only files are legal in a project) and rejects two schema blocks in one file; the single-file API still requires exactly one | `src/parser/schema.rs` (`SchemaFragment` doc; `parse_schema_fragment` rejects more than one block; `parse_schema_document` requires exactly one) |

Master-codex structure as read on 2026-12-06 (content in flight may have
changed since; used as read):

| Module directory | `package` headers seen | Example entity IDs |
|------------------|------------------------|--------------------|
| `axiom/` | `soul` (`axiom/axiom-zero/axiom-zero.vdl`) | `soul.axiom-zero` |
| `divine-alignment/` | `soul.alignment.foundation` (`divine-alignment/foundation/core-philosophy/core-philosophy.vdl`) | `soul.alignment.foundation.core-philosophy` |
| `human-os/` | `soul.human-os` (`human-os/kernel/kernel.vdl`) | `soul.human-os.kernel` |
| `dalil/` | `soul.revelation.quran.2` (`dalil/quran/2/102.vdl`) | `soul.revelation.quran.2.102` |

Additional observations: `F:\voidlight-master-codex\vdl.toml` is one central
manifest at the repo root (`out_dir = "vdl/dist"`) with 45 `[[build.markdown]]`
targets covering `human-os`, `divine-alignment`, `axiom` (`soul.axiom-zero`),
and two further module directories, `riya-checker/` and `universal-inversion/`,
and none for dalil; `schema.vdl` sits at the repo root (F1). Artifact and
framework entities are one per file, and each artifact with typed passages has
a sibling `<artifact>.passages.vdl` file that may bundle several passage
entities
(`axiom/axiom-zero/`, `divine-alignment/foundation/core-philosophy/`);
`dalil/` is a registry layout (`dalil/quran/<surah>/<verse>.vdl`,
`dalil/hadith/<collection>/<n>.vdl`) with no composition targets.

## 1. Manifest shape

Three options for where module governance metadata lives.

**Option A: per-module `module.toml`, root `vdl.toml` stays the workspace
manifest.** Each module directory gets its own manifest with `name`,
`version`, dependencies, and (per decision 5) build targets. The root
`vdl.toml` keeps its current role. Trade-offs: gains an unambiguous file role
(the filename says workspace or module) and a self-contained module directory;
non-`.vdl` files are invisible to project discovery today, so placement needs
no discovery change (F6). It pays for a second manifest format next to
`vdl.toml`: two shapes to document, and the loader grows a second parse path
(or one parser with two entry structs). Nothing in the current loader breaks:
`module.toml` files are simply not discovered sources today. Structure note
for the amended design (not a property of today's loader): a module is a
top-level directory, the workspace root itself is not a module, and module
discovery stops at module boundaries. The schema block lives inside its
owning module, in that same top-level directory, in any file of the
directory: discovery is name-blind, so `schema.vdl` is a naming convention
only, and the at-most-one-schema-block-per-module rule stands; after the
migration the workspace root holds no schema block. Both points follow from
A.1 and A.2, not a new decision.

**Option B: `vdl.toml` inside every module directory.** Reuses
`src/project/manifest.rs` as-is: a module directory becomes a normal schema
project with its own manifest, and `build_project` already loads
`<root>/vdl.toml` (F8, F16). Trade-offs: gains one parser and one filename,
and a module can compile standalone with zero new code. It pays for role
ambiguity: the workspace root `vdl.toml` and a module `vdl.toml` look
identical, so "which vdl.toml am I editing" becomes a real question, and the
workspace-level metadata (dependencies, versions) has no home in the current
schema, which is build-only (`[build]` with `deny_unknown_fields`, F7).

**Option C: extend the central `vdl.toml` with `[[module]]` tables.** All
governance metadata stays in one file. Trade-offs: gains a single reviewable
file and no new loader walk. It pays for a crowded schema: the manifest parser
is strictly build-shaped today (unknown keys rejected, F7), so this is a new
concern in an existing file; every module addition edits a shared file
(merge conflicts in a multi-writer repo; another session was editing
master-codex content during this arc's reads); and a module cannot be copied
out of the workspace without extracting its tables.

**Owner decision (2026-12-07): Option A.**

- Performance: no meaningful difference; all options parse one small file per
  module. Decided on the other tiers.
- Maintainability: the filename carries the role, module addition touches
  only the new module directory, and the workspace manifest keeps a single
  concern. B's ambiguous filename and C's shared-file contention both grow
  with module count.
- Context fit: the decided crate analogy suggests a manifest per module as
  the governance home (decision 1), and master-codex
  modules are already self-contained
  top-level directories (table above). Option B is the natural fallback if
  the owner prefers zero new formats.

**Decided (owner, 2026-12-07):** `module.toml` per module carrying at least
`name` and `version` (the canonical minimum of section 4); the root
`vdl.toml` becomes the workspace manifest.

## 2. Mapping modules to package namespaces

The crate analogy suggests module name = namespace. Current content does not
follow that rule (table above): the `axiom` module publishes IDs under
`soul`, and the `dalil` module publishes under `soul.revelation.*`. Options:

**Option A: identity (module name is the enforced package prefix).** Every
entity ID in module `divine-alignment` must start `divine-alignment.`.
Trade-offs: gains one mental rule and self-describing IDs. It pays for a mass
migration of existing IDs (`soul.alignment.foundation.core-philosophy` →
`divine-alignment.foundation...`, `soul.revelation.quran.2.102` →
`dalil.quran.2.102`, and the whole `axiom` module out of `soul`); every such
rename is a major bump by the decided input; and it breaks the coordinate
citation convention (`soul.revelation.quran.30.30` is documented as the
stable dalil handle in `SKILL.md`, read 2026-12-06; some internal path
references in that skill are stale against the current layout), invalidating
prose and tooling that quote coordinates.

**Option B: declared mapping (namespace key in the module manifest).**
`module.toml` records `namespace = "soul.alignment"` (or a list of prefixes);
the compiler checks that every entity ID the module contributes starts with a
declared prefix, on dot boundaries (the same rule the prefix-closure rename
uses, F14): prefix `soul.axiom-zero` matches `soul.axiom-zero` and
`soul.axiom-zero.dua-kelas-wujud`, but not `soul.axiomatization` or, notably,
`soul.axiom-zero` under a `soul.axiom` prefix (the character after `axiom` is
`-`, not `.`). Trade-offs: gains adoption with zero renames when the declared
prefix is chosen to fit the IDs a module already publishes, an explicit
machine-checkable contract, and freedom to keep stable coordinate IDs. It
pays for two names per module (folder name + namespace), for drift risk (the
containment check must be part of validation, not documentation, or the
mapping rots), and for a prefix that is too wide: a prefix shared by several
modules (for example every module under plain `soul`) makes the containment
check vacuous for those modules and cannot tell decision 4 which module owns
an ID.

**Option C: folder-only modules (no namespace coupling).** Modules are
directories; package headers stay ad hoc. Trade-offs: gains zero new rules.
Three functions need separating here. Visibility is already enforced by
closure boundaries alone: v1 detects undeclared use through the closure
(transitive references are allowed, section 4), so option C loses nothing
there. Diagnostics and the semver policy (decision 3) are what the mapping
serves: without a declared namespace, no diagnostic can name the owning
module, and the bump policy has no ownership key; bump enforcement itself
does not exist in v1 under any option (bumps are author-declared, section
3).

**Owner decision (2026-12-07): Option B**, with namespaces chosen per module
so that each prefix actually discriminates that module's IDs without
renames: `divine-alignment` → `soul.alignment`, `human-os` →
`soul.human-os`, `dalil` → `soul.revelation`, and for `axiom` →
`soul.axiom-zero` (the dot-boundary prefix that already contains every
axiom-module ID seen above, from `soul.axiom-zero` itself down to its
leaves). Declaring plain `soul` for the axiom module would make its
containment check vacuous (every module here publishes under `soul.*`),
which trades away exactly the ownership signal decisions 3 and 4 consume.
Any later namespace cleanup stays an explicit, opt-in major bump executed
with the prefix-closure rename (F14).

- Performance: A and B are both linear ID-prefix checks per load; C is
  cheapest but the difference is noise at knowledge-base scale.
- Maintainability: B documents the contract that diagnostics and the semver
  policy key on; A buys cleaner names at the cost of a repository-wide
  migration now and churn on every future reorganization; C keeps visibility
  on closure boundaries but leaves every diagnostic or bump policy without
  an owner to name. Bump enforcement itself is out of scope for v1 under
  all options (author-declared bumps, section 3).
- Context fit: current packages already cross module-name boundaries, and the
  coordinate citation convention (SKILL.md, read 2026-12-06, stale-path
  caveat above) pins `soul.revelation.*` IDs as stable handles; the decided
  input makes rename a major bump, so renames should be
  opt-in rather than the adoption path.

**Decided (owner, 2026-12-07):** declared mapping per module manifest,
adopting the recommended prefixes above (the axiom namespace question was
answered with `soul.axiom-zero`). Still open, recorded in the closing list:
the namespaces for the two new types-only modules (`vocabulary`,
`framework-contract`), and whether namespaces must be disjoint across
modules (compiler-enforced uniqueness).

## 3. Semver for knowledge

The API surface of a module is machine-visible: its entity ID set, its
declared schema (types, fields, field kinds, flags, ref allowed types), and
its package prefixes. A bump rule is operational when it is defined over that
surface and checkable by diffing two versions. `export` already projects the
validated document onto a deterministic shape, and equal inputs produce equal
bytes (F13), so a proposed `vdl module diff OLD NEW` can derive breaking
changes from export JSON rather than prose policy.

Two options for how a bump is decided and enforced:

**Option A: author-declared bumps.** The module author states the bump in the
release; the table below is policy, not machinery. Trade-offs: gains zero new
tooling and immediate adoption. It pays for human error: a missed rename ships
as minor, and consumers discover the breakage at their own build (F4, F17)
instead of at resolution time.

**Option B: machine-checked surface diff.** A `vdl module diff OLD NEW`
derives the ID set and declared schema from export JSON (F13) and enforces
that the declared bump matches the observed changes. Trade-offs: gains an
operational, testable contract and removes the guesswork. It pays for a new
checker tool (deferred; see the owner decision below) and for edge cases
a mechanical diff cannot judge alone, such as whether an ambiguity-creating
addition is minor or major (recorded in the closing list).

**Bump table** (a change in a dependency module, seen from a consumer).
Three groups: rows 1-6 change the API surface (entity IDs, declarations,
package prefixes) and are readable from a diff of two versions; rows 8-10
are value edits with no surface change; rows 7 and 11 concern things
outside the surface entirely and are author decisions. No machine bump
check exists in v1: the table runs on author discipline and review, and the
grouping only marks where a change would be visible, not what verifies it:

| Change | Bump | Operational rule |
|--------|------|------------------|
| Rename any entity ID, including a prefix-closure chain | major | consumer's refs, includes, and imports name the old ID; decided input: rename = major; the mechanical path is `src/rename.rs` |
| Remove an entity | major | ID set shrinks |
| Change a `package` header that defines bare-declared IDs (F3) | major | ID set or namespace prefix changes |
| Remove a type or field; narrow `ref` allowed types; un-`heading` or un-`compose` a field | major | declared schema shrinks or tightens; consumer documents stop validating (F15) |
| Add an entity | minor (see the closing list) | ID set grows; consumers referencing the new ID only after adopting the version |
| Add a field; widen `ref` allowed types | minor | declared schema grows |
| Add a build target | minor | author decision, not surface-checked: outside the API surface (manifest only, decision 5); cannot break a referencing consumer |
| Edit body, title, or passage text | patch | values change, surface unchanged |
| Change audit metadata values (`sanad_status`, `grade_status`) | patch | values change, surface unchanged |
| Correct a dalil locator (`locator`, `surah`) | patch | content correction; consumer output bytes change, nothing breaks |
| Move files or folders (IDs unchanged) | patch | author decision, not surface-checked: outside the API surface (sources and layout only); F6 keeps IDs unchanged and validation must stay green after the move |

Edge cases from the plan, made explicit:

- **Rename ID = major**, mechanically executable: the prefix-closure rename
  rewrites declarations, references, includes, packages, imports, and paths
  in one validated plan (F14); the ID-set diff of the two versions is the
  testable proof of the bump.
- **Add entity = minor**, with a known sharp edge: a consumer file that
  wildcard-imports a shared package and uses a bare name can flip from
  resolved to ambiguous when the dependency adds a matching ID; the compiler
  already reports this as a located ambiguity error at consumer build time
  (F4, "ambiguous; candidates"). Whether that edge should force minor to
  major stays in the closing list.
- **Change body = patch**: rendered output changes, no reference can break.
- **Change passage = patch**: same reasoning; typed passage entities follow
  the add/remove rules above when they appear or disappear.
- **Remove entity = major**: F17 means every consumer reference breaks with
  no resolution fallback today.
- **Change package = major** when it renames published IDs (F3); a package
  header edit that changes no ID is patch, but the safe operational rule is
  to check the ID set, not the header text.

**Owner decision (2026-12-07): the bump table is adopted; the machine
surface diff is deferred.** In v1 the table runs on author discipline and
review: the module author states the bump per the table, with no mechanical
check. Option A is the v1 mechanism; Option B's `vdl module diff` over
export JSON (F13) stays recorded as the future tool that turns the table
into an operational check. Consequence, stated as paid: until that tool
exists, a wrong bump is caught by review, not by the compiler.

- Performance: no runtime cost in v1; the deferred surface diff is linear
  in entities per comparison.
- Maintainability: a future-tool benefit, not v1: once the deferred surface
  diff lands, a machine-checkable surface replaces judgment calls, authors
  stop guessing bumps, and consumers can automate upgrade checks; in v1 the
  same table runs on author discipline and review.
- Context fit: the project already has the two ingredients: deterministic
  export (F13) and mechanical rename (F14), so both the bump definition and
  its enforcement path reuse existing behavior.

**Decided (owner, 2026-12-07):** author-declared bumps in v1; the compiler
neither computes nor enforces the bump in v1, and `vdl module diff` stays a
future tool. Still open, recorded in the closing list: whether an entity
addition that creates a new wildcard-ambiguity for existing consumers bumps
minor or major, and whether dalil locator corrections are patch (as
tabled) or minor.

## 4. Dependency resolution

Today everything is one project: imports resolve after all entities load in a
single merged document (F4), and no cross-project reference exists (F17).
Modules turn that single load into an ordered walk over a dependency graph.
The direction in this section is the owner-approved amendment of 2026-12-06.
It replaces the earlier standalone-then-verify draft, which suspended
individual validator verdicts for cross-module names; each review round of
that draft found one more validator arm missing from its suspension list
(V8/V9, then V13 and the compose-target check, then body includes). The
approved direction removes the suspension mechanism entirely: the validator
runs intact, or nothing validates.

**Approved direction (amendment A-D, owner 2026-12-06).**

- The compiler stays domain-agnostic: no module name, type name, or field
  name in Rust. The guard is the existing test
  `tests/schema_test.rs::renaming_types_needs_no_rust_change`; the module
  machinery must keep it passing (A.5).
- A type is owned by the module that declares it in its schema block. A
  schema block may hold types without entities; a module whose files only
  declare entities may omit the block; and at least one schema block must
  exist across any loaded dependency chain. The parser machinery already
  exists: the project-facing `parse_schema_fragment` accepts entity-only
  files and one optional schema block per file (F18) (A.1, A.2).
- Assembly is a union with exactly one owner per type. A second declaration
  of a type name is an error naming both modules (A.3).
- Portability (A.4) is written as the design test below: a module plus its
  declared dependencies must load in a foreign repository with no other
  files.
- v1 has no version resolver and no requirement grammar (C). A dependency
  requirement is matched exactly against the version the workspace module
  declares. Compatible-range (caret) defaults stay recorded as a future
  design, motivated by the decided input rename = major (section 3); they
  are not v1 behavior.

### Resolution order

Steps, each with its failure behavior:

1. **Discover modules.** Enumerate the workspace's modules (identification
   follows decision 1: `module.toml` per module). Failure: none beyond
   ordinary IO.
2. **Read manifests, build the dependency graph.** Each module manifest
   carries `name`, `version`, and `[dependencies]`. Failure behaviors: a
   dependency naming a module absent from the workspace errors with the
   manifest and the missing name; two modules claiming the same `name`
   error naming both; a requirement whose version differs from the named
   module's declared version errors naming required and present versions
   (exact match, C); a dependency cycle errors reporting the cycle chain.
   Cycle detection is its own graph check; the entity-level composition
   cycle the composer already rejects (F11) is an analogy, not a
   transferable mechanism.
3. **Validate in topological order; each module sees exactly its dependency
   closure.** Walk the graph from its roots. For each module: discover its
   `.vdl` sources recursively (F6), with discovery stopping at module
   boundaries: a module's sources are exactly the `.vdl` files inside its
   own top-level directory, the workspace root itself is not a module, and
   no module's directory is scanned inside another module's, so no source
   is counted twice and no other module's files leak into a closure
   through discovery; parse each file as a fragment (F18), and combine
   them with the already-validated modules of its transitive dependency
   closure into one document. The document a module is validated
   against is the module plus its closure, never sibling modules: module B
   sees module A only when A is in B's declared closure, so B's verdict
   depends only on that closure, which is the same set the portability test
   (A.4) checks. Name resolution runs once, for the validating module's own
   entities: the file-local imports and bare references of the module's new
   fragments resolve against the closure's entity IDs (F4, F5), while
   entities of already-validated dependencies keep their final full IDs and
   are never re-resolved; re-running bare-name resolution over a dotted ID
   that already carries a package produces no candidate
   (`resolve_short_name`, `src/model/mod.rs:301-328`) and would raise
   today's unmatched-bare-reference loader error
   (`src/project/loader.rs:239`) against text that is already final. Then
   schema validation runs intact: `collect_schema_errors` runs all of its
   checks (`check_type_declarations`, `check_composition_targets`,
   `check_instances`, `check_references`, `check_body_includes`,
   `check_enum_values`, `src/validator/schema.rs:38-47`) over the one
   merged document, the same single-document shape today's
   `load_schema_project` validates (F15). Nothing is suspended and no rule
   is skipped: dependencies load first, so every cross-module fact a rule
   needs is already in the document (a consumer field declared
   `ref "axiom"` passes V13 because the axiom module's declaration is in
   the closure; a body `include` resolves inside `check_body_includes` for
   the same reason; an `inline` target's body check sees the loaded
   target). The loader's project-level exactly-one-schema rule (F1) is
   replaced by the amendment's rule: at most one schema block per module,
   zero allowed for entity-only modules (A.2), at least one in each
   validated closure (otherwise today's "no schema block found" error, F2,
   now keyed to the loaded set). A module that validates over its own
   closure with a manifest carrying `name` and `version` is *canonical*;
   the definition is adopted (owner, 2026-12-07). A failing module stops the
   walk with its own diagnostics; later modules are not validated. The
   cost is stated as paid: validation runs once per module over its
   closure, so a shared dependency is re-parsed and re-validated for every
   module that depends on it; at master-codex scale (369 files) that
   repetition is the price of per-module attribution, not a defect.
4. **Assemble, then validate the full workspace once.** The union of all
   validated modules is the workspace model; provenance is the file, line,
   and column every AST node already carries, so each diagnostic points
   into the module that owns it. A whole-workspace rule pair gets one extra
   validation pass over the full union here. A closure can contain two
   sibling modules, because the validating module may depend on both. V2
   between such siblings, and V3 for a type that two modules of one
   closure both declare, are already checked inside that closure during
   step 3. The union pass therefore covers only what the closures never
   see: A.3 for type declarations made by two modules that never share a
   closure, reported through V3 with the first declaration's location in
   the message, so the error names both modules; and V2 across sibling
   pairs that never share a closure, the same entity ID declared by two
   modules that do not depend on each other. Two qualifications, stated as
   code facts: the first-location promise is a future code change,
   because today's V3 message carries only the second declaration's
   location (`src/validator/schema.rs:166-171`), unlike V2 which already
   names the first declaration; and this pass runs only after all
   per-module walks succeeded, so its failures are workspace-level.
   Rejected alternative, recorded: loading every module and validating
   once over the full union would make the topological order pointless
   and lose the attribution of a failure to the module that caused it.
5. **Plan and write.** All build targets (decision 5) plan their
   destinations and render in memory before anything is written (F8); a
   failure in any step above leaves existing output untouched.

### Version requirements in v1 (C)

`[dependencies] axiom = "1.2"` is satisfied only when the workspace module
named `axiom` declares exactly version `1.2`; anything else errors at step
2. Consequences: upgrades are always explicit manifest edits; a dependency
major can never be adopted silently; and there is no selection to specify,
because the workspace holds one copy per module name (a second copy
collides on the name and, with it, on entity IDs, V2, F15). Future note,
recorded not decided: once dependency sources can come from outside the
workspace (section 6, Option B), compatible-range defaults become the
natural grammar and the section 3 bump table needs selection-time
enforcement; rename = major is the decided input that motivates that future
design.

### Behavior when declarations and real use do not match

| Situation | Behavior |
|-----------|----------|
| Dependency named but module absent from the workspace | error at step 2, naming the manifest and the missing name |
| Dependency cycle between modules | error at step 2, reported as the cycle chain (own graph check; F11 is an analogy) |
| Requirement version differs from the workspace module's version | error at step 2, naming required and present versions (exact match, C) |
| Dependency fails validation, or lacks a manifest, name, or version | the walk stops at the failing module; depending modules are not reached; without a manifest, name, or version the module is non-canonical and cannot be a dependency (decided input) |
| Two modules declare the same type | error naming both modules at the step 4 full-union pass (V3, first declaration location carried in the message) |
| Two modules require incompatible versions of one shared dependency | impossible in v1: one workspace holds one copy per module name, and a second copy collides on name and entity IDs (V2, F15) |
| Module declares no schema block and no loaded module does either | "no schema block found" (F2), keyed to the loaded union |
| Module declares no schema block, its dependencies carry the types | valid entity-only module (A.2) |
| Entity used from a module outside the validated closure | fails at the referencing location: a bare reference errors in the loader (`src/project/loader.rs:239`, "no matching local entity or import"), while a dotted or quoted ID that survives name resolution reaches V8; the direct-declaration rule is decided in the Decided block below |
| Dependency declared but never referenced across modules | warning in v1 (decided 2026-12-07) |

### Portability as a design test (A.4)

A module, together with the modules it declares as dependencies, must load
and validate in a workspace that contains nothing else. Testable form: copy
the module's directory and each declared dependency's directory (sources
plus manifests) into an empty workspace and run `vdl validate`; it must
succeed with no file outside that set. Anything the module needs beyond the
set (for example a schema type declared in a module it did not declare)
must surface as a missing-dependency error at step 2 or a validation error
at step 3, never a silent pass. The set is exactly the module's declared
dependency closure, computed transitively: type dependencies are declared
in the manifest like any other dependency, so the portability set and the
step 3 validation set are the same set. A future implementation slice
demonstrates acceptance with this test.

### Merged-model schema ownership (settled by the amendment)

The union rule of A.3 settles what the earlier draft left open: one owner
per type. Per-module closures catch a module naming a foreign type
incorrectly (V13 inside step 3), and the step 4 full-union pass rejects a
type declared by two modules, naming both. The content-side consequence
(which module declares the vocabulary types) is recorded in the content
convention section and the schema inventory
(`docs/plans/crates-phase2/schema-inventory.md`). The rejected alternative
(per-module schemas with a merge-time compatibility check) paid for a
structural comparison whose winner could make one entity render differently
depending on which declaration won composition, exactly the nondeterminism
the export contract prevents (F13). Cross-module type references need no
special permission: a module's schema block may name a type declared by a
dependency, because V13 runs over the closure after dependencies load.

### Decided remainders (owner, 2026-12-07)

The four leftovers from the earlier draft are now rules:

- Transitive references are allowed; the direct-declaration strictness
  proposal is rejected. A module validates over its transitive closure, so
  an entity from a transitively loaded module resolves even for a module
  that declared only the intermediate dependency. No provenance check is
  added in v1.
- A declared-but-unused dependency is a warning in v1; no strict mode is
  part of v1.
- *Canonical* is adopted as tabled (step 3): a module that passed
  validation with a manifest carrying `name` and `version`.
- No lockfile in v1: one workspace, exact match, nothing to select. A
  lockfile becomes relevant only once dependency sources can come from
  outside the workspace (section 6, Option B).

### Recorded as future design, not v1

- Caret semantics (a bare requirement like `"1.2"` meaning
  `>= 1.2, < 2.0`) as the default requirement grammar, motivated by the
  decided input rename = major; explicit `>=` spelling and exact pins are
  extensions of the same grammar when that future lands.
- Minimum-version selection, version sourcing (a workspace-local registry
  directory, git tags, or a manifest-adjacent listing), and lockfiles, all
  only once dependency sources exist outside the workspace.

## 5. Build target ownership

`[[build.markdown]]` and `[[build.toc]]` targets name roots and outputs;
graph artifacts render the whole project (F10); `cite_links` needs the
manifest's full Markdown target list to compute relative links (F9); the
build plans everything before writing (F8). Options:

**Option A: split ownership.** Markdown and TOC targets move into each
module's manifest (a module owns documents for its own entities); the
workspace manifest keeps cross-module artifacts: graph/search-index outputs
and the cross-module `cite_links` map. Trade-offs: gains local
edit-where-content-lives, self-contained module addition, and a workspace
that still sees all targets for link computation. It pays for targets living
in two places, and for the workspace build needing an aggregation and
de-confliction pass (destination collision checks extended across module
manifests, reusing `plan_destination`, F8).

**Option B: everything stays centralized.** All targets remain in the root
manifest. Trade-offs: gains one place and unchanged `cite_links` semantics
(F9 is already manifest-local). It pays for a manifest that grows linearly
with modules (master-codex `vdl.toml` already carries 45 targets spanning
five module directories; dalil owns none of them, which the dependency-only
discussion below takes up), for modules that cannot be lifted out with their
build config, and for contradicting the module-ownership direction this
section proposes.

**Option C: fully distributed.** Each module builds everything, including its
own graph artifacts. Trade-offs: gains maximal independence (a module builds
alone). It pays for breaking current graph semantics: `[[build.graph]]`
renders the whole validated project (F10), so per-module graphs are a
different product, and a whole-workspace graph or search index would need
re-aggregation anyway; the consumer story (decision 6) still requires one
workspace-level build.

**Owner decision (2026-12-07): Option A.**

- Performance: one workspace build pass plans and renders everything as
  today; C duplicates rendering work and fragments the search index.
- Maintainability: adding a layer or section means editing that module only;
  B routes every module change through a shared file; C spreads one mental
  model (whole-project artifacts) across modules.
- Context fit: matches the crate analogy (a crate owns its targets; the
  workspace aggregates), the decided manifest-per-module shape (decision 1),
  and the existing output convention
  `vdl/dist/soul/<module>/<doc>.md` (module
  standard), while keeping the whole-project graph that consumers of
  `graph.json`/`search.json` expect today.

**Dependency-only modules (no build target), decided by the same review
(controller change A, owner-approved 2026-12-07).** The library flag is
dropped from the design: build targets are optional for every module, and a
module with no target gets a warning, not an error. This replaces the "at
least one build target per module" requirement and the whole dependency-only
sub-question. How the earlier options fare: Option A's `kind = "library"`
flag is rejected as unneeded machinery (no conditional manifest validation,
no flag spelling to choose); Option B's forced target per module is
rejected (it would invent an artifact the module design deliberately omits,
as dalil and the two types-only modules show); Option C is rejected by the
crate-like direction (registry modules must be able to be dependencies).
One input stays quoted, not assumed: the module standard's update records
dalil as a registry-type module without composition, "pola beda memang by
design" (`F:\voidlight-codex\labs\projects\vdl\memory\module-standard.md`,
update 2026-11-29), and under the decided rule dalil, `vocabulary`, and
`framework-contract` simply carry no targets, with the compiler warning on
target-less modules.

**Still open, recorded in the closing list:** when two module manifests
claim the same output path, who wins (build error proposed)? Does `out_dir`
stay workspace-relative (`vdl/dist`) with module outputs placed under
`soul/<module>/`, or does each module get its own `out_dir`? Do graph
targets ever need a module-scoped variant, or is whole-workspace the only
mode? These three were asked alongside the six decision points and are not
covered by them.

## 6. Consumer story

Two shapes for a framework module consuming `axiom` and `dalil`:

**Option A: in-workspace consumer.** The consumer module lives in the same
workspace as its dependencies; one `vdl compile` sees all sources on disk.
Trade-offs: gains full verification (the ordered validation runs against
real sources, every name resolves, output is reproducible from the
workspace) and zero new machinery. It pays for coupling: consumer and
dependencies version together, and an external framework cannot stay in its
own repository.

**Option B: cross-repo consumer.** The consumer lives in another repository
and consumes published dependency artifacts (a workspace-local registry
directory, an archive, or a git checkout pinned by the selected version;
version sourcing is future work, section 4). Resolution selects versions
from those published artifacts instead of workspace sources; the consumer
build fetches the pinned versions into a local cache and then runs the same
ordered validation over the cached sources. Trade-offs: gains independence,
the shape an external framework author actually wants. It pays for a
publishing step per dependency release, cache management, and a hard
verification boundary: the compiler can only verify what is on disk, so a
consumer built against published artifacts is exactly as trustworthy as the
pinning of those artifacts, and nothing can prove the published artifact
matches the dependency repository's HEAD (that requires a separate
reproducible-build promise outside this design's scope).

**Owner decision (2026-12-07): Option A for v1** (it is the example below).
Option B stays recorded as the future path, available once version sourcing
is decided (section 4's future note). The two share the same ordered
validation; B changes only where the loaded sources come from.

The example module is `tazkiyah-journal`, a reflective framework owned
outside master-codex (hypothetical; no such module exists there today), with
its own module manifest. As an entity-only module it declares no schema
block (A.2): its instances use the `framework` type owned by the framework
owner (content convention section), and the types its instances need come
from its declared dependencies. Schema field names used below
(`based_on` pointing at axioms, `grounded_in` at revelations) follow the
current Soul schema as documented in `SKILL.md`, read 2026-12-06, with the
stale-path caveat from section 2.

**Manifest side.** `tazkiyah-journal/module.toml`:

```toml
name = "tazkiyah-journal"
version = "0.3.0"
namespace = "tazkiyah.journal"

[dependencies]
framework-contract = "1.0"  # the framework owner: separate types-only module (decided 2026-12-07)
axiom = "1.2"               # exact match against the workspace module's version
dalil = "1.0"               # owns revelation and audit_note (decided ownership)
vocabulary = "1.0"          # the vocabulary module: owns artifact, synthesis, analogy (decided 2026-12-07)

[[build.markdown]]
root = "tazkiyah.journal.tazkiyah-cycle"
output = "tazkiyah/tazkiyah-cycle.md"
cites = "link"
cite_links = true
```

**Module side.** `dalil/module.toml` (excerpt; the module owns the documents
for its own entities, decision 5), where the dalil coordinate is registered:

```toml
name = "dalil"
version = "1.0"
namespace = "soul.revelation"

[[build.markdown]]
root = "soul.revelation.quran.13.28"
output = "dalil/quran-13-28.md"
```

**Source side.** One consumer file, two entities:

```vdl
package tazkiyah.journal
import soul.axiom-zero
import soul.revelation.quran.55.33 as ar-rahman

framework tazkiyah-cycle {
    title "Tazkiyah Cycle: A Weekly Reflection Protocol"
    version "0.3.0"
    based_on [axiom-zero]
    grounded_in [ar-rahman]
    includes [tazkiyah-reading-list]
    body {
        Weekly journaling loop grounded in the existence boundary.
    }
}

artifact tazkiyah-reading-list {
    title "Tazkiyah Reading List"
    cites [soul.revelation.quran.13.28, ar-rahman]
}
```

This example was rendered with the real compiler (validated and compiled on
2026-12-09; the render evidence, including exact commands and output, is in
`docs/plans/crates-phase2/report-cadence-amend1.md`, section Delta 12).

Type correctness of the example, checked against the content read this arc:
`based_on` points at an axiom-typed entity, and `axiom-zero.vdl` declares
`axiom axiom-zero` under `package soul` (full ID `soul.axiom-zero`,
`F:\voidlight-master-codex\axiom\axiom-zero\axiom-zero.vdl`); its leaves such
as `dua-kelas-wujud` declare `artifact` (full ID
`soul.axiom-zero.dua-kelas-wujud`,
`F:\voidlight-master-codex\axiom\axiom-zero\dua-kelas-wujud.vdl`) and would
not satisfy an axiom-typed field. The dalil coordinate is real:
`dalil/quran/55/33.vdl` declares `revelation 33` under
`package soul.revelation.quran.55` (surah Ar-Rahman). The two imports differ
in form for different reasons: the axiom root needs no alias, because a
non-wildcard import already supplies its target's last segment as the bare
name (`axiom-zero`; `src/model/mod.rs` `resolve_short_name` matches an
explicit import by its alias or, when none is given, by the target's last
segment), while the dalil coordinate takes an explicit alias because its own
last segment is the numeric `33`, not a usable bare name (`SKILL.md`, import
discipline; caveat above). The one-level wildcard `soul.axiom-zero.*` would
only ever build candidates like `soul.axiom-zero.<name>`, never
`soul.axiom-zero` itself (F5; `resolve_short_name` forms wildcard candidates
as `target.name`). Both names resolve through the explicit-import precedence
(F5). The second entity instantiates `artifact`, the type owned by
`vocabulary`: the consumer adds no type declaration of its own, the type
arrives through its declared dependency, and against the real schema its
only required field is `title` (`schema.vdl`, verified 2026-12-07: `field
"title" text heading`; its `cites` field is `field "cites" ref "revelation"
cite optional`, so the two coordinates are valid values for it). The
consumer's `includes` field is `ref "artifact" compose`, which composes the
reading list into the cycle document as a child, and that composition is
what puts the reading list's `cites` field on the cite path. The two cited
coordinates are both real dalil entities: `dalil/quran/13/28.vdl` declares
`revelation 28` under `package soul.revelation.quran.13`, and
`dalil/quran/55/33.vdl` declares `revelation 33` (surah Ar-Rahman).

**Resolution side.** `vdl compile` on the workspace containing both
dependency modules and the consumer:

1. Manifests are read and the graph is built: `tazkiyah-journal` declares
   framework-contract, `axiom`, `dalil`, and `vocabulary`,
   the type dependencies following the decided layered ownership (content
   convention section); declaring all four directly is this example's
   choice, not a requirement, since transitive availability would also
   satisfy the rule; there is no cycle, and every requirement matches
   the workspace module's declared version exactly, so the walk may proceed
   (section 4, step 2). All five carry manifests with `name` and `version`
   (the canonical minimum); the canonical status is granted per module
   after it passes validation over its closure in the next step.
2. The walk validates in topological order with earlier modules kept loaded
   (section 4, step 3), following the type graph: `dalil` first (owns
   `revelation` and `audit_note`, depends on nothing), then the middle
   vocabulary module (its types reference dalil's), then the axiom module
   (type `axiom` references revelation and the middle types), then the
   framework-contract, then `tazkiyah-journal`. The consumer's two import
   targets point into the `soul.axiom-zero` and `soul.revelation`
   namespaces owned by already-loaded modules, so they resolve through the
   ordinary precedence (F5) with no special handling; the `framework` type
   the consumer instantiates, owned by framework-contract, declares
   `based_on` as a `ref "axiom"` field and `grounded_in` as a
   `ref "revelation"` field, and all three type names (axiom, revelation,
   artifact) are in the closure when the consumer validates, so V13 passes
   inside the intact validator. Had
   the consumer used a name whose owning module was outside its closure,
   the bare-reference loader error (`src/project/loader.rs:239`) or the
   unresolved-reference V8 error would name the file and line.
3. Assembly is the union of the per-module closures (section 4, step 4),
   with the one full-union validation pass on top; the build then plans all
   targets and writes only after everything renders (F8).

**Output side, verified against a real render.** This exact example was
validated and compiled with the compiler built from this repository
(validate: "5 files, 5 entities", no errors; compile wrote two targets).
Render evidence with commands and full output lives in the Delta 12 section
of `docs/plans/crates-phase2/report-cadence-amend1.md`. Every claim below
cites the rendered file and line.

`dist/tazkiyah/tazkiyah-cycle.md` renders root
`tazkiyah.journal.tazkiyah-cycle` (the file's package plus the entity's
local name, F3). Rendered lines 1-10 are the frontmatter: `id` (line 2),
`type` (line 3), the heading field `"title"` (line 4), the text field
`"version"` (line 5), and the non-composed reference lists `"based_on"`
(lines 6-7) and `"grounded_in"` (lines 8-9). `based_on` and `grounded_in`
are ref fields with no `cite` flag, so the renderer puts them only here,
in the frontmatter reference list (F11), and nowhere else: the rendered
document contains no cite link for them. Line 12 is the `# ` heading from
the heading field, line 14 the body, line 16 the compiler-inserted
separator, and line 18 the `## ` heading of the composed child.

Line 20 is where cite links come from:

`**Cites:** [soul.revelation.quran.13.28](../dalil/quran-13-28.md),
soul.revelation.quran.55.33`

The composed child `tazkiyah-reading-list` carries the cite-flagged field
(`artifact.cites`, `schema.vdl`), and because it is composed as a child
through the `includes` compose field, it passes through `entity_preamble`
(`src/codegen/compose.rs:221-227`: the preamble runs only for non-root
entities; the `cite` check is inside `entity_preamble`, :582-590), which
emits the `**Cites:**` line through the cite path. Within that line the two
coordinates render differently, exactly as registered in the render:
`soul.revelation.quran.13.28` has a registered Markdown target (under
decision 5 that target belongs to `dalil/module.toml`, the module that owns
the entity; the rendered fixture registered it in the flat `vdl.toml`), so
it renders as the relative link `../dalil/quran-13-28.md` (F9: the link map
is keyed by target root and consumed only in `Link` mode), while `ar-rahman`
(`soul.revelation.quran.55.33`) has no registered target and renders as a
plain ID.

Renderer-tool caveat, stated once: today's compiler builds the link map
from a single manifest (`src/project/build.rs:521-547`, verified
2026-12-09), and the flat `vdl.toml` in the rendered fixture is the
renderer's tool, not a test of cross-manifest aggregation; a link map
across several module manifests is module-era behavior, untested.

Three claims in this subsection are code-checked, not render-checked. With
`cites = "short"` the cite renders the target's heading when it has one and
falls back to the plain ID otherwise, and the dalil entities in this
fixture have no heading, so `short` would render plain IDs here (F12,
`cite_target` in `src/codegen/compose.rs`). With `cites = "none"` no cite
line renders at all (`entity_preamble` skips the cite loop when the mode is
`None`). And the `export --root` claim below is checked against
`src/export/`, not against this render.

The second rendered file, `dist/dalil/quran-13-28.md`, is the registered
dalil target itself: its rendered lines 1-4 are only the frontmatter `id`
and `type` (every `revelation` field is optional in `schema.vdl`, and this
entity supplies no fields), with no reference lists and no body. One
marking for the record: today's master-codex `vdl.toml` has no dalil target
at all (45 targets, none under `soul.revelation.*`), so the registered
dalil target in this example is the migration's future state made concrete,
not a description of today's content.

The cycle output's frontmatter (rendered lines 1-10) carries the full IDs
and the non-composed reference lists (F11); the dalil output's frontmatter
carries only `id` and `type`, as shown. `export --root
tazkiyah.journal.tazkiyah-cycle` (code-checked, not render-checked) gives
the site the recursive composition closure as deterministic JSON (F13);
graph and search-index artifacts remain whole-workspace outputs owned by
the workspace manifest (decision 5).

**What a major bump feels like.** If `dalil` ships `2.0.0` that relocates its
namespace (major per section 3, executed with the prefix-closure rename,
F14), the consumer's exact requirement `dalil = "1.0"` stops matching at
section 4 step 2: the workspace module's version differs, the build errors,
and the upgrade happens only when this manifest is edited (raise the
requirement, update aliases and IDs). A dependency major cannot enter
silently in v1, because exact matching leaves no selection to make; the
compatible-range grammar that would generalize this guarantee to published
artifacts stays recorded as a future design, not v1 behavior (section 4).

## Content convention: type ownership across content modules (not a compiler rule)

Approved direction D (2026-12-06): the shared Voidlight vocabulary lives in
modules; the compiler never learns their names and never learns any domain
vocabulary, and the guard test of section 4
(`renaming_types_needs_no_rust_change`) must keep passing whatever the
content decides. Where the types live is a content-standard decision, and
the owner made it on 2026-12-06.

**Owner decision (2026-12-06): layered type ownership.** The type-to-type
graph of today's `schema.vdl` determines what any split can do. V13 runs
without instances (`check_type_declarations` rejects a `ref` or body
compose target type that no loaded declaration provides,
`src/validator/schema.rs:225-240`), so with amendment A (a type is owned by
the module that declares it) the schema block alone creates hard dependency
edges between type owners:

| Type | Refs to (field: targets) |
|---|---|
| `framework` | `axiom` (`based_on`, `opening_axioms`), `revelation` (`grounded_in`), `artifact` (`includes`; `body` compose ["artifact"]) |
| `axiom` | `revelation` (`cites`, `passages`), `synthesis`, `analogy`, `audit_note` (`passages`), `artifact` (`includes`) |
| `artifact` | `revelation` (`cites`, `passages`), `synthesis`, `analogy`, `audit_note` (`passages`), `artifact` (`includes`, self) |
| `revelation` | `revelation` (`cites`, self), `audit_note` (`notes`) |
| `synthesis` | `revelation` (`cites`) |
| `analogy` | `revelation` (`cites`) |
| `audit_note` | none |

The decided ownership:

- `dalil` owns `revelation` and `audit_note` (base layer).
- The vocabulary module owns `artifact`, `synthesis`, and `analogy` (name
  decided 2026-12-07).
- The axiom module owns type `axiom`.
- `framework` is owned by framework-contract, a separate types-only module
  above the axiom module (owner decision 2026-12-07, option ii); both
  module names are decided: `vocabulary`, `framework-contract`.

**Owner-approved concept definition (2026-12-06):** a framework is one
unified body of inquiry forming a single core idea (for example the Divine
Alignment Framework), composed of separate inquiries that merge into it.
Axioms are inquiries; the framework is the unity layer above the inquiries;
`framework.includes` holds artifacts and `framework.based_on` holds axioms
exactly per that definition. The definition points at the top layer; the
owner's 2026-12-07 decision (option ii) put the framework owner there.

Consequences, stated as paid:

- Validation order follows the type graph: dalil first, then the middle
  module, then the axiom module, then framework-contract (the types-only
  framework owner, decided 2026-12-07).
- Every content module (divine-alignment, human-os, riya-checker,
  universal-inversion) depends on framework-contract, the axiom module,
  dalil, and vocabulary, in that order; the type declarations are the
  minimum reason for those dependencies, not the only one (riya-checker
  also references an axiom entity directly through `based_on`); dalil, as
  the base owner, depends on none of them. For riya-checker,
  which references an axiom entity (`based_on [axiom-zero]` in
  `riya-checker/riya-checker.vdl`) but no revelation entities anywhere,
  the axiom edge is entity-level while the dalil edge is a pure type-level
  cost; the earlier entity-level statement "riya-checker needs no dalil"
  is corrected: true at the entity level, false at the type level. For
  human-os the axiom edge is not a cost: the
  owner confirmed (2026-12-06) that human-os is meant to be axiom-based, so
  the edge is a design confirmation; its missing `based_on` today is a
  content gap recorded as follow-up below.
- Every module manifest declares dependencies so that its closure holds
  every type its content needs, directly or transitively (forced direct
  declaration is rejected; owner 2026-12-07), and the portability test
  (A.4) uses exactly that same declared set.
- Content migration peels today's root `schema.vdl` down to exactly one
  owner per type (four schema blocks at the end: dalil, vocabulary, axiom,
  framework-contract); the peel-from-the-root order with each step's manifest
  edges is recorded in the schema inventory
  (`docs/plans/crates-phase2/schema-inventory.md`), and its
  green-at-every-step claim is reasoning from the written rules, untested
  until the amendment-era compiler exists.

Content follow-up (outside the compiler, owned by master-codex): human-os
does not supply `based_on` yet, the one framework module without an axiom
basis; the owner confirmed it should have one, and the fix goes through the
content standard, not through the compiler.

The rejected alternative is recorded: one vocabulary module holding all
seven types (today's `schema.vdl` becoming a single types-only module)
would have kept inter-module edges to entity references only, but the owner
chose the layered split for finer ownership (dalil carries its own two
types; the middle vocabulary is separable from framework).

**Owner decision (2026-12-07): option (ii).** A separate types-only module
above the axiom module owns type `framework`. Option (i) is recorded as the
rejected alternative: fusing `framework` into the axiom module's existing
schema block (a module holds at most one schema block, so it would have
been an edit of that block) would have saved a module, but it would have
mixed layers: framework modules would have depended on module axiom, so a
major bump of that active content module would have reached every framework
module. For human-os that reach would be type-only today (it references no
axiom entity yet, its `based_on` being the confirmed content follow-up);
riya-checker does reference an axiom entity (`based_on [axiom-zero]` in
`riya-checker/riya-checker.vdl`). The owner's concept definition points the
same way: the
framework is the unity layer above the inquiries, so housing it inside one
inquiry's module sits the unity under a part. The decided names:
`vocabulary` for the middle module, `framework-contract` for the top
module (both 2026-12-07).

## Decisions taken (owner, 2026-12-07) and what remains open

All six decision points are decided. Earlier decisions stand: the 2026-12-06
amendment (the domain-agnostic machinery with its guard test (A.5), type
ownership per declaring module with the single-owner union and
duplicate-type errors naming both modules (A.3), optional schema blocks per
module with at least one per loaded chain (A.1, A.2), portability as the
design test of section 4 (A.4), and exact version matching with no resolver
or requirement grammar in v1 (C)), the layered type ownership (option b)
and the human-os confirmation, and the framework owner with module names
(content convention section). The owner adopted the six recommendations
with two controller changes: the library flag is dropped (build targets
optional, warning on a target-less module; section 5), and the two
non-surface bump-table rows are marked author decisions (section 3).

1. Manifest: `module.toml` per module; the root `vdl.toml` becomes the
   workspace manifest; a module manifest carries at least `name` and
   `version`. (Section 1, Option A.)
2. Namespace: declared mapping in the module manifest (`divine-alignment` →
   `soul.alignment`, `human-os` → `soul.human-os`, `dalil` →
   `soul.revelation`, `axiom` → `soul.axiom-zero`), not forced module-name
   prefixes. (Section 2, Option B.)
3. Semver: the bump table is adopted (rename/remove/package/schema
   narrowing = major; additive = minor; content edits = patch); the
   surface diff is deferred, so v1 runs on author-declared bumps with
   review, and `vdl module diff` stays a future tool. (Section 3.)
4. Resolution: transitive references allowed and direct-declaration
   strictness rejected; declared-but-unused dependencies warn; canonical =
   a module that passed validation with a manifest carrying `name` and
   `version`; no lockfile in v1. (Section 4.)
5. Build targets: split ownership. Markdown and TOC targets are
   module-owned; graph, search index, and cross-module cite links are
   workspace-owned. (Section 5, Option A; plus controller change A:
   targets optional, warning on a target-less module, library flag
   dropped.)
6. Consumer: in-workspace consumers for v1; cross-repo consumers stay a
   recorded future path, available once version sourcing is decided.
   (Section 6, Option A.)

Still open after the six decisions, in three groups:

- Compiler-side sub-questions the six decisions do not cover: namespaces
  for `vocabulary` and `framework-contract` and whether namespaces must be
  disjoint across modules (section 2); whether a wildcard-ambiguity-
  creating entity addition bumps minor or major and whether dalil locator
  corrections are patch or minor (section 3); destination conflicts,
  `out_dir` layout, and module-scoped graph variants (section 5).
- Content-standard decisions (master-codex, not the compiler): keep or drop
  the dead schema surface (`revelation.notes`, the `framework` compose
  arm), and whether local revelation passages in axiom, divine-alignment,
  and universal-inversion duplicate dalil text that should be cited
  instead.
- Content follow-up (owner-confirmed): human-os does not supply `based_on`
  yet; the fix goes through the content standard, not the compiler.
- Answered by existing rules, no decision needed: where the schema block
  lives (inside its owning module, any file of that directory, `schema.vdl`
  as a naming convention, at most one per module; the workspace root holds
  none after migration (section 1, following from A.1 and A.2).

## Impact on the next arc

- All six decision points are decided (owner, 2026-12-07); the compiler
  implementation that follows is gated only by the remaining open items,
  which are content-side decisions and narrow sub-questions.
- Per-module schema blocks are a prerequisite of ordered module validation;
  master-codex holds a single `schema.vdl` at the root today (F1, F2), so
  the schema split recorded in
  `docs/plans/crates-phase2/schema-inventory.md` is content migration in
  master-codex that accompanies or precedes compiler work.
- Decision 2 determines whether any renames are needed before modules can
  declare dependencies; the recommended mapping requires none.
- Implementation acceptance for the module machinery is fixed by the
  amendment: the portability design test (section 4, A.4) and the guard
  test `tests/schema_test.rs::renaming_types_needs_no_rust_change` (A.5).
- The semver surface-diff checker (section 3) is a candidate follow-up
  tool; a lockfile only becomes meaningful once dependency sources can come
  from outside the workspace (section 4). Neither is part of the first
  implementation slice.
- Build target migration (decision 5) eventually moves master-codex
  `vdl.toml` targets into module manifests; master-codex itself stays out of
  compiler-arc scope.
- Layered type ownership and the framework owner (option ii, a separate
  types-only module) are decided, as are the module names (`vocabulary`,
  `framework-contract`), recorded in the master-codex content standard
  (content convention section); the compiler consumes whatever the content
  decides without naming it. The peel-from-the-root migration
  order is in the schema inventory; its green-at-every-step claim is
  reasoning from the written rules, untested until the amendment-era
  compiler exists.
- Content follow-up in master-codex, outside compiler scope: human-os does
  not supply `based_on` yet; the owner confirmed it should be axiom-based,
  and the fix goes through the content standard.
