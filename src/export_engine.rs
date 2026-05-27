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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ticket::Ticket;


    fn make_tickets() -> Vec<Ticket> {
        vec![
            Ticket::new(
                vec!["01".to_string(), "14".to_string(), "23".to_string()],
                "PKG-001".to_string(),
                "001".to_string(),
            ),
            Ticket::new(
                vec!["02".to_string(), "07".to_string(), "33".to_string()],
                "PKG-001".to_string(),
                "002".to_string(),
            ),
            Ticket::new(
                vec!["05".to_string(), "12".to_string(), "42".to_string()],
                "PKG-002".to_string(),
                "003".to_string(),
            ),
        ]
    }

    #[test]
    fn test_export_csv_format() {
        let dir = tempfile::tempdir().expect("temp dir");
        let engine = ExportEngine::new(&dir.path().join("out"));
        let tickets = make_tickets();
        engine.export_csv(&tickets).expect("CSV export");

        let csv_path = dir.path().join("out").join("tickets.csv");
        assert!(csv_path.exists(), "CSV file should exist");

        let content = std::fs::read_to_string(csv_path).expect("read CSV");
        assert!(content.contains("ticket_id,number_1,number_2,number_3,package"), "Header");
        assert!(content.contains("001,01,14,23,PKG-001"), "Ticket 001");
        assert!(content.contains("002,02,07,33,PKG-001"), "Ticket 002");
        assert!(content.contains("003,05,12,42,PKG-002"), "Ticket 003");
    }

    #[test]
    fn test_export_csv_dynamic_header() {
        let dir = tempfile::tempdir().expect("temp dir");
        let engine = ExportEngine::new(&dir.path().join("out"));

        // Tickets with 2 numbers
        let tickets = vec![
            Ticket::new(
                vec!["01".to_string(), "02".to_string()],
                "PKG-001".to_string(),
                "001".to_string(),
            ),
        ];
        engine.export_csv(&tickets).expect("CSV export");
        let csv_path = dir.path().join("out").join("tickets.csv");
        let content = std::fs::read_to_string(csv_path).expect("read CSV");
        assert!(content.contains("number_1,number_2"), "Should have 2 number columns");
        assert!(!content.contains("number_3"), "Should NOT have number_3");
    }

    #[test]
    fn test_export_json_format() {
        let dir = tempfile::tempdir().expect("temp dir");
        let engine = ExportEngine::new(&dir.path().join("out"));
        let tickets = make_tickets();
        engine.export_json(&tickets).expect("JSON export");

        let json_path = dir.path().join("out").join("tickets.json");
        assert!(json_path.exists(), "JSON file should exist");

        let content = std::fs::read_to_string(json_path).expect("read JSON");
        let parsed: Vec<ExportTicket> = serde_json::from_str(&content).expect("valid JSON");
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].ticket_id, "001");
        assert_eq!(parsed[0].lottery_numbers, vec!["01", "14", "23"]);
        assert_eq!(parsed[0].package, "PKG-001");
        assert_eq!(parsed[2].package, "PKG-002");
    }

    #[test]
    fn test_export_json_empty() {
        let dir = tempfile::tempdir().expect("temp dir");
        let engine = ExportEngine::new(&dir.path().join("out"));
        engine.export_json(&[]).expect("JSON export empty");

        let json_path = dir.path().join("out").join("tickets.json");
        let content = std::fs::read_to_string(json_path).expect("read JSON");
        assert_eq!(content.trim(), "[]", "Empty array for no tickets");
    }

    #[test]
    fn test_export_creates_directory() {
        let dir = tempfile::tempdir().expect("temp dir");
        let nested = dir.path().join("deeply").join("nested").join("out");
        assert!(!nested.exists(), "Dir should not exist yet");
        let engine = ExportEngine::new(&nested);
        let tickets = make_tickets();
        engine.export_csv(&tickets).expect("CSV export creates dir");
        assert!(nested.exists(), "Should create nested directory");
    }
}
