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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ticket_new() {
        let nums = vec!["01".to_string(), "14".to_string(), "23".to_string()];
        let t = Ticket::new(nums.clone(), "PKG-001".to_string(), "001".to_string());
        assert_eq!(t.ticket_id, "001");
        assert_eq!(t.lottery_numbers, nums);
        assert_eq!(t.package, "PKG-001");
    }

    #[test]
    fn test_first_number() {
        let t = Ticket::new(
            vec!["07".to_string(), "01".to_string()],
            "PKG-001".to_string(),
            "001".to_string(),
        );
        assert_eq!(t.first_number(), "07");
    }

    #[test]
    fn test_first_number_empty() {
        let t = Ticket::new(vec![], "PKG-001".to_string(), "001".to_string());
        assert_eq!(t.first_number(), "");
    }

    #[test]
    fn test_numbers_display_default_separator() {
        let nums = vec!["01".to_string(), "14".to_string(), "23".to_string()];
        let t = Ticket::new(nums, "PKG-001".to_string(), "001".to_string());
        assert_eq!(t.numbers_display(" · "), "01 · 14 · 23");
    }

    #[test]
    fn test_numbers_display_custom_separator() {
        let nums = vec!["01".to_string(), "02".to_string()];
        let t = Ticket::new(nums, "PKG-001".to_string(), "001".to_string());
        assert_eq!(t.numbers_display(", "), "01, 02");
    }

    #[test]
    fn test_numbers_display_single() {
        let nums = vec!["42".to_string()];
        let t = Ticket::new(nums, "PKG-001".to_string(), "001".to_string());
        assert_eq!(t.numbers_display(" · "), "42");
    }
}
