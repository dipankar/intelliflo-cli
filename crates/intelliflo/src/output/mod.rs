//! Output formatting for CLI

mod json;
mod table;

use clap::ValueEnum;
use serde::Serialize;

pub use json::JsonOutput;
pub use table::TableOutput;

/// Output format
#[derive(Debug, Clone, Copy, Default, ValueEnum)]
pub enum OutputFormat {
    /// JSON output (default, best for AI agents)
    #[default]
    Json,
    /// Table output (for human readability)
    Table,
}

/// Pagination metadata printed alongside a list
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListMeta {
    /// Total matching items, when the API reports it
    pub total_count: Option<i64>,
    /// Whether more items exist beyond those returned
    pub has_more: bool,
    /// `--skip` value for the next page, when known
    pub next_skip: Option<u32>,
}

/// Trait for CLI output (uses serde_json::Value for dyn compatibility)
pub trait Output {
    /// Print a single item
    fn print(&self, data: &serde_json::Value) -> anyhow::Result<()>;

    /// Print a list of items with pagination metadata
    fn print_list(&self, items: &serde_json::Value, meta: &ListMeta) -> anyhow::Result<()>;

    /// Print an error
    fn print_error(&self, error: &serde_json::Value);

    /// Print a success message
    fn print_success(&self, message: &str);

    /// Print a boolean result (for exists checks)
    fn print_exists(&self, exists: bool);
}

/// Extension trait for convenient serialization
pub trait OutputExt {
    /// Print any serializable item
    fn print_data<T: Serialize>(&self, data: &T) -> anyhow::Result<()>;

    /// Print a list of serializable items
    fn print_data_list<T: Serialize>(
        &self,
        items: &[T],
        count: Option<i64>,
        has_more: bool,
    ) -> anyhow::Result<()>;
}

impl<O: Output + ?Sized> OutputExt for O {
    fn print_data<T: Serialize>(&self, data: &T) -> anyhow::Result<()> {
        let value = serde_json::to_value(data)?;
        Output::print(self, &value)
    }

    fn print_data_list<T: Serialize>(
        &self,
        items: &[T],
        count: Option<i64>,
        has_more: bool,
    ) -> anyhow::Result<()> {
        let value = serde_json::to_value(items)?;
        let meta = ListMeta {
            total_count: count,
            has_more,
            next_skip: None,
        };
        Output::print_list(self, &value, &meta)
    }
}

/// Create an output instance for the given format
pub fn create_output(format: OutputFormat) -> Box<dyn Output> {
    match format {
        OutputFormat::Json => Box::new(JsonOutput::new()),
        OutputFormat::Table => Box::new(TableOutput::new()),
    }
}
