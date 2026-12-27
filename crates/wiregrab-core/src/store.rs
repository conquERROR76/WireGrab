use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::classifier::classify_event;
use crate::models::{CaptureFilter, CapturedMedia, DownloadStatus, DownloadTask, RawNetworkEvent};

/// Thread-safe state store for captured media and download tasks (with optional JSON history persistence).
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
    history_path: Option<PathBuf>,
}

impl CaptureStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Configures a JSON file path for persisting download history and loads any existing entries.
    pub async fn init_history_file(&self, path: PathBuf) {
        let loaded = load_history_from_disk(&path);
        let mut guard = self.inner.write().await;
        guard.history_path = Some(path);
        for mut task in loaded {
            // Tasks that were still running when the app closed become Paused (if resumable) or Failed
            if matches!(
                task.status,
                DownloadStatus::Downloading | DownloadStatus::Queued | DownloadStatus::Merging
            ) {
                task.status = if task.can_resume {
                    DownloadStatus::Paused
                } else {
                    DownloadStatus::Failed
                };
                task.speed_bytes_per_sec = None;
                task.eta_seconds = None;
            }
            if !guard.downloads.contains_key(&task.id) {
                guard.download_order.push(task.id.clone());
                guard.downloads.insert(task.id.clone(), task);
            }
        }
    }

    /// Persists the current download list to disk if a history path is configured.
    pub async fn persist_history(&self) {
        let snapshot = {
            let guard = self.inner.read().await;
            let Some(path) = guard.history_path.clone() else {
                return;
            };
            let items: Vec<DownloadTask> = guard
                .download_order
                .iter()
                .filter_map(|id| guard.downloads.get(id).cloned())
                .collect();
            (path, items)
        };

        let (path, items) = snapshot;
        if let Some(parent) = path.parent() {
            let _ = tokio::fs::create_dir_all(parent).await;
        }
        if let Ok(json) = serde_json::to_string_pretty(&items) {
            let _ = tokio::fs::write(&path, json).await;
        }
    }

    /// Processes a raw network event, deduplicates by URL, and stores it if it's media.
    /// Returns the newly captured item if added.
    pub async fn ingest(&self, event: RawNetworkEvent) -> Option<CapturedMedia> {
        let item = classify_event(&event)?;
        let mut guard = self.inner.write().await;

        if guard.seen_urls.contains(&item.url) {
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
                if filter.hide_segments {
                    if matches!(item.extension.as_deref(), Some("ts" | "m4s")) {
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
        {
            let mut guard = self.inner.write().await;
            if !guard.downloads.contains_key(&task.id) {
                guard.download_order.push(task.id.clone());
            }
            guard.downloads.insert(task.id.clone(), task);
        }
        self.persist_history().await;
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

    pub async fn get_download(&self, id: &str) -> Option<DownloadTask> {
        let guard = self.inner.read().await;
        guard.downloads.get(id).cloned()
    }

    pub async fn remove_download(&self, id: &str) {
        {
            let mut guard = self.inner.write().await;
            guard.downloads.remove(id);
            guard.download_order.retain(|x| x != id);
        }
        self.persist_history().await;
    }

    pub async fn clear_finished_downloads(&self) {
        {
            let mut guard = self.inner.write().await;
            let finished_ids: HashSet<String> = guard
                .downloads
                .iter()
                .filter(|(_, t)| {
                    matches!(
                        t.status,
                        DownloadStatus::Completed
                            | DownloadStatus::Failed
                            | DownloadStatus::Cancelled
                    )
                })
                .map(|(id, _)| id.clone())
                .collect();
            for id in &finished_ids {
                guard.downloads.remove(id);
            }
            guard.download_order.retain(|id| !finished_ids.contains(id));
        }
        self.persist_history().await;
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

fn load_history_from_disk(path: &Path) -> Vec<DownloadTask> {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}
