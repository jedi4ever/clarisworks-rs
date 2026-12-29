use super::*;
use crate::serve::test_root::TestRoot;
use std::sync::atomic::{AtomicUsize, Ordering};

fn counting(calls: Arc<AtomicUsize>) -> Arc<Converter> {
    Arc::new(move |_path: &Path, step: Step| {
        calls.fetch_add(1, Ordering::SeqCst);
        assert!(step != Step::Json, "converter panicked on purpose");
        if step == Step::Pictures {
            std::thread::sleep(Duration::from_millis(400));
        }
        StepOutput {
            text: "x".repeat(100),
            ..StepOutput::default()
        }
    })
}

fn setup(name: &str, cache_bytes: usize) -> (TestRoot, PathBuf, Conversions, Arc<AtomicUsize>) {
    let root = TestRoot::new(name);
    let path = root.file("a.cwk", b"one");
    let calls = Arc::new(AtomicUsize::new(0));
    let conversions = Conversions::new(
        counting(Arc::clone(&calls)),
        cache_bytes,
        Duration::from_millis(100),
        4,
    );
    (root, path, conversions, calls)
}

#[test]
fn converts_once_then_serves_from_the_cache() {
    let (_root, path, conversions, calls) = setup("conv-cache", 1 << 20);
    assert_eq!(conversions.get(&path, Step::Info).text.len(), 100);
    assert_eq!(conversions.get(&path, Step::Info).text.len(), 100);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    std::fs::write(&path, b"changed size").unwrap();
    let _ = conversions.get(&path, Step::Info);
    assert_eq!(calls.load(Ordering::SeqCst), 2, "a new size is a new version");
}

#[test]
fn a_panicking_conversion_becomes_a_failed_step() {
    let (_root, path, conversions, _calls) = setup("conv-panic", 1 << 20);
    let failed = conversions.get(&path, Step::Json);
    assert!(failed.failed);
    assert!(
        failed.problems[0].contains("panicked on purpose"),
        "{:?}",
        failed.problems
    );
    assert!(!conversions.get(&path, Step::Info).failed, "others still work");
}

#[test]
fn a_slow_conversion_answers_within_the_budget_and_is_cached_later() {
    let (_root, path, conversions, calls) = setup("conv-slow", 1 << 20);
    let waiting = conversions.get(&path, Step::Pictures);
    assert!(
        waiting.problems[0].contains("still converting"),
        "{:?}",
        waiting.problems
    );
    std::thread::sleep(Duration::from_millis(600));
    assert!(!conversions.get(&path, Step::Pictures).failed);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn the_cache_is_capped_by_bytes() {
    let (_root, path, conversions, calls) = setup("conv-cap", 400);
    for step in [
        Step::Info,
        Step::Text("auto"),
        Step::Text("mac-roman"),
        Step::Info,
    ] {
        let _ = conversions.get(&path, step);
    }
    assert!(conversions.cached_bytes() <= 400);
    assert_eq!(
        calls.load(Ordering::SeqCst),
        4,
        "Info was evicted and converted again"
    );
}
