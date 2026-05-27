use rand::seq::SliceRandom;
use rand::thread_rng;
use std::fmt;

/// Generates unique lottery numbers within a specified range using Fisher-Yates shuffle.
///
/// Each ticket gets `numbers_per_ticket` unique numbers. All numbers across all tickets
/// are guaranteed unique (no repeats between tickets either).
pub struct LotteryEngine {
    from: u32,
    to: u32,
    count: u32,
    numbers_per_ticket: u32,
    padding: usize,
}

impl LotteryEngine {
    pub fn new(from: u32, to: u32, count: u32, numbers_per_ticket: u32, padding: usize) -> Self {
        let available = to - from + 1;
        let needed = count * numbers_per_ticket;
        if needed > available {
            panic!(
                "Requested {} numbers ({} tickets × {} numbers each) exceeds available range of {} ({} to {})",
                needed, count, numbers_per_ticket, available, from, to
            );
        }

        LotteryEngine {
            from,
            to,
            count,
            numbers_per_ticket,
            padding,
        }
    }

    /// Generate all tickets, each with `numbers_per_ticket` unique numbers.
    ///
    /// Returns `Vec<Vec<String>>` — one inner vec per ticket.
    pub fn generate(&self) -> Vec<Vec<String>> {
        let total_needed = (self.count * self.numbers_per_ticket) as usize;

        // Create full sequence and shuffle
        let mut numbers: Vec<u32> = (self.from..=self.to).collect();
        numbers.shuffle(&mut thread_rng());

        // Take the first N and format with padding
        let formatted: Vec<String> = numbers[..total_needed]
            .iter()
            .map(|n| format!("{:0width$}", n, width = self.padding))
            .collect();

        // Chunk into groups of numbers_per_ticket, sort each group ascending
        formatted
            .chunks(self.numbers_per_ticket as usize)
            .map(|chunk| {
                let mut sorted = chunk.to_vec();
                sorted.sort();
                sorted
            })
            .collect()
    }
}

impl fmt::Display for LotteryEngine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "LotteryEngine {{ range: {}->{}, tickets: {}, numbers_per_ticket: {}, padding: {} }}",
            self.from, self.to, self.count, self.numbers_per_ticket, self.padding
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_correct_count() {
        let engine = LotteryEngine::new(1, 50, 5, 6, 2);
        let tickets = engine.generate();
        assert_eq!(tickets.len(), 5);
    }

    #[test]
    fn test_generate_correct_numbers_per_ticket() {
        let engine = LotteryEngine::new(1, 30, 5, 6, 2);
        let tickets = engine.generate();
        for ticket in &tickets {
            assert_eq!(ticket.len(), 6, "Each ticket must have 6 numbers");
        }
    }

    #[test]
    fn test_generate_all_unique() {
        let engine = LotteryEngine::new(1, 100, 10, 5, 2);
        let tickets = engine.generate();

        // Collect all numbers in one big set
        let total_numbers: Vec<&String> = tickets.iter().flatten().collect();
        let unique: std::collections::HashSet<&String> = total_numbers.iter().copied().collect();
        assert_eq!(unique.len(), total_numbers.len(), "All numbers must be unique across all tickets");
    }

    #[test]
    fn test_generate_each_ticket_sorted() {
        let engine = LotteryEngine::new(1, 50, 5, 4, 2);
        let tickets = engine.generate();
        for ticket in &tickets {
            let mut sorted = ticket.clone();
            sorted.sort();
            assert_eq!(ticket, &sorted, "Each ticket's numbers must be sorted ascending");
        }
    }

    #[test]
    fn test_generate_padding() {
        let engine = LotteryEngine::new(1, 9, 3, 3, 3);
        let tickets = engine.generate();
        for ticket in &tickets {
            for num in ticket {
                assert_eq!(num.len(), 3, "Each number must be 3-digit padded");
            }
        }
    }

    #[test]
    fn test_generate_no_padding() {
        let engine = LotteryEngine::new(1, 9, 3, 3, 1);
        let tickets = engine.generate();
        for ticket in &tickets {
            for num in ticket {
                assert_eq!(num.len(), 1, "Numbers should not be padded");
            }
        }
    }

    #[test]
    fn test_generate_large_range() {
        let engine = LotteryEngine::new(0, 999, 200, 5, 3);
        let tickets = engine.generate();
        assert_eq!(tickets.len(), 200);
        assert_eq!(tickets[0].len(), 5);
    }

    #[test]
    fn test_generate_single_ticket() {
        let engine = LotteryEngine::new(1, 6, 1, 6, 1);
        let tickets = engine.generate();
        assert_eq!(tickets.len(), 1);
        assert_eq!(tickets[0].len(), 6);
    }

    #[test]
    fn test_generate_numbers_in_range() {
        let engine = LotteryEngine::new(10, 20, 5, 2, 2);
        let tickets = engine.generate();
        for ticket in &tickets {
            for num in ticket {
                let val: u32 = num.parse().expect("Should be a number");
                assert!((10..=20).contains(&val), "Number {} should be in range 10..=20", val);
            }
        }
    }

    #[test]
    #[should_panic(expected = "exceeds available range")]
    fn test_generate_not_enough_numbers() {
        let _engine = LotteryEngine::new(1, 5, 10, 5, 2); // need 50, have 5
    }

    #[test]
    fn test_display() {
        let engine = LotteryEngine::new(1, 50, 5, 6, 2);
        let s = format!("{}", engine);
        assert!(s.contains("1->50"));
        assert!(s.contains("tickets: 5"));
        assert!(s.contains("numbers_per_ticket: 6"));
    }
}
