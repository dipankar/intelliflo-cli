//! Table output formatter (for human readability)

use super::{ListMeta, Output};
use serde_json::Value;
use tabled::builder::Builder;
use tabled::settings::Style;

/// Maximum characters shown per cell before truncation
const MAX_CELL: usize = 40;
/// Maximum columns shown for a list
const MAX_COLUMNS: usize = 8;

/// Table output formatter
pub struct TableOutput;

impl TableOutput {
    pub fn new() -> Self {
        Self
    }
}

/// Render a JSON value as a short single-line cell.
fn cell(value: &Value) -> String {
    let text = match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Object(map) => {
            // Show references and named objects compactly.
            if let Some(v) = map.get("name").or_else(|| map.get("id")) {
                return cell(v);
            }
            value.to_string()
        }
        other => other.to_string(),
    };
    let text = text.replace(['\n', '\r'], " ");
    if text.chars().count() > MAX_CELL {
        let cut: String = text.chars().take(MAX_CELL - 1).collect();
        format!("{cut}…")
    } else {
        text
    }
}

/// Columns for a list: keys of the first objects, preferring scalar fields.
fn columns(items: &[Value]) -> Vec<String> {
    let mut cols: Vec<String> = Vec::new();
    for item in items.iter().take(20) {
        if let Value::Object(map) = item {
            for (key, value) in map {
                if !cols.contains(key) && !value.is_array() {
                    cols.push(key.clone());
                }
            }
        }
    }
    // Put "id" first, then keep API order.
    if let Some(pos) = cols.iter().position(|c| c == "id") {
        let id = cols.remove(pos);
        cols.insert(0, id);
    }
    cols.truncate(MAX_COLUMNS);
    cols
}

/// Render a list of items as a table.
pub fn render_list(items: &Value) -> String {
    let Some(items) = items.as_array() else {
        return render_item(items);
    };
    if items.is_empty() {
        return "(no results)".to_string();
    }
    if !items.iter().all(Value::is_object) {
        let mut builder = Builder::default();
        builder.push_record(["value"]);
        for item in items {
            builder.push_record([cell(item)]);
        }
        return builder.build().with(Style::psql()).to_string();
    }
    let cols = columns(items);
    let mut builder = Builder::default();
    builder.push_record(cols.iter().cloned());
    for item in items {
        builder.push_record(
            cols.iter()
                .map(|c| cell(item.get(c).unwrap_or(&Value::Null))),
        );
    }
    builder.build().with(Style::psql()).to_string()
}

/// Render a single item as a two-column field/value table.
pub fn render_item(item: &Value) -> String {
    match item {
        Value::Object(map) => {
            let mut builder = Builder::default();
            builder.push_record(["field", "value"]);
            for (key, value) in map {
                builder.push_record([key.clone(), cell(value)]);
            }
            builder.build().with(Style::psql()).to_string()
        }
        Value::Array(_) => render_list(item),
        other => cell(other),
    }
}

impl Output for TableOutput {
    fn print(&self, data: &Value) -> anyhow::Result<()> {
        println!("{}", render_item(data));
        Ok(())
    }

    fn print_list(&self, items: &Value, meta: &ListMeta) -> anyhow::Result<()> {
        println!("{}", render_list(items));
        let count = items.as_array().map(|a| a.len()).unwrap_or(0);
        let mut summary = match meta.total_count {
            Some(total) => format!("Showing {count} of {total} results"),
            None => format!("Showing {count} results"),
        };
        if meta.has_more {
            match meta.next_skip {
                Some(next) => summary.push_str(&format!(" (more available: --skip {next})")),
                None => summary.push_str(" (more available)"),
            }
        }
        // The summary is not data: keep stdout to the table itself.
        eprintln!("{summary}");
        Ok(())
    }

    fn print_error(&self, error: &Value) {
        eprintln!(
            "Error: {}",
            error["message"].as_str().unwrap_or("Unknown error")
        );
        if let Some(code) = error["code"].as_str() {
            eprintln!("Code: {}", code);
        }
        if let Some(hint) = error["hint"].as_str() {
            eprintln!("Hint: {}", hint);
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn list_table_has_id_first_and_flattens_refs() {
        let out = render_list(&json!([
            {"name": "A", "id": 1, "adviser": {"id": 7, "href": "/advisers/7"}, "tags": ["x"]},
            {"name": "B", "id": 2, "adviser": null}
        ]));
        let header = out.lines().next().unwrap();
        assert!(header.trim_start().starts_with("id"), "{out}");
        assert!(!header.contains("tags"));
        assert!(out.contains(" 7 "), "{out}");
    }

    #[test]
    fn long_cells_are_truncated() {
        let long = "x".repeat(100);
        assert_eq!(cell(&json!(long)).chars().count(), MAX_CELL);
        assert_eq!(render_list(&json!([])), "(no results)");
    }
}
