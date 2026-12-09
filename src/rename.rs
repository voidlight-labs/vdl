//! Chain-closure rename: one `vdl rename OLD NEW` maps OLD and every entity
//! ID under it (dot-boundary prefix closure) across a project's sources.
//!
//! The plan locates every source occurrence of every mapped ID — its
//! declaration, every reference-field value (quoted, dotted, or bare),
//! braced-body `include` directives, `package` headers, and `import` targets
//! — as byte-span edits, and every path move as one central [`PathMap`]. The
//! rewritten model is validated in memory before anything is written, so a
//! rename that would break the project fails without touching a single file.
//!
//! Reference and declaration spellings are preserved: quoted stays quoted,
//! dotted stays dotted, and a bare reference whose local name does not change
//! is left untouched (its resolution is verified against the simulated
//! model). Files named after the renamed entity, and folders with its local
//! name anywhere under the project root, move with the chain.

use crate::error::{VdlError, VdlResult};
use crate::lexer::{self, token::Token};
use crate::model::{
    body_include_directives, resolve_include_candidates, resolve_short_name, ImportDecl, SchemaDoc,
    Value,
};
use crate::project::SchemaProject;
use crate::validator::schema::validate_schema;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// One source splice: replace `start..end` with `replacement`.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceEdit {
    pub file: PathBuf,
    pub start: usize,
    pub end: usize,
    pub replacement: String,
    /// What the edit rewrites, for the dry-run summary.
    pub kind: EditKind,
}

/// What a planned edit touches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditKind {
    /// The entity's own ID declaration.
    Declaration,
    /// A reference-field value pointing into the closure.
    Reference,
    /// An `include <id>` directive inside a braced body.
    Include,
    /// A `package` header whose name is inside the closure.
    Package,
    /// An `import` target inside the closure; aliases are untouched.
    Import,
}

/// Everything needed to apply one rename: edits grouped by file, plus the
/// file contents they were computed against.
#[derive(Debug, Clone)]
pub struct RenamePlan {
    pub old: String,
    pub new: String,
    /// Every mapped ID as `(old, new)` pairs, in declaration order.
    pub id_mappings: Vec<(String, String)>,
    /// The original import declarations whose targets are being rewritten,
    /// so the dry run can print the full `import` statement.
    pub imports: Vec<ImportDecl>,
    pub edits: Vec<SourceEdit>,
    /// Non-fatal findings: bare include spellings that mention the chain
    /// but cannot be rewritten mechanically.
    pub warnings: Vec<String>,
    pub path_map: PathMap,
    pub order_shifts: Vec<String>,
    contents: HashMap<PathBuf, String>,
}

impl RenamePlan {
    /// Total number of edits across all files.
    pub fn total(&self) -> usize {
        self.edits.len()
    }

    /// Number of edits per file, sorted by path.
    pub fn per_file(&self) -> Vec<(PathBuf, usize)> {
        let mut counts: HashMap<&Path, usize> = HashMap::new();
        for edit in &self.edits {
            *counts.entry(edit.file.as_path()).or_default() += 1;
        }
        let mut files: Vec<(PathBuf, usize)> = counts
            .into_iter()
            .map(|(file, count)| (file.to_path_buf(), count))
            .collect();
        files.sort();
        files
    }

    pub fn source_spelling(&self, edit: &SourceEdit) -> String {
        self.contents
            .get(&edit.file)
            .and_then(|source| source.get(edit.start..edit.end))
            .unwrap_or("")
            .to_string()
    }

