//! Structured export of a validated schema project.
//!
//! [`build_export`] turns the whole project — schema declarations plus every
//! entity with its field values — into a data shape [`json`] serializes for
//! downstream consumers that must not need this compiler. Nothing here knows
//! a particular type or field name: everything is read from the declared
//! schema, and the output follows declaration order so equal inputs produce
//! equal bytes.
//!
//! [`build_export_rooted`] narrows the same shape to one entity and the full
//! closure a composition of it would render: everything reachable through
//! `compose` fields and braced-body include directives.

pub mod json;

use crate::error::{VdlError, VdlResult};
use crate::model::{
    body_include_directives, resolve_include_candidates, FieldDecl, FieldKind, ImportDecl,
    InlineItem, Instance, SchemaDoc, TypeDecl, Value,
};
use std::collections::HashMap;

/// The exportable shape of a project: schema declarations plus entities.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportData {
    pub schema: ExportSchema,
    /// Entities in declaration order (filtered to the closure when rooted).
    pub entities: Vec<ExportEntity>,
}

/// The declared types of the project's single schema block.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportSchema {
    pub name: String,
    pub types: Vec<ExportType>,
}

/// One declared type and its fields, in declaration order.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportType {
    pub name: String,
    pub label: Option<String>,
    pub fields: Vec<ExportField>,
}

/// One declared field: its kind, targets, and every renderer-affecting flag.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportField {
    pub name: String,
    pub kind: ExportFieldKind,
    pub heading: bool,
    pub compose: bool,
    pub inline: bool,
    pub cite: bool,
    pub optional: bool,
    /// Allowed types for `body compose ["..."]` include directives.
    pub compose_targets: Vec<String>,
    /// The `text in ["a", "b"]` restriction; empty when unrestricted.
    pub allowed_values: Vec<String>,
}

/// What a declared field holds. Every `ref` is an ordered collection; the
/// language has no scalar references.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportFieldKind {
    Text,
    Body,
    Ref { targets: Vec<String> },
}

/// One entity instance: identity, provenance, and supplied field values in
/// authored order.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportEntity {
    pub id: String,
    pub type_name: String,
    /// Package of the file the entity was declared in, when it declares one.
    pub package: Option<String>,
    /// The declaring file's imports, in their source spelling.
    pub imports: Vec<String>,
    /// Supplied values, keyed by field name in authored order.
    pub fields: Vec<(String, ExportValue)>,
}

/// A supplied field value, tagged so downstream can tell kinds apart.
#[derive(Debug, Clone, PartialEq)]
pub enum ExportValue {
    Text(String),
    /// Raw Markdown. `includes` lists the resolved targets of standalone
    /// `include <id>` directives active in a braced compose body, in source
    /// order; it stays empty for literal bodies.
    Body {
        value: String,
        includes: Vec<String>,
    },
    Refs(Vec<String>),
    /// An inline composition list preserving authored order and item kinds.
    Inline(Vec<ExportInlineItem>),
}

/// One item of an inline composition list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportInlineItem {
    Ref(String),
    Prose(String),
}

/// Export the whole project: every declared type and every entity.
pub fn build_export(doc: &SchemaDoc) -> ExportData {
    build_export_over(doc, doc.entities.iter())
}

/// Export `root` and the full closure a composition of it would render:
/// everything reachable through `compose` fields and braced-body include
/// directives. Ordinary (non-composed) references stay as IDs on their
/// fields without pulling their targets in.
///
/// # Errors
///
/// [`crate::error::VdlError::Graph`] when `root` is not a declared entity ID.
pub fn build_export_rooted(doc: &SchemaDoc, root: &str) -> VdlResult<ExportData> {
    let kept = compose_closure(doc, root)?;
    let entities = doc
        .entities
        .iter()
        .enumerate()
        .filter(|(index, _)| kept[*index])
        .map(|(_, entity)| entity);
    Ok(build_export_over(doc, entities))
}

