//! History importer for Nami (CSV / TSV / URL list).
//! Zero external crate dependencies.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedHistoryItem {
    pub title: String,
    pub url: String,
    pub visited_at_unix: Option<i64>,
}

/// Parses CSV/TSV history lines exported from desktop/mobile browsers:
/// `url,title[,unix_timestamp]` or `url\ttitle[\tunix_timestamp]`.
pub fn parse_history_table(text: &str) -> Vec<ImportedHistoryItem> {
    let mut items = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = if line.contains('\t') {
            line.split('\t').collect()
        } else {
            line.splitn(3, ',').collect()
        };
        let url = parts[0].trim().trim_matches('"');
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            continue;
        }
        let title = parts
            .get(1)
            .map(|s| s.trim().trim_matches('"'))
            .filter(|s| !s.is_empty())
            .unwrap_or(url);
        let visited_at_unix = parts
            .get(2)
            .and_then(|s| s.trim().trim_matches('"').parse::<i64>().ok());

        items.push(ImportedHistoryItem {
            title: title.to_string(),
            url: url.to_string(),
            visited_at_unix,
        });
    }
    dedup_history(items)
}

/// Parses plain-text URL lists (one URL per line, ignoring comments/blank lines).
pub fn parse_history_urls(text: &str) -> Vec<ImportedHistoryItem> {
    let items = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter(|line| line.starts_with("http://") || line.starts_with("https://"))
        .map(|url| ImportedHistoryItem {
            title: url.to_string(),
            url: url.to_string(),
            visited_at_unix: None,
        })
        .collect();

    dedup_history(items)
}

fn dedup_history(items: Vec<ImportedHistoryItem>) -> Vec<ImportedHistoryItem> {
    let mut seen = std::collections::HashSet::new();
    let mut result = Vec::with_capacity(items.len());
    for item in items {
        if seen.insert(item.url.clone()) {
            result.push(item);
        }
    }
    result
}
