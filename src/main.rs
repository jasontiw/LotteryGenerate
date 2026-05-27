use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;

mod config;
mod export_engine;
mod lottery_engine;
mod package_engine;
mod pdf_engine;
mod template_engine;
mod ticket;

use crate::config::Config;
use crate::export_engine::ExportEngine;
use crate::lottery_engine::LotteryEngine;
use crate::package_engine::PackageEngine;
use crate::pdf_engine::PdfEngine;
use crate::template_engine::TemplateEngine;
use crate::ticket::Ticket;

#[derive(Parser)]
#[command(name = "lottery")]
#[command(about = "Lottery Ticket Generator CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate lottery tickets based on configuration file
    Generate {
        #[arg(value_name = "CONFIG_FILE")]
        config: PathBuf,
    },

    /// Validate a configuration file
    Validate {
        #[arg(value_name = "CONFIG_FILE")]
        config: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let cli = Cli::parse();

    match &cli.command {
        Commands::Generate { config } => generate_tickets(config).await?,
        Commands::Validate { config } => validate_config(config)?,
    }

    Ok(())
}

async fn generate_tickets(config_path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    println!("Loading configuration from: {}", config_path.display());

    let config_str = fs::read_to_string(config_path)?;
    let config: Config = toml::from_str(&config_str)?;

    let effective_count = config.lottery.effective_count(&config.packages);
    let effective_padding = config.lottery.effective_padding();

    println!("Configuration loaded successfully");
    println!(
        "Lottery range: {} to {} | tickets: {} ({}) | numbers per ticket: {} | padding: {}",
        config.lottery.from,
        config.lottery.to,
        effective_count,
        config.lottery.count_source(&config.packages),
        config.lottery.numbers_per_ticket,
        effective_padding,
    );

    if let Some(ref pkg) = config.packages {
        let tpp = pkg.effective_tickets_per_package(effective_count);
        if pkg.tickets_per_package.is_some() {
            println!("Packages: {} × {} tickets each", pkg.count, tpp);
        } else {
            println!("Packages: {} × {} tickets each (auto-derived)", pkg.count, tpp);
        }
    }

    // Validate
    if !config.lottery.is_valid(&config.packages) {
        let available = config.lottery.to - config.lottery.from + 1;
        let needed = effective_count * config.lottery.numbers_per_ticket;
        if available < config.lottery.numbers_per_ticket {
            return Err(format!(
                "Invalid configuration: range {}-{} has {} numbers, but each ticket requires {} numbers (numbers_per_ticket)",
                config.lottery.from, config.lottery.to, available,
                config.lottery.numbers_per_ticket,
            ).into());
        }
        return Err(format!(
            "Invalid configuration: need {} unique numbers ({} tickets × {} numbers each) but range {}-{} only has {} available",
            needed, effective_count, config.lottery.numbers_per_ticket,
            config.lottery.from, config.lottery.to, available
        ).into());
    }

    // Initialize engines
    let lottery_engine = LotteryEngine::new(
        config.lottery.from,
        config.lottery.to,
        effective_count,
        config.lottery.numbers_per_ticket,
        effective_padding,
    );

    let packages = config.packages.as_ref();

    let template_engine = TemplateEngine::new(&config.template.as_ref()
        .map_or_else(|| PathBuf::from("./src/templates/classic.html"), |t| t.file.clone()))?;

    let pdf_engine = PdfEngine::new(
        config.print.page_size.clone(),
        config.print.columns,
        config.print.rows,
        config.print.margin,
        config.print.gap,
    );

    let export_engine = ExportEngine::new(&config.output.directory);

    // Generate unique number groups
    let total_needed = (effective_count * config.lottery.numbers_per_ticket) as usize;
    println!(
        "Generating {} unique numbers for {} tickets...",
        total_needed, effective_count
    );
    let number_groups = lottery_engine.generate();
    println!(
        "Generated {} tickets with {} numbers each",
        number_groups.len(),
        config.lottery.numbers_per_ticket
    );

    // Create tickets with sequential IDs
    let id_width = effective_count.to_string().len().max(2);
    let mut tickets: Vec<Ticket> = Vec::new();
    for (i, group) in number_groups.into_iter().enumerate() {
        let ticket_id = format!("{:0width$}", i + 1, width = id_width);
        tickets.push(Ticket::new(group, String::new(), ticket_id));
    }

    // Assign packages if configured
    let packaged_tickets = if let Some(ref pkg) = packages {
        let tpp = pkg.effective_tickets_per_package(effective_count);
        let package_engine = PackageEngine::new(pkg.count, tpp);
        let total_expected = package_engine.total_tickets();
        if tickets.len() as u32 != total_expected {
            return Err(format!(
                "Mismatch: generated {} tickets but expected {} for package configuration",
                tickets.len(),
                total_expected
            )
            .into());
        }
        println!(
            "Assigning {} tickets to {} packages ({} per package)...",
            tickets.len(),
            pkg.count,
            tpp,
        );
        package_engine.assign_packages(tickets)
    } else {
        println!("No package configuration — using flat distribution");
        for ticket in &mut tickets {
            ticket.package = "PKG-001".to_string();
        }
        tickets
    };

    // Render to HTML
    println!("Rendering tickets to HTML templates...");
    let mut ticket_fragments: Vec<String> = Vec::new();
    for ticket in &packaged_tickets {
        let rendered = template_engine.render_ticket(ticket)?;
        ticket_fragments.push(rendered);
    }

    // Ensure output directory exists
    if !config.output.directory.exists() {
        fs::create_dir_all(&config.output.directory)?;
        println!(
            "Created output directory: {}",
            config.output.directory.display()
        );
    }

    // Export CSV
    if config.output.csv {
        println!("Exporting to CSV...");
        export_engine.export_csv(&packaged_tickets)?;
        println!("CSV export completed");
    }

    // Export JSON
    if config.output.json {
        println!("Exporting to JSON...");
        export_engine.export_json(&packaged_tickets)?;
        println!("JSON export completed");
    }

    // Generate PDF
    if config.output.pdf {
        println!("Generating PDF...");
        let pdf_path = config.output.directory.join("tickets.pdf");
        let css = template_engine.get_css();
        pdf_engine
            .generate_pdf(&ticket_fragments, css, &pdf_path)
            .await?;
        println!("PDF generation completed: {}", pdf_path.display());
    }

    println!("Lottery ticket generation completed successfully!");
    println!("Output files are in: {}", config.output.directory.display());

    Ok(())
}