fn build_export_over<'a>(
    doc: &'a SchemaDoc,
    entities: impl Iterator<Item = &'a Instance>,
) -> ExportData {
    ExportData {
        schema: ExportSchema {
            name: doc.schema.name.clone(),
            types: doc.schema.types.iter().map(export_type).collect(),
        },
        entities: entities.map(|entity| export_entity(doc, entity)).collect(),
    }
}

fn export_type(type_decl: &TypeDecl) -> ExportType {
    ExportType {
        name: type_decl.name.clone(),
        label: type_decl.label.clone(),
        fields: type_decl.fields.iter().map(export_field).collect(),
    }
}

fn export_field(field: &FieldDecl) -> ExportField {
    let kind = match &field.kind {
        FieldKind::Text => ExportFieldKind::Text,
        FieldKind::Body => ExportFieldKind::Body,
        FieldKind::Refs { target } => ExportFieldKind::Ref {
            targets: vec![target.clone()],
        },
        FieldKind::RefsAny { targets } => ExportFieldKind::Ref {
            targets: targets.clone(),
        },
    };
    ExportField {
        name: field.name.clone(),
        kind,
        heading: field.heading,
        compose: field.compose,
        inline: field.inline,
        cite: field.cite,
        optional: field.optional,
        compose_targets: field.compose_targets.clone(),
        allowed_values: field.allowed_values.clone(),
    }
}

fn export_entity(doc: &SchemaDoc, entity: &Instance) -> ExportEntity {
    let type_decl = doc.type_decl(&entity.type_name);
    let fields = entity
        .values
        .iter()
        .map(|value| {
            let exported = export_value(doc, entity, type_decl, &value.value);
            (value.name.clone(), exported)
        })
        .collect();
    ExportEntity {
        id: entity.id.clone(),
        type_name: entity.type_name.clone(),
        package: entity.package.clone(),
        imports: entity.imports.iter().map(import_spelling).collect(),
        fields,
    }
}

/// The declaring file's imports, spelled as written: `target`, `target.*`,
/// or `target as alias`.
fn import_spelling(import: &ImportDecl) -> String {
    let mut spelling = import.target.clone();
    if import.wildcard {
        spelling.push_str(".*");
    }
    if let Some(alias) = &import.alias {
        spelling.push_str(" as ");
        spelling.push_str(alias);
    }
    spelling
}

fn export_value(
    doc: &SchemaDoc,
    entity: &Instance,
    type_decl: Option<&TypeDecl>,
    value: &Value,
) -> ExportValue {
    match value {
        Value::Text(text) => ExportValue::Text(text.clone()),
        // Triple-quoted bodies never activate include directives.
        Value::Body(body) => ExportValue::Body {
            value: body.clone(),
            includes: Vec::new(),
        },
        Value::BracedBody(body) => {
            let active = type_decl
                .and_then(|type_decl| type_decl.body_field())
                .is_some_and(|field| !field.compose_targets.is_empty());
            let includes = if active {
                active_includes(doc, entity, body)
            } else {
                Vec::new()
            };
            ExportValue::Body {
                value: body.clone(),
                includes,
            }
        }
        Value::Refs(ids) => ExportValue::Refs(ids.clone()),
        Value::Inline(items) => ExportValue::Inline(
            items
                .iter()
                .map(|item| match item {
                    InlineItem::Ref(id) => ExportInlineItem::Ref(id.clone()),
                    InlineItem::Prose(prose) => ExportInlineItem::Prose(prose.clone()),
                })
                .collect(),
        ),
    }
}

/// Resolved targets of the standalone `include <id>` directives in a braced
/// body, in source order. The caller gates on directives being active.
fn active_includes(doc: &SchemaDoc, entity: &Instance, body: &str) -> Vec<String> {
    body_include_directives(body)
        .iter()
        .filter_map(|(_, name)| {
            resolve_include_candidates(entity, name, doc)
                .into_iter()
                .next()
        })
        .collect()
}

