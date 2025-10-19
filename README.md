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

### SLO Checking

Check if a path meets a Service Level Objective (maximum latency):

```bash
gcheck slo --graph graph.json --from api --to db --max-latency 10
```

Output (when SLO is met):
```
SLO Check:
  Route: api → auth → db
  Actual Latency: 8ms
  Max Allowed: 10ms
  Status: ✓ PASS
  Bottleneck: api → auth (5ms)
```

Output (when SLO is violated):
```
SLO Check:
  Route: api → cache → db
  Actual Latency: 15ms
  Max Allowed: 10ms
  Status: ✗ FAIL
  Bottleneck: api → cache (12ms)
```

**Exit Codes:**
- Exit 0 if SLO is met
- Exit 3 if SLO is violated (path exists but too slow)
- Exit 2 if no path exists

### SLO Check with JSON

```bash
gcheck slo --graph graph.json --from api --to db --max-latency 10 --format json
```

Output:
```json
{
  "slo_met": true,
  "max_latency_ms": 10,
  "actual_latency_ms": 8,
  "path": {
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
}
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

- `0` - Success (path found, SLO met)
- `2` - No path exists between nodes
- `3` - SLO violated (path exists but exceeds max latency)
- `4` - Invalid input (bad file, invalid graph, missing node)

### Using Exit Codes in CI/CD

```bash
# Check if path meets SLO
gcheck slo -g graph.json -f api -t db --max-latency 100

case $? in
  0) echo "✓ SLO met" ;;
  2) echo "✗ No path - CRITICAL" ; exit 1 ;;
  3) echo "⚠ SLO violated - WARNING" ;;
  4) echo "✗ Invalid input" ; exit 1 ;;
esac
```
