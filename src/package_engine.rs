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
