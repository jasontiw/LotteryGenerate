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
