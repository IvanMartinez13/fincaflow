use std::sync::atomic::{AtomicU64, Ordering};

use laravel::config::{Config, Env};

static MAX_UPLOAD_BYTES: AtomicU64 = AtomicU64::new(20 * 1024 * 1024);

pub(crate) fn configure(_: &mut Config, env: &Env) {
    let megabytes = env.get::<u64>("DOCUMENT_MAX_FILE_SIZE_MB").unwrap_or(20).clamp(1, 512);
    MAX_UPLOAD_BYTES.store(megabytes * 1024 * 1024, Ordering::Relaxed);
}

pub fn max_upload_bytes() -> u64 {
    MAX_UPLOAD_BYTES.load(Ordering::Relaxed)
}
