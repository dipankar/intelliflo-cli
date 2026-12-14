//! JSON output formatter

use super::{ListMeta, Output};

/// JSON output formatter (default, best for AI agents)
///
/// Results go to stdout (pretty-printed); errors go to stderr as a single
/// compact line so they are easy to parse.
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

/// Build the list envelope: `{"success", "data", "count", "has_more",
/// "total_count"?, "next_skip"?}`.
pub fn list_envelope(items: &serde_json::Value, meta: &ListMeta) -> serde_json::Value {
    let count = items.as_array().map(|a| a.len()).unwrap_or(0);
    let mut output = serde_json::json!({
        "success": true,
        "data": items,
        "count": count,
        "has_more": meta.has_more
    });
    if let Some(total) = meta.total_count {
        output["total_count"] = serde_json::json!(total);
    }
    if let Some(next) = meta.next_skip {
        output["next_skip"] = serde_json::json!(next);
    }
    output
}

/// Build the error envelope: `{"success": false, "error": {...}}`.
pub fn error_envelope(error: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "success": false,
        "error": error
    })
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

    fn print_list(&self, items: &serde_json::Value, meta: &ListMeta) -> anyhow::Result<()> {
        self.print_json(&list_envelope(items, meta));
        Ok(())
    }

    fn print_error(&self, error: &serde_json::Value) {
        eprintln!(
            "{}",
            serde_json::to_string(&error_envelope(error)).unwrap_or_default()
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn list_envelope_field_names_are_stable() {
        let meta = ListMeta {
            total_count: Some(40),
            has_more: true,
            next_skip: Some(25),
        };
        let out = list_envelope(&json!([{"id": 1}, {"id": 2}]), &meta);
        assert_eq!(
            out,
            json!({"success": true, "data": [{"id": 1}, {"id": 2}], "count": 2,
                   "has_more": true, "total_count": 40, "next_skip": 25})
        );
        let out = list_envelope(&json!([]), &ListMeta::default());
        assert_eq!(
            out,
            json!({"success": true, "data": [], "count": 0, "has_more": false})
        );
    }

    #[test]
    fn error_envelope_shape() {
        let out = error_envelope(&json!({"code": "NOT_FOUND", "message": "m"}));
        assert_eq!(out["success"], false);
        assert_eq!(out["error"]["code"], "NOT_FOUND");
    }
}
