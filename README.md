# Graph Check - gcheck

**Graph path analysis and simulation tool**

`gcheck` is a command-line tool for analyzing network graphs and finding optimal paths between nodes.

## Features

- 🚀 **Fast shortest path finding** using Dijkstra's algorithm
- 🔍 **Bottleneck detection** - identify the slowest edge on any path
- 📊 **Multiple output formats** - human-readable text or JSON for scripting
- ✅ **Graph validation** - catches invalid edges, self-loops, and missing nodes
- 🎯 **Exit codes** - proper error codes for CI/CD integration

## Installation

### From Source

```bash
git clone <repository-url>
cd gopt
cargo build --release
```

The binary will be at `target/release/gcheck`

## Usage

### Basic Path Analysis

Find the shortest path between two nodes:

```bash
gcheck path --graph graph.json --from api --to db
```

Output:
```
Shortest Path:
  Route: api → auth → db
  Total Cost: 8ms
  Bottleneck: api → auth (5ms)
```

### JSON Output

Get structured JSON output for scripting:

```bash
gcheck path --graph graph.json --from api --to db --format json
```

Output:
```json
{
  "from": "api",
  "to": "db",
  "path": ["api", "auth", "db"],
  "total_latency_ms": 8,
  "bottleneck": {
    "from": "api",
    "to": "auth",
    "latency_ms": 5
  }
}
```

### Short Flags

```bash
gcheck path -g graph.json -f api -t db
```

## Input Format

`gcheck` reads directed graphs in JSON format:

```json
{
  "nodes": ["api", "auth", "db", "cache"],
  "edges": [
    { "from": "api", "to": "auth", "latency_ms": 5.2 },
    { "from": "auth", "to": "db", "latency_ms": 3.1 },
    { "from": "api", "to": "cache", "latency_ms": 7.4 },
    { "from": "cache", "to": "db", "latency_ms": 2.3 }
  ]
}
```

### Field Descriptions

- `nodes` - Array of unique node names (strings)
- `edges` - Array of directed edges with:
  - `from` - Source node name
  - `to` - Destination node name  
  - `latency_ms` - Edge weight in milliseconds (float)

## Exit Codes

`gcheck` uses standard exit codes for automation:

- `0` - Success, path found
- `2` - No path exists between nodes
- `4` - Invalid input (bad file, invalid graph, missing node)
