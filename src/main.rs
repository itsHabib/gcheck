mod error;
mod graph;
mod io;
mod path;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use std::process;

/// Graph path analyzer - find shortest paths and bottlenecks in network graphs
#[derive(Parser)]
#[command(name = "gcheck")]
#[command(about = "Graph path analysis and simulation tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Find shortest path between two nodes
    Path {
        /// Path to graph JSON file
        #[arg(short, long)]
        graph: String,

        /// Source node name
        #[arg(short, long)]
        from: String,

        /// Destination node name
        #[arg(short, long)]
        to: String,

        /// Output format
        #[arg(long, value_enum, default_value = "text")]
        format: OutputFormat,
    },
}

#[derive(Clone, ValueEnum)]
enum OutputFormat {
    /// Human-readable text output
    Text,
    /// JSON output for scripting
    Json,
}

// Exit codes from spec
const EXIT_SUCCESS: i32 = 0;
const EXIT_NO_PATH: i32 = 2;
const EXIT_INVALID_INPUT: i32 = 4;

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Path {
            graph,
            from,
            to,
            format,
        } => run_path(&graph, &from, &to, format),
    };

    match result {
        Ok(()) => process::exit(EXIT_SUCCESS),
        Err(e) => {
            eprintln!("Error: {:#}", e);

            // Determine exit code based on error type
            let exit_code = if e.to_string().contains("No path")
                || e.to_string().contains("PathNotFound")
            {
                EXIT_NO_PATH
            } else {
                EXIT_INVALID_INPUT
            };

            process::exit(exit_code);
        }
    }
}

fn run_path(graph_file: &str, from: &str, to: &str, format: OutputFormat) -> Result<()> {
    // Load graph
    let graph = graph::Graph::load_json(graph_file)
        .context(format!("Failed to load graph from {}", graph_file))?;

    // Find shortest path
    let path = graph
        .shortest_path(from, to)
        .context(format!("Failed to find path from {} to {}", from, to))?;

    // Output based on format
    match format {
        OutputFormat::Text => print_text(&graph, &path),
        OutputFormat::Json => print_json(&graph, &path)?,
    }

    Ok(())
}

fn print_text(graph: &graph::Graph, path: &path::Path) {
    println!("Shortest Path:");
    println!("  Route: {}", graph.format_path(path));
    println!("  Total Cost: {}ms", path.cost);

    if let Some(bottleneck) = &path.bottleneck {
        let from_name = &graph.to_name[bottleneck.from.0 as usize];
        let to_name = &graph.to_name[bottleneck.to.0 as usize];
        println!(
            "  Bottleneck: {} → {} ({}ms)",
            from_name, to_name, bottleneck.latency_ms
        );
    }
}

fn print_json(graph: &graph::Graph, path: &path::Path) -> Result<()> {
    let output = graph.path_output(path);
    let json =
        serde_json::to_string_pretty(&output).context("Failed to serialize output to JSON")?;
    println!("{}", json);
    Ok(())
}
