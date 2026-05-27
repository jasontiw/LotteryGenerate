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
