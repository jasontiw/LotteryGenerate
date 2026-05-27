# Lottery Ticket Generator CLI

Generador de boletas de lotería único, offline y configurable vía CLI, escrito en **Rust**.

## Arquitectura

```
CLI (clap)
 ├── LotteryEngine   — Generación única vía Fisher-Yates shuffle (con múltiples números por boleta)
 ├── PackageEngine   — Agrupación en paquetes con distribución round-robin
 ├── TemplateEngine  — Render HTML con Tera
 ├── PDF Engine      — Generación PDF via carbonpdf (Chromium Headless)
 └── ExportEngine    — Exportación CSV / JSON
```

## Stack

| Capa            | Tecnología         |
| --------------- | ------------------ |
| Lenguaje        | Rust (edition 2024)|
| CLI             | clap (derive)      |
| Templates HTML  | tera               |
| PDF             | carbonpdf + Chrome |
| Config          | TOML               |
| Serialización   | serde / serde_json |
| CSV             | csv crate          |
| UUIDs           | uuid v4            |
| Random          | rand + thread_rng  |

## Uso

```bash
# Generar boletas desde una configuración
cargo run -- generate ./configs/lottery.toml

# Validar configuración sin generar
cargo run -- validate ./configs/lottery.toml
```

## Configuración

Todo se define en un solo archivo TOML. **Solo 3 campos son obligatorios** (`from`, `to`, `numbers_per_ticket`) — todo lo demás tiene defaults o se auto-deriva.

### Mínimo necesario

```toml
[lottery]
from = 1
to = 50
numbers_per_ticket = 5
```

Esto solo genera 10 boletas (50 ÷ 5) con 5 números cada una, exporta CSV + JSON + PDF a `./output`, template classic, print letter.

### Parámetros completos

```toml
[lottery]
from = 1                       # Requerido — inicio del rango numérico
to = 50                        # Requerido — fin del rango
numbers_per_ticket = 5         # Requerido — cuántos números por boleta
count = 10                     # Opcional — default: auto-derivado del rango
padding = 2                    # Opcional — default: dígitos de `to`

[packages]
count = 5                      # Opcional — si se omite, flat distribution
tickets_per_package = 2        # Requerido si [packages] existe

[template]
file = "./src/templates/classic.html"   # Opcional — default: ./src/templates/classic.html

[print]
page_size = "letter"           # Opcional — default: "letter"
columns = 4                    # Opcional — default: 4
rows = 5                       # Opcional — default: 5
margin = 10                    # Opcional — default: 10
gap = 5                        # Opcional — default: 5

[output]
csv = true                     # Opcional — default: true
json = true                    # Opcional — default: true
pdf = true                     # Opcional — default: true
directory = "./output"         # Opcional — default: "./output"
```

### Resolución automática de `count`

El sistema determina la cantidad de boletas en este orden:

1. `lottery.count` si está definido
2. `packages.count × tickets_per_package` si existe `[packages]`
3. **Auto-derivado del rango**: `(to - from + 1) / numbers_per_ticket`

Así que `from=1, to=500, numbers_per_ticket=5` genera automáticamente 100 boletas usando todo el rango.

### Múltiples números por boleta

Con `numbers_per_ticket = 5`, cada boleta tiene 5 números únicos. Todos los números son únicos entre sí en toda la generación (sin repeticiones).

```
Boleta 1:  01 · 14 · 23 · 37 · 42
Boleta 2:  02 · 07 · 12 · 17 · 33
...
```

### Sin paquetes (config mínima)

Si omitís `[packages]`, las boletas se generan planas (todas en PKG-001). Esto permite configuraciones mínimas:

```toml
[lottery]
from = 1
to = 20
count = 10
numbers_per_ticket = 2
```

### Count derivado de packages

Si omitís `lottery.count` pero definís `[packages]`, el total se calcula automáticamente:

```toml
[lottery]
from = 1
to = 50
numbers_per_ticket = 5

[packages]
count = 10
tickets_per_package = 10       # → 100 boletas × 5 números = 500 únicos
```

## Comandos

### `generate`

Ejecuta el pipeline completo:

1. Carga y valida la configuración
2. Genera números únicos usando **Fisher-Yates shuffle** (O(n), sin loops infinitos)
3. Agrupa de a `numbers_per_ticket` por boleta
4. Asigna UUID v4 a cada boleta
5. Agrupa en paquetes (PKG-001, PKG-002, …) si está configurado
6. Renderiza cada boleta con el template HTML/CSS
7. Exporta CSV, JSON y/o PDF según lo configurado

### `validate`

Valida la configuración sin generar nada:

- Rango vs cantidad total de números necesarios
- Coherencia entre count y packages
- Existencia del template
- Creación del directorio de salida

## Formatos de exportación

### CSV

```csv
ticket_id,number_1,number_2,number_3,number_4,number_5,package
uuid-abc,01,14,23,37,42,PKG-001
```

### JSON

```json
[
  {
    "ticket_id": "uuid-abc",
    "lottery_numbers": ["01", "14", "23", "37", "42"],
    "package": "PKG-001"
  }
]
```

## Flujo de ejecución

```
Load Config → Generate Numbers → Shuffle (Fisher-Yates)
  → Chunk by numbers_per_ticket → Assign Packages (optional)
  → Render Templates → Generate PDFs → Export Files
```

## Estructura del proyecto

```
LotteryGenerate/
├── configs/
│   ├── lottery.toml
│   ├── minimal.toml
│   └── derived.toml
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

| Fase | Features |
|------|----------|
| **MVP** | CLI, generación, paquetes, CSV, JSON, PDF básico ✅ |
| **Fase 2** | Templates avanzados, layouts de impresión, QR/barcodes |
| **Fase 3** | TUI (ratatui), previews, themes |
| **Fase 4** | Editor visual, automatización avanzada, impresión industrial |

## Principios de diseño

- **Sin random-looping**: se genera el rango completo y se hace shuffle — garantiza unicidad sin degradación cerca del límite.
- **PDFs bajo demanda**: no se almacenan permanentemente, solo datos + templates.
- **HTML/CSS como estándar visual**: todo el render se basa en HTML+CSS, no en dibujo manual de PDF.
- **100% offline**: no requiere conexión a internet para funcionar.