    /// Write every planned edit back to its file, then move every path in
    /// the [`PathMap`]. A failed source write names the files that were
    /// already written, so the partially renamed state can be restored by
    /// hand; there is no automatic rollback.
    pub fn apply(&self) -> VdlResult<()> {
        let files = self.per_file();
        let mut written: Vec<PathBuf> = Vec::new();
        for (index, (file, _)) in files.iter().enumerate() {
            let content = self
                .contents
                .get(file)
                .ok_or_else(|| VdlError::Io {
                    message: format!(
                        "planned file '{}' is missing from the rename plan",
                        file.display()
                    ),
                })?
                .clone();
            let mut edits: Vec<&SourceEdit> = self
                .edits
                .iter()
                .filter(|edit| edit.file == *file)
                .collect();
            edits.sort_by_key(|edit| std::cmp::Reverse(edit.start));

            let mut result = content;
            for edit in edits {
                result.replace_range(edit.start..edit.end, &edit.replacement);
            }
            if let Err(e) = fs::write(file, result) {
                let written_list = if written.is_empty() {
                    "none".to_string()
                } else {
                    written
                        .iter()
                        .map(|path| path.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let not_attempted = files[index + 1..]
                    .iter()
                    .map(|(path, _)| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(VdlError::Io {
                    message: format!(
                        "source write failed after {} completed write(s).\nwritten: {written_list}\nfailed: {} ({e})\nnot attempted: {not_attempted}\nrestore the written files manually if the rename cannot be retried",
                        written.len(),
                        file.display()
                    ),
                });
            }
            written.push(file.clone());
        }
        self.path_map.apply()
    }
}

/// One planned path move.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PathMove {
    pub from: PathBuf,
    pub to: PathBuf,
    pub is_folder: bool,
}

/// Every planned path move of one rename, in one place.
///
/// `resolve` maps any path onto its post-move location through the planned
/// ancestor (and direct) moves; `apply` is the only writer: folders move
/// shallow-first, then files, each resolved through already-moved ancestors.
/// A missing source or an existing destination is a hard error naming the
/// path.
#[derive(Debug, Clone, Default)]
pub struct PathMap {
    moves: Vec<PathMove>,
}

impl PathMap {
    /// All planned moves; folders come before files.
    pub fn moves(&self) -> &[PathMove] {
        &self.moves
    }

    /// The post-move location of `path`: its own move when planned,
    /// otherwise every planned ancestor move applied.
    pub fn resolve(&self, path: &Path) -> PathBuf {
        if let Some(move_) = self.moves.iter().find(|move_| move_.from == path) {
            return move_.to.clone();
        }
        self.map_ancestors(path)
    }

    /// Apply every planned ancestor move to `path` without consulting the
    /// filesystem. Strictly ancestors: a path that is itself a move source
    /// is not remapped by its own move.
    fn map_ancestors(&self, path: &Path) -> PathBuf {
        let mut current = path.to_path_buf();
        loop {
            let next = self
                .moves
                .iter()
                .filter(|move_| {
                    move_.is_folder && current != move_.from && current.starts_with(&move_.from)
                })
                .max_by_key(|move_| move_.from.components().count())
                .and_then(|move_| {
                    current
                        .strip_prefix(&move_.from)
                        .ok()
                        .map(|relative| move_.to.join(relative))
                });
            match next {
                Some(next) if next != current => current = next,
                _ => return current,
            }
        }
    }

    /// The inverse of [`PathMap::map_ancestors`]: translate a post-move
    /// path back to its pre-move coordinates, so destination parents can be
    /// inspected where they exist today.
    fn map_ancestors_back(&self, path: &Path) -> PathBuf {
        let mut current = path.to_path_buf();
        loop {
            let next = self
                .moves
                .iter()
                .filter(|move_| move_.is_folder && current.starts_with(&move_.to))
                .max_by_key(|move_| move_.to.components().count())
                .and_then(|move_| {
                    current.strip_prefix(&move_.to).ok().map(|relative| {
                        if relative.as_os_str().is_empty() {
                            move_.from.clone()
                        } else {
                            move_.from.join(relative)
                        }
                    })
                });
            match next {
                Some(next) if next != current => current = next,
                _ => return current,
            }
        }
    }

    /// Move the planned tree: folders shallow-first, then files, each
    /// resolved through already-moved ancestors.
    ///
    /// Every edit and check is decided before the first write, but the moves
    /// themselves are filesystem operations: if one fails halfway, the error
    /// lists the moves that already happened, the one that failed, and the
    /// ones never attempted, so the partial state can be restored by hand.
    /// There is no automatic rollback.
    pub fn apply(&self) -> VdlResult<()> {
        let mut folders: Vec<&PathMove> = self.moves.iter().filter(|m| m.is_folder).collect();
        folders.sort_by_key(|m| m.from.components().count());
        let ordered: Vec<&PathMove> = folders
            .into_iter()
            .chain(self.moves.iter().filter(|m| !m.is_folder))
            .collect();

        let mut completed: Vec<String> = Vec::new();
        for (index, move_) in ordered.iter().enumerate() {
            let current = self.map_ancestors(&move_.from);
            match attempt_move(move_, &current) {
                Ok(_) => completed.push(format!(
                    "{} -> {}",
                    move_.from.display(),
                    move_.to.display()
                )),
                Err(error) => {
                    let remaining: Vec<String> = ordered[index + 1..]
                        .iter()
                        .map(|move_| format!("{} -> {}", move_.from.display(), move_.to.display()))
                        .collect();
                    return Err(VdlError::Other {
                        message: format!(
                            "rename interrupted after {} completed move(s).\ncompleted: {}\nfailed: {} -> {} ({error})\nnot attempted: {}\nrestore the completed moves manually if the rename cannot be retried",
                            completed.len(),
                            if completed.is_empty() {
                                "none".to_string()
                            } else {
                                completed.join(", ")
                            },
                            move_.from.display(),
                            move_.to.display(),
                            if remaining.is_empty() {
                                "none".to_string()
                            } else {
                                remaining.join(", ")
                            }
                        ),
                    });
                }
            }
        }
        Ok(())
    }
}

/// Try one planned move. `Ok(false)` means the source already sits at its
/// destination (it rode along with a moved ancestor folder), so only a
/// different destination location must be free.
fn attempt_move(move_: &PathMove, current: &Path) -> VdlResult<bool> {
    if current == move_.to {
        return Ok(false);
    }
    let present = if move_.is_folder {
        current.is_dir()
    } else {
        current.is_file()
    };
    if !present {
        return Err(VdlError::Io {
            message: format!("rename source '{}' is missing", current.display()),
        });
    }
    if move_.to.exists() {
        return Err(VdlError::Io {
            message: format!("rename destination '{}' already exists", move_.to.display()),
        });
    }
    if let Some(parent) = move_.to.parent() {
        fs::create_dir_all(parent).map_err(|e| VdlError::Io {
            message: format!("Failed to create {}: {}", parent.display(), e),
        })?;
    }
    fs::rename(current, &move_.to).map_err(|e| VdlError::Io {
        message: format!(
            "Failed to rename {} to {}: {}",
            current.display(),
            move_.to.display(),
            e
        ),
    })?;
    Ok(true)
}

/// `true` when `id` is `prefix` itself or lives under it at a dot boundary.
fn in_closure(id: &str, prefix: &str) -> bool {
    id == prefix || id.strip_prefix(&format!("{prefix}.")).is_some()
}

/// Map one ID through the closure: the prefix itself and everything under it
/// move; other IDs come back unchanged (`a.b` never touches `a.b2`).
fn map_id(id: &str, old: &str, new: &str) -> String {
    if id == old {
        return new.to_string();
    }
    match id.strip_prefix(&format!("{old}.")) {
        Some(rest) => format!("{new}.{rest}"),
        None => id.to_string(),
    }
}

/// Plan a chain-closure rename without touching any file.
///
/// # Errors
///
/// [`VdlError::Other`] when the IDs are unusable, the entity does not exist,
/// a mapped ID is taken, a declaration cannot represent its mapped ID, or
/// the rewritten project would no longer validate.
pub fn plan(project: &SchemaProject, old: &str, new: &str) -> VdlResult<RenamePlan> {
    let old = old.trim();
    let new = new.trim();
    if new.is_empty()
        || new
            .chars()
            .any(|c| c.is_whitespace() || c == '"' || c == '\\')
    {
        return Err(VdlError::Other {
            message: format!("invalid new entity ID: \"{new}\""),
        });
    }
    if old == new {
        return Err(VdlError::Other {
            message: "the old and new entity IDs are identical".to_string(),
        });
    }
    let head = project.doc.instance(old).ok_or_else(|| VdlError::Other {
        message: format!("entity not found: \"{old}\""),
    })?;
    if project
        .doc
        .entities
        .iter()
        .any(|entity| entity.id.eq_ignore_ascii_case(new) && entity.id != old)
    {
        return Err(VdlError::Other {
            message: format!("entity \"{new}\" already exists"),
        });
    }

    // The closure: the head and every ID under it, in declaration order.
    let id_mappings: Vec<(String, String)> = project
        .doc
        .entities
        .iter()
        .map(|entity| entity.id.clone())
        .filter(|id| in_closure(id, old))
        .map(|id| {
            let mapped = map_id(&id, old, new);
            (id, mapped)
        })
        .collect();

    // Every mapped ID must land on free space: no entity outside the closure
    // may collide case-insensitively.
    for (from, to) in &id_mappings {
        if let Some(existing) = project
            .doc
            .entities
            .iter()
            .find(|entity| !in_closure(&entity.id, old) && entity.id.eq_ignore_ascii_case(to))
        {
            return Err(VdlError::Other {
                message: format!(
                    "renaming \"{from}\" to \"{to}\" collides with existing entity \"{}\" (case-insensitive)",
                    existing.id
                ),
            });
        }
    }

    // The head declaration must stay representable in its own file.
    ensure_declaration_remains_local(
        head.package.as_deref(),
        old,
        new,
        &head.source_location.file,
    )?;

    let simulated = simulate(&project.doc, old, new);
    let errors = collect_validation_errors(&simulated);
    if !errors.is_empty() {
        return Err(VdlError::Other {
            message: format!(
                "renaming \"{old}\" to \"{new}\" would break the project:\n{}",
                errors.join("\n")
            ),
        });
    }

    let mut edits: Vec<SourceEdit> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut contents: HashMap<PathBuf, String> = HashMap::new();

    // Read every source once, in deterministic order.
    let path_map = plan_path_map(project, old, new, &head.source_location.file)?;
    let order_shifts = predict_order_shifts(project, &path_map);

    for source in &project.sources {
        let content = fs::read_to_string(source).map_err(|e| VdlError::Io {
            message: format!("Failed to read {}: {}", source.display(), e),
        })?;
        contents.insert(source.clone(), content.clone());
        collect_include_edits(source, &content, old, new, &project.doc, &mut edits)?;
    }

    ensure_bare_reference_resolutions(&project.doc, &simulated, old, new, &contents)?;
    ensure_include_resolutions(&project.doc, &simulated, old, new, &contents)?;

    // Descendants keep their declaration spelling: a bare declaration picks
    // up its new ID from the rewritten package header. A descendant spelled
    // as a full ID would keep the old ID no matter what the plan rewrites,
    // so it is refused instead of silently half-renamed.
    for entity in &project.doc.entities {
        if entity.id == old {
            continue;
        }
        let Some(mapped) = id_mappings
            .iter()
            .find(|(from, _)| *from == entity.id)
            .map(|(_, to)| to)
        else {
            continue;
        };
        let spelling = contents
            .get(&entity.source_location.file)
            .and_then(|source| source.get(entity.id_span.start..entity.id_span.end))
            .unwrap_or("");
        if spelling.starts_with('"') || spelling.contains('.') {
            return Err(VdlError::Other {
                message: format!(
                    "cannot rename \"{0}\" to \"{mapped}\": its declaration in {file} is spelled as a full ID and would keep the old ID; rename it manually",
                    entity.id,
                    mapped = mapped,
                    file = entity.source_location.file.display()
                ),
            });
        }
    }

    // Package headers whose name is inside the closure.
    for package in &project.doc.packages {
        let mapped = map_id(&package.name, old, new);
        if mapped == package.name {
            continue;
        }
        edits.push(SourceEdit {
            file: package.source_location.file.clone(),
            start: package.span.start,
            end: package.span.end,
            replacement: mapped,
            kind: EditKind::Package,
        });
    }

    // Import targets inside the closure; aliases are untouched. The original
    // declarations are kept for the dry-run display.
    let mut renamed_imports: Vec<ImportDecl> = Vec::new();
    for import in &project.doc.imports {
        let mapped = map_id(&import.target, old, new);
        if mapped == import.target {
            continue;
        }
        renamed_imports.push(import.clone());
        let mut replacement = mapped;
        if import.wildcard {
            replacement.push('.');
        }
        edits.push(SourceEdit {
            file: import.source_location.file.clone(),
            start: import.target_span.start,
            end: import.target_span.end,
            replacement,
            kind: EditKind::Import,
        });
    }

    // Declaration edit: the head only. Its local name is the only one that
    // changes; descendants follow the rewritten package headers.
    edits.push(SourceEdit {
        file: head.source_location.file.clone(),
        start: head.id_span.start,
        end: head.id_span.end,
        replacement: declaration_spelling(head.package.as_deref(), new),
        kind: EditKind::Declaration,
    });

    // Reference values pointing into the closure.
    for entity in &project.doc.entities {
        let file = &entity.source_location.file;
        for value in &entity.values {
            for (index, id) in value.value.reference_ids().enumerate() {
                let mapped = map_id(id, old, new);
                if mapped == *id {
                    continue;
                }
                let Some(span) = value.ref_spans.get(index) else {
                    warnings.push(format!(
                        "{}:{}: reference to \"{}\" has no recorded span; rewrite it manually",
                        file.display(),
                        value.source_location.line,
                        id
                    ));
                    continue;
                };
                let bare = value.bare_ref_indices.contains(&index);
                let original = contents
                    .get(file)
                    .and_then(|source| source.get(span.start..span.end))
                    .unwrap_or("");
                let replacement = match bare {
                    false if original.starts_with('"') => format!("\"{mapped}\""),
                    false => mapped,
                    // An alias spelling follows its rewritten import; the
                    // source stays untouched.
                    true if spelled_through_alias(entity, original, id) => continue,
                    true => match bare_replacement(original, &mapped) {
                        // The unchanged spelling still resolves (verified in
                        // ensure_bare_reference_resolutions); leave the
                        // source untouched.
                        None => continue,
                        Some(segment) => segment,
                    },
                };
                edits.push(SourceEdit {
                    file: file.clone(),
                    start: span.start,
                    end: span.end,
                    replacement,
                    kind: EditKind::Reference,
                });
            }
        }
    }

    verify_spliced_sources(&edits, &contents)?;

    Ok(RenamePlan {
        old: old.to_string(),
        new: new.to_string(),
        id_mappings,
        imports: renamed_imports,
        edits,
        warnings,
        path_map,
        order_shifts,
        contents,
    })
}

/// The bare replacement for a mapped ID, when the spelling must change: the
/// mapped ID's final segment. `None` when the written spelling already is
/// that segment, so the source can stay untouched.
fn bare_replacement(original_spelling: &str, mapped: &str) -> Option<String> {
    let segment = local_id(mapped);
    (segment != original_spelling).then_some(segment)
}

/// Apply every planned edit in memory, then lex and parse each rewritten
/// source with the same parser the loader uses, before anything is written.
/// A rewritten source the parser rejects (for example `import text as
/// target`, where the new ID lexes as a keyword) refuses the rename here,
/// with the parser's own file:line location.
fn verify_spliced_sources(
    edits: &[SourceEdit],
    contents: &HashMap<PathBuf, String>,
) -> VdlResult<()> {
    let mut files: Vec<&Path> = edits.iter().map(|edit| edit.file.as_path()).collect();
    files.sort();
    files.dedup();
    for file in files {
        let content = contents
            .get(file)
            .ok_or_else(|| VdlError::Io {
                message: format!(
                    "planned file '{}' is missing from the rename plan",
                    file.display()
                ),
            })?
            .clone();
        let mut result = content;
        let mut file_edits: Vec<&SourceEdit> =
            edits.iter().filter(|edit| edit.file == file).collect();
        file_edits.sort_by_key(|edit| std::cmp::Reverse(edit.start));
        for edit in file_edits {
            result.replace_range(edit.start..edit.end, &edit.replacement);
        }
        let tokens = lexer::lex(&result, file).map_err(|e| VdlError::Other {
            message: format!("the rewritten source does not parse: {e}"),
        })?;
        crate::parser::schema::parse_schema_fragment(&tokens, &result, file).map_err(|e| {
            VdlError::Other {
                message: format!("the rewritten source does not parse: {e}"),
            }
        })?;
    }
    Ok(())
}

/// `true` when the bare spelling is the alias of an explicit import whose
/// target is `id`. Aliases are never rewritten, so such a reference keeps
/// its spelling while its target follows the renamed import.
fn spelled_through_alias(entity: &crate::model::Instance, spelling: &str, id: &str) -> bool {
    entity.imports.iter().any(|import| {
        !import.wildcard && import.target == id && import.alias.as_deref() == Some(spelling)
    })
}

/// The model after the rename, used to decide whether the project survives.
/// IDs, references, inline refs, resolvable body includes, `package` headers,
/// and `import` targets all go through the same [`map_id`].
fn simulate(doc: &SchemaDoc, old: &str, new: &str) -> SchemaDoc {
    let original = doc.clone();
    let mut doc = doc.clone();
    for package in &mut doc.packages {
        package.name = map_id(&package.name, old, new);
    }
    for import in &mut doc.imports {
        import.target = map_id(&import.target, old, new);
    }
    for entity in &mut doc.entities {
        let entity_context = entity.clone();
        entity.id = map_id(&entity.id, old, new);
        if let Some(package) = entity.package.as_deref() {
            entity.package = Some(map_id(package, old, new));
        }
        for import in &mut entity.imports {
            import.target = map_id(&import.target, old, new);
        }
        for value in &mut entity.values {
            match &mut value.value {
                Value::Refs(ids) => {
                    for id in ids.iter_mut() {
                        *id = map_id(id, old, new);
                    }
                }
                Value::Inline(items) => {
                    for item in items.iter_mut() {
                        if let crate::model::InlineItem::Ref(id) = item {
                            *id = map_id(id, old, new);
                        }
                    }
                }
                Value::BracedBody(text) => {
                    *text = rewrite_resolvable_body_includes(
                        text,
                        &entity_context,
                        &original,
                        old,
                        new,
                    );
                }
                _ => {}
            }
        }
    }
    doc
}

/// Rewrite `include <id>` lines whose single candidate lies inside the
/// closure. Bare includes whose local name does not change stay untouched.
fn rewrite_resolvable_body_includes(
    body: &str,
    entity: &crate::model::Instance,
    doc: &SchemaDoc,
    old: &str,
    new: &str,
) -> String {
    let directives = body_include_directives(body);
    if directives.is_empty() {
        return body.to_string();
    }
    let mut lines: Vec<String> = body.lines().map(str::to_owned).collect();
    for (line_index, id) in directives {
        let candidates = resolve_include_candidates(entity, id, doc);
        let [candidate] = candidates.as_slice() else {
            continue;
        };
        let mapped = map_id(candidate, old, new);
        if mapped == *candidate {
            continue;
        }
        let replacement = include_replacement(id, &mapped);
        if replacement == *id {
            continue;
        }
        if let Some(line) = lines.get_mut(line_index) {
            if let Some(start) = include_argument_offset(line)
                .and_then(|offset| line[offset..].find(id).map(|index| index + offset))
            {
                line.replace_range(start..start + id.len(), &replacement);
            }
        }
    }
    let mut result = lines.join("\n");
    if body.ends_with('\n') {
        result.push('\n');
    }
    result
}

#[cfg(test)]
fn rewrite_body_includes(body: &str, old: &str, new: &str) -> String {
    let mut lines: Vec<String> = body.lines().map(str::to_owned).collect();
    for (line_index, id) in body_include_directives(body) {
        let quoted = id.starts_with('"') && id.ends_with('"');
        if id == old || (quoted && id.trim_matches('"') == old) {
            let replacement = if quoted {
                format!("\"{new}\"")
            } else {
                new.to_string()
            };
            if let Some(line) = lines.get_mut(line_index) {
                if let Some(start) = include_argument_offset(line)
                    .and_then(|offset| line[offset..].find(id).map(|found| found + offset))
                {
                    line.replace_range(start..start + id.len(), &replacement);
                }
            }
        }
    }
    let mut result = lines.join("\n");
    if body.ends_with('\n') {
        result.push('\n');
    }
    result
}

fn include_argument_offset(line: &str) -> Option<usize> {
    let trimmed = line.trim_start();
    let leading = line.len() - trimmed.len();
    let rest = trimmed.strip_prefix("include ")?;
    Some(leading + "include ".len() + (rest.len() - rest.trim_start().len()))
}

fn raw_line_offsets(source: &str) -> Vec<usize> {
    let bytes = source.as_bytes();
    let mut offsets = vec![0];
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'\r' => {
                index += if bytes.get(index + 1) == Some(&b'\n') {
                    2
                } else {
                    1
                };
                offsets.push(index);
            }
            b'\n' => {
                index += 1;
                offsets.push(index);
            }
            _ => index += 1,
        }
    }
    offsets
}

