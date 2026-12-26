use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::classifier::classify_event;
use crate::models::{CaptureFilter, CapturedMedia, DownloadTask, RawNetworkEvent};

/// Thread-safe in-memory state store for captured media and download tasks.
#[derive(Debug, Clone, Default)]
pub struct CaptureStore {
    inner: Arc<RwLock<StoreInner>>,
}

#[derive(Debug, Default)]
struct StoreInner {
    captures: Vec<CapturedMedia>,
    seen_urls: HashSet<String>,
    downloads: HashMap<String, DownloadTask>,
    download_order: Vec<String>,
}

impl CaptureStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Processes a raw network event, deduplicates by URL, and stores it if it's media.
    /// Returns the newly captured item if added.
    pub async fn ingest(&self, event: RawNetworkEvent) -> Option<CapturedMedia> {
        let item = classify_event(&event)?;
        let mut guard = self.inner.write().await;

        if guard.seen_urls.contains(&item.url) {
            // Update size if we previously lacked it
            if let Some(existing) = guard.captures.iter_mut().find(|c| c.url == item.url) {
                if existing.size_bytes.is_none() && item.size_bytes.is_some() {
                    existing.size_bytes = item.size_bytes;
                }
            }
            return None;
        }

        guard.seen_urls.insert(item.url.clone());
        guard.captures.push(item.clone());
        Some(item)
    }

    /// Lists captured media matching the optional filter (newest first).
    pub async fn list_captures(&self, filter: &CaptureFilter) -> Vec<CapturedMedia> {
        let guard = self.inner.read().await;
        let query_lower = filter.query.as_ref().map(|q| q.to_ascii_lowercase());

        guard
            .captures
            .iter()
            .rev()
            .filter(|item| {
                if let Some(cat) = filter.category {
                    if item.category != cat {
                        return false;
                    }
                }
                if let Some(min_sz) = filter.min_size_bytes {
                    if item.size_bytes.unwrap_or(0) < min_sz {
                        return false;
                    }
                }
                if let Some(q) = &query_lower {
                    if !q.is_empty() {
                        let matched = item.filename.to_ascii_lowercase().contains(q)
                            || item.url.to_ascii_lowercase().contains(q)
                            || item.mime_type.to_ascii_lowercase().contains(q);
                        if !matched {
                            return false;
                        }
                    }
                }
                true
            })
            .cloned()
            .collect()
    }

    pub async fn get_capture(&self, id: &str) -> Option<CapturedMedia> {
        let guard = self.inner.read().await;
        guard.captures.iter().find(|c| c.id == id).cloned()
    }

    pub async fn clear_captures(&self) {
        let mut guard = self.inner.write().await;
        guard.captures.clear();
        guard.seen_urls.clear();
    }

    pub async fn upsert_download(&self, task: DownloadTask) {
        let mut guard = self.inner.write().await;
        if !guard.downloads.contains_key(&task.id) {
            guard.download_order.push(task.id.clone());
        }
        guard.downloads.insert(task.id.clone(), task);
    }

    pub async fn update_download<F>(&self, id: &str, f: F) -> Option<DownloadTask>
    where
        F: FnOnce(&mut DownloadTask),
    {
        let mut guard = self.inner.write().await;
        let task = guard.downloads.get_mut(id)?;
        f(task);
        Some(task.clone())
    }

    pub async fn list_downloads(&self) -> Vec<DownloadTask> {
        let guard = self.inner.read().await;
        guard
            .download_order
            .iter()
            .rev()
            .filter_map(|id| guard.downloads.get(id).cloned())
            .collect()
    }
}
