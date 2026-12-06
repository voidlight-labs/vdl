//! End-to-end tests for `vdl rename`: reference rewrites across files,
//! dry-run safety, and validation of the rewritten project.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Helper: run the `vdl` binary via `cargo run -- <args>`.
fn run_vdl<I, S>(args: I) -> Output
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    Command::new("cargo")
        .arg("run")
        .arg("--quiet")
        .arg("--")
        .args(args)
        .output()
        .expect("Failed to execute `cargo run` — is the VDL project buildable?")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    // Collapse whitespace so assertions survive miette's terminal-width
    // line wrapping, which differs between terminals and CI.
    String::from_utf8_lossy(&output.stderr)
        .replace('│', " ") // miette's box-drawing line prefix
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

const SCHEMA: &str = r#"
schema "guide" {
    type "Guide" {
        field "label" text heading
        field "sections" ref "Section" compose
    }
    type "Section" {
        field "label" text heading
        field "content" body compose ["Section"] optional
        field "next" ref "Section" optional
        field "flow" ref "Section" inline optional
    }
}
"#;

const INTRO: &str = r#"package guide.sections

entity "Section" "guide.sections.intro" {
    field "label" "Intro"
    field "content" {
        Intro prose.

        include guide.sections.detail
    }
    field "flow" [
        detail,
        prose {
            Keep going.
        },
        "guide.sections.intro"
    ]
}
"#;

const DETAIL: &str = r#"package guide.sections

entity "Section" "guide.sections.detail" {
    field "label" "Detail"
    field "content" """Detail body."""
}

entity "Section" "guide.sections.final" {
    field "label" "Final"
    field "content" {
        Final prose.

        include guide.sections.intro
    }
    field "next" [ intro ]
}
"#;

const OLD: &str = "guide.sections.intro";
const NEW: &str = "guide.sections.introduction";

fn fresh_project() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().to_path_buf();
    fs::write(root.join("schema.vdl"), SCHEMA).expect("schema written");
    fs::create_dir_all(root.join("sections")).expect("sections dir");
    fs::write(root.join("sections").join("intro.vdl"), INTRO).expect("intro written");
    fs::write(root.join("sections").join("detail.vdl"), DETAIL).expect("detail written");
    (dir, root)
}

fn copy_fixture(name: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().to_path_buf();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    fn copy_tree(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }
    copy_tree(&fixture, &root);
    (dir, root)
}

fn read(root: &Path, relative: &str) -> String {
    fs::read_to_string(root.join(relative)).expect("source readable")
}

#[test]
fn rename_dry_run_reports_without_writing() {
    let (_dir, root) = fresh_project();
    let before_intro = read(&root, "sections/intro.vdl");
    let before_detail = read(&root, "sections/detail.vdl");

    let output = run_vdl(["rename", OLD, NEW, root.to_str().unwrap()]);
    let out = stdout(&output);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(out.contains("Dry run"), "stdout: {}", out);
    // Two edits live in intro.vdl (declaration + inline self-reference);
    // the bare reference is in detail.vdl.
    assert!(out.contains("intro.vdl"), "stdout: {}", out);
    assert!(out.contains("detail.vdl"), "stdout: {}", out);
    assert_eq!(
        fs::read(root.join("sections/intro.vdl")).unwrap(),
        before_intro.as_bytes()
    );
    assert_eq!(
        fs::read(root.join("sections/detail.vdl")).unwrap(),
        before_detail.as_bytes()
    );
}

#[test]
fn rename_writes_every_reference_form_and_stays_valid() {
    let (_dir, root) = fresh_project();

    let output = run_vdl(["rename", OLD, NEW, root.to_str().unwrap(), "--write"]);
    let out = stdout(&output);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(out.contains("Renamed"), "stdout: {}", out);

    let intro = read(&root, "sections/introduction.vdl");
    let detail = read(&root, "sections/detail.vdl");
    // The package-local declaration remains local and is no longer quoted.
    assert!(intro.contains("entity \"Section\" introduction"), "{intro}");
    // The sibling include directive is untouched.
    assert!(intro.contains("include guide.sections.detail"), "{intro}");
    // The old ID is gone in its exact spellings (the new ID shares the old
    // one as a prefix, so raw substring checks would lie).
    assert!(
        !intro.contains("\"guide.sections.intro\""),
        "old ID must be gone: {intro}"
    );
    // Inline self-reference rewritten to the quoted new ID.
    assert!(intro.contains("\"guide.sections.introduction\""), "{intro}");
    // The include of the renamed entity is rewritten; the bare reference
    // keeps its bare spelling with the new final segment.
    assert!(
        detail.contains("include guide.sections.introduction"),
        "{detail}"
    );
    assert!(
        detail.contains("field \"next\" [ introduction ]"),
        "{detail}"
    );
    assert!(
        !detail.contains("include guide.sections.intro\n"),
        "{detail}"
    );
    assert!(!detail.contains("[ intro ]"), "{detail}");

    // The rewritten project still validates and the new ID resolves.
    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
    let compose = run_vdl([
        "compose",
        root.to_str().unwrap(),
        "--root",
        "guide.sections.introduction",
    ]);
    assert!(compose.status.success(), "{}", stderr(&compose));
    assert!(
        stdout(&compose).contains("Detail body."),
        "{}",
        stdout(&compose)
    );
}

