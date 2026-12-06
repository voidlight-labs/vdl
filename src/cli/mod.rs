pub mod commands;

use crate::error::{VdlError, VdlResult};
#[cfg(any(unix, windows))]
use crate::fsutil::same_file;
use crate::project;
use miette::{miette, Result};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------
// Error conversion: VdlError → miette::Report
// ---------------------------------------------------------------------------

/// Convert a [`VdlError`] into a [`miette::Report`] for rich CLI diagnostics.
fn report_vdl_error(err: VdlError) -> miette::Report {
    match err {
        VdlError::Lexer {
            location,
            message,
        } => miette!(
            "[{}:{}:{}] Lexical error: {}",
            location.file.display(),
            location.line,
            location.column,
            message
        ),
        VdlError::Parser {
            location,
            message,
        } => miette!(
            "[{}:{}:{}] Parse error: {}",
            location.file.display(),
            location.line,
            location.column,
            message
        ),
        VdlError::Validation {
            location,
            message,
        } => miette!(
            "[{}:{}:{}] Validation error: {}",
            location.file.display(),
            location.line,
            location.column,
            message
        ),
        VdlError::ValidationErrors { count, messages } => {
            miette!("Validation failed with {} error(s):\n{}", count, messages)
        }
        VdlError::Codegen { message } => miette!("Codegen error: {}", message),
        VdlError::Graph { message } => miette!("Graph error: {}", message),
        VdlError::Io { message } => miette!("IO error: {}", message),
        VdlError::Other { message } => miette!("{}", message),
    }
}

/// Convenience wrapper: [`VdlResult<T>`] → [`miette::Result<T>`].
fn wrap<T>(result: VdlResult<T>) -> Result<T> {
    result.map_err(report_vdl_error)
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Collect all `.vdl` files from a path.
///
/// * If `path` points to a single `.vdl` file → returns a one-element vec.
/// * If `path` is a directory → recursively finds all `.vdl` files, sorted
///   for deterministic output.
fn collect_vdl_files(path: &str) -> Result<Vec<PathBuf>> {
    wrap(project::discover_vdl_files(Path::new(path)))
}

// ---------------------------------------------------------------------------
// CLI entry point
// ---------------------------------------------------------------------------

/// Run the VDL CLI.
///
/// Parses command-line arguments and dispatches to the appropriate subcommand.
pub fn run() -> Result<()> {
    use clap::Parser;
    let args = commands::Cli::parse();

    match args.command {
        commands::Commands::Validate { path } => cmd_validate(&path),
        commands::Commands::Compile { path, split_entities } => cmd_compile(&path, split_entities),
        commands::Commands::Compose { path, root, out, cites } => {
            cmd_compose(&path, &root, out.as_deref(), cites.as_deref())
        }
        commands::Commands::Graph { path, format, root, out } => {
            cmd_graph(&path, format, root.as_deref(), out.as_deref())
        }
        commands::Commands::Search { query, path } => cmd_search(&query, &path),
        commands::Commands::Export { path, root, out } => {
            cmd_export(&path, root.as_deref(), out.as_deref())
        }
        commands::Commands::Stats { path, json } => cmd_stats(&path, json),
        commands::Commands::Rename { old, new, path, write } => {
            cmd_rename(&old, &new, &path, write)
        }
    }
}

// ---------------------------------------------------------------------------
// Command handlers
// ---------------------------------------------------------------------------

/// Validate VDL files and report errors with precise locations.
///
/// The path is loaded as one schema project: all files are merged, the single
/// schema block is checked once, and references resolve project-wide. Legacy
/// (v0.1 fixed-type) documents are rejected by the loader with a migration
/// hint.
fn cmd_validate(path: &str) -> Result<()> {
    let files = collect_vdl_files(path)?;
    let file_count = files.len();

    let loaded = wrap(project::load_schema_project(Path::new(path)))?;
    println!(
        "✓ Validated {} files, {} entities. No errors.",
        file_count,
        loaded.doc.entities.len()
    );
    Ok(())
}

/// Compose one root entity from a schema project into Markdown.
///
/// The input may be one `.vdl` file or a project directory. `--out` is only
/// opened after the whole project has loaded, and the open handle is compared
/// with every project source and the manifest before anything is truncated.
fn cmd_compose(path: &str, root: &str, out: Option<&Path>, cites: Option<&str>) -> Result<()> {
    let project = wrap(project::load_schema_project(Path::new(path)))?;
    let options = crate::codegen::compose::ComposeOptions {
        cites: match cites.map(str::trim) {
            None | Some("") | Some("none") => crate::codegen::compose::CiteMode::None,
            Some("link") => crate::codegen::compose::CiteMode::Link,
            Some("short") => crate::codegen::compose::CiteMode::Short,
            Some(other) => {
                return Err(miette!("--cites must be one of \"none\", \"link\", \"short\"; found \"{}\"", other))
            }
        },
        number_headings: false,
        cite_links: None,
    };
    let markdown = wrap(crate::codegen::compose::compose_with_options(&project.doc, root, &options))?;

    match out {
        Some(out_path) => {
            write_protected(&project, out_path, &markdown)?;
            println!("✓ Composed '{}' → {}", root, out_path.display());
        }
        None => print!("{}", markdown),
    }

    Ok(())
}

/// Write `contents` to `out_path`, refusing to truncate any project source or
/// the manifest.
///
/// The output is opened without truncation and compared with every protected
/// file before anything is written, so a path change after the check cannot
/// redirect the write to the input.
fn write_protected(project: &project::SchemaProject, out_path: &Path, contents: &str) -> Result<()> {
    let write_error = |e| miette!("Failed to write {}: {}", out_path.display(), e);
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(false);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{FILE_GENERIC_WRITE, FILE_READ_ATTRIBUTES};

        options.access_mode(FILE_GENERIC_WRITE | FILE_READ_ATTRIBUTES);
    }
    let mut output = options.open(out_path).map_err(write_error)?;

    for protected in project.protected_files() {
        #[cfg(any(unix, windows))]
        let aliases = fs::File::open(protected).and_then(|input| same_file(&output, &input));
        #[cfg(not(any(unix, windows)))]
        let aliases = crate::fsutil::paths_alias(out_path, protected);

        let aliases = aliases.map_err(|e| {
            miette!(
                "Failed to compare output path {} with project source '{}': {}",
                out_path.display(),
                protected.display(),
                e
            )
        })?;
        if aliases {
            if project.manifest_path.as_deref() == Some(protected) {
                return Err(miette!(
                    "refusing to write output over the build manifest '{}'",
                    protected.display()
                ));
            }
            return Err(miette!(
                "refusing to write output over the input file '{}'",
                protected.display()
            ));
        }
    }

    output.set_len(0).map_err(write_error)?;
    output.write_all(contents.as_bytes()).map_err(write_error)?;
    Ok(())
}