fn validate_config(config_path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    println!("Validating configuration from: {}", config_path.display());

    let config_str = fs::read_to_string(config_path)?;
    let config: Config = toml::from_str(&config_str)?;

    let effective_count = config.lottery.effective_count(&config.packages);

    println!(
        "Range: {}–{} | tickets: {} ({}) | numbers/ticket: {} | padding: {}",
        config.lottery.from,
        config.lottery.to,
        effective_count,
        config.lottery.count_source(&config.packages),
        config.lottery.numbers_per_ticket,
        config.lottery.effective_padding(),
    );

    // Validate lottery configuration
    if !config.lottery.is_valid(&config.packages) {
        let available = config.lottery.to - config.lottery.from + 1;
        let needed = effective_count * config.lottery.numbers_per_ticket;
        if available < config.lottery.numbers_per_ticket {
            return Err(format!(
                "Invalid: range {}-{} has {} numbers, but each ticket needs {}",
                config.lottery.from, config.lottery.to, available,
                config.lottery.numbers_per_ticket,
            ).into());
        }
        return Err(format!(
            "Invalid: need {} unique numbers ({} tickets × {} each) but range {}-{} only has {}",
            needed, effective_count, config.lottery.numbers_per_ticket,
            config.lottery.from, config.lottery.to, available
        ).into());
    }

    // If packages are configured, validate they match count
    if let Some(ref pkg) = config.packages {
        if let Some(tpp) = pkg.tickets_per_package {
            let expected = pkg.count * tpp;
            if effective_count != expected {
                return Err(format!(
                    "Package mismatch: {} tickets can't fit into {} packages × {} per package = {}",
                    effective_count, pkg.count, tpp, expected
                ).into());
            }
        } else {
            // tickets_per_package will be derived — validate exact division
            if effective_count % pkg.count != 0 {
                return Err(format!(
                    "Package mismatch: {} tickets cannot be evenly divided into {} packages (remainder: {})",
                    effective_count, pkg.count, effective_count % pkg.count
                ).into());
            }
        }

        // Show resolved packages info
        let tpp = pkg.effective_tickets_per_package(effective_count);
        if pkg.tickets_per_package.is_some() {
            println!("Packages: {} × {} tickets each", pkg.count, tpp);
        } else {
            println!("Packages: {} × {} tickets each (auto-derived)", pkg.count, tpp);
        }
    }

    // Validate template file exists
    let template_path = config.template.as_ref()
        .map(|t| t.file.clone())
        .unwrap_or_else(|| PathBuf::from("./src/templates/classic.html"));
    if !template_path.exists() {
        return Err(format!("Template file not found: {}", template_path.display()).into());
    }

    // Validate output directory can be created
    let out_dir = &config.output.directory;
    if !out_dir.exists() {
        match fs::create_dir_all(out_dir) {
            Ok(_) => println!("Output directory can be created: {}", out_dir.display()),
            Err(e) => return Err(format!("Cannot create output directory: {}", e).into()),
        }
    }

    println!("Configuration validation passed!");
    Ok(())
}
