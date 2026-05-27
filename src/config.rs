use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub lottery: LotteryConfig,
    #[serde(default)]
    pub packages: Option<PackageConfig>,
    #[serde(default)]
    pub template: Option<TemplateConfig>,
    #[serde(default)]
    pub print: PrintConfig,
    #[serde(default)]
    pub output: OutputConfig,
}

#[derive(Debug, Deserialize)]
pub struct LotteryConfig {
    pub from: u32,
    pub to: u32,

    /// Total number of tickets. If `packages` is set, this can be omitted (derived).
    pub count: Option<u32>,

    /// How many numbers each ticket has (default: 1).
    #[serde(default = "default_numbers_per_ticket")]
    pub numbers_per_ticket: u32,

    /// Zero-padding width. Auto-derived from `to` if omitted.
    pub padding: Option<usize>,
}

const fn default_numbers_per_ticket() -> u32 {
    1
}

impl LotteryConfig {
    /// Resolve the actual count:
    ///   1. from `count` if explicitly set
    ///   2. from `packages` if `tickets_per_package` is set
    ///   3. auto-derived from the range: (to - from + 1) / numbers_per_ticket
    pub fn effective_count(&self, pkg: &Option<PackageConfig>) -> u32 {
        self.count
            .or_else(|| {
                pkg.as_ref()
                    .and_then(|p| p.tickets_per_package.map(|tpp| p.count * tpp))
            })
            .unwrap_or_else(|| {
                let available = self.to - self.from + 1;
                available / self.numbers_per_ticket
            })
    }

    /// Human-readable description of how count was resolved
    pub fn count_source(&self, pkg: &Option<PackageConfig>) -> String {
        if self.count.is_some() {
            "explicit".to_string()
        } else if let Some(p) = pkg {
            if p.tickets_per_package.is_some() {
                "derived from [packages]".to_string()
            } else {
                "auto-derived from range".to_string()
            }
        } else {
            "auto-derived from range".to_string()
        }
    }

    /// Resolve padding width
    pub fn effective_padding(&self) -> usize {
        self.padding
            .unwrap_or_else(|| self.to.to_string().len() as usize)
    }

    pub fn is_valid(&self, pkg: &Option<PackageConfig>) -> bool {
        let available = self.to - self.from + 1;
        // Can't have a ticket with more numbers than the range allows
        if available < self.numbers_per_ticket {
            return false;
        }
        let needed = self.effective_count(pkg) * self.numbers_per_ticket;
        needed <= available
    }

}

#[derive(Debug, Deserialize)]
pub struct PackageConfig {
    pub count: u32,

    /// How many tickets per package. Optional — if omitted, derived from total_tickets / count.
    pub tickets_per_package: Option<u32>,
}

impl PackageConfig {
    /// Resolve tickets_per_package: explicit value or derived from total
    pub fn effective_tickets_per_package(&self, total_tickets: u32) -> u32 {
        self.tickets_per_package.unwrap_or(total_tickets / self.count)
    }
}

#[derive(Debug, Deserialize)]
pub struct TemplateConfig {
    #[serde(default = "default_template_file")]
    pub file: PathBuf,
}

fn default_template_file() -> PathBuf {
    PathBuf::from("./src/templates/classic.html")
}

#[derive(Debug, Deserialize)]
pub struct PrintConfig {
    #[serde(default = "default_page_size")]
    pub page_size: String,
    #[serde(default = "default_columns")]
    pub columns: u32,
    #[serde(default = "default_rows")]
    pub rows: u32,
    #[serde(default = "default_margin")]
    pub margin: f64,
    #[serde(default = "default_gap")]
    pub gap: f64,
}

fn default_page_size() -> String {
    "letter".to_string()
}
const fn default_columns() -> u32 {
    4
}
const fn default_rows() -> u32 {
    5
}
const fn default_margin() -> f64 {
    10.0
}
const fn default_gap() -> f64 {
    5.0
}

#[derive(Debug, Deserialize)]
pub struct OutputConfig {
    #[serde(default = "default_true")]
    pub csv: bool,
    #[serde(default = "default_true")]
    pub json: bool,
    #[serde(default = "default_true")]
    pub pdf: bool,
    #[serde(default = "default_output_dir")]
    pub directory: PathBuf,
}

const fn default_true() -> bool {
    true
}

fn default_output_dir() -> PathBuf {
    PathBuf::from("./output")
}

impl Default for PrintConfig {
    fn default() -> Self {
        PrintConfig {
            page_size: default_page_size(),
            columns: default_columns(),
            rows: default_rows(),
            margin: default_margin(),
            gap: default_gap(),
        }
    }
}

