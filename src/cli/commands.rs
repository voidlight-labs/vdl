use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Voidlight Definition Language compiler.
///
/// Validates schema documents and composes schema projects into Markdown.
#[derive(Parser)]
#[command(name = "vdl")]
#[command(about = "Voidlight Definition Language compiler")]
#[command(version = env!("CARGO_PKG_VERSION"))]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

// The graph output format lives with the graph domain and is re-exported so
// `commands::GraphFormat` keeps working for CLI consumers.
pub use crate::graph::GraphFormat;

#[derive(Subcommand)]
pub enum Commands {
    /// Validate VDL files and report errors with precise locations.
    ///
    /// A file or directory is loaded as a schema project: every `.vdl` file is
    /// merged, exactly one schema block is required, and IDs resolve across
    /// folders without a build manifest. Documents in the removed legacy
    /// (v0.1 fixed-type) form are rejected with a migration hint.
    Validate {
        /// Path to a .vdl file or directory containing .vdl files.
        path: String,
    },

    /// Compile a schema project through its `vdl.toml` manifest.
    ///
    /// Every registered Markdown target is rendered, validated, and only then
    /// written. A directory without a `vdl.toml` is an error, not a fallback.
    Compile {
        /// Project directory containing vdl.toml.
        path: String,
        /// Write one Markdown page per entity under entities/<package>/<full-id>.md.
        #[arg(long)]
        split_entities: bool,
    },

    /// Compose a schema document or project into one Markdown file.
    ///
    /// The input may be one `.vdl` file or a directory of project sources; a
    /// directory is merged exactly like `validate` and needs no manifest.
    /// Composition renders the root entity, its heading and body, then every
    /// collection marked `compose` in declared order.
    Compose {
        /// Path to one .vdl schema document or a project directory.
        path: String,
        /// Entity ID of the composition root.
        #[arg(long)]
        root: String,
        /// Output file path. Prints to stdout when omitted.
        #[arg(long)]
        out: Option<PathBuf>,
        /// How `cite`-flagged reference fields render: none, link, or short.
        #[arg(long)]
        cites: Option<String>,
    },

    /// Emit the project graph as JSON, Graphviz DOT, or a search index.
    ///
    /// The input may be one `.vdl` file or a directory of project sources,
    /// loaded exactly like `validate`. Nodes are entities in declaration
    /// order; edges are reference-field targets in authored order. No type or
    /// field name is known to the compiler: the graph is read entirely from
    /// the schema.
    Graph {
        /// Path to one .vdl schema document or a project directory.
        path: String,
        /// Output format: json, dot, or index.
        #[arg(long, value_enum, default_value_t = GraphFormat::Json)]
        format: GraphFormat,
        /// Restrict output to one entity and its one-hop neighborhood.
        #[arg(long)]
        root: Option<String>,
        /// Output file path. Prints to stdout when omitted.
        #[arg(long)]
        out: Option<PathBuf>,
    },

    /// Search entity content for a case-insensitive substring.
    ///
    /// Matches entity IDs, type names, heading labels, text fields, and body
    /// content; prints one line per matching entity in declaration order.
    Search {
        /// Case-insensitive substring to look for.
        query: String,
        /// Path to one .vdl schema document or a project directory.
        path: String,
    },

    /// Export a schema project as structured JSON for downstream consumers.
    ///
    /// The input may be one `.vdl` file or a directory of project sources,
    /// loaded exactly like `validate`. The output carries the declared schema
    /// (types, field kinds, and flags) and every entity with its supplied
    /// field values, in declaration order, so downstream consumers need
    /// neither Markdown rendering nor this compiler.
    Export {
        /// Path to one .vdl schema document or a project directory.
        path: String,
        /// Export only one entity and everything its composition renders.
        #[arg(long)]
        root: Option<String>,
        /// Output file path. Prints to stdout when omitted.
        #[arg(long)]
        out: Option<PathBuf>,
    },

    /// Report field population and reference health.
    ///
    /// For every declared type: how many entities exist and how many supply
    /// each field (gaps only appear on optional fields). Also lists entities
    /// no reference field points at.
    Stats {
        /// Path to one .vdl schema document or a project directory.
        path: String,
        /// Emit JSON instead of a text table.
        #[arg(long)]
        json: bool,
    },

    /// Rename an entity ID across a project's sources.
    ///
    /// Rewrites the entity's declaration, every reference to it, and exact
    /// `include <id>` directives. Without `--write` the command only prints
    /// the planned edits; the rewritten project is validated in memory and
    /// nothing is written unless it still validates.
    Rename {
        /// Existing entity ID to replace.
        old: String,
        /// New entity ID (must not exist yet).
        new: String,
        /// Path to one .vdl schema document or a project directory.
        path: String,
        /// Apply the rewrite. Without this flag the command only previews.
        #[arg(long)]
        write: bool,
    },
}