/// Compile a schema project through its `vdl.toml` manifest.
///
/// A directory without a manifest is an error, not a fallback: there is no
/// legacy graph pipeline anymore.
fn cmd_compile(path: &str, split_entities: bool) -> Result<()> {
    let target = Path::new(path);

    if !target.is_dir() {
        return Err(miette!(
            "`vdl compile` requires a project directory with a '{}' manifest; '{}' is not a directory.",
            project::MANIFEST_FILE,
            path
        ));
    }

    if !target.join(project::MANIFEST_FILE).is_file() {
        return Err(miette!("{}", project::missing_manifest_error(target)));
    }

    let report = wrap(project::build_project_with_options(target, split_entities))?;
    for output in report.outputs {
        println!("  → {}", output.display());
    }
    println!("✓ Compilation complete.");
    Ok(())
}

/// Emit the project graph as JSON, DOT, or a search index.
///
/// The input is loaded exactly like `validate`; `--root` narrows the output
/// to one entity and its one-hop neighborhood before rendering.
fn cmd_graph(
    path: &str,
    format: commands::GraphFormat,
    root: Option<&str>,
    out: Option<&Path>,
) -> Result<()> {
    use commands::GraphFormat;
    use std::collections::HashSet;

    let project = wrap(project::load_schema_project(Path::new(path)))?;
    let graph = crate::graph::Graph::build(&project.doc);
    let graph = match root {
        Some(root) => wrap(graph.one_hop(root))?,
        None => graph,
    };

    let output = match format {
        GraphFormat::Json => crate::graph::json::to_json(&graph),
        GraphFormat::Dot => crate::graph::dot::to_dot(&graph),
        GraphFormat::Index => {
            let documents = crate::graph::search::build_index(&project.doc);
            let kept: HashSet<&str> = graph.nodes.iter().map(|n| n.id.as_str()).collect();
            let kept: Vec<_> = documents
                .iter()
                .filter(|d| kept.contains(d.id.as_str()))
                .cloned()
                .collect();
            crate::graph::search::to_json(&kept)
        }
    };

    match out {
        Some(out_path) => {
            write_protected(&project, out_path, &output)?;
            println!("✓ Graph written to {}", out_path.display());
        }
        None => print!("{}", output),
    }

    Ok(())
}

