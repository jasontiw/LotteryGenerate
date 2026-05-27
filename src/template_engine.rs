use tera::{Context, Tera};
use std::fs;
use std::path::Path;

/// Engine responsible for rendering HTML templates with ticket data
pub struct TemplateEngine {
    tera: Tera,
    css: String,
}

/// Extract the `<style>...</style>` block from a template.
/// Returns (css, html_without_style).
fn extract_style(template: &str) -> (String, String) {
    let start_tag = "<style>";
    let end_tag = "</style>";

    if let Some(start) = template.find(start_tag) {
        let content_start = start + start_tag.len();
        if let Some(end) = template[content_start..].find(end_tag) {
            let css = template[content_start..content_start + end]
                .trim()
                .to_string();
            // Rebuild HTML: everything before <style> + everything after </style>
            let html: String = template[..start]
                .lines()
                .chain(template[content_start + end + end_tag.len()..].lines())
                .filter(|l| !l.trim().is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            return (css, html);
        }
    }
    // No <style> block found
    (String::new(), template.to_string())
}

impl TemplateEngine {
    /// Create a new TemplateEngine from a template file path.
    /// Extracts the CSS `<style>` block once; registers only the HTML as the Tera template.
    pub fn new(template_path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let template_content = fs::read_to_string(template_path)?;

        let (css, html_template) = extract_style(&template_content);

        let mut tera = Tera::default();
        tera.add_raw_template("ticket", &html_template)?;

        Ok(TemplateEngine { tera, css })
    }

    /// Return the extracted CSS (to be injected once in the page `<head>`).
    pub fn get_css(&self) -> &str {
        &self.css
    }

    /// Render a single ticket using the template (HTML only, no `<style>` block).
    pub fn render_ticket(&self, ticket: &crate::ticket::Ticket) -> Result<String, Box<dyn std::error::Error>> {
        let mut context = Context::new();
        context.insert("ticket_id", &ticket.ticket_id);
        context.insert("lottery_numbers", &ticket.lottery_numbers);
        context.insert("lottery_number", &ticket.numbers_display(" · "));
        context.insert("package", &ticket.package);
        context.insert("qr_code", &"" as &str);
        context.insert("barcode", &"" as &str);

        let rendered = self.tera.render("ticket", &context)?;
        Ok(rendered)
    }
}
