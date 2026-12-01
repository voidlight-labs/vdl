//! JSON serialization of the structured export.

use super::{
    ExportData, ExportEntity, ExportField, ExportFieldKind, ExportInlineItem, ExportValue,
};
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

#[derive(Serialize)]
struct JsonExport<'a> {
    generator: Generator,
    schema: JsonSchema<'a>,
    entities: Vec<JsonEntity<'a>>,
}

#[derive(Serialize)]
struct Generator {
    name: &'static str,
    version: &'static str,
}

#[derive(Serialize)]
struct JsonSchema<'a> {
    name: &'a str,
    types: Vec<JsonType<'a>>,
}

#[derive(Serialize)]
struct JsonType<'a> {
    name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<&'a str>,
    fields: Vec<JsonField<'a>>,
}

#[derive(Serialize)]
struct JsonField<'a> {
    name: &'a str,
    /// `text`, `body`, or `ref`.
    kind: &'static str,
    /// Allowed target types; present only for `ref` fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    ref_targets: Option<&'a Vec<String>>,
    heading: bool,
    compose: bool,
    inline: bool,
    cite: bool,
    optional: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    compose_targets: &'a Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    allowed_values: &'a Vec<String>,
}

#[derive(Serialize)]
struct JsonEntity<'a> {
    id: &'a str,
    #[serde(rename = "type")]
    type_name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    package: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    imports: &'a Vec<String>,
    fields: FieldValues<'a>,
}

/// The entity's supplied values as a JSON object whose keys follow the
/// authored value order rather than map sort order.
struct FieldValues<'a>(&'a [(String, ExportValue)]);

impl Serialize for FieldValues<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (name, value) in self.0 {
            map.serialize_entry(name, &json_value(value))?;
        }
        map.end()
    }
}

#[derive(Serialize)]
struct JsonValue<'a> {
    /// `text`, `body`, `refs`, or `inline`.
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    targets: Option<&'a Vec<String>>,
    /// Active include targets of a braced compose body; absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    includes: Option<&'a Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Vec<JsonInlineItem<'a>>>,
}

#[derive(Serialize)]
struct JsonInlineItem<'a> {
    /// `ref` or `prose`.
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<&'a str>,
}

fn json_field<'a>(field: &'a ExportField) -> JsonField<'a> {
    let (kind, ref_targets) = match &field.kind {
        ExportFieldKind::Text => ("text", None),
        ExportFieldKind::Body => ("body", None),
        ExportFieldKind::Ref { targets } => ("ref", Some(targets)),
    };
    JsonField {
        name: &field.name,
        kind,
        ref_targets,
        heading: field.heading,
        compose: field.compose,
        inline: field.inline,
        cite: field.cite,
        optional: field.optional,
        compose_targets: &field.compose_targets,
        allowed_values: &field.allowed_values,
    }
}

fn json_value<'a>(value: &'a ExportValue) -> JsonValue<'a> {
    let body_includes = |includes: &'a Vec<String>| (!includes.is_empty()).then_some(includes);
    match value {
        ExportValue::Text(text) => JsonValue {
            kind: "text",
            value: Some(text),
            targets: None,
            includes: None,
            items: None,
        },
        ExportValue::Body { value, includes } => JsonValue {
            kind: "body",
            value: Some(value),
            targets: None,
            includes: body_includes(includes),
            items: None,
        },
        ExportValue::Refs(ids) => JsonValue {
            kind: "refs",
            value: None,
            targets: Some(ids),
            includes: None,
            items: None,
        },
        ExportValue::Inline(items) => JsonValue {
            kind: "inline",
            value: None,
            targets: None,
            includes: None,
            items: Some(items.iter().map(json_inline_item).collect()),
        },
    }
}

fn json_inline_item<'a>(item: &'a ExportInlineItem) -> JsonInlineItem<'a> {
    match item {
        ExportInlineItem::Ref(id) => JsonInlineItem {
            kind: "ref",
            target: Some(id),
            value: None,
        },
        ExportInlineItem::Prose(prose) => JsonInlineItem {
            kind: "prose",
            target: None,
            value: Some(prose),
        },
    }
}

fn json_entity<'a>(entity: &'a ExportEntity) -> JsonEntity<'a> {
    JsonEntity {
        id: &entity.id,
        type_name: &entity.type_name,
        package: entity.package.as_deref(),
        imports: &entity.imports,
        fields: FieldValues(&entity.fields),
    }
}

