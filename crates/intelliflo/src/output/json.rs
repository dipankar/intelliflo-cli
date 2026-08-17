//! JSON output formatter

use super::Output;

/// JSON output formatter (default, best for AI agents)
pub struct JsonOutput {
    pretty: bool,
}

impl JsonOutput {
    pub fn new() -> Self {
        Self { pretty: true }
    }

    fn print_json(&self, value: &serde_json::Value) {
        if self.pretty {
            println!(
                "{}",
                serde_json::to_string_pretty(value).unwrap_or_default()
            );
        } else {
            println!("{}", serde_json::to_string(value).unwrap_or_default());
        }
    }
}

impl Output for JsonOutput {
    fn print(&self, data: &serde_json::Value) -> anyhow::Result<()> {
        let output = serde_json::json!({
            "success": true,
            "data": data
        });
        self.print_json(&output);
        Ok(())
    }

    fn print_list(
        &self,
        items: &serde_json::Value,
        total_count: Option<i64>,
        has_more: bool,
    ) -> anyhow::Result<()> {
        let count = items.as_array().map(|a| a.len()).unwrap_or(0);
        let mut output = serde_json::json!({
            "success": true,
            "data": items,
            "count": count,
            "has_more": has_more
        });

        if let Some(total) = total_count {
            output["total_count"] = serde_json::json!(total);
        }

        self.print_json(&output);
        Ok(())
    }

    fn print_error(&self, error: &serde_json::Value) {
        let output = serde_json::json!({
            "success": false,
            "error": error
        });
        eprintln!(
            "{}",
            serde_json::to_string_pretty(&output).unwrap_or_default()
        );
    }

    fn print_success(&self, message: &str) {
        let output = serde_json::json!({
            "success": true,
            "message": message
        });
        self.print_json(&output);
    }

    fn print_exists(&self, exists: bool) {
        let output = serde_json::json!({
            "success": true,
            "exists": exists
        });
        self.print_json(&output);
    }
}

impl Default for JsonOutput {
    fn default() -> Self {
        Self::new()
    }
}
