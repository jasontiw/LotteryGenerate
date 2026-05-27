use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

/// Engine responsible for exporting tickets to CSV and JSON formats
pub struct ExportEngine {
    output_dir: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExportTicket {
    pub ticket_id: String,
    pub lottery_numbers: Vec<String>,
    pub package: String,
}

impl ExportEngine {
    pub fn new(output_dir: &PathBuf) -> Self {
        ExportEngine {
            output_dir: output_dir.clone(),
        }
    }

    fn ensure_dir(&self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.output_dir.exists() {
            std::fs::create_dir_all(&self.output_dir)?;
        }
        Ok(())
    }

    /// Export tickets to CSV with dynamic number columns
    pub fn export_csv(&self, tickets: &[crate::ticket::Ticket]) -> Result<(), Box<dyn std::error::Error>> {
        self.ensure_dir()?;

        let file_path = self.output_dir.join("tickets.csv");
        let file = File::create(file_path)?;
        let mut wtr = csv::Writer::from_writer(BufWriter::new(file));

        // Build dynamic header based on max number count
        let num_count = tickets
            .first()
            .map(|t| t.lottery_numbers.len())
            .unwrap_or(1);

        let mut header = vec!["ticket_id".to_string()];
        for i in 1..=num_count {
            header.push(format!("number_{}", i));
        }
        header.push("package".to_string());
        wtr.write_record(&header)?;

        // Write ticket data
        for ticket in tickets {
            let mut record = vec![ticket.ticket_id.clone()];
            record.extend(ticket.lottery_numbers.clone());
            record.push(ticket.package.clone());
            wtr.write_record(&record)?;
        }

        wtr.flush()?;
        Ok(())
    }

    /// Export tickets to JSON format
    pub fn export_json(&self, tickets: &[crate::ticket::Ticket]) -> Result<(), Box<dyn std::error::Error>> {
        self.ensure_dir()?;

        let file_path = self.output_dir.join("tickets.json");
        let file = File::create(file_path)?;
        let mut writer = BufWriter::new(file);

        let export_tickets: Vec<ExportTicket> = tickets
            .iter()
            .map(|t| ExportTicket {
                ticket_id: t.ticket_id.clone(),
                lottery_numbers: t.lottery_numbers.clone(),
                package: t.package.clone(),
            })
            .collect();

        serde_json::to_writer_pretty(&mut writer, &export_tickets)?;
        writer.flush()?;
        Ok(())
    }
}
