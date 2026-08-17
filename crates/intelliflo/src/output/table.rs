//! Table output formatter

use super::Output;

/// Table output formatter (for human readability)
pub struct TableOutput;

impl TableOutput {
    pub fn new() -> Self {
        Self
    }
}

impl Output for TableOutput {
    fn print(&self, data: &serde_json::Value) -> anyhow::Result<()> {
        // For now, fall back to pretty JSON
        // In a full implementation, we'd use the tabled crate
        let json = serde_json::to_string_pretty(data)?;
        println!("{}", json);
        Ok(())
    }

    fn print_list(
        &self,
        items: &serde_json::Value,
        total_count: Option<i64>,
        has_more: bool,
    ) -> anyhow::Result<()> {
        // For now, fall back to pretty JSON
        let json = serde_json::to_string_pretty(items)?;
        println!("{}", json);

        let count = items.as_array().map(|a| a.len()).unwrap_or(0);
        if let Some(total) = total_count {
            println!("\nTotal: {}", total);
        }
        println!("Showing: {} items", count);
        if has_more {
            println!("(more results available)");
        }
        Ok(())
    }

    fn print_error(&self, error: &serde_json::Value) {
        eprintln!(
            "Error: {}",
            error["message"].as_str().unwrap_or("Unknown error")
        );
        if let Some(code) = error["code"].as_str() {
            eprintln!("Code: {}", code);
        }
    }

    fn print_success(&self, message: &str) {
        println!("{}", message);
    }

    fn print_exists(&self, exists: bool) {
        if exists {
            println!("Resource exists");
        } else {
            println!("Resource does not exist");
        }
    }
}

impl Default for TableOutput {
    fn default() -> Self {
        Self::new()
    }
}