impl Default for OutputConfig {
    fn default() -> Self {
        OutputConfig {
            csv: true,
            json: true,
            pdf: true,
            directory: default_output_dir(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_minimal_config() {
        let toml_str = r#"
            [lottery]
            from = 1
            to = 50
            numbers_per_ticket = 5
        "#;
        let cfg: Config = toml::from_str(toml_str).expect("Should parse");
        assert_eq!(cfg.lottery.from, 1);
        assert_eq!(cfg.lottery.to, 50);
        assert_eq!(cfg.lottery.numbers_per_ticket, 5);
        assert!(cfg.lottery.count.is_none());
        assert!(cfg.packages.is_none());
        // Defaults
        assert_eq!(cfg.print.columns, 4);
        assert_eq!(cfg.print.rows, 5);
        assert_eq!(cfg.print.page_size, "letter");
        assert!(cfg.output.csv);
        assert!(cfg.output.json);
        assert!(cfg.output.pdf);
    }

    #[test]
    fn test_parse_full_config() {
        let toml_str = r#"
            [lottery]
            from = 1
            to = 100
            numbers_per_ticket = 5
            count = 10
            padding = 3

            [packages]
            count = 5
            tickets_per_package = 2

            [print]
            page_size = "a4"
            columns = 2
            rows = 4
            margin = 15.0
            gap = 3.0

            [output]
            csv = false
            json = true
            pdf = false
            directory = "./custom"
        "#;
        let cfg: Config = toml::from_str(toml_str).expect("Should parse");
        assert_eq!(cfg.lottery.count, Some(10));
        assert_eq!(cfg.lottery.padding, Some(3));
        let pkg = cfg.packages.expect("packages should exist");
        assert_eq!(pkg.count, 5);
        assert_eq!(pkg.tickets_per_package, Some(2));
        assert_eq!(cfg.print.page_size, "a4");
        assert_eq!(cfg.print.columns, 2);
        assert_eq!(cfg.print.rows, 4);
        assert!(!cfg.output.csv);
        assert!(cfg.output.json);
        assert!(!cfg.output.pdf);
        assert_eq!(cfg.output.directory.to_str().unwrap(), "./custom");
    }

    #[test]
    fn test_effective_count_explicit() {
        let cfg = LotteryConfig {
            from: 1, to: 100, count: Some(20), numbers_per_ticket: 5, padding: None,
        };
        assert_eq!(cfg.effective_count(&None), 20);
    }

    #[test]
    fn test_effective_count_from_packages() {
        let cfg = LotteryConfig {
            from: 1, to: 100, count: None, numbers_per_ticket: 5, padding: None,
        };
        let pkg = Some(PackageConfig {
            count: 5,
            tickets_per_package: Some(10),
        });
        assert_eq!(cfg.effective_count(&pkg), 50);
    }

    #[test]
    fn test_effective_count_auto_derived() {
        let cfg = LotteryConfig {
            from: 1, to: 100, count: None, numbers_per_ticket: 5, padding: None,
        };
        assert_eq!(cfg.effective_count(&None), 20); // (100 - 1 + 1) / 5 = 20
    }

    #[test]
    fn test_effective_count_auto_derived_exact() {
        let cfg = LotteryConfig {
            from: 0, to: 999, count: None, numbers_per_ticket: 2, padding: None,
        };
        assert_eq!(cfg.effective_count(&None), 500); // 1000 / 2 = 500
    }

    #[test]
    fn test_count_source_explicit() {
        let cfg = LotteryConfig {
            from: 1, to: 50, count: Some(5), numbers_per_ticket: 1, padding: None,
        };
        assert_eq!(cfg.count_source(&None), "explicit");
    }

    #[test]
    fn test_count_source_from_packages() {
        let cfg = LotteryConfig {
            from: 1, to: 50, count: None, numbers_per_ticket: 1, padding: None,
        };
        let pkg = Some(PackageConfig { count: 2, tickets_per_package: Some(5) });
        assert_eq!(cfg.count_source(&pkg), "derived from [packages]");
    }

    #[test]
    fn test_count_source_auto() {
        let cfg = LotteryConfig {
            from: 1, to: 50, count: None, numbers_per_ticket: 5, padding: None,
        };
        assert_eq!(cfg.count_source(&None), "auto-derived from range");
    }

    #[test]
    fn test_effective_padding_default() {
        let cfg = LotteryConfig {
            from: 1, to: 100, count: None, numbers_per_ticket: 1, padding: None,
        };
        assert_eq!(cfg.effective_padding(), 3); // "100" has 3 digits
    }

    #[test]
    fn test_effective_padding_explicit() {
        let cfg = LotteryConfig {
            from: 1, to: 100, count: None, numbers_per_ticket: 1, padding: Some(5),
        };
        assert_eq!(cfg.effective_padding(), 5);
    }

    #[test]
    fn test_is_valid_ok() {
        let cfg = LotteryConfig {
            from: 1, to: 50, count: Some(10), numbers_per_ticket: 5, padding: None,
        };
        assert!(cfg.is_valid(&None)); // need 50, have 50
    }

    #[test]
    fn test_is_valid_exceeds_range() {
        let cfg = LotteryConfig {
            from: 1, to: 20, count: Some(10), numbers_per_ticket: 5, padding: None,
        };
        assert!(!cfg.is_valid(&None)); // need 50, have 20
    }

    #[test]
    fn test_is_valid_numbers_per_ticket_exceeds_available() {
        let cfg = LotteryConfig {
            from: 1, to: 3, count: Some(1), numbers_per_ticket: 5, padding: None,
        };
        assert!(!cfg.is_valid(&None)); // need 5 per ticket, only 3 available
    }

    #[test]
    fn test_package_effective_tpp_explicit() {
        let pkg = PackageConfig { count: 5, tickets_per_package: Some(10) };
        assert_eq!(pkg.effective_tickets_per_package(100), 10);
    }

    #[test]
    fn test_package_effective_tpp_derived() {
        let pkg = PackageConfig { count: 5, tickets_per_package: None };
        assert_eq!(pkg.effective_tickets_per_package(100), 20); // 100 / 5
    }

    #[test]
    fn test_print_config_default() {
        let p = PrintConfig::default();
        assert_eq!(p.columns, 4);
        assert_eq!(p.rows, 5);
        assert_eq!(p.page_size, "letter");
        assert_eq!(p.margin, 10.0);
        assert_eq!(p.gap, 5.0);
    }

    #[test]
    fn test_output_config_default() {
        let o = OutputConfig::default();
        assert!(o.csv);
        assert!(o.json);
        assert!(o.pdf);
        assert_eq!(o.directory.to_str().unwrap(), "./output");
    }
}
