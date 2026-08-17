//! Pagination support for list endpoints

use serde::{Deserialize, Serialize};

/// Common parameters for list endpoints
#[derive(Debug, Clone, Default)]
pub struct ListParams {
    /// OData filter expression
    pub filter: Option<String>,
    /// Number of results to return (max 100)
    pub top: Option<u32>,
    /// Number of results to skip
    pub skip: Option<u32>,
    /// Order by field (e.g., "id desc")
    pub order_by: Option<String>,
    /// Fields to select
    pub select: Option<Vec<String>>,
}

impl ListParams {
    /// Create new list params with defaults
    pub fn new() -> Self {
        Self::default()
    }

    /// Set filter
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }

    /// Set top (page size)
    pub fn top(mut self, top: u32) -> Self {
        self.top = Some(top.min(100));
        self
    }

    /// Set skip (offset)
    pub fn skip(mut self, skip: u32) -> Self {
        self.skip = Some(skip);
        self
    }

    /// Set order by
    pub fn order_by(mut self, order_by: impl Into<String>) -> Self {
        self.order_by = Some(order_by.into());
        self
    }

    /// Set fields to select
    pub fn select(mut self, fields: Vec<String>) -> Self {
        self.select = Some(fields);
        self
    }

    /// Convert to query string parameters
    pub fn to_query_params(&self) -> Vec<(String, String)> {
        let mut params = Vec::new();

        if let Some(filter) = &self.filter {
            params.push(("filter".to_string(), filter.clone()));
        }

        if let Some(top) = self.top {
            params.push(("$top".to_string(), top.to_string()));
        }

        if let Some(skip) = self.skip {
            params.push(("$skip".to_string(), skip.to_string()));
        }

        if let Some(order_by) = &self.order_by {
            params.push(("$orderby".to_string(), order_by.clone()));
        }

        if let Some(select) = &self.select {
            params.push(("$select".to_string(), select.join(",")));
        }

        params
    }
}

/// Response wrapper for paginated results
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(bound(deserialize = "T: serde::de::DeserializeOwned"))]
pub struct PagedResponse<T> {
    /// Items in this page
    #[serde(default = "Vec::new")]
    pub items: Vec<T>,

    /// Total count (if requested with $count=true)
    #[serde(rename = "@count")]
    pub count: Option<i64>,

    /// Link to next page
    #[serde(rename = "@nextLink")]
    pub next_link: Option<String>,
}

impl<T> PagedResponse<T> {
    /// Check if there are more pages
    pub fn has_more(&self) -> bool {
        self.next_link.is_some()
    }

    /// Get the number of items in this page
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Check if the response is empty
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// Metadata about a paginated response for CLI output
#[derive(Debug, Clone, Serialize)]
pub struct PaginationMeta {
    pub count: usize,
    pub total_count: Option<i64>,
    pub has_more: bool,
    pub next_skip: Option<u32>,
}

impl<T> From<&PagedResponse<T>> for PaginationMeta {
    fn from(response: &PagedResponse<T>) -> Self {
        Self {
            count: response.len(),
            total_count: response.count,
            has_more: response.has_more(),
            next_skip: response.next_link.as_ref().and_then(|_| {
                // Parse skip from next_link if available
                None // TODO: Parse actual skip value
            }),
        }
    }
}