/// Serialize the export as pretty-printed JSON.
///
/// The output carries no timestamp and no machine paths, so equal inputs
/// produce equal bytes.
pub fn to_json(export: &ExportData) -> String {
    let output = JsonExport {
        generator: Generator {
            name: "vdl",
            version: env!("CARGO_PKG_VERSION"),
        },
        schema: JsonSchema {
            name: &export.schema.name,
            types: export
                .schema
                .types
                .iter()
                .map(|type_decl| JsonType {
                    name: &type_decl.name,
                    label: type_decl.label.as_deref(),
                    fields: type_decl.fields.iter().map(json_field).collect(),
                })
                .collect(),
        },
        entities: export.entities.iter().map(json_entity).collect(),
    };
    let mut json =
        serde_json::to_string_pretty(&output).expect("serializing plain data cannot fail");
    json.push('\n');
    json
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SchemaDoc;
    use std::path::Path;

    const SOURCE: &str = r#"
schema "runbooks" {
    type "Runbook" {
        field "label" text heading
        field "chapters" ref "Chapter" compose
    }
    type "Chapter" {
        field "label" text heading
        field "content" body
    }
}

entity "Chapter" "intro" {
    field "label" "Introduction"
    field "content" """Intro body."""
}

entity "Runbook" "core-guide" {
    field "label" "Core Guide"
    field "chapters" [ "intro" ]
}
"#;

    fn doc(src: &str) -> SchemaDoc {
        let file = Path::new("test.vdl");
        let tokens = crate::lexer::lex(src, file).expect("lexing should succeed");
        crate::parser::schema::parse_schema_document(&tokens, src, file)
            .expect("parsing should succeed")
    }

    #[test]
    fn json_shape_is_stable_and_ordered() {
        let export = super::super::build_export(&doc(SOURCE));
        let expected = r#"{
  "generator": {
    "name": "vdl",
    "version": "0.1.0"
  },
  "schema": {
    "name": "runbooks",
    "types": [
      {
        "name": "Runbook",
        "fields": [
          {
            "name": "label",
            "kind": "text",
            "heading": true,
            "compose": false,
            "inline": false,
            "cite": false,
            "optional": false
          },
          {
            "name": "chapters",
            "kind": "ref",
            "ref_targets": [
              "Chapter"
            ],
            "heading": false,
            "compose": true,
            "inline": false,
            "cite": false,
            "optional": false
          }
        ]
      },
      {
        "name": "Chapter",
        "fields": [
          {
            "name": "label",
            "kind": "text",
            "heading": true,
            "compose": false,
            "inline": false,
            "cite": false,
            "optional": false
          },
          {
            "name": "content",
            "kind": "body",
            "heading": false,
            "compose": false,
            "inline": false,
            "cite": false,
            "optional": false
          }
        ]
      }
    ]
  },
  "entities": [
    {
      "id": "intro",
      "type": "Chapter",
      "fields": {
        "label": {
          "kind": "text",
          "value": "Introduction"
        },
        "content": {
          "kind": "body",
          "value": "Intro body."
        }
      }
    },
    {
      "id": "core-guide",
      "type": "Runbook",
      "fields": {
        "label": {
          "kind": "text",
          "value": "Core Guide"
        },
        "chapters": {
          "kind": "refs",
          "targets": [
            "intro"
          ]
        }
      }
    }
  ]
}
"#;
        assert_eq!(to_json(&export), expected);
    }

    #[test]
    fn optional_and_unrestricted_lists_are_omitted() {
        // A declaration with no compose targets, allowed values, or label
        // keeps those keys out of the JSON entirely.
        let source = r#"
schema "s" {
    type "A" { field "note" text optional }
}
entity "A" "a" { field "note" "x" }
"#;
        let export = super::super::build_export(&doc(&source));
        let json = to_json(&export);
        assert!(!json.contains("compose_targets"), "{json}");
        assert!(!json.contains("allowed_values"), "{json}");
        assert!(!json.contains("ref_targets"), "{json}");
        assert!(!json.contains("package"), "{json}");
        assert!(!json.contains("imports"), "{json}");
    }

    #[test]
    fn inline_values_keep_item_order_and_kinds() {
        let source = r#"
schema "s" {
    type "Page" {
        field "blocks" ref ["Note"] inline
    }
    type "Note" { field "content" body }
}
entity "Note" "n" { field "content" """Note body.""" }
entity "Page" "p" {
    field "blocks" [
        "n",
        prose {
            Authored prose.
        },
    ]
}
"#;
        let export = super::super::build_export(&doc(&source));
        let json = to_json(&export);
        let blocks = json.find(r#""blocks""#).expect("blocks value present");
        let ref_item = blocks + json[blocks..].find(r#""kind": "ref""#).expect("ref item");
        let target = blocks + json[blocks..].find(r#""target": "n""#).expect("target");
        let prose_item = blocks
            + json[blocks..]
                .find(r#""kind": "prose""#)
                .expect("prose item");
        let prose_value = blocks
            + json[blocks..]
                .find(r#""value": "Authored prose.""#)
                .expect("prose value");
        assert!(
            blocks < ref_item
                && ref_item < target
                && target < prose_item
                && prose_item < prose_value,
            "{json}"
        );
    }

    #[test]
    fn entity_provenance_is_emitted_when_present() {
        let source = r#"
package soul
import revelation.*
schema "s" {
    type "A" { field "note" text }
}
entity "A" "revelation.intro" { field "note" "x" }
"#;
        let export = super::super::build_export(&doc(&source));
        let json = to_json(&export);
        let expected = r#""id": "revelation.intro",
      "type": "A",
      "package": "soul",
      "imports": [
        "revelation.*"
      ],"#;
        assert!(json.contains(expected), "{json}");
    }
}
