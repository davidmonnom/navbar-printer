//! In-memory history of received print jobs.

use std::{
    collections::VecDeque,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use ts_rs::TS;

use crate::{
    epos::{Answer, Document, Segment},
    printer::simulation::Fault,
};

/// How many jobs are kept.
const CAPACITY: usize = 100;

#[derive(Serialize, TS, Clone, Debug)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Job {
    #[ts(type = "number")]
    pub id: u64,
    /// Unix time in milliseconds.
    #[ts(type = "number")]
    pub received_at: u64,
    /// HTTP path the job was sent to.
    pub path: String,
    /// Whether the job was accepted (reported back to the PoS).
    pub success: bool,
    /// Error code sent back to the PoS; empty on success.
    pub code: String,
    /// The fault simulated when the job arrived, if any.
    pub simulated: Option<Fault>,
    pub segments: Vec<Segment>,
    pub warnings: Vec<String>,
    /// Raw request body.
    pub xml: String,
}

struct Entry {
    job: Job,
    /// Last raster image of the job, for "Save image".
    png: Option<Vec<u8>>,
}

#[derive(Default)]
pub struct JobStore {
    entries: VecDeque<Entry>,
    last_id: u64,
}

impl JobStore {
    /// Record a parsed request and the answer it got; return the new job.
    pub fn add(
        &mut self,
        path: &str,
        xml: &str,
        doc: Document,
        answer: Answer,
        simulated: Option<Fault>,
    ) -> Job {
        self.last_id += 1;
        let job = Job {
            id: self.last_id,
            received_at: now_ms(),
            path: path.to_string(),
            success: answer.error.is_none(),
            code: answer.code().to_string(),
            simulated,
            segments: doc.segments,
            warnings: doc.warnings,
            xml: xml.to_string(),
        };
        self.entries.push_back(Entry {
            job: job.clone(),
            png: doc.last_png,
        });
        while self.entries.len() > CAPACITY {
            self.entries.pop_front();
        }
        job
    }

    /// All jobs, oldest first.
    pub fn list(&self) -> Vec<Job> {
        self.entries.iter().map(|e| e.job.clone()).collect()
    }

    pub fn image(&self, id: u64) -> Option<&[u8]> {
        self.entries
            .iter()
            .find(|e| e.job.id == id)
            .and_then(|e| e.png.as_deref())
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(store: &mut JobStore, path: &str, xml: &str, doc: Document) -> Job {
        store.add(path, xml, doc, Answer::success(), None)
    }

    #[test]
    fn records_the_answer() {
        let mut store = JobStore::default();
        let job = store.add(
            "/",
            "",
            Document::default(),
            Answer::failure(crate::epos::ErrorCode::RecEmpty),
            Some(Fault::PaperEnd),
        );
        assert!(!job.success);
        assert_eq!(job.code, "EPTR_REC_EMPTY");
        assert_eq!(job.simulated, Some(Fault::PaperEnd));
    }

    fn doc_with_png() -> Document {
        Document {
            last_png: Some(vec![1, 2, 3]),
            ..Default::default()
        }
    }

    #[test]
    fn ids_increase_and_images_are_kept() {
        let mut store = JobStore::default();
        let a = add(&mut store, "/a", "<a/>", Document::default());
        let b = add(&mut store, "/b", "<b/>", doc_with_png());
        assert_eq!((a.id, b.id), (1, 2));
        assert!(store.image(a.id).is_none());
        assert_eq!(store.image(b.id), Some(&[1, 2, 3][..]));
    }

    #[test]
    fn keeps_only_the_latest_jobs() {
        let mut store = JobStore::default();
        for _ in 0..CAPACITY + 5 {
            add(&mut store, "/", "", Document::default());
        }
        let jobs = store.list();
        assert_eq!(jobs.len(), CAPACITY);
        assert_eq!(jobs[0].id, 6);
    }

    #[test]
    fn clear_keeps_numbering() {
        let mut store = JobStore::default();
        add(&mut store, "/", "", Document::default());
        store.clear();
        assert!(store.list().is_empty());
        assert_eq!(add(&mut store, "/", "", Document::default()).id, 2);
    }
}
