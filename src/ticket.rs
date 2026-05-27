use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ticket {
    pub ticket_id: String,
    pub lottery_numbers: Vec<String>,
    pub package: String,
}

impl Ticket {
    pub fn new(lottery_numbers: Vec<String>, package: String, ticket_id: String) -> Self {
        Ticket {
            ticket_id,
            lottery_numbers,
            package,
        }
    }

    /// First number (convenience for sorting / display)
    pub fn first_number(&self) -> &str {
        self.lottery_numbers
            .first()
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    /// Numbers joined for display (e.g. "01 · 14 · 23 · 37 · 42 · 45")
    pub fn numbers_display(&self, separator: &str) -> String {
        self.lottery_numbers.join(separator)
    }
}