fn collect_validation_errors(doc: &SchemaDoc) -> Vec<String> {
    match validate_schema(doc) {
        Ok(()) => Vec::new(),
        Err(error) => vec![error.to_string()],
    }
}

fn local_id(id: &str) -> String {
    id.rsplit('.').next().unwrap_or(id).to_string()
}

/// The local segment of `id` for external callers (the CLI's stale-folder
/// audit names the old local segment).
pub(crate) fn local_segment(id: &str) -> String {
    local_id(id)
}

/// Post-move audit: every planned destination must exist on disk.
pub(crate) fn verify_path_map_destinations(moves: &[PathMove]) -> VdlResult<()> {
    for move_ in moves {
        if !move_.to.exists() {
            return Err(VdlError::Other {
                message: format!(
                    "rename left '{}' missing after the move; inspect the project",
                    move_.to.display()
                ),
            });
        }
    }
    Ok(())
}

/// Post-reload audit: no entity may survive under any old closure ID, not
/// just the head.
pub(crate) fn verify_no_old_ids(
    doc: &SchemaDoc,
    id_mappings: &[(String, String)],
) -> VdlResult<()> {
    for (old_id, _) in id_mappings {
        if doc.instance(old_id).is_some() {
            return Err(VdlError::Other {
                message: format!(
                    "rename applied but \"{old_id}\" still exists after reload; inspect the rewritten files"
                ),
            });
        }
    }
    Ok(())
}

