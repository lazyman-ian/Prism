use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use notify::RecursiveMode;
use notify_debouncer_full::{new_debouncer, DebounceEventResult, Debouncer, RecommendedCache};

use crate::models::AppError;
use crate::utils::paths::is_session_file;

#[derive(Debug)]
pub enum WatchEvent {
    Changed(PathBuf),
    Created(PathBuf),
    Removed(PathBuf),
}

pub struct FileWatcher {
    _debouncer: Debouncer<notify::RecommendedWatcher, RecommendedCache>,
    pub receiver: mpsc::Receiver<WatchEvent>,
}

impl FileWatcher {
    pub fn new(watch_path: &PathBuf) -> Result<Self, AppError> {
        let (tx, rx) = mpsc::channel();

        let event_tx = tx;
        let mut debouncer = new_debouncer(
            Duration::from_millis(500),
            None,
            move |result: DebounceEventResult| {
                if let Ok(events) = result {
                    for event in events {
                        for path in &event.paths {
                            if !is_session_file(path) {
                                continue;
                            }
                            let watch_event = match event.kind {
                                notify::EventKind::Create(_) => WatchEvent::Created(path.clone()),
                                notify::EventKind::Modify(_) => WatchEvent::Changed(path.clone()),
                                notify::EventKind::Remove(_) => WatchEvent::Removed(path.clone()),
                                _ => continue,
                            };
                            let _ = event_tx.send(watch_event);
                        }
                    }
                }
            },
        )
        .map_err(|e| AppError::Watcher(e.to_string()))?;

        debouncer
            .watch(watch_path, RecursiveMode::Recursive)
            .map_err(|e| AppError::Watcher(e.to_string()))?;

        Ok(FileWatcher {
            _debouncer: debouncer,
            receiver: rx,
        })
    }

    pub fn try_recv(&self) -> Option<WatchEvent> {
        self.receiver.try_recv().ok()
    }

    #[allow(dead_code)]
    pub fn recv_timeout(&self, timeout: Duration) -> Result<WatchEvent, mpsc::RecvTimeoutError> {
        self.receiver.recv_timeout(timeout)
    }
}
