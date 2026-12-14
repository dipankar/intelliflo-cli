//! Command handlers

pub mod advisers;
pub mod assets;
pub mod clients;
pub mod config;
pub mod documents;
pub mod fees;
pub mod funds;
pub mod leads;
pub mod opportunities;
pub mod plans;
pub mod quotes;
pub mod servicecases;
pub mod tenants;
pub mod webhooks;

use crate::cli::{DataOptions, ListOptions};
use crate::error::CliError;
use crate::output::ListMeta;
use intelliflo_api::pagination::PaginationMeta;
use intelliflo_api::{ApiError, ListParams, PagedResponse};
use serde::Serialize;
use std::future::Future;
use std::io::Read;

/// Read input data from the provided options
pub fn read_input_data(opts: &DataOptions) -> Result<serde_json::Value, CliError> {
    if let Some(data) = &opts.data {
        Ok(serde_json::from_str(data)?)
    } else if let Some(file) = &opts.file {
        let content = std::fs::read_to_string(file)?;
        Ok(serde_json::from_str(&content)?)
    } else if opts.stdin {
        let mut input = String::new();
        std::io::stdin().read_to_string(&mut input)?;
        Ok(serde_json::from_str(&input)?)
    } else {
        Err(CliError::InvalidInput(
            "One of --data, --file, or --stdin must be provided".to_string(),
        ))
    }
}

/// Result of a (possibly multi-page) list request
#[derive(Debug)]
pub struct ListPage {
    pub items: Vec<serde_json::Value>,
    pub meta: ListMeta,
}

/// Safety net against an API that ignores `$skip` and keeps returning data.
const MAX_PAGES: usize = 10_000;

/// Run a list request honouring `--top`, `--skip`, `--filter`, `--order-by`,
/// `--all` and `--limit`.
///
/// Without `--all`/`--limit` exactly one page is fetched. With them, pages of
/// `--top` items are requested at increasing `$skip` offsets until a short or
/// empty page, the reported total, or the limit is reached.
pub async fn fetch_list<T, F, Fut>(opts: &ListOptions, mut fetch: F) -> Result<ListPage, CliError>
where
    T: Serialize,
    F: FnMut(ListParams) -> Fut,
    Fut: Future<Output = Result<PagedResponse<T>, ApiError>>,
{
    let base = |top: u32, skip: u32| {
        let mut params = ListParams::new().top(top).skip(skip);
        if let Some(f) = &opts.filter {
            params = params.filter(f.clone());
        }
        if let Some(o) = &opts.order_by {
            params = params.order_by(o.clone());
        }
        params
    };
    let page_size = opts.top.clamp(1, 100);

    if !opts.all && opts.limit.is_none() {
        let page = fetch(base(page_size, opts.skip)).await?;
        let n = page.items.len() as u32;
        let has_more = page.has_more()
            || page
                .count
                .is_some_and(|total| i64::from(opts.skip) + i64::from(n) < total);
        let next_skip = has_more.then(|| {
            PaginationMeta::from(&page)
                .next_skip
                .unwrap_or(opts.skip + n)
        });
        return Ok(ListPage {
            items: to_values(&page.items)?,
            meta: ListMeta {
                total_count: page.count,
                has_more,
                next_skip,
            },
        });
    }

    let limit = opts.limit.map(|l| l as usize);
    let mut items: Vec<serde_json::Value> = Vec::new();
    let mut skip = opts.skip;
    let mut total_count = None;
    let mut previous_first: Option<serde_json::Value> = None;
    let mut has_more = false;

    for page_number in 0..MAX_PAGES {
        let want = match limit {
            Some(limit) => (limit - items.len()).min(page_size as usize) as u32,
            None => page_size,
        };
        let page = fetch(base(want, skip)).await?;
        total_count = page.count.or(total_count);
        let values = to_values(&page.items)?;
        let n = values.len() as u32;

        if n > 0 && values.first() == previous_first.as_ref() {
            tracing::warn!("API returned the same page twice; stopping pagination at skip={skip}");
            break;
        }
        previous_first = values.first().cloned();
        items.extend(values);
        skip += n;
        tracing::debug!(
            "page {} returned {} items (skip now {})",
            page_number + 1,
            n,
            skip
        );

        let reached_total = total_count.is_some_and(|t| i64::from(skip) >= t);
        if n == 0 || n < want || reached_total {
            break;
        }
        if limit.is_some_and(|l| items.len() >= l) {
            // Stopped by --limit after a full page: more may exist.
            has_more = true;
            break;
        }
    }

    Ok(ListPage {
        items,
        meta: ListMeta {
            total_count,
            has_more,
            next_skip: has_more.then_some(skip),
        },
    })
}