fn declaration_spelling(package: Option<&str>, id: &str) -> String {
    if package.is_some() {
        local_id(id)
    } else {
        id.to_string()
    }
}

fn ensure_declaration_remains_local(
    package: Option<&str>,
    old: &str,
    new: &str,
    file: &Path,
) -> VdlResult<()> {
    let local = declaration_spelling(package, new);
    let representable = match package {
        Some(package) => new.strip_prefix(&format!("{package}.")) == Some(local.as_str()),
        None => true,
    };
    if !representable {
        return Err(VdlError::Other {
            message: format!("cannot rename \"{old}\" to \"{new}\": a package-local declaration in {:?} would resolve to a different ID", package),
        });
    }
    let tokens = lexer::lex(&local, file).map_err(|_| VdlError::Other {
        message: format!("new local declaration name \"{local}\" is not a valid bare name"),
    })?;
    let valid_segments = local.split('.').all(|segment| {
        !segment.is_empty()
            && !segment.starts_with('-')
            && !segment.ends_with('-')
            && segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    });
    if valid_segments && tokens.len() == 1 && tokens[0].0.word() == Some(local.as_str()) {
        Ok(())
    } else {
        Err(VdlError::Other {
            message: format!("new local declaration name \"{local}\" is not a valid bare name"),
        })
    }
}