/// Search entity content for a case-insensitive substring.
fn cmd_search(query: &str, path: &str) -> Result<()> {
    let project = wrap(project::load_schema_project(Path::new(path)))?;
    let documents = crate::graph::search::build_index(&project.doc);

    let mut matched = false;
    for document in &documents {
        if crate::graph::search::matches(document, query) {
            matched = true;
            println!(
                "{} | {} | {}",
                document.id,
                document.type_name,
                document.label.as_deref().unwrap_or("-")
            );
        }
    }
    if !matched {
        println!("No entities matching '{}'.", query);
    }
    Ok(())
}

/// Export a schema project as structured JSON.
///
/// The input is loaded exactly like `validate`; `--root` narrows the output
/// to one entity and everything its composition renders. `--out` reuses the
/// guarded write shared with `compose` and `graph`.
fn cmd_export(path: &str, root: Option<&str>, out: Option<&Path>) -> Result<()> {
    let project = wrap(project::load_schema_project(Path::new(path)))?;
    let data = match root {
        Some(root) => wrap(crate::export::build_export_rooted(&project.doc, root))?,
        None => crate::export::build_export(&project.doc),
    };
    let output = crate::export::json::to_json(&data);

    match out {
        Some(out_path) => {
            write_protected(&project, out_path, &output)?;
            println!("✓ Export written to {}", out_path.display());
        }
        None => print!("{}", output),
    }

    Ok(())
}

/// Report field population and reference health for a project.
fn cmd_stats(path: &str, json: bool) -> Result<()> {
    let project = wrap(project::load_schema_project(Path::new(path)))?;
    let report = crate::stats::build_report(&project.doc);
    if json {
        print!("{}", crate::stats::to_json(&report));
    } else {
        print!("{}", crate::stats::to_text(&report));
    }
    Ok(())
}

