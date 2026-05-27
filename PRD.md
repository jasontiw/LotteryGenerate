# PRD — Lottery Ticket Generator CLI

## 1. Resumen del Proyecto

### Nombre provisional

`lottery-generator`

---

## Objetivo

Construir una aplicación CLI/TUI en Rust capaz de:

* generar boletas de lotería únicas
* evitar duplicados completamente
* organizar boletas en paquetes
* exportar datos estructurados
* generar PDFs imprimibles
* usar templates HTML/CSS personalizables
* optimizar distribución de múltiples boletas por página
* funcionar completamente offline

---

# 2. Objetivos Funcionales

El sistema debe permitir:

1. Generar boletas aleatorias únicas
2. Configurar rangos numéricos
3. Organizar boletas en paquetes
4. Exportar resultados
5. Renderizar boletas usando templates HTML/CSS
6. Generar PDFs listos para impresión
7. Soportar layouts de múltiples boletas por hoja
8. Operar desde línea de comandos
9. Tener una futura TUI (Terminal UI)

---

# 3. Alcance Inicial (MVP)

El MVP incluirá:

* generación de boletas
* validación de unicidad
* paquetes
* exportación CSV/JSON
* templates HTML/CSS
* generación PDF
* layout múltiple por página
* configuración vía TOML
* CLI básica

---

# 4. Fuera de Alcance Inicial

No incluir inicialmente:

* multiusuario
* autenticación
* cloud
* sincronización online
* base de datos compleja
* editor visual drag-and-drop
* APIs públicas
* pagos
* panel web

---

# 5. Requerimientos Funcionales

---

# 5.1 Generación de Boletas

El sistema debe generar boletas aleatorias únicas dentro de un rango configurable.

---

## Inputs

| Campo   | Tipo   | Ejemplo |
| ------- | ------ | ------- |
| from    | number | 1       |
| to      | number | 9999    |
| count   | number | 5000    |
| padding | number | 4       |

---

## Resultado esperado

```text
0001
0045
1200
9877
```

---

# 5.2 Restricciones de Unicidad

El sistema DEBE garantizar:

* ninguna boleta duplicada
* ningún número repetido
* consistencia entre paquetes

---

## Validación máxima

La cantidad solicitada no puede superar el total disponible del rango.

Ejemplo:

```text
Rango:
0001–9999
```

Máximo permitido:

9999

boletas únicas.

---

# 5.3 Algoritmo de Generación

El sistema utilizará:

# Fisher-Yates Shuffle

Proceso:

1. Crear secuencia completa
2. Mezclar aleatoriamente
3. Tomar N elementos

---

## Complejidad esperada

O(n)

---

## Justificación

Evita:

* loops infinitos
* colisiones excesivas
* degradación de performance

---

# 5.4 Organización por Paquetes

El sistema debe permitir agrupar boletas automáticamente.

---

## Inputs

| Campo               | Ejemplo |
| ------------------- | ------- |
| packages            | 50      |
| tickets_per_package | 100     |

---

## Resultado

```text
Package 1:
0001
0045
1200

Package 2:
0555
0666
0777
```

---

# 5.5 IDs Únicos

Cada boleta debe poseer:

* UUID interno
* número visible de lotería

---

## Ejemplo

```json
{
  "ticket_id": "uuid",
  "lottery_number": "0421"
}
```

---

# 5.6 Exportación

El sistema debe soportar:

| Formato | Obligatorio |
| ------- | ----------- |
| CSV     | Sí          |
| JSON    | Sí          |
| PDF     | Sí          |
| XLSX    | Futuro      |

---

# 5.7 Exportación CSV

Ejemplo:

```csv
ticket_id,lottery_number,package
uuid1,0045,PKG-001
```

---

# 5.8 Exportación JSON

Ejemplo:

```json
{
  "tickets": []
}
```

---

# 5.9 Generación PDF

El sistema debe generar PDFs imprimibles usando templates HTML/CSS.

---

# 5.10 Templates HTML/CSS

Los templates serán editables directamente.

---

## Variables soportadas

| Variable             | Descripción      |
| -------------------- | ---------------- |
| `{{ticket_id}}`      | UUID             |
| `{{lottery_number}}` | Número visible   |
| `{{package}}`        | Nombre paquete   |
| `{{qr_code}}`        | QR opcional      |
| `{{barcode}}`        | Barcode opcional |

---

## Ejemplo HTML

```html
<div class="ticket">
  <div class="number">
    {{ lottery_number }}
  </div>
</div>
```

---

## Ejemplo CSS

```css
.ticket {
  width: 45mm;
  height: 20mm;
}
```

---

# 5.11 Layout de Impresión

El sistema debe permitir múltiples boletas por hoja.

---

## Configuración

| Campo     | Ejemplo |
| --------- | ------- |
| page_size | letter  |
| columns   | 2       |
| rows      | 4       |
| margin    | 10      |
| gap       | 5       |