/// Every bare reference must resolve to its post-rename target inside the
/// simulated model: spelled-out imports and packages are mapped, so a bare
/// spelling is kept exactly when it still resolves to the mapped ID. When it
/// would not, the rename is refused with the location and a suggestion.
fn ensure_bare_reference_resolutions(
    original: &SchemaDoc,
    simulated: &SchemaDoc,
    old: &str,
    new: &str,
    contents: &HashMap<PathBuf, String>,
) -> VdlResult<()> {
    for entity in &original.entities {
        let mapped_id = map_id(&entity.id, old, new);
        let simulated_entity = simulated
            .instance(&mapped_id)
            .ok_or_else(|| VdlError::Other {
                message: format!("simulated model lost entity \"{mapped_id}\""),
            })?;
        for value in &entity.values {
            for (index, target) in value.value.reference_ids().enumerate() {
                if !value.bare_ref_indices.contains(&index) {
                    continue;
                }
                let mapped = map_id(target, old, new);
                let Some(span) = value.ref_spans.get(index) else {
                    return Err(VdlError::Other {
                        message: format!("{}: bare reference span is unavailable; cannot verify resolution preservation", value.source_location),
                    });
                };
                let original_spelling = contents
                    .get(&value.source_location.file)
                    .and_then(|source| source.get(span.start..span.end))
                    .ok_or_else(|| VdlError::Other {
                        message: format!(
                            "{}: bare reference source span is invalid",
                            value.source_location
                        ),
                    })?;
                let spelling = if spelled_through_alias(entity, original_spelling, target) {
                    // The alias is untouched; resolution follows the
                    // rewritten import.
                    original_spelling.to_string()
                } else {
                    bare_replacement(original_spelling, &mapped)
                        .unwrap_or_else(|| original_spelling.to_string())
                };
                let resolved = resolve_short_name(
                    &simulated_entity.imports,
                    simulated_entity.package.as_deref(),
                    &spelling,
                    |id| simulated.instance(id).is_some(),
                );
                if resolved != [mapped.clone()] {
                    return Err(VdlError::Other {
                        message: format!(
                            "{}: bare reference \"{spelling}\" would resolve to {:?} after the rename instead of \"{mapped}\"; add an explicit import or use the quoted full ID",
                            value.source_location,
                            resolved
                        ),
                    });
                }
            }
        }
    }
    Ok(())
}

fn ensure_include_resolutions(
    original: &SchemaDoc,
    simulated: &SchemaDoc,
    old: &str,
    new: &str,
    contents: &HashMap<PathBuf, String>,
) -> VdlResult<()> {
    for (file, source) in contents {
        let tokens = lexer::lex(source, file).map_err(|e| VdlError::Other {
            message: format!(
                "cannot verify include resolutions in {}: {e}",
                file.display()
            ),
        })?;
        for (token, span) in tokens {
            let Token::BracedBody(raw_body) = token else {
                continue;
            };
            let body = crate::parser::schema::dedent(&raw_body);
            let Some(owner) = original
                .entities
                .iter()
                .filter(|entity| {
                    entity.source_location.file == *file && entity.source_location.line <= span.line
                })
                .max_by_key(|entity| entity.source_location.line)
            else {
                continue;
            };
            let simulated_owner = simulated
                .instance(&map_id(&owner.id, old, new))
                .ok_or_else(|| VdlError::Other {
                    message: format!("simulated model lost entity \"{}\"", owner.id),
                })?;
            for (_, spelling) in body_include_directives(&body) {
                let before = resolve_include_candidates(owner, spelling, original);
                if before.len() > 1
                    && before
                        .iter()
                        .any(|candidate| map_id(candidate, old, new) != *candidate)
                {
                    return Err(VdlError::Other { message: format!("{}: ambiguous include \"{spelling}\" mentions the renamed chain; update it manually", owner.source_location) });
                }
                let expected: Vec<String> = before
                    .iter()
                    .map(|candidate| map_id(candidate, old, new))
                    .collect();
                let replacement = match before.as_slice() {
                    [candidate] if expected[0] != *candidate => {
                        include_replacement(spelling, &expected[0])
                    }
                    _ => spelling.to_string(),
                };
                let after = resolve_include_candidates(simulated_owner, &replacement, simulated);
                if after != expected {
                    return Err(VdlError::Other { message: format!("{}: preserving include \"{replacement}\" would change its target from {:?} to {:?}", owner.source_location, expected, after) });
                }
            }
        }
    }
    Ok(())
}

fn include_replacement(spelling: &str, new: &str) -> String {
    if spelling.starts_with('"') && spelling.ends_with('"') {
        format!("\"{new}\"")
    } else if spelling.contains('.') {
        new.to_string()
    } else {
        local_id(new)
    }
}

/// Scan the whole project tree and collect every move the chain implies:
/// each directory carrying the old local name (anywhere under the root),
/// the head's own file when named `<old-local>.vdl`, and every source inside
/// a moved folder.
fn plan_path_map(
    project: &SchemaProject,
    old: &str,
    new: &str,
    entity_file: &Path,
) -> VdlResult<PathMap> {
    let old_local = local_id(old);
    let new_local = local_id(new);
    let mut folders: Vec<(PathBuf, PathBuf)> = Vec::new();

    let mut directories = Vec::new();
    collect_directories(&project.root, &mut directories)?;
    directories.sort_by_key(|path| path.components().count());
    // Containment is decided by file identity, not spelling: a symlinked
    // folder whose canonical target leaves the project is not ours to move.
    let root_anchor = crate::fsutil::canonical_anchor(&project.root).map_err(|e| VdlError::Io {
        message: format!(
            "Failed to resolve project directory {}: {}",
            project.root.display(),
            e
        ),
    })?;
    for directory in directories {
        if directory == project.root {
            continue;
        }
        if !directory
            .file_name()
            .is_some_and(|name| name.to_string_lossy() == old_local)
        {
            continue;
        }
        let symlinked = fs::symlink_metadata(&directory)
            .map(|metadata| metadata.file_type().is_symlink())
            .unwrap_or(true);
        if symlinked {
            let contained = crate::fsutil::canonical_anchor(&directory)
                .map(|anchor| anchor.starts_with(&root_anchor))
                .unwrap_or(false);
            if !contained {
                continue;
            }
        }
        let target = map_path_through_folders(&directory, &folders).with_file_name(&new_local);
        folders.push((directory, target));
    }

    let head_file_moves = entity_file
        .file_name()
        .is_some_and(|name| name.to_string_lossy() == format!("{old_local}.vdl"));
    let mut files: Vec<(PathBuf, PathBuf)> = Vec::new();
    for source in &project.sources {
        let in_moved_folder = folders.iter().any(|(from, _)| source.starts_with(from));
        let is_entity_file = head_file_moves && source == entity_file;
        if !in_moved_folder && !is_entity_file {
            continue;
        }
        let mut target = map_path_through_folders(source, &folders);
        if is_entity_file {
            target.set_file_name(format!("{new_local}.vdl"));
        }
        if target != *source {
            files.push((source.clone(), target));
        }
    }

    let mut moves: Vec<PathMove> = folders
        .iter()
        .map(|(from, to)| PathMove {
            from: from.clone(),
            to: to.clone(),
            is_folder: true,
        })
        .collect();
    moves.extend(files.iter().map(|(from, to)| PathMove {
        from: from.clone(),
        to: to.clone(),
        is_folder: false,
    }));
    moves.sort();
    check_path_moves(project, &moves)?;
    Ok(PathMap { moves })
}