/// Rename an entity ID chain across a project's sources: the ID itself plus
/// every ID under it moves together.
///
/// Without `--write` the command prints the planned edits, the ID mapping
/// table, and per-category totals; with it, the files are rewritten, the
/// paths move, and the project is reloaded and audited as the final
/// confirmation: every planned destination exists, no entity survives under
/// an old ID, and folders still carrying the old local name are reported.
fn cmd_rename(old: &str, new: &str, path: &str, write: bool) -> Result<()> {
    let source_path = Path::new(path);
    let was_file = source_path.is_file();
    let project = wrap(project::load_schema_project(source_path))?;
    let entity_count = project.doc.entities.len();
    let plan = wrap(crate::rename::plan(&project, old, new))?;

    for (file, count) in plan.per_file() {
        let target = plan.path_map.resolve(&file);
        let moved = if target != file {
            format!(" -> {}", target.display())
        } else {
            String::new()
        };
        println!("  {} edit(s) in {}{}", count, file.display(), moved);
        for edit in plan.edits.iter().filter(|edit| edit.file == file) {
            let import = plan.imports.iter().find(|import| {
                import.source_location.file == *file && import.target_span.start == edit.start
            });
            if let (crate::rename::EditKind::Import, Some(import)) = (edit.kind, import) {
                // Print the whole import statement, not the target splice:
                // the span ends before the wildcard dot or the alias.
                let suffix = match (&import.alias, import.wildcard) {
                    (Some(alias), _) => format!(" as {alias}"),
                    (None, true) => ".*".to_string(),
                    (None, false) => String::new(),
                };
                let from = plan.source_spelling(edit);
                let from = from.trim_end_matches('.');
                let to = edit.replacement.trim_end_matches('.');
                println!("    Import: import {from}{suffix} -> import {to}{suffix}");
            } else {
                println!(
                    "    {:?}: {} -> {}",
                    edit.kind,
                    plan.source_spelling(edit),
                    edit.replacement
                );
            }
        }
    }
    for path_move in plan.path_map.moves() {
        if !plan.edits.iter().any(|edit| edit.file == path_move.from) {
            let kind = if path_move.is_folder {
                "folder"
            } else {
                "file"
            };
            println!(
                "  {kind}: {} -> {}",
                path_move.from.display(),
                path_move.to.display()
            );
        }
    }
    if !plan.id_mappings.is_empty() {
        println!("  id mapping ({} entity ID(s)):", plan.id_mappings.len());
        for (from, to) in &plan.id_mappings {
            println!("    {} -> {}", from, to);
        }
    }
    let total_of = |kind| plan.edits.iter().filter(|edit| edit.kind == kind).count();
    println!(
        "  edit totals: declaration {}, reference {}, include {}, package {}, import {}",
        total_of(crate::rename::EditKind::Declaration),
        total_of(crate::rename::EditKind::Reference),
        total_of(crate::rename::EditKind::Include),
        total_of(crate::rename::EditKind::Package),
        total_of(crate::rename::EditKind::Import),
    );
    for shift in &plan.order_shifts {
        println!("  order shift: {shift} (accept the shift or choose a name that preserves sorted order)");
    }
    if plan.total() == 0 {
        println!(
            "No occurrences of \"{}\" outside its declaration.",
            plan.old
        );
    }
    for warning in &plan.warnings {
        println!("warning: {warning}");
    }
    let reload_path = if was_file {
        plan.path_map.resolve(source_path)
    } else {
        source_path.to_path_buf()
    };
    if !write {
        println!(
            "Dry run: {} edit(s) would rename \"{}\" to \"{}\". Re-run with --write to apply.",
            plan.total(),
            plan.old,
            plan.new
        );
        return Ok(());
    }

    plan.apply().map_err(|e| miette!("{}", e))?;
    // Audit the destinations before reloading: every planned move must have
    // landed.
    wrap(crate::rename::verify_path_map_destinations(
        plan.path_map.moves(),
    ))?;
    let reloaded = wrap(project::load_schema_project(&reload_path))?;
    if reloaded.doc.entities.len() != entity_count {
        return Err(miette!(
            "rename changed entity count from {} to {}; inspect the moved sources",
            entity_count,
            reloaded.doc.entities.len()
        ));
    }
    if reloaded.doc.instance(new).is_none() {
        return Err(miette!(
            "rename applied but \"{}\" is missing after reload; check the rewritten files",
            new
        ));
    }
    wrap(crate::rename::verify_no_old_ids(
        &reloaded.doc,
        &plan.id_mappings,
    ))?;
    let old_local = crate::rename::local_segment(&plan.old);
    for folder in wrap(stale_folders(
        &project.root,
        &old_local,
        plan.path_map.moves(),
    ))? {
        println!(
            "warning: folder '{}' still carries the old name \"{}\"; rename it manually if it belongs to the chain",
            folder.display(),
            old_local
        );
    }
    println!(
        "✓ Renamed \"{}\" → \"{}\" across {} file(s).",
        plan.old,
        plan.new,
        plan.per_file().len()
    );
    Ok(())
}

/// Folders anywhere under `root` still named `old_local` that the rename did
/// not move. The compiler is name-blind, so this is a warning, not a refusal.
/// The walk sees exactly what source discovery sees: hidden folders included,
/// read errors reported, not swallowed.
fn stale_folders(
    root: &Path,
    old_local: &str,
    moves: &[crate::rename::PathMove],
) -> VdlResult<Vec<PathBuf>> {
    let report = |dir: &Path, error: std::io::Error| crate::error::VdlError::Io {
        message: format!("Failed to scan directory {}: {}", dir.display(), error),
    };
    let mut stale = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = fs::read_dir(&dir).map_err(|error| report(&dir, error))?;
        for entry in entries {
            let entry = entry.map_err(|error| report(&dir, error))?;
            let path = entry.path();
            let is_dir = fs::metadata(&path)
                .map(|metadata| metadata.is_dir())
                .unwrap_or(false);
            if !is_dir {
                continue;
            }
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().to_string());
            let matches = name
                .as_deref()
                .is_some_and(|name| name.eq_ignore_ascii_case(old_local));
            let moved_away = moves.iter().any(|move_| move_.from == path);
            if matches && !moved_away {
                stale.push(path.clone());
            }
            stack.push(path);
        }
    }
    stale.sort();
    Ok(stale)
}
