use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub(crate) struct WorkerRegistry {
	workers: Arc<RwLock<HashMap<Uuid, Worker>>>
}

#[derive(Debug)]
struct Worker {
	proc: std::process::Child
}

impl WorkerRegistry {
	pub(crate) fn new() -> Self {
		Self {
			workers: Arc::new(RwLock::new(HashMap::new()))
		}
	}
}