/// Every directory under `dir`, with the same visibility as source
/// discovery: hidden folders are entered, symlinks to directories are
/// followed, and read errors are reported instead of swallowed.
fn collect_directories(dir: &Path, out: &mut Vec<PathBuf>) -> VdlResult<()> {
    let entries = fs::read_dir(dir).map_err(|e| VdlError::Io {
        message: format!("Failed to scan directory {}: {}", dir.display(), e),
    })?;
    for entry in entries {
        let entry = entry.map_err(|e| VdlError::Io {
            message: format!("Failed to scan directory {}: {}", dir.display(), e),
        })?;
        let path = entry.path();
        // Matches discovery's `path.is_dir()`: follows symlinks, and a
        // broken link is simply not a directory.
        let is_dir = fs::metadata(&path)
            .map(|metadata| metadata.is_dir())
            .unwrap_or(false);
        if !is_dir {
            continue;
        }
        out.push(path.clone());
        collect_directories(&path, out)?;
    }
    Ok(())
}

/// Refuse ambiguous or colliding moves before anything is written.
fn check_path_moves(project: &SchemaProject, moves: &[PathMove]) -> VdlResult<()> {
    let sources: Vec<_> = project.sources.iter().collect();
    let planned = PathMap {
        moves: moves.to_vec(),
    };
    for move_ in moves {
        if let Some(existing) = sources.iter().find(|source| {
            source.as_path() != move_.from.as_path()
                && source
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&move_.to.to_string_lossy())
        }) {
            return Err(VdlError::Other {
                message: format!(
                    "rename path collision: '{}' conflicts with '{}' (case-insensitive)",
                    move_.to.display(),
                    existing.display()
                ),
            });
        }
        if move_.to.exists() && !moves.iter().any(|other| other.from == move_.to) {
            return Err(VdlError::Other {
                message: format!(
                    "rename destination already exists: '{}'",
                    move_.to.display()
                ),
            });
        }
    }
    let mut targets = Vec::new();
    for move_ in moves {
        if targets.iter().any(|path: &PathBuf| {
            path.to_string_lossy()
                .eq_ignore_ascii_case(&move_.to.to_string_lossy())
        }) {
            return Err(VdlError::Other {
                message: format!(
                    "multiple sources map to '{}' (case-insensitive)",
                    move_.to.display()
                ),
            });
        }
        targets.push(move_.to.clone());
    }
    let planned_sources: Vec<_> = moves.iter().map(|m| m.from.clone()).collect();
    for move_ in moves {
        let Some(file_name) = move_.to.file_name() else {
            continue;
        };
        let Some(parent) = move_.to.parent() else {
            continue;
        };
        // The destination parent may only exist at the source location when
        // an ancestor is itself moving; inspect it where it lives today.
        let parent = planned.map_ancestors_back(parent);
        if !parent.is_dir() {
            continue;
        }
        let entries = fs::read_dir(&parent).map_err(|error| VdlError::Io {
            message: format!(
                "Failed to inspect rename destination parent {}: {}",
                parent.display(),
                error
            ),
        })?;
        for entry in entries {
            let entry = entry.map_err(|error| VdlError::Io {
                message: format!(
                    "Failed to inspect rename destination parent {}: {}",
                    parent.display(),
                    error
                ),
            })?;
            if entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(&file_name.to_string_lossy())
            {
                let existing = entry.path();
                if !planned_sources.contains(&existing) {
                    return Err(VdlError::Other {
                        message: format!(
                            "rename destination '{}' collides case-insensitively with '{}'",
                            move_.to.display(),
                            existing.display()
                        ),
                    });
                }
            }
        }
    }
    Ok(())
}

fn map_path_through_folders(path: &Path, folders: &[(PathBuf, PathBuf)]) -> PathBuf {
    folders
        .iter()
        .filter(|(folder, _)| path.starts_with(folder))
        .max_by_key(|(folder, _)| folder.components().count())
        .and_then(|(folder, target)| {
            path.strip_prefix(folder)
                .ok()
                .map(|relative| target.join(relative))
        })
        .unwrap_or_else(|| path.to_path_buf())
}

fn predict_order_shifts(project: &SchemaProject, path_map: &PathMap) -> Vec<String> {
    let mapping: HashMap<_, _> = path_map
        .moves()
        .iter()
        .map(|m| (m.from.clone(), m.to.clone()))
        .collect();
    let mut old_order: Vec<_> = project.doc.entities.iter().enumerate().collect();
    let mut new_order = old_order.clone();
    new_order.sort_by(|(left_index, left), (right_index, right)| {
        let left_path = mapping
            .get(&left.source_location.file)
            .unwrap_or(&left.source_location.file);
        let right_path = mapping
            .get(&right.source_location.file)
            .unwrap_or(&right.source_location.file);
        left_path.cmp(right_path).then(left_index.cmp(right_index))
    });
    let mut new_positions = HashMap::new();
    for (position, (index, _)) in new_order.iter().enumerate() {
        new_positions.insert(*index, position + 1);
    }
    old_order
        .drain(..)
        .enumerate()
        .filter_map(|(old_position, (index, entity))| {
            let new_position = new_positions[&index];
            (new_position != old_position + 1)
                .then(|| format!("{}: {} -> {}", entity.id, old_position + 1, new_position))
        })
        .collect()
}

