# Lottery Ticket Generator CLI

Offline, configurable lottery ticket generator via CLI, written in **Rust**.

![Generated ticket sample](docs/images/app_result.png)

## Architecture

```
CLI (clap)
 ├── LotteryEngine   — Unique number generation via Fisher-Yates shuffle
 ├── PackageEngine   — Package grouping with round-robin distribution
 ├── TemplateEngine  — HTML rendering with Tera
 ├── PDF Engine      — PDF generation via carbonpdf (Chromium Headless)
 └── ExportEngine    — CSV / JSON export
```

## Stack

| Layer            | Technology          |
| ---------------- | ------------------- |
| Language         | Rust (edition 2024) |
| CLI              | clap (derive)       |
| HTML Templates   | tera                |
| PDF              | carbonpdf + Chrome  |
| Config           | TOML                |
| Serialization    | serde / serde_json  |
| CSV              | csv crate           |
| Random           | rand + thread_rng   |

## Usage

```bash
# Generate tickets from a config file
cargo run -- generate ./configs/lottery.toml

# Validate config without generating
cargo run -- validate ./configs/lottery.toml
```

## Configuration

Everything lives in a single TOML file. **Only 3 fields are required** (`from`, `to`, `numbers_per_ticket`) — everything else has sensible defaults or is auto-derived.

### Minimum required

```toml
[lottery]
from = 1
to = 50
numbers_per_ticket = 5
```

This generates 10 tickets (50 ÷ 5) with 5 numbers each, exports CSV + JSON + PDF to `./output`, uses classic template, letter paper.

### Full reference

```toml
[lottery]
from = 1                       # Required — range start
to = 50                        # Required — range end
numbers_per_ticket = 5         # Required — numbers per ticket
count = 10                     # Optional — default: auto-derived from range
padding = 2                    # Optional — default: digits of `to`

[packages]
count = 5                      # Optional — omit for flat distribution
tickets_per_package = 2        # Required if [packages] exists

[template]
file = "./src/templates/classic.html"   # Optional — default: ./src/templates/classic.html

[print]
page_size = "letter"           # Optional — default: "letter"
columns = 4                    # Optional — default: 4
rows = 5                       # Optional — default: 5
margin = 10                    # Optional — default: 10
gap = 5                        # Optional — default: 5

[output]
csv = true                     # Optional — default: true
json = true                    # Optional — default: true
pdf = true                     # Optional — default: true
directory = "./output"         # Optional — default: "./output"
```

### Automatic `count` resolution

The system determines the ticket count in this order:

1. `lottery.count` if explicitly set
2. `packages.count × tickets_per_package` if `[packages]` is defined
3. **Auto-derived from range**: `(to - from + 1) / numbers_per_ticket`

So `from=1, to=500, numbers_per_ticket=5` auto-generates 100 tickets using the full range.

### Multiple numbers per ticket

With `numbers_per_ticket = 5`, each ticket has 5 unique numbers. All numbers are globally unique across the entire generation (no repetitions).

```
Ticket 1:  01 · 14 · 23 · 37 · 42
Ticket 2:  02 · 07 · 12 · 17 · 33
...
```

### Without packages (minimal config)

Omit `[packages]` for flat distribution (all tickets in PKG-001):

```toml
[lottery]
from = 1
to = 20
count = 10
numbers_per_ticket = 2
```

### Count derived from packages

If `lottery.count` is omitted but `[packages]` is defined, the total is auto-calculated:

```toml
[lottery]
from = 1
to = 50
numbers_per_ticket = 5

[packages]
count = 10
tickets_per_package = 10       # → 100 tickets × 5 numbers = 500 unique
```

## Commands

### `generate`

Runs the full pipeline:

1. Loads and validates configuration
2. Generates unique numbers via **Fisher-Yates shuffle** (O(n), no infinite loops)
3. Groups into chunks of `numbers_per_ticket`
4. Assigns sequential ticket IDs
5. Groups into packages (PKG-001, PKG-002, …) if configured
6. Renders each ticket with HTML/CSS template
7. Exports CSV, JSON, and/or PDF as configured

### `validate`

Validates the configuration without generating anything:

- Range vs total number of required numbers
- Consistency between count and packages
- Template file existence
- Output directory creation

## Export formats

### CSV

```csv
ticket_id,number_1,number_2,number_3,number_4,number_5,package
001,01,14,23,37,42,PKG-001
```

### JSON

```json
[
  {
    "ticket_id": "001",
    "lottery_numbers": ["01", "14", "23", "37", "42"],
    "package": "PKG-001"
  }
]
```

## Testing

Run all unit tests with a single command:

```bash
cargo test
```

**46 tests** across all core modules, covering:

| Module | Tests | What's tested |
|--------|-------|---------------|
| `config.rs` | 16 | TOML parsing, defaults, count resolution (`effective_count`), padding, validation (`is_valid`), package derivation |
| `lottery_engine.rs` | 10 | Number generation, global uniqueness, per-ticket sorting, padding, range validation, panic on overflow |
| `package_engine.rs` | 5 | Round-robin assignment, sorting by first number, package counts (single + large), `total_tickets` |
| `ticket.rs` | 6 | Construction, `first_number`, `numbers_display` with various separators |
| `export_engine.rs` | 5 | CSV dynamic header, JSON format, empty input, auto-created directories |

All tests run in **~0.01s** with no external dependencies and no file pollution (temp directories for exports).

## Execution flow

```
Load Config → Generate Numbers → Shuffle (Fisher-Yates)
  → Chunk by numbers_per_ticket → Assign Packages (optional)
  → Render Templates → Generate PDFs → Export Files
```

## Project structure

```
LotteryGenerate/
├── configs/
│   └── lottery.toml
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── ticket.rs
│   ├── lottery_engine.rs
│   ├── package_engine.rs
│   ├── template_engine.rs
│   ├── pdf_engine.rs
│   ├── export_engine.rs
│   ├── templates/
│   │   └── classic.html
│   └── output/
├── Cargo.toml
└── README.md
```

## Roadmap

| Phase | Features |
|-------|----------|
| **MVP** | CLI, generation, packages, CSV, JSON, basic PDF ✅ |
| **Phase 2** | Advanced templates, print layouts, QR/barcodes |
| **Phase 3** | TUI (ratatui), previews, themes |
| **Phase 4** | Visual editor, advanced automation, industrial printing |

## Design principles

- **No random-looping**: generate the full range and shuffle — guarantees uniqueness without degradation near the limit.
- **PDFs on demand**: no permanent storage, only data + templates.
- **HTML/CSS as visual standard**: all rendering is based on HTML+CSS, not manual PDF drawing.
- **100% offline**: does not require an internet connection to run.