#[test]
fn rename_v2_demo_preserves_forms_moves_paths_and_keeps_entity_count() {
    let (_dir, root) = copy_fixture("rename-v2");
    let old = "guide.sections.child-a";
    let new = "guide.sections.child-z";
    let before_count = 5;
    let dry = run_vdl(["rename", old, new, root.to_str().unwrap()]);
    let report = stdout(&dry);
    assert!(dry.status.success(), "{}", stderr(&dry));
    assert!(report.contains("Reference: child-a -> child-z"), "{report}");
    assert!(
        report.contains("Reference: \"guide.sections.child-a\" -> \"guide.sections.child-z\""),
        "{report}"
    );
    assert!(
        report.contains("guide.sections.child-b: 2 -> 1"),
        "{report}"
    );
    assert!(report.contains("child-a.vdl ->"), "{report}");
    assert!(
        root.join("children/child-a/child-a.vdl").exists(),
        "dry-run must not move paths"
    );

    let write = run_vdl(["rename", old, new, root.to_str().unwrap(), "--write"]);
    assert!(write.status.success(), "{}", stderr(&write));
    assert!(!root.join("children/child-a").exists());
    assert!(root.join("children/child-z/child-z.vdl").exists());
    assert!(
        root.join("unrelated/child-a.vdl").exists(),
        "same-named unrelated source must not move"
    );
    let target = read(&root, "children/child-z/child-z.vdl");
    assert!(target.contains("entity \"Page\" child-z"), "{target}");
    let sibling = read(&root, "children/child-b/child-b.vdl");
    assert!(sibling.contains("[ child-z ]"), "{sibling}");
    // The committed fixture is checked out with CRLF line endings on Windows
    // (core.autocrlf), so multi-line assertions normalize before matching.
    let sibling_normalized = sibling.replace("\r\n", "\n");
    assert!(
        sibling_normalized.contains("        }\n        include guide.sections.child-z"),
        "{sibling_normalized}"
    );
    assert!(
        sibling_normalized.contains(
            "include guide.sections.child-z\n        include \"guide.sections.child-z\"\n        include child-z"
        ),
        "{sibling_normalized}"
    );
    assert_eq!(
        sibling
            .lines()
            .filter(|line| line.contains("include guide.sections.child-a"))
            .count(),
        2,
        "fenced and indented examples stay literal: {sibling}"
    );
    let external = read(&root, "external/reader.vdl");
    assert!(
        external.contains("\"guide.sections.child-z\", guide.sections.child-z"),
        "{external}"
    );
    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
    let graph = run_vdl(["stats", root.to_str().unwrap(), "--json"]);
    assert!(graph.status.success(), "{}", stderr(&graph));
    assert!(
        stdout(&graph).contains(&format!("\"entities\": {before_count}")),
        "{}",
        stdout(&graph)
    );
}