fn to_values<T: Serialize>(items: &[T]) -> Result<Vec<serde_json::Value>, CliError> {
    items
        .iter()
        .map(|i| serde_json::to_value(i).map_err(CliError::from))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use std::cell::RefCell;

    #[derive(Parser)]
    struct Args {
        #[command(flatten)]
        opts: ListOptions,
    }

    fn opts(args: &[&str]) -> ListOptions {
        let mut full = vec!["test"];
        full.extend_from_slice(args);
        Args::parse_from(full).opts
    }

    /// Fake API holding `total` items (0..total) that honours top/skip.
    fn fake(
        total: u32,
        report_count: bool,
        calls: &RefCell<Vec<(u32, u32)>>,
    ) -> impl FnMut(ListParams) -> std::future::Ready<Result<PagedResponse<u32>, ApiError>> + '_
    {
        move |p: ListParams| {
            let (top, skip) = (p.top.unwrap(), p.skip.unwrap_or(0));
            calls.borrow_mut().push((top, skip));
            let items: Vec<u32> = (skip..total.min(skip + top)).collect();
            std::future::ready(Ok(PagedResponse {
                items,
                count: report_count.then_some(i64::from(total)),
                next_link: None,
            }))
        }
    }

    fn run(o: &ListOptions, total: u32, report_count: bool) -> (ListPage, Vec<(u32, u32)>) {
        let calls = RefCell::new(Vec::new());
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let page = rt
            .block_on(fetch_list(o, fake(total, report_count, &calls)))
            .unwrap();
        (page, calls.into_inner())
    }

    #[test]
    fn single_page_by_default() {
        let (page, calls) = run(&opts(&["--top", "10"]), 35, true);
        assert_eq!(calls, vec![(10, 0)]);
        assert_eq!(page.items.len(), 10);
        assert!(page.meta.has_more);
        assert_eq!(page.meta.next_skip, Some(10));
        assert_eq!(page.meta.total_count, Some(35));
    }

    #[test]
    fn all_follows_pages_until_short_page() {
        let (page, calls) = run(&opts(&["--top", "10", "--all"]), 35, false);
        assert_eq!(calls, vec![(10, 0), (10, 10), (10, 20), (10, 30)]);
        assert_eq!(page.items.len(), 35);
        assert_eq!(page.items[34], 34);
        assert!(!page.meta.has_more);
        assert_eq!(page.meta.next_skip, None);
    }

    #[test]
    fn all_stops_at_reported_total_without_extra_request() {
        let (page, calls) = run(&opts(&["--top", "10", "--all"]), 20, true);
        assert_eq!(calls, vec![(10, 0), (10, 10)]);
        assert_eq!(page.items.len(), 20);
        assert!(!page.meta.has_more);
    }

    #[test]
    fn all_with_exact_multiple_and_no_count_ends_on_empty_page() {
        let (page, calls) = run(&opts(&["--top", "10", "--all"]), 20, false);
        assert_eq!(calls, vec![(10, 0), (10, 10), (10, 20)]);
        assert_eq!(page.items.len(), 20);
        assert!(!page.meta.has_more);
    }

    #[test]
    fn limit_caps_items_and_last_page_size() {
        let (page, calls) = run(
            &opts(&["--top", "10", "--skip", "5", "--limit", "25"]),
            100,
            true,
        );
        assert_eq!(calls, vec![(10, 5), (10, 15), (5, 25)]);
        assert_eq!(page.items.len(), 25);
        assert_eq!(page.items[0], 5);
        assert!(page.meta.has_more);
        assert_eq!(page.meta.next_skip, Some(30));
    }

    #[test]
    fn repeated_page_stops_pagination() {
        let calls = RefCell::new(0);
        let fetch = |_p: ListParams| {
            *calls.borrow_mut() += 1;
            std::future::ready(Ok::<_, ApiError>(PagedResponse {
                items: vec![1u32, 2],
                count: None,
                next_link: None,
            }))
        };
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let page = rt
            .block_on(fetch_list(&opts(&["--top", "2", "--all"]), fetch))
            .unwrap();
        assert_eq!(*calls.borrow(), 2);
        assert_eq!(page.items.len(), 2);
    }
}
