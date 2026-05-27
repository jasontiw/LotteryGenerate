use tera::{Context, Tera};
use std::fs;
use std::path::Path;

/// Engine responsible for rendering HTML templates with ticket data
pub struct TemplateEngine {
    tera: Tera,
}

impl TemplateEngine {
    /// Create a new TemplateEngine from a template file path
    pub fn new(template_path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let template_content = fs::read_to_string(template_path)?;

        let mut tera = Tera::default();
        tera.add_raw_template("ticket", &template_content)?;

        Ok(TemplateEngine { tera })
    }

    /// Render a single ticket using the template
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