/// IDs one composition step away from `entity`: every target of a `compose`
/// field plus every braced-body include the renderer would expand.
fn compose_targets_of(doc: &SchemaDoc, entity: &Instance, type_decl: &TypeDecl) -> Vec<String> {
    let mut targets = Vec::new();
    for field in type_decl.composed_fields() {
        if let Some(value) = entity.value(&field.name) {
            targets.extend(value.reference_ids().map(str::to_owned));
        }
    }
    if let Some(body_field) = type_decl.body_field() {
        if !body_field.compose_targets.is_empty() {
            if let Some(Value::BracedBody(body)) = entity.value(&body_field.name) {
                targets.extend(active_includes(doc, entity, body));
            }
        }
    }
    targets
}

/// The `keep` mask marking `root` and every entity its composition renders.
fn compose_closure(doc: &SchemaDoc, root: &str) -> VdlResult<Vec<bool>> {
    let by_id: HashMap<&str, usize> = doc
        .entities
        .iter()
        .enumerate()
        .map(|(index, entity)| (entity.id.as_str(), index))
        .collect();
    let start = *by_id.get(root).ok_or_else(|| VdlError::Graph {
        message: format!("entity not found: \"{}\"", root),
    })?;
    let mut kept = vec![false; doc.entities.len()];
    kept[start] = true;
    let mut worklist = vec![start];
    while let Some(index) = worklist.pop() {
        let entity = &doc.entities[index];
        let Some(type_decl) = doc.type_decl(&entity.type_name) else {
            continue;
        };
        for target in compose_targets_of(doc, entity, type_decl) {
            if let Some(&next) = by_id.get(target.as_str()) {
                if !kept[next] {
                    kept[next] = true;
                    worklist.push(next);
                }
            }
        }
    }
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validator::schema::validate_schema;
    use std::path::Path;

    const SOURCE: &str = r#"
package soul
import revelation.*
schema "runbooks" {
    type "Runbook" {
        field "label" text heading
        field "chapters" ref "Chapter" compose
        field "passages" ref ["Chapter", "Note"] inline optional
        field "see_also" ref "Chapter"
        field "kind" text in ["guide", "ops"]
    }
    type "Chapter" label "REVELATION" {
        field "label" text heading
        field "content" body
    }
    type "Note" {
        field "content" body compose ["Chapter"] optional
    }
}

entity "Chapter" "revelation.intro" {
    field "label" "Introduction"
    field "content" """Intro body."""
}

entity "Chapter" "rules" {
    field "label" "Rules"
    field "content" """Rules body."""
}

entity "Note" "note-one" {
    field "content" {
        Before.

        include revelation.intro
    }
}

entity "Runbook" "core-guide" {
    field "label" "Core Guide"
    field "chapters" [ "revelation.intro" ]
    field "passages" [
        "rules",
        prose {
            A short note between references.
        },
    ]
    field "see_also" [ "rules" ]
    field "kind" "guide"
}
"#;

    fn doc(src: &str) -> SchemaDoc {
        let file = Path::new("test.vdl");
        let tokens = crate::lexer::lex(src, file).expect("lexing should succeed");
        let parsed = crate::parser::schema::parse_schema_document(&tokens, src, file)
            .expect("parsing should succeed");
        validate_schema(&parsed).expect("fixtures should validate");
        parsed
    }

    #[test]
    fn schema_lists_types_fields_flags_and_targets() {
        let export = build_export(&doc(SOURCE));
        assert_eq!(export.schema.name, "runbooks");
        assert_eq!(
            export
                .schema
                .types
                .iter()
                .map(|t| t.name.as_str())
                .collect::<Vec<_>>(),
            vec!["Runbook", "Chapter", "Note"]
        );

        let runbook = &export.schema.types[0];
        assert_eq!(runbook.label, None);
        let chapters = &runbook.fields[1];
        assert_eq!(chapters.name, "chapters");
        assert_eq!(
            chapters.kind,
            ExportFieldKind::Ref {
                targets: vec!["Chapter".into()]
            }
        );
        assert!(chapters.compose);
        assert!(!chapters.inline && !chapters.cite && !chapters.heading && !chapters.optional);

        let passages = &runbook.fields[2];
        assert_eq!(
            passages.kind,
            ExportFieldKind::Ref {
                targets: vec!["Chapter".into(), "Note".into()]
            }
        );
        assert!(passages.inline && passages.optional);

        let kind = &runbook.fields[4];
        assert_eq!(kind.allowed_values, vec!["guide", "ops"]);

        let chapter = &export.schema.types[1];
        assert_eq!(chapter.label.as_deref(), Some("REVELATION"));
        assert!(chapter.fields[1].kind == ExportFieldKind::Body);
    }

    #[test]
    fn entity_values_preserve_source_information() {
        let export = build_export(&doc(SOURCE));
        let core = export
            .entities
            .iter()
            .find(|e| e.id == "core-guide")
            .expect("entity");
        assert_eq!(core.type_name, "Runbook");
        assert_eq!(core.package.as_deref(), Some("soul"));
        assert_eq!(core.imports, vec!["revelation.*".to_string()]);

        let supplied = core
            .fields
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            supplied,
            vec!["label", "chapters", "passages", "see_also", "kind"]
        );

        assert_eq!(core.fields[0].1, ExportValue::Text("Core Guide".into()));
        assert_eq!(
            core.fields[1].1,
            ExportValue::Refs(vec!["revelation.intro".into()])
        );
        // Inline order and item kinds survive: a named ref, then authored prose.
        assert_eq!(
            core.fields[2].1,
            ExportValue::Inline(vec![
                ExportInlineItem::Ref("rules".into()),
                ExportInlineItem::Prose("A short note between references.".into()),
            ])
        );
    }

    #[test]
    fn braced_compose_bodies_report_active_includes() {
        let export = build_export(&doc(SOURCE));
        let note = export
            .entities
            .iter()
            .find(|e| e.id == "note-one")
            .expect("entity");
        assert_eq!(
            note.fields[0].1,
            ExportValue::Body {
                value: "Before.\n\ninclude revelation.intro".into(),
                includes: vec!["revelation.intro".into()],
            }
        );
        // Triple-quoted bodies never activate includes.
        let intro = export
            .entities
            .iter()
            .find(|e| e.id == "revelation.intro")
            .expect("entity");
        assert_eq!(
            intro.fields[1].1,
            ExportValue::Body {
                value: "Intro body.".into(),
                includes: Vec::new(),
            }
        );
    }

    #[test]
    fn root_closure_follows_compose_fields_and_includes() {
        let export = build_export_rooted(&doc(SOURCE), "core-guide").expect("root exists");
        // chapters composes revelation.intro; passages (inline) composes rules;
        // see_also is an ordinary reference and pulls nothing in on its own.
        assert_eq!(
            export
                .entities
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            vec!["revelation.intro", "rules", "core-guide"]
        );

        let note_export = build_export_rooted(&doc(SOURCE), "note-one").expect("root exists");
        // The braced body's `include revelation.intro` pulls the chapter in.
        assert_eq!(
            note_export
                .entities
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            vec!["revelation.intro", "note-one"]
        );
    }

    #[test]
    fn unknown_root_is_an_error() {
        let error = build_export_rooted(&doc(SOURCE), "nope").unwrap_err();
        assert!(
            error.to_string().contains("entity not found: \"nope\""),
            "{}",
            error
        );
    }

    #[test]
    fn full_export_matches_declaration_order() {
        let export = build_export(&doc(SOURCE));
        assert_eq!(
            export
                .entities
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            vec!["revelation.intro", "rules", "note-one", "core-guide"]
        );
    }
}