---

## Resultado

```text
8 boletas por página
```

---

# 5.12 Tipos de Impresión

Debe soportar:

* Carta
* A4
* Térmica
* Tamaños personalizados

---

# 5.13 CLI

El sistema operará principalmente vía CLI.

---

## Ejemplo

```bash
lottery generate config.toml
```

---

# 5.14 TUI (Futuro)

El sistema podrá incluir una TUI interactiva.

Ejemplo conceptual:

```text
┌──────────────────────────┐
│ Lottery Generator        │
├──────────────────────────┤
│ Range:     0001-9999     │
│ Tickets:   5000          │
│ Packages:  50            │
├──────────────────────────┤
│ [ Generate ]             │
└──────────────────────────┘
```

---

# 6. Configuración del Sistema

La configuración principal utilizará TOML.

---

# Ejemplo

```toml
[lottery]
from = 1
to = 9999
count = 5000
padding = 4

[packages]
count = 50
tickets_per_package = 100

[template]
file = "./templates/classic.html"

[print]
page_size = "letter"
columns = 2
rows = 4
margin = 10
gap = 5

[output]
csv = true
json = true
pdf = true
directory = "./output"
```

---

# 7. Arquitectura Técnica

---

# 7.1 Stack Tecnológico

| Capa          | Tecnología        |
| ------------- | ----------------- |
| Lenguaje      | Rust              |
| CLI           | clap              |
| TUI           | ratatui           |
| Templates     | tera              |
| Configuración | TOML              |
| Random        | rand              |
| Serialización | serde             |
| CSV           | csv crate         |
| PDF           | Chromium Headless |
| UUIDs         | uuid crate        |

---

# 7.2 Arquitectura Modular

```text
CLI
 ├── Lottery Engine
 ├── Package Engine
 ├── Template Engine
 ├── PDF Engine
 ├── Export Engine
 └── Print Layout Engine
```

---

# 7.3 Lottery Engine

Responsable de:

* generación aleatoria
* unicidad
* validaciones
* shuffle

---

# 7.4 Package Engine

Responsable de:

* distribución
* agrupación
* ordenamiento

---

# 7.5 Template Engine

Responsable de:

* render HTML
* inyección variables
* CSS

---

# 7.6 PDF Engine

Responsable de:

* renderización PDF
* impresión
* layouts

---

# 7.7 Export Engine

Responsable de:

* CSV
* JSON
* ZIP
* futuros formatos

---

# 8. Estructura del Proyecto

```text
project/
├── configs/
├── templates/
├── output/
├── src/
│
├── Cargo.toml
└── README.md
```

---

# 9. Estructura de Templates

```text
templates/
├── classic.html
├── modern.html
├── thermal.html
└── styles/
```

---

# 10. Flujo de Ejecución

```text
Load Config
    ↓
Generate Numbers
    ↓
Shuffle
    ↓
Validate Uniqueness
    ↓
Assign Packages
    ↓
Render Templates
    ↓
Generate PDFs
    ↓
Export Files
```

---

# 11. Performance Esperada

El sistema debe poder:

* generar miles de boletas rápidamente
* renderizar PDFs masivos
* operar offline
* consumir poca memoria

---

# 12. Consideraciones Técnicas Importantes

---

# 12.1 No usar random-looping

NO usar:

```rust
loop {
  random()
}
```

Porque degrada performance cerca del límite.

---

# 12.2 Usar generación determinística + shuffle

Esto garantiza:

* velocidad
* unicidad
* estabilidad

---

# 12.3 PDFs bajo demanda

NO almacenar PDFs permanentemente.

Guardar solamente:

* configuración
* datos
* templates

---

# 12.4 HTML/CSS como estándar visual

El render visual debe basarse completamente en:

* HTML
* CSS

No en dibujo manual PDF.

---

# 13. Roadmap

---

# Fase 1 — MVP

* CLI
* generación
* paquetes
* CSV
* JSON
* PDF básico

---

# Fase 2

* templates avanzados
* layouts impresión
* QR/barcodes

---

# Fase 3

* TUI
* previews
* themes

---

# Fase 4

* editor visual
* automatización avanzada
* impresión industrial

---

# 14. Riesgos Técnicos

| Riesgo              | Mitigación      |
| ------------------- | --------------- |
| demasiadas boletas  | validar límites |
| PDFs pesados        | render paginado |
| templates inválidos | validación HTML |
| consumo memoria     | streams/chunks  |

---

# 15. Resultado Esperado

El sistema final debe ser:

* rápido
* portable
* offline
* configurable
* automatizable
* imprimible
* extensible
* profesional

---

# 16. Comando Objetivo Final

```bash
lottery generate ./configs/lottery.toml
```

---

# 17. Resultado Esperado del Comando

```text
output/
├── tickets.csv
├── tickets.json
├── tickets.pdf
└── packages/
```