#[test]
fn rename_rejects_case_folded_entity_collision() {
    let (_dir, root) = copy_fixture("rename-v2");
    fs::write(root.join("collision.vdl"), "package guide.sections\nentity \"Page\" \"guide.sections.Child-Z\" { field \"label\" \"collision\" }\n").unwrap();
    let output = run_vdl([
        "rename",
        "guide.sections.child-a",
        "guide.sections.child-z",
        root.to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("already exists"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn rename_rejects_non_local_declarations_and_rewrites_explicit_imports() {
    let (_dir, root) = copy_fixture("rename-v2");
    let cross_package = run_vdl([
        "rename",
        "guide.sections.child-a",
        "other.child-z",
        root.to_str().unwrap(),
    ]);
    assert!(!cross_package.status.success());
    assert!(stderr(&cross_package).contains("package-local declaration"));
    let invalid_bare = run_vdl([
        "rename",
        "guide.sections.child-a",
        "guide.sections.-new",
        root.to_str().unwrap(),
    ]);
    assert!(!invalid_bare.status.success());
    assert!(stderr(&invalid_bare).contains("not a valid bare name"));
    let trailing_hyphen = run_vdl([
        "rename",
        "guide.sections.child-a",
        "guide.sections.new-",
        root.to_str().unwrap(),
    ]);
    assert!(!trailing_hyphen.status.success());
    assert!(stderr(&trailing_hyphen).contains("not a valid bare name"));

    // Explicit imports follow the rename: the target is rewritten, the
    // alias and every reference through the alias stay untouched.
    fs::write(
        root.join("external/alias.vdl"),
        r#"
package external
import guide.sections.child-a as target
entity "Page" "external.alias-reader" {
    field "label" "Alias reader"
    field "related" [ target ]
}
"#,
    )
    .unwrap();
    // The dry run prints the whole import statement, with the alias intact.
    let dry = run_vdl([
        "rename",
        "guide.sections.child-a",
        "guide.sections.child-z",
        root.to_str().unwrap(),
    ]);
    assert!(dry.status.success(), "{}", stderr(&dry));
    let dry_report = stdout(&dry);
    assert!(
        dry_report.contains(
            "Import: import guide.sections.child-a as target -> import guide.sections.child-z as target"
        ),
        "stdout: {dry_report}"
    );
    let imported = run_vdl([
        "rename",
        "guide.sections.child-a",
        "guide.sections.child-z",
        root.to_str().unwrap(),
        "--write",
    ]);
    assert!(imported.status.success(), "{}", stderr(&imported));
    let alias = read(&root, "external/alias.vdl");
    assert!(
        alias.contains("import guide.sections.child-z as target"),
        "{alias}"
    );
    assert!(alias.contains("[ target ]"), "{alias}");
    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));

    let (_other_dir, import_only_root) = copy_fixture("rename-v2");
    fs::write(
        import_only_root.join("import-only.vdl"),
        "import guide.sections.child-a as unused\n",
    )
    .unwrap();
    let import_only = run_vdl([
        "rename",
        "guide.sections.child-a",
        "guide.sections.child-z",
        import_only_root.to_str().unwrap(),
        "--write",
    ]);
    assert!(import_only.status.success(), "{}", stderr(&import_only));
    let import_only_source = read(&import_only_root, "import-only.vdl");
    assert!(
        import_only_source.contains("import guide.sections.child-z as unused"),
        "{import_only_source}"
    );
}

#[test]
fn rename_rejects_bare_reference_retargeting_through_wildcard_imports() {
    let (_dir, root) = copy_fixture("rename-v2");
    fs::write(
        root.join("external/alias.vdl"),
        r#"
package alt
entity "Page" "alt.child-z" { field "label" "Alternative" }
"#,
    )
    .unwrap();
    fs::write(
        root.join("external/reader-extra.vdl"),
        r#"
package external
import alt.*
import guide.sections.*
entity "Page" "external.reader-extra" {
    field "label" "Wildcard reader"
    field "related" [ child-z ]
}
"#,
    )
    .unwrap();
    let output = run_vdl([
        "rename",
        "guide.sections.child-a",
        "guide.sections.child-z",
        root.to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("would resolve"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn rename_rejects_include_retargeting_and_case_folded_folder_collision() {
    let (_dir, root) = copy_fixture("rename-v2");
    fs::create_dir_all(root.join("alternate")).unwrap();
    fs::write(
        root.join("alternate/child-z.vdl"),
        r#"
package alt
entity "Page" "alt.child-z" {
    field "label" "Alternate"
    field "content" {
        Alternate content.
    }
}
"#,
    )
    .unwrap();
    let child_b = root.join("children/child-b/child-b.vdl");
    let source = fs::read_to_string(&child_b).unwrap().replace(
        "package guide.sections",
        "package guide.sections\nimport alt.*",
    );
    fs::write(
        &child_b,
        source.replace(
            "include child-a",
            "include child-a\n        include child-z",
        ),
    )
    .unwrap();
    let include = run_vdl([
        "rename",
        "guide.sections.child-a",
        "guide.sections.child-z",
        root.to_str().unwrap(),
    ]);
    assert!(!include.status.success());
    assert!(
        stderr(&include).contains("preserving include"),
        "{}",
        stderr(&include)
    );

    let (_dir2, collision_root) = copy_fixture("rename-v2");
    fs::create_dir_all(collision_root.join("children/CHILD-Z")).unwrap();
    fs::write(collision_root.join("children/CHILD-Z/keep.txt"), "keep").unwrap();
    let collision = run_vdl([
        "rename",
        "guide.sections.child-a",
        "guide.sections.child-z",
        collision_root.to_str().unwrap(),
    ]);
    assert!(!collision.status.success());
    let err = stderr(&collision);
    assert!(
        err.contains("collides case-insensitively") || err.contains("destination already exists"),
        "{err}"
    );

    let nested_dir = tempfile::tempdir().unwrap();
    let nested_root = nested_dir.path();
    fs::create_dir_all(nested_root.join("old/NEW")).unwrap();
    fs::create_dir_all(nested_root.join("old/old")).unwrap();
    fs::write(nested_root.join("old/NEW/keep.txt"), "keep").unwrap();
    fs::write(
        nested_root.join("schema.vdl"),
        "schema \"s\" { type \"Page\" { field \"label\" text heading } }\n",
    )
    .unwrap();
    fs::write(
        nested_root.join("old/old/old.vdl"),
        "package p\nentity \"Page\" \"p.old\" { field \"label\" \"Old\" }\n",
    )
    .unwrap();
    let nested_collision = run_vdl(["rename", "p.old", "p.new", nested_root.to_str().unwrap()]);
    assert!(
        !nested_collision.status.success(),
        "{}",
        stdout(&nested_collision)
    );
    assert!(
        stderr(&nested_collision).contains("case-insensitively"),
        "{}",
        stderr(&nested_collision)
    );
}

#[test]
fn rename_single_file_invocation_reloads_its_new_path() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("old.vdl");
    fs::write(
        &source,
        r#"
schema "solo" {
    type "Page" {
        field "label" text heading
    }
}

entity "Page" "old" {
    field "label" "Old"
}
"#,
    )
    .unwrap();
    let output = run_vdl(["rename", "old", "new", source.to_str().unwrap(), "--write"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!source.exists());
    assert!(dir.path().join("new.vdl").exists());
}

#[test]
fn rename_preserves_dotted_ids_without_a_package_header() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("schema.vdl");
    fs::write(
        &source,
        r#"
schema "solo" {
    type "Page" {
        field "label" text heading
    }
}
entity "Page" "old.id" {
    field "label" "Dotted"
}
"#,
    )
    .unwrap();
    let output = run_vdl([
        "rename",
        "old.id",
        "new.id",
        source.to_str().unwrap(),
        "--write",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let rewritten = read(dir.path(), "schema.vdl");
    assert!(rewritten.contains("entity \"Page\" new.id"), "{rewritten}");
    let validate = run_vdl(["validate", source.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
}

#[test]
fn rename_moves_a_container_sibling_folder_with_its_source_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("schema.vdl"),
        r#"
schema "s" {
    type "Page" {
        field "label" text heading
        field "children" ref "Page" optional
    }
}

"#,
    )
    .unwrap();
    fs::write(
        root.join("container.vdl"),
        r#"
package p
entity "Page" "p.container" {
    field "label" "Container"
    field "children" [ child ]
}
"#,
    )
    .unwrap();
    fs::create_dir_all(root.join("container")).unwrap();
    fs::write(
        root.join("container/child.vdl"),
        r#"
package p
entity "Page" child {
    field "label" "Child"
}
"#,
    )
    .unwrap();
    let output = run_vdl([
        "rename",
        "p.container",
        "p.vessel",
        root.to_str().unwrap(),
        "--write",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(root.join("vessel.vdl").exists());
    assert!(root.join("vessel/child.vdl").exists());
    assert!(!root.join("container").exists());
    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
    let stats = run_vdl(["stats", root.to_str().unwrap(), "--json"]);
    assert!(stdout(&stats).contains("\"entities\": 2"));
}

#[test]
fn rename_maps_sibling_container_through_matching_ancestor() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("schema.vdl"),
        "schema \"s\" { type \"Page\" { field \"label\" text heading } }\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("old/old")).unwrap();
    fs::write(
        root.join("old/old.vdl"),
        "package p\nentity \"Page\" \"p.old\" { field \"label\" \"Old\" }\n",
    )
    .unwrap();
    fs::write(
        root.join("old/old/child.vdl"),
        "package p\nentity \"Page\" \"p.child\" { field \"label\" \"Child\" }\n",
    )
    .unwrap();

    let dry = run_vdl(["rename", "p.old", "p.new", root.to_str().unwrap()]);
    assert!(dry.status.success(), "{}", stderr(&dry));
    let report = stdout(&dry);
    let expected_folder_move = format!(
        "folder: {} -> {}",
        root.join("old").join("old").display(),
        root.join("new").join("new").display()
    );
    assert!(report.contains(&expected_folder_move), "{report}");

    let write = run_vdl([
        "rename",
        "p.old",
        "p.new",
        root.to_str().unwrap(),
        "--write",
    ]);
    assert!(write.status.success(), "{}", stderr(&write));
    assert!(root.join("new/new.vdl").is_file());
    assert!(root.join("new/new/child.vdl").is_file());
    assert!(!root.join("old").exists());
    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
    let stats = run_vdl(["stats", root.to_str().unwrap(), "--json"]);
    assert!(stats.status.success(), "{}", stderr(&stats));
    assert!(stdout(&stats).contains("\"entities\": 2"), "{}", stdout(&stats));
}

#[test]
fn rename_resolves_bare_include_before_rewriting_same_spelling() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("schema.vdl"),
        r#"
schema "s" {
    type "Page" {
        field "label" text heading
        field "content" body compose ["Page"] optional
    }
}

"#,
    )
    .unwrap();
    fs::write(
        root.join("global.vdl"),
        r#"
entity "Page" "old" {
    field "label" "Global old"
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("package.vdl"),
        r#"
package p
entity "Page" old {
    field "label" "Package local old"
    field "content" {
        Local body.
    }
}
entity "Page" owner {
    field "label" "Owner"
    field "content" {
        include old
    }
}
"#,
    )
    .unwrap();
    let output = run_vdl(["rename", "old", "new", root.to_str().unwrap(), "--write"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let package = read(root, "package.vdl");
    assert!(
        package.contains("include old"),
        "include resolves to p.old and must stay unchanged: {package}"
    );
    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
}

#[test]
fn rename_maps_include_offsets_after_lone_cr_newlines() {
    let (_dir, root) = copy_fixture("rename-v2");
    let path = root.join("children/child-b/child-b.vdl");
    let source = fs::read_to_string(&path).unwrap();
    let mixed = source.replacen(
        "include guide.sections.child-a",
        "Text\r        include guide.sections.child-a",
        1,
    );
    fs::write(&path, mixed).unwrap();
    let output = run_vdl([
        "rename",
        "guide.sections.child-a",
        "guide.sections.child-z",
        root.to_str().unwrap(),
        "--write",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let rewritten = read(&root, "children/child-b/child-b.vdl");
    assert!(
        rewritten.contains("Text\r        include guide.sections.child-z"),
        "{rewritten}"
    );
    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
}

#[test]
fn rename_rejects_an_unknown_old_id() {
    let (_dir, root) = fresh_project();
    let output = run_vdl(["rename", "guide.sections.nope", NEW, root.to_str().unwrap()]);
    let err = stderr(&output);
    assert!(!output.status.success());
    assert!(err.contains("entity not found"), "stderr: {}", err);
}

#[test]
fn rename_rejects_a_taken_new_id() {
    let (_dir, root) = fresh_project();
    let output = run_vdl([
        "rename",
        OLD,
        "guide.sections.detail",
        root.to_str().unwrap(),
    ]);
    let err = stderr(&output);
    assert!(!output.status.success());
    assert!(err.contains("already exists"), "stderr: {}", err);
}

#[test]
fn rename_rejects_a_breaking_rewrite() {
    let (_dir, root) = fresh_project();
    // Renaming to the same ID is rejected before any file is read.
    let output = run_vdl(["rename", OLD, OLD, root.to_str().unwrap()]);
    let err = stderr(&output);
    assert!(!output.status.success());
    assert!(err.contains("identical"), "stderr: {}", err);
}

#[test]
fn rename_refuses_bare_references_that_would_lose_their_target() {
    let (_dir, root) = fresh_project();
    // The bare `intro` reference in detail.vdl resolves through the local
    // package; a rename into another namespace cannot keep that spelling.
    let output = run_vdl([
        "rename",
        OLD,
        "elsewhere.intro",
        root.to_str().unwrap(),
        "--write",
    ]);
    let err = stderr(&output);
    assert!(!output.status.success());
    assert!(err.contains("package-local declaration"), "stderr: {}", err);
    // Nothing was written: the dry-run contract holds even under --write.
    let before = read(&root, "sections/intro.vdl");
    assert!(before.contains(OLD), "source must be untouched: {before}");
}

const V3_OLD: &str = "soul.alignment.threat-model.attack-vectors";
const V3_NEW: &str = "soul.alignment.threat-model.attack-surface";

#[test]
fn rename_v3_moves_the_whole_chain_and_stays_valid() {
    let (_dir, root) = copy_fixture("rename-v3");

    let write = run_vdl(["rename", V3_OLD, V3_NEW, root.to_str().unwrap(), "--write"]);
    assert!(write.status.success(), "{}", stderr(&write));

    // Gap A: every descendant file moves and its package header is rewritten.
    let head = read(&root, "divine-alignment/threat-model/attack-surface.vdl");
    // Same normalization as the v2 tests: the fixture is checked out with
    // CRLF line endings on Windows (core.autocrlf).
    let head_normalized = head.replace("\r\n", "\n");
    assert!(
        head_normalized.contains("package soul.alignment.threat-model\n"),
        "{head}"
    );
    assert!(head.contains("artifact attack-surface"), "{head}");
    for name in [
        "divine-alignment/threat-model/attack-surface/signal-attribution-protocol.vdl",
        "divine-alignment/threat-model/attack-surface/signal-attribution-protocol.passages.vdl",
        "divine-alignment/threat-model/attack-surface/jin-sihir-attack.vdl",
        "divine-alignment/threat-model/attack-surface/jin-sihir-attack.passages.vdl",
    ] {
        let source = read(&root, name);
        assert!(
            source.contains("package soul.alignment.threat-model.attack-surface"),
            "{name}: {source}"
        );
        assert!(
            !source.contains("package soul.alignment.threat-model.attack-vectors"),
            "{name}: stale package header: {source}"
        );
    }
    assert!(!root
        .join("divine-alignment/threat-model/attack-vectors.vdl")
        .exists());
    assert!(!root
        .join("divine-alignment/threat-model/attack-vectors")
        .exists());

    // The wildcard import in the container file is rewritten.
    let container = read(&root, "divine-alignment/threat-model/threat-model.vdl");
    assert!(
        container.contains("import soul.alignment.threat-model.attack-surface.*"),
        "{container}"
    );
    assert!(
        container.contains("field \"includes\" [ attack-surface ]"),
        "{container}"
    );

    // Gap C: bare references to descendants keep their spelling but must
    // still resolve after the package headers moved.
    assert!(head.contains("signal-attribution-protocol"), "{head}");
    assert!(head.contains("jin-sihir-attack"), "{head}");

    // Quoted full IDs outside the chain are rewritten to the new full ID.
    let axiom = read(&root, "axiom/axiom-zero.vdl");
    assert!(
        axiom
            .contains("\"soul.alignment.threat-model.attack-surface.signal-attribution-protocol\""),
        "{axiom}"
    );
    assert!(
        !axiom.contains("attack-vectors"),
        "old full ID must be gone: {axiom}"
    );

    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
    let stats = run_vdl(["stats", root.to_str().unwrap(), "--json"]);
    assert!(stats.status.success(), "{}", stderr(&stats));
    assert!(
        stdout(&stats).contains("\"entities\": 7"),
        "{}",
        stdout(&stats)
    );
}

#[test]
fn rename_v3_refuses_a_bare_reference_that_would_resolve_differently() {
    let (_dir, root) = copy_fixture("rename-v3");
    fs::create_dir_all(root.join("external")).unwrap();
    fs::write(
        root.join("external/rival.vdl"),
        r#"
package other

artifact attack-surface {
    field "title" "Rival surface"
    field "note" """Unrelated entity with the new local name."""
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("external/lookout.vdl"),
        r#"
package soul.watch
import soul.alignment.threat-model.attack-vectors
import other.attack-surface

artifact lookout {
    field "title" "Lookout"
    field "note" """Watching the chain."""
    field "passages" [ attack-vectors ]
}
"#,
    )
    .unwrap();

    let output = run_vdl(["rename", V3_OLD, V3_NEW, root.to_str().unwrap()]);
    assert!(!output.status.success(), "{}", stdout(&output));
    let err = stderr(&output);
    assert!(err.contains("would resolve"), "{}", err);
    assert!(err.contains("lookout.vdl"), "{}", err);
    // The refusal is a plan-time failure: nothing was written.
    let head = read(&root, "divine-alignment/threat-model/attack-vectors.vdl");
    assert!(
        head.contains("attack-vectors"),
        "source must be untouched: {head}"
    );
}

#[test]
fn rename_v3_refuses_mappings_that_collide_outside_the_closure() {
    let (_dir, root) = copy_fixture("rename-v3");
    fs::create_dir_all(root.join("external")).unwrap();
    fs::write(
        root.join("external/collision.vdl"),
        r#"
package external

artifact "soul.alignment.threat-model.attack-surface.Signal-Attribution-Protocol" {
    field "title" "Collision"
    field "note" """Case-folded clash with a mapped descendant."""
}
"#,
    )
    .unwrap();

    let output = run_vdl(["rename", V3_OLD, V3_NEW, root.to_str().unwrap()]);
    assert!(!output.status.success(), "{}", stdout(&output));
    let err = stderr(&output);
    assert!(
        err.contains("collides") && err.contains("case-insensitive"),
        "{}",
        err
    );
}

fn write_chain_project(root: &Path, head_file: &str) {
    fs::write(
        root.join("schema.vdl"),
        r#"
schema "s" {
    type "Page" {
        field "label" text heading
    }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join(head_file),
        r#"
package p
entity "Page" attack-vectors {
    field "label" "Container"
}
"#,
    )
    .unwrap();
    fs::create_dir_all(root.join("attack-vectors")).unwrap();
    fs::write(
        root.join("attack-vectors/child.vdl"),
        r#"
package p.attack-vectors
entity "Page" child {
    field "label" "Child"
}
"#,
    )
    .unwrap();
}

/// Gap B, H1: the chain folder must move even when the head entity lives in
/// a file that does not carry the chain's local name.
#[test]
fn rename_v3_moves_the_chain_folder_when_the_head_file_has_another_name() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write_chain_project(root, "model.vdl");

    let write = run_vdl([
        "rename",
        "p.attack-vectors",
        "p.vessel",
        root.to_str().unwrap(),
        "--write",
    ]);
    assert!(write.status.success(), "{}", stderr(&write));
    assert!(
        root.join("vessel/child.vdl").is_file(),
        "the chain folder must move with the rename; stdout: {}",
        stdout(&write)
    );
    assert!(!root.join("attack-vectors").exists());
    // The head file carries an unrelated name, so only the folder moves.
    assert!(root.join("model.vdl").is_file());
    let child = read(root, "vessel/child.vdl");
    assert!(
        child.contains("package p.vessel"),
        "stale package header: {child}"
    );
    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
}

/// Gap B, H2: a folder named like the chain at an unrelated depth must be
/// found, not just the head's parent chain and one sibling.
#[test]
fn rename_v3_moves_chain_named_folders_at_any_depth() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write_chain_project(root, "attack-vectors.vdl");
    fs::create_dir_all(root.join("docs/archive")).unwrap();
    fs::rename(
        root.join("attack-vectors"),
        root.join("docs/archive/attack-vectors"),
    )
    .unwrap();

    let write = run_vdl([
        "rename",
        "p.attack-vectors",
        "p.vessel",
        root.to_str().unwrap(),
        "--write",
    ]);
    assert!(write.status.success(), "{}", stderr(&write));
    assert!(
        root.join("docs/archive/vessel/child.vdl").is_file(),
        "a deep chain folder must move; stdout: {}",
        stdout(&write)
    );
    assert!(root.join("vessel.vdl").is_file());
    assert!(!root.join("docs/archive/attack-vectors").exists());
    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
}

/// Post-write audit: no entity survives under any old closure ID — not just
/// the head — so a re-plan for the old head ID fails with "entity not found"
/// and the stats report carries no old ID at all.
#[test]
fn rename_v3_leaves_no_entity_under_the_old_ids() {
    let (_dir, root) = copy_fixture("rename-v3");
    let write = run_vdl(["rename", V3_OLD, V3_NEW, root.to_str().unwrap(), "--write"]);
    assert!(write.status.success(), "{}", stderr(&write));

    let replay = run_vdl([
        "rename",
        V3_OLD,
        "soul.alignment.threat-model.z",
        root.to_str().unwrap(),
    ]);
    assert!(!replay.status.success());
    assert!(
        stderr(&replay).contains("entity not found"),
        "{}",
        stderr(&replay)
    );
    // Sweeping every old descendant ID at once: the stats JSON must not
    // mention the old chain name anywhere.
    let stats = run_vdl(["stats", root.to_str().unwrap(), "--json"]);
    assert!(stats.status.success(), "{}", stderr(&stats));
    let report = stdout(&stats);
    assert!(
        !report.contains("attack-vectors"),
        "old descendant IDs must be gone: {report}"
    );
    assert!(report.contains("\"entities\": 7"), "{}", report);
}

/// Post-write audit: a folder that still carries the old local name (here a
/// case-folded twin the case-sensitive scan does not move) is reported.
#[test]
fn rename_v3_warns_about_folders_still_carrying_the_old_name() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write_chain_project(root, "attack-vectors.vdl");
    fs::create_dir_all(root.join("unrelated/ATTACK-VECTORS")).unwrap();
    fs::write(root.join("unrelated/ATTACK-VECTORS/keep.txt"), "keep").unwrap();

    let write = run_vdl([
        "rename",
        "p.attack-vectors",
        "p.vessel",
        root.to_str().unwrap(),
        "--write",
    ]);
    assert!(write.status.success(), "{}", stderr(&write));
    let out = stdout(&write);
    assert!(out.contains("warning"), "stdout: {out}");
    assert!(out.contains("ATTACK-VECTORS"), "stdout: {out}");
    assert!(root.join("unrelated/ATTACK-VECTORS/keep.txt").is_file());
}

/// Dry run: the ID mapping table and per-category totals are printed, and
/// without `--write` not a single file or folder changes.
#[test]
fn rename_v3_dry_run_prints_mapping_totals_and_writes_nothing() {
    let (_dir, root) = copy_fixture("rename-v3");
    let head_before =
        fs::read(root.join("divine-alignment/threat-model/attack-vectors.vdl")).unwrap();
    let container_before =
        fs::read(root.join("divine-alignment/threat-model/threat-model.vdl")).unwrap();

    let dry = run_vdl(["rename", V3_OLD, V3_NEW, root.to_str().unwrap()]);
    assert!(dry.status.success(), "{}", stderr(&dry));
    let out = stdout(&dry);
    assert!(
        out.contains("id mapping (5 entity ID(s)):"),
        "stdout: {out}"
    );
    assert!(
        out.contains(&format!("{V3_OLD} -> {V3_NEW}")),
        "stdout: {out}"
    );
    assert!(
        out.contains("soul.alignment.threat-model.attack-vectors.binding-contract -> soul.alignment.threat-model.attack-surface.binding-contract"),
        "stdout: {out}"
    );
    // The import lines print as whole statements, not target splices.
    assert!(
        out.contains(
            "Import: import soul.alignment.threat-model.attack-vectors.* -> import soul.alignment.threat-model.attack-surface.*"
        ),
        "stdout: {out}"
    );
    // Only the head's declaration changes; descendants keep their spelling
    // and follow the rewritten package headers.
    assert!(
        out.contains("edit totals: declaration 1, reference 2, include 1, package 4, import 2"),
        "stdout: {out}"
    );
    assert!(
        root.join("divine-alignment/threat-model/attack-vectors")
            .is_dir(),
        "dry run must not move paths"
    );
    assert_eq!(
        fs::read(root.join("divine-alignment/threat-model/attack-vectors.vdl")).unwrap(),
        head_before,
        "dry run must not rewrite the head file"
    );
    assert_eq!(
        fs::read(root.join("divine-alignment/threat-model/threat-model.vdl")).unwrap(),
        container_before,
        "dry run must not rewrite the container file"
    );
}

/// Review finding: a new ID that the lexer turns into a keyword (`text`) must
/// be refused before anything is written, because `import <new> as target`
/// cannot be parsed back. Splice verification must catch it pre-write.
#[test]
fn rename_refuses_new_ids_the_parser_cannot_reimport() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("schema.vdl"),
        r#"
schema "s" {
    type "Page" {
        field "label" text heading
        field "related" ref "Page" optional
    }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("def.vdl"),
        r#"
entity "Page" old {
    field "label" "Old"
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("use.vdl"),
        r#"
import old as target

entity "Page" "use.reader" {
    field "label" "Reader"
    field "related" [ target ]
}
"#,
    )
    .unwrap();

    let output = run_vdl(["rename", "old", "text", root.to_str().unwrap(), "--write"]);
    assert!(!output.status.success(), "stdout: {}", stdout(&output));
    assert!(
        stderr(&output).contains("does not parse"),
        "{}",
        stderr(&output)
    );
    // The refusal happened before any write: both sources are untouched.
    let def = read(root, "def.vdl");
    assert!(
        def.contains("\"Page\" old"),
        "source must be untouched: {def}"
    );
    let use_source = read(root, "use.vdl");
    assert!(
        use_source.contains("import old as target"),
        "source must be untouched: {use_source}"
    );
}

/// Review finding: an include that must be rewritten, on the first content
/// line of a body opened `{` + CRLF, must not be silently skipped.
#[test]
fn rename_rewrites_first_line_include_after_crlf_opening_brace() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("schema.vdl"),
        r#"
schema "s" {
    type "Page" {
        field "label" text heading
        field "note" body compose ["Page"] optional
    }
}
"#,
    )
    .unwrap();
    let target = fs::write;
    target(
        root.join("head.vdl"),
        "entity \"Page\" old {\r\n    field \"label\" \"Old\"\r\n}\r\n",
    )
    .unwrap();
    let body = "entity \"Page\" reader {\r\n    field \"label\" \"Reader\"\r\n    field \"note\" {\r\n        include old\r\n    }\r\n}\r\n";
    fs::write(root.join("reader-crlf.vdl"), body).unwrap();
    // Lone CR after the opening brace line: the include still maps.
    let lone_cr = "entity \"Page\" watcher {\r\n    field \"label\" \"Watcher\"\r\n    field \"note\" {\n\r        include old\n    }\n}\n";
    fs::write(root.join("watcher-lone-cr.vdl"), lone_cr).unwrap();

    let write = run_vdl(["rename", "old", "new", root.to_str().unwrap(), "--write"]);
    assert!(write.status.success(), "{}", stderr(&write));
    let reader = read(root, "reader-crlf.vdl");
    assert!(
        reader.contains("include new"),
        "CRLF-opened body must rewrite the include: {reader}"
    );
    let watcher = read(root, "watcher-lone-cr.vdl");
    assert!(
        watcher.contains("include new"),
        "lone-CR-opened body must rewrite the include: {watcher}"
    );
    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
}

/// The path scan must see what source discovery sees: a hidden folder under
/// a moved chain folder holds real sources, so its package header must be
/// rewritten and the file must ride along.
#[test]
fn rename_v3_rewrites_sources_inside_hidden_folders_under_a_moved_chain() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write_chain_project(root, "attack-vectors.vdl");
    fs::create_dir_all(root.join("unrelated/.archive/attack-vectors")).unwrap();
    fs::write(
        root.join("unrelated/.archive/attack-vectors/nested.vdl"),
        r#"
package p.attack-vectors
entity "Page" nested {
    field "label" "Nested"
}
"#,
    )
    .unwrap();

    let write = run_vdl([
        "rename",
        "p.attack-vectors",
        "p.vessel",
        root.to_str().unwrap(),
        "--write",
    ]);
    assert!(write.status.success(), "{}", stderr(&write));
    // The chain-named folder inside a hidden folder must move like any
    // other, not just be rewritten in place.
    let nested = read(root, "unrelated/.archive/vessel/nested.vdl");
    assert!(
        nested.contains("package p.vessel"),
        "hidden-folder source must be rewritten: {nested}"
    );
    assert!(
        !root.join("unrelated/.archive/attack-vectors").exists(),
        "the deep hidden chain folder must move"
    );
    let validate = run_vdl(["validate", root.to_str().unwrap()]);
    assert!(validate.status.success(), "{}", stderr(&validate));
    let replay = run_vdl([
        "rename",
        "p.attack-vectors",
        "p.stern",
        root.to_str().unwrap(),
    ]);
    assert!(!replay.status.success());
    assert!(
        stderr(&replay).contains("entity not found"),
        "archived descendant must have moved too: {}",
        stderr(&replay)
    );
}

/// Adjudicated contract (Delta 2): a descendant declared with a quoted or
/// dotted full ID keeps the old ID no matter what is rewritten, so the
/// rename is refused before anything is written, with an actionable message.
#[test]
fn rename_refuses_full_id_descendant_declarations_before_writing() {
    let schema = r#"
schema "s" {
    type "Page" {
        field "label" text heading
    }
}
"#;
    let head = r#"
package p
entity "Page" attack-vectors {
    field "label" "Head"
}
"#;
    for (name, body) in [
        (
            "quoted",
            r#"
package p
entity "Page" "p.attack-vectors.pinned" {
    field "label" "Pinned"
}
"#,
        ),
        (
            "dotted",
            r#"
Page p.attack-vectors.dotted {
    field "label" "Dotted"
}
"#,
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("schema.vdl"), schema).unwrap();
        fs::write(root.join("head.vdl"), head).unwrap();
        fs::write(root.join(format!("{name}.vdl")), body).unwrap();

        let output = run_vdl([
            "rename",
            "p.attack-vectors",
            "p.vessel",
            root.to_str().unwrap(),
            "--write",
        ]);
        assert!(
            !output.status.success(),
            "{name}: rename must be refused; stdout: {}",
            stdout(&output)
        );
        assert!(
            stderr(&output).contains("spelled as a full ID"),
            "{name}: {}",
            stderr(&output)
        );
        // Nothing was written: the head still carries the old ID.
        let untouched = read(root, "head.vdl");
        assert!(
            untouched.contains("attack-vectors"),
            "{name}: source must be untouched: {untouched}"
        );
    }
}
