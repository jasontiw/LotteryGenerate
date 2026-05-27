use crate::ticket::Ticket;

/// Engine responsible for organizing tickets into packages
pub struct PackageEngine {
    packages_count: u32,
    tickets_per_package: u32,
}

impl PackageEngine {
    pub fn new(packages_count: u32, tickets_per_package: u32) -> Self {
        PackageEngine {
            packages_count,
            tickets_per_package,
        }
    }

    /// Assign tickets to packages in round-robin fashion
    pub fn assign_packages(&self, mut tickets: Vec<Ticket>) -> Vec<Ticket> {
        // Sort by first number for consistent distribution
        tickets.sort_by(|a, b| a.first_number().cmp(b.first_number()));

        for (i, ticket) in tickets.iter_mut().enumerate() {
            let package_num = (i % (self.packages_count * self.tickets_per_package) as usize)
                / self.tickets_per_package as usize
                + 1;
            ticket.package = format!("PKG-{:03}", package_num);
        }

        tickets
    }

    pub fn total_tickets(&self) -> u32 {
        self.packages_count * self.tickets_per_package
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ticket::Ticket;

    fn make_ticket(_first: &str, full: &[&str]) -> Ticket {
        Ticket::new(
            full.iter().map(|s| s.to_string()).collect(),
            String::new(),
            String::new(),
        )
    }

    #[test]
    fn test_assign_packages_creates_correct_packages() {
        let engine = PackageEngine::new(3, 4); // 3 packages × 4 tickets = 12
        let nums = [
            "01", "02", "03", "04", "05", "06", "07", "08",
            "09", "10", "11", "12",
        ];
        let tickets: Vec<Ticket> = nums.iter().map(|n| {
            make_ticket(n, &[n])
        }).collect();

        let result = engine.assign_packages(tickets);
        assert_eq!(result.len(), 12);

        // Check each package has 4 tickets
        let mut pkg_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for t in &result {
            *pkg_counts.entry(t.package.clone()).or_insert(0) += 1;
        }
        assert_eq!(pkg_counts.len(), 3, "Should have 3 packages");
        for (_, count) in &pkg_counts {
            assert_eq!(*count, 4, "Each package should have 4 tickets");
        }
    }

    #[test]
    fn test_assign_packages_round_robin() {
        let engine = PackageEngine::new(2, 4); // 2 packages × 4 = 8 tickets
        let nums = ["01", "02", "03", "04", "05", "06", "07", "08"];
        let tickets: Vec<Ticket> = nums.iter().map(|n| {
            make_ticket(n, &[n])
        }).collect();

        let result = engine.assign_packages(tickets);
        // Round-robin: odd indices PKG-001, even indices PKG-002
        // But sorted by first_number, so order is by number
        assert_eq!(result[0].package, "PKG-001");
        assert_eq!(result[4].package, "PKG-002");
    }

    #[test]
    fn test_assign_packages_sort_by_first_number() {
        let engine = PackageEngine::new(2, 2);
        // Unsorted input
        let tickets = vec![
            make_ticket("05", &["05"]),
            make_ticket("01", &["01"]),
            make_ticket("03", &["03"]),
            make_ticket("07", &["07"]),
        ];
        let result = engine.assign_packages(tickets);
        // Should be sorted: 01, 03, 05, 07
        assert_eq!(result[0].first_number(), "01");
        assert_eq!(result[1].first_number(), "03");
        assert_eq!(result[2].first_number(), "05");
        assert_eq!(result[3].first_number(), "07");
    }

    #[test]
    fn test_total_tickets() {
        let engine = PackageEngine::new(5, 20);
        assert_eq!(engine.total_tickets(), 100);
    }

    #[test]
    fn test_assign_packages_single_package() {
        let engine = PackageEngine::new(1, 5);
        let tickets: Vec<Ticket> = (1..=5).map(|i| {
            make_ticket(&format!("{:02}", i), &[&format!("{:02}", i)])
        }).collect();

        let result = engine.assign_packages(tickets);
        for t in &result {
            assert_eq!(t.package, "PKG-001");
        }
    }

    #[test]
    fn test_assign_packages_large() {
        let engine = PackageEngine::new(5, 100); // 500 tickets
        let nums: Vec<String> = (1..=500).map(|i| format!("{:03}", i)).collect();
        let tickets: Vec<Ticket> = nums.iter().map(|n| {
            make_ticket(n, &[n.as_str()])
        }).collect();

        let result = engine.assign_packages(tickets);
        assert_eq!(result.len(), 500);

        let mut pkg_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for t in &result {
            *pkg_counts.entry(t.package.clone()).or_insert(0) += 1;
        }
        assert_eq!(pkg_counts.len(), 5);
        for (_, count) in &pkg_counts {
            assert_eq!(*count, 100);
        }
    }
}
