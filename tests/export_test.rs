//! End-to-end export coverage over the multi-file project fixture: the
//! entity count tracks the graph, output is deterministic across loads, and
//! `--root` narrows to the composition closure.

use std::path::Path;
use vdl::export::{self, json};
use vdl::graph::Graph;
use vdl::project;

const PROJECT: &str = "tests/fixtures/project";

fn load() -> vdl::project::SchemaProject {
    project::load_schema_project(Path::new(PROJECT)).expect("project fixture loads")
}

#[test]
fn export_entity_count_matches_graph_nodes() {
    let loaded = load();
    let graph = Graph::build(&loaded.doc);
    let data = export::build_export(&loaded.doc);
    assert_eq!(data.entities.len(), graph.nodes.len());
    assert_eq!(data.schema.types.len(), loaded.doc.schema.types.len());
}

#[test]
fn export_is_deterministic_across_loads() {
    let first = json::to_json(&export::build_export(&load().doc));
    let second = json::to_json(&export::build_export(&load().doc));
    assert_eq!(first, second);
    assert!(first.starts_with("{\n  \"generator\": {"), "{}", first);
}

#[test]
fn rooted_export_is_the_composition_closure_subset() {
    let loaded = load();
    let full = export::build_export(&loaded.doc);
    let rooted = export::build_export_rooted(&loaded.doc, "deploy").expect("root exists");

    // `deploy` composes `intro` and `deploy-steps` through its chapters
    // field; the ordinary see_also reference adds nothing.
    let ids = rooted
        .entities
        .iter()
        .map(|entity| entity.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ids, vec!["deploy-steps", "deploy", "intro"]);
    assert!(rooted.entities.len() < full.entities.len());

    let full_ids = full
        .entities
        .iter()
        .map(|entity| entity.id.as_str())
        .collect::<Vec<_>>();
    assert!(ids.iter().all(|id| full_ids.contains(id)));
}

#[test]
fn rooted_export_keeps_entity_values_intact() {
    use vdl::export::ExportValue;

    let loaded = load();
    let full = export::build_export(&loaded.doc);
    let rooted = export::build_export_rooted(&loaded.doc, "deploy").expect("root exists");

    let full_deploy = full
        .entities
        .iter()
        .find(|e| e.id == "deploy")
        .expect("deploy in full");
    let rooted_deploy = rooted
        .entities
        .iter()
        .find(|e| e.id == "deploy")
        .expect("deploy in rooted");
    assert_eq!(
        rooted_deploy
            .fields
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        full_deploy
            .fields
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        rooted_deploy.fields[1].1,
        ExportValue::Refs(vec!["intro".into(), "deploy-steps".into()])
    );
    // An inline field would keep its authored item kinds; the fixture's
    // see_also reference stays an ordinary refs value.
    assert_eq!(
        rooted_deploy.fields[2].1,
        ExportValue::Refs(vec!["intro".into()])
    );
}

#[test]
fn unknown_root_fails_with_the_graph_error_shape() {
    let loaded = load();
    let error = export::build_export_rooted(&loaded.doc, "nope").unwrap_err();
    assert!(
        error.to_string().contains("entity not found: \"nope\""),
        "{}",
        error
    );
}
