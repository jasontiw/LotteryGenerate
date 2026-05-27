use carbonpdf::{PdfBuilder, PageSize};
use std::fs;
use std::path::Path;

/// Engine responsible for generating PDFs from HTML content
pub struct PdfEngine {
    page_size: String,
    columns: u32,
    rows: u32,
    margin: f64,
    gap: f64,
    timeout_seconds: u64,
}

impl PdfEngine {
    pub fn new(page_size: String, columns: u32, rows: u32, margin: f64, gap: f64) -> Self {
        PdfEngine {
            page_size,
            columns,
            rows,
            margin,
            gap,
            timeout_seconds: 120, // generous default for large ticket counts
        }
    }

    /// Build a complete HTML page with tickets paginated into groups of `columns × rows`.
    /// The CSS is injected once in the `<head>` — not repeated per ticket.
    fn build_page_html(&self, ticket_fragments: &[String], css: &str) -> String {
        let per_page = self.tickets_per_page() as usize;
        let mut pages_html = String::new();

        for chunk in ticket_fragments.chunks(per_page) {
            let tickets_html = chunk.join("\n");
            pages_html.push_str(&format!(
                r#"<div class="page">{tickets}</div>"#,
                tickets = tickets_html
            ));
        }

        format!(
            r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Lottery Tickets</title>
    <style>
        * {{ margin: 0; padding: 0; box-sizing: border-box; }}
        @page {{ margin: {margin}mm; }}
        .page {{
            display: grid;
            grid-template-columns: repeat({cols}, 1fr);
            grid-template-rows: repeat({rows}, auto);
            gap: {gap}mm;
            page-break-after: always;
            min-height: 100vh;
            align-content: start;
        }}
        .page:last-child {{
            page-break-after: avoid;
        }}
    </style>
    <style>
{css}
    </style>
</head>
<body>
    {pages}
</body>
</html>"#,
            margin = self.margin,
            cols = self.columns,
            rows = self.rows,
            gap = self.gap,
            pages = pages_html,
            css = css
        )
    }

    /// Generate a PDF with multiple tickets per page.
    /// `ticket_fragments` are individual ticket HTML (without `<style>` blocks).
    /// `css` is the shared stylesheet injected once in the page `<head>`.
    pub async fn generate_pdf(
        &self,
        ticket_fragments: &[String],
        css: &str,
        output_path: &Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let page_size_enum = match self.page_size.to_lowercase().as_str() {
            "letter" => PageSize::Letter,
            "a4" => PageSize::A4,
            _ => PageSize::Letter, // Default to letter
        };

        // Build complete page HTML with grid layout + shared CSS
        let page_html = self.build_page_html(ticket_fragments, css);

        // Generate PDF from the complete page
        let pdf = PdfBuilder::new()
            .html(&page_html)
            .page_size(page_size_enum)
            .margin_all(0.0) // Margins are handled by CSS
            .timeout(self.timeout_seconds)
            .build()
            .await?;

        // Write PDF to file
        fs::write(output_path, pdf)?;

        Ok(())
    }

    /// Calculate how many tickets fit on a page based on columns and rows
    pub fn tickets_per_page(&self) -> u32 {
        self.columns * self.rows
    }
}
