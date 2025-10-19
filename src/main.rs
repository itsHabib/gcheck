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

    /// Check if path meets SLO (Service Level Objective)
    Slo {
        /// Path to graph JSON file
        #[arg(short, long)]
        graph: String,

        /// Source node name
        #[arg(short, long)]
        from: String,

        /// Destination node name
        #[arg(short, long)]
        to: String,

        /// Maximum allowed latency in milliseconds
        #[arg(short, long)]
        max_latency: u32,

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
const EXIT_SLO_VIOLATED: i32 = 3;
const EXIT_INVALID_INPUT: i32 = 4;

fn main() {
    let cli = Cli::parse();

    let (result, exit_code) = match cli.command {
        Commands::Path {
            graph,
            from,
            to,
            format,
        } => (run_path(&graph, &from, &to, format), EXIT_SUCCESS),
        Commands::Slo {
            graph,
            from,
            to,
            max_latency,
            format,
        } => run_check_slo(&graph, &from, &to, max_latency, format),
    };

    match result {
        Ok(()) => process::exit(exit_code),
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

fn run_check_slo(
    graph_file: &str,
    from: &str,
    to: &str,
    max_latency: u32,
    format: OutputFormat,
) -> (Result<()>, i32) {
    // Load graph
    let graph = match graph::Graph::load_json(graph_file)
        .context(format!("Failed to load graph from {}", graph_file))
    {
        Ok(g) => g,
        Err(e) => return (Err(e), EXIT_INVALID_INPUT),
    };

    // Find shortest path
    let path = match graph
        .shortest_path(from, to)
        .context(format!("Failed to find path from {} to {}", from, to))
    {
        Ok(p) => p,
        Err(e) => return (Err(e), EXIT_NO_PATH),
    };

    // Check if SLO is met
    let slo_met = path.cost <= max_latency;
    let exit_code = if slo_met {
        EXIT_SUCCESS
    } else {
        EXIT_SLO_VIOLATED
    };

    // Output based on format
    let result = match format {
        OutputFormat::Text => {
            print_slo_text(&graph, &path, max_latency, slo_met);
            Ok(())
        }
        OutputFormat::Json => print_slo_json(&graph, &path, max_latency, slo_met),
    };

    (result, exit_code)
}

fn print_slo_text(graph: &graph::Graph, path: &path::Path, max_latency: u32, slo_met: bool) {
    println!("SLO Check:");
    println!("  Route: {}", graph.format_path(path));
    println!("  Actual Latency: {}ms", path.cost);
    println!("  Max Allowed: {}ms", max_latency);
    println!("  Status: {}", if slo_met { "✓ PASS" } else { "✗ FAIL" });

    if let Some(bottleneck) = &path.bottleneck {
        let from_name = &graph.to_name[bottleneck.from.0 as usize];
        let to_name = &graph.to_name[bottleneck.to.0 as usize];
        println!(
            "  Bottleneck: {} → {} ({}ms)",
            from_name, to_name, bottleneck.latency_ms
        );
    }
}

fn print_slo_json(
    graph: &graph::Graph,
    path: &path::Path,
    max_latency: u32,
    slo_met: bool,
) -> Result<()> {
    use serde_json::json;

    let path_output = graph.path_output(path);
    let output = json!({
        "slo_met": slo_met,
        "max_latency_ms": max_latency,
        "actual_latency_ms": path.cost,
        "path": path_output,
    });

    let json = serde_json::to_string_pretty(&output).context("Failed to serialize output to JSON")?;
    println!("{}", json);
    Ok(())
}
