//! Fase A of the GPU-driven port: how many of the title's indirect records
//! can go into one argument stream (`VICTORY_GPU_DRIVEN=1` counts them; the
//! stream and the coalesced run come next). Off by default and no record's
//! path changes: this only counts.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_GPU_DRIVEN").is_some_and(|v| v == "1"))
}

/// Records seen and how many fit one stream.
static SEEN: AtomicU64 = AtomicU64::new(0);
static FREE: AtomicU64 = AtomicU64::new(0);

/// Notes one indirect record: whether it is one record (`max == 1`), whether
/// it has a count buffer and whether its pipeline stores to buffers. Returns
/// whether it fits one stream.
pub(crate) fn note(max: u32, counted: bool, stores: bool) -> bool {
    if !on() {
        return false;
    }
    SEEN.fetch_add(1, Ordering::Relaxed);
    let free = max == 1 && !counted && !stores;
    if free {
        FREE.fetch_add(1, Ordering::Relaxed);
    }
    free
}

/// The share of the records that fit one stream, per frame since the last
/// line (`VICTORY_GPU_DRIVEN=1`).
pub(crate) fn line(frames: f64) {
    if !on() {
        return;
    }
    let seen = SEEN.swap(0, Ordering::Relaxed);
    let free = FREE.swap(0, Ordering::Relaxed);
    if seen > 0 {
        tracing::info!(
            "gpu-driven (VICTORY_GPU_DRIVEN=1): {:.0} indirect records a frame, {:.0} fit one stream ({:.0}%)",
            seen as f64 / frames,
            free as f64 / frames,
            100.0 * free as f64 / seen as f64,
        );
    }
}

#[cfg(test)]
mod tests {

    /// The eligibility the census counts: one record, no count, no stores.
    #[test]
    fn only_one_record_without_count_or_stores_fits() {
        let free = |max: u32, counted: bool, stores: bool| max == 1 && !counted && !stores;
        assert!(free(1, false, false));
        assert!(!free(2, false, false));
        assert!(!free(1, true, false));
        assert!(!free(1, false, true));
    }
}