/// Rewrite `include <id>` lines inside every braced body of one file by
/// scanning the source region each braced-body token covers, so directive
/// edits carry exact byte offsets even under CRLF line endings (the token
/// text itself is newline-normalized, the source region is not). Includes
/// whose spelling survives the mapping produce no edit.
fn collect_include_edits(
    file: &Path,
    content: &str,
    old: &str,
    new: &str,
    doc: &SchemaDoc,
    edits: &mut Vec<SourceEdit>,
) -> VdlResult<()> {
    let tokens = lexer::lex(content, file).map_err(|e| VdlError::Other {
        message: format!("cannot plan include rewrites in {}: {e}", file.display()),
    })?;
    for (token, span) in &tokens {
        let Token::BracedBody(raw_body) = token else {
            continue;
        };
        let model_body = crate::parser::schema::dedent(raw_body);
        let region = content
            .get(span.start..span.end)
            .expect("token span in bounds");
        let owner = doc
            .entities
            .iter()
            .filter(|entity| {
                entity.source_location.file == file && entity.source_location.line <= span.line
            })
            .max_by_key(|entity| entity.source_location.line);
        let line_offsets = raw_line_offsets(region);
        for (body_line_index, id) in body_include_directives(&model_body) {
            let Some(owner) = owner else {
                return Err(VdlError::Other {
                    message: format!(
                        "{}:{}: braced body has no owning entity; cannot plan include rewrites",
                        file.display(),
                        span.line
                    ),
                });
            };
            let candidates = resolve_include_candidates(owner, id, doc);
            let [candidate] = candidates.as_slice() else {
                continue;
            };
            let mapped = map_id(candidate, old, new);
            if mapped == *candidate {
                continue;
            }
            let replacement = include_replacement(id, &mapped);
            if replacement == *id {
                continue;
            }
            let line_index = body_line_index + 1; // raw span starts with the opening brace line
            let Some(line_offset) = line_offsets.get(line_index) else {
                return Err(VdlError::Other {
                    message: format!(
                        "{}:{}: the include directive for \"{id}\" could not be located in the source",
                        file.display(),
                        span.line
                    ),
                });
            };
            let line_start = span.start + line_offset;
            let line_end = content[line_start..span.end]
                .split(['\n', '\r'])
                .next()
                .unwrap_or("");
            let Some(argument_offset) = include_argument_offset(line_end) else {
                return Err(VdlError::Other {
                    message: format!(
                        "{}:{}: the include directive for \"{id}\" could not be located in the source",
                        file.display(),
                        span.line
                    ),
                });
            };
            let Some(offset_in_line) = line_end[argument_offset..]
                .find(id)
                .map(|offset| offset + argument_offset)
            else {
                return Err(VdlError::Other {
                    message: format!(
                        "{}:{}: the include directive for \"{id}\" could not be located in the source",
                        file.display(),
                        span.line
                    ),
                });
            };
            let start = line_start + offset_in_line;
            edits.push(SourceEdit {
                file: file.to_path_buf(),
                start,
                end: start + id.len(),
                replacement,
                kind: EditKind::Include,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser;
    use std::path::Path;

    #[test]
    fn body_include_rewrite_targets_exact_directives() {
        let body = "include alpha\n\n```markdown\ninclude alpha\n```\ninclude beta\n";
        assert_eq!(
            rewrite_body_includes(body, "alpha", "gamma"),
            "include gamma\n\n```markdown\ninclude alpha\n```\ninclude beta\n"
        );
    }

    #[test]
    fn body_include_rewrite_leaves_unrelated_bodies_alone() {
        let body = "prose only, no directives";
        assert_eq!(rewrite_body_includes(body, "alpha", "gamma"), body);
    }

    #[test]
    fn simulate_rewrites_refs_and_declarations() {
        let source = r#"
schema "s" {
    type "Item" {
        field "name" text heading
        field "next" ref "Item" optional
    }
}

entity "Item" "a" {
    field "name" "A"
}

entity "Item" "b" {
    field "name" "B"
    field "next" [ "a" ]
}
"#;
        let file = std::path::Path::new("test.vdl");
        let tokens = crate::lexer::lex(source, file).expect("lex");
        let doc = parser::schema::parse_schema_document(&tokens, source, file).expect("parse");
        let renamed = simulate(&doc, "a", "z");
        assert_eq!(renamed.instance("z").expect("renamed").values.len(), 1);
        assert!(renamed.instance("a").is_none());
        let next = renamed
            .instance("b")
            .and_then(|b| b.value("next"))
            .expect("next value");
        match next {
            Value::Refs(ids) => assert_eq!(ids, &["z".to_string()]),
            _ => panic!("expected refs"),
        }
    }

    #[test]
    fn map_id_respects_dot_boundaries() {
        assert_eq!(map_id("a.b", "a.b", "z"), "z");
        assert_eq!(map_id("a.b.c", "a.b", "z"), "z.c");
        // A longer sibling segment is not a child.
        assert_eq!(map_id("a.b2", "a.b", "z"), "a.b2");
        assert_eq!(map_id("a.bb.c", "a.b", "z"), "a.bb.c");
        // An ID that merely starts with the same text is untouched.
        assert_eq!(map_id("a.b", "a.b.c", "z"), "a.b");
    }

    #[test]
    fn path_map_resolve_maps_moved_ancestors() {
        let path_map = PathMap {
            moves: vec![
                PathMove {
                    from: PathBuf::from("/root/old"),
                    to: PathBuf::from("/root/new"),
                    is_folder: true,
                },
                PathMove {
                    from: PathBuf::from("/root/old/old.vdl"),
                    to: PathBuf::from("/root/new/new.vdl"),
                    is_folder: false,
                },
            ],
        };
        assert_eq!(
            path_map.resolve(Path::new("/root/old/old.vdl")),
            PathBuf::from("/root/new/new.vdl")
        );
        assert_eq!(
            path_map.resolve(Path::new("/root/old/keep.txt")),
            PathBuf::from("/root/new/keep.txt")
        );
        assert_eq!(
            path_map.resolve(Path::new("/root/untouched.vdl")),
            PathBuf::from("/root/untouched.vdl")
        );
    }

    #[test]
    fn path_map_apply_fails_when_the_source_is_missing() {
        let temp = tempfile::tempdir().expect("tempdir");
        let path_map = PathMap {
            moves: vec![PathMove {
                from: temp.path().join("gone.vdl"),
                to: temp.path().join("here.vdl"),
                is_folder: false,
            }],
        };
        let error = path_map.apply().expect_err("missing source is an error");
        assert!(error.to_string().contains("is missing"), "{error}");
    }

    #[test]
    fn path_map_apply_fails_when_the_destination_exists() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("from.vdl");
        let destination = temp.path().join("to.vdl");
        fs::write(&source, "source").expect("source written");
        fs::write(&destination, "destination").expect("destination written");
        let path_map = PathMap {
            moves: vec![PathMove {
                from: source,
                to: destination,
                is_folder: false,
            }],
        };
        let error = path_map
            .apply()
            .expect_err("existing destination is an error");
        assert!(error.to_string().contains("already exists"), "{error}");
        // The source is untouched: nothing was renamed.
        assert!(temp.path().join("from.vdl").is_file());
    }

    #[test]
    fn apply_reports_sources_written_before_a_failed_write() {
        let temp = tempfile::tempdir().expect("tempdir");
        let first = temp.path().join("first.vdl");
        let second = temp.path().join("second.vdl");
        let source_text = "entity \"Page\" old { field \"label\" \"A\" }";
        fs::write(&first, source_text).expect("first written");
        // The second path refuses writes: it is a directory, on every
        // platform, without touching permission APIs.
        fs::create_dir(&second).expect("second path is a directory");

        let plan = RenamePlan {
            old: "old".into(),
            new: "new".into(),
            id_mappings: vec![("old".into(), "new".into())],
            imports: Vec::new(),
            edits: vec![
                SourceEdit {
                    file: first.clone(),
                    start: 14,
                    end: 17,
                    replacement: "new".into(),
                    kind: EditKind::Declaration,
                },
                SourceEdit {
                    file: second.clone(),
                    start: 14,
                    end: 17,
                    replacement: "new".into(),
                    kind: EditKind::Declaration,
                },
            ],
            warnings: Vec::new(),
            path_map: PathMap::default(),
            order_shifts: Vec::new(),
            contents: HashMap::from([
                (first.clone(), source_text.to_string()),
                (second.clone(), source_text.to_string()),
            ]),
        };
        let error = plan.apply().expect_err("directory target must fail");
        let message = error.to_string();
        assert!(message.contains("written:"), "{message}");
        assert!(
            message.contains("first.vdl"),
            "completed write named: {message}"
        );
        assert!(message.contains("failed:"), "{message}");
        assert!(message.contains("second.vdl"), "{message}");
        // The first file really was rewritten before the failure.
        let rewritten = fs::read_to_string(&first).unwrap();
        assert!(rewritten.contains("\"Page\" new"), "{rewritten}");
    }

    #[test]
    fn simulate_maps_package_headers_and_imports() {
        let source = r#"
package p.chain
import p.chain.tail.*

schema "s" {
    type "Page" {
        field "label" text heading
    }
}

Page head { field "label" "Head" }
Page "p.chain.tail.leaf" { field "label" "Leaf" }
"#;
        let file = std::path::Path::new("test.vdl");
        let tokens = crate::lexer::lex(source, file).expect("lex");
        let doc = parser::schema::parse_schema_document(&tokens, source, file).expect("parse");
        let renamed = simulate(&doc, "p.chain", "q.chain");
        assert_eq!(renamed.packages[0].name, "q.chain");
        assert_eq!(renamed.imports[0].target, "q.chain.tail");
        let head = renamed.instance("q.chain.head").expect("mapped head");
        assert_eq!(head.package.as_deref(), Some("q.chain"));
        assert_eq!(head.imports[0].target, "q.chain.tail");
        assert!(renamed.instance("q.chain.tail.leaf").is_some());
        assert!(renamed.instance("p.chain.head").is_none());
    }

    #[test]
    fn path_map_apply_reports_partial_moves() {
        let temp = tempfile::tempdir().expect("tempdir");
        // The first move succeeds; the second move's destination is taken.
        let folder = temp.path().join("chain");
        fs::create_dir_all(&folder).expect("folder");
        fs::write(folder.join("keep.txt"), "keep").expect("file");
        fs::write(temp.path().join("late.vdl"), "late").expect("late source");
        let occupied = temp.path().join("already-there.vdl");
        fs::write(&occupied, "occupied").expect("occupied destination");
        let path_map = PathMap {
            moves: vec![
                PathMove {
                    from: folder.clone(),
                    to: temp.path().join("chain-moved"),
                    is_folder: true,
                },
                PathMove {
                    from: temp.path().join("late.vdl"),
                    to: occupied,
                    is_folder: false,
                },
            ],
        };
        let error = path_map.apply().expect_err("second move must fail");
        let message = error.to_string();
        assert!(message.contains("completed"), "{message}");
        assert!(
            message.contains("chain-moved"),
            "completed move named: {message}"
        );
        assert!(message.contains("failed"), "{message}");
        assert!(message.contains("not attempted"), "{message}");
        // The first move really happened; nothing was rolled back.
        assert!(temp.path().join("chain-moved/keep.txt").is_file());
        assert!(!folder.exists());
        // The failed move's source is still in place.
        assert!(temp.path().join("late.vdl").is_file());
    }

    #[test]
    fn destination_audit_names_the_missing_path() {
        let temp = tempfile::tempdir().expect("tempdir");
        let missing = temp.path().join("never-created.vdl");
        let moves = vec![PathMove {
            from: temp.path().join("a.vdl"),
            to: missing.clone(),
            is_folder: false,
        }];
        let error =
            verify_path_map_destinations(&moves).expect_err("missing destination is an error");
        assert!(error.to_string().contains("never-created.vdl"), "{error}");
        fs::write(&missing, "now exists").expect("destination written");
        verify_path_map_destinations(&moves).expect("existing destination passes");
    }

    #[test]
    fn old_id_audit_names_any_survivor() {
        let source = r#"
schema "s" {
    type "Page" {
        field "label" text heading
    }
}

entity "Page" "old.child" {
    field "label" "C"
}
"#;
        let file = std::path::Path::new("test.vdl");
        let tokens = crate::lexer::lex(source, file).expect("lex");
        let doc = parser::schema::parse_schema_document(&tokens, source, file).expect("parse");
        let mappings = vec![
            ("old".to_string(), "new".to_string()),
            ("old.child".to_string(), "new.child".to_string()),
        ];
        let error = verify_no_old_ids(&doc, &mappings).expect_err("survivor must be named");
        assert!(error.to_string().contains("old.child"), "{error}");
        let mapped = simulate(&doc, "old", "new");
        verify_no_old_ids(&mapped, &mappings).expect("mapped model has no old IDs");
    }

    #[cfg(unix)]
    #[test]
    fn plan_does_not_schedule_symlinked_folders_pointing_outside_the_project() {
        let workspace = tempfile::tempdir().expect("workspace");
        let root = workspace.path().join("root");
        fs::create_dir_all(&root).expect("root");
        fs::write(
            root.join("schema.vdl"),
            "schema \"s\" { type \"Page\" { field \"label\" text heading } }
",
        )
        .expect("schema");
        fs::write(
            root.join("attack-vectors.vdl"),
            "package p
entity \"Page\" attack-vectors { field \"label\" \"Head\" }
",
        )
        .expect("head");
        let outside = workspace.path().join("outside");
        fs::create_dir_all(&outside).expect("outside folder");
        fs::create_dir_all(root.join(".links")).expect("links folder");
        std::os::unix::fs::symlink(&outside, root.join(".links/attack-vectors"))
            .expect("symlink created");

        let project = crate::project::load_schema_project(&root).expect("project loads");
        let plan = plan(&project, "p.attack-vectors", "p.vessel").expect("plan");
        let moves = plan.path_map.moves();
        // The external symlink folder itself must never be scheduled.
        assert!(
            moves.iter().all(|m| !m.is_folder),
            "an external symlink named like the chain must not schedule folder moves: {:?}",
            moves
        );
        assert!(
            moves
                .iter()
                .all(|m| !m.from.starts_with(root.join(".links"))),
            "no move may originate inside the external symlink folder: {:?}",
            moves
        );
        // The head's declaration file is renamed by design; that is the only move.
        let expected = [PathMove {
            from: root.join("attack-vectors.vdl"),
            to: root.join("vessel.vdl"),
            is_folder: false,
        }];
        assert_eq!(
            moves,
            expected.as_slice(),
            "only the head file move must stay scheduled: {:?}",
            moves
        );
    }
}
