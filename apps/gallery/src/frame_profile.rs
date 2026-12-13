use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use gpui::{
    App,
    profiler::{FrameEvent, FrameTimingCollector, set_trace_enabled},
};

static CAPTURING: AtomicBool = AtomicBool::new(false);

struct CaptureGuard;

impl Drop for CaptureGuard {
    fn drop(&mut self) {
        CAPTURING.store(false, Ordering::Release);
    }
}

struct TraceGuard {
    enabled_here: bool,
}

impl TraceGuard {
    fn start() -> Self {
        Self {
            enabled_here: set_trace_enabled(true),
        }
    }

    fn finish(mut self) {
        if self.enabled_here {
            set_trace_enabled(false);
            self.enabled_here = false;
        }
    }
}

impl Drop for TraceGuard {
    fn drop(&mut self) {
        if self.enabled_here {
            set_trace_enabled(false);
        }
    }
}

pub(crate) fn capture(cx: &App) {
    if CAPTURING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    let executor = cx.background_executor().clone();
    cx.spawn(async move |_| {
        let _capture = CaptureGuard;
        executor.timer(Duration::from_secs(2)).await;
        let mut collector = FrameTimingCollector::new();
        let trace = TraceGuard::start();
        println!("Frame profile started (10 seconds)");
        executor.timer(Duration::from_secs(10)).await;
        let events = collector.collect_unseen();
        trace.finish();

        let mut draws = Vec::new();
        let mut submissions = Vec::new();
        for event in events {
            match event {
                FrameEvent::Draw(frame) => draws.push(frame.draw_end - frame.draw_start),
                FrameEvent::Present(frame) => submissions.extend(frame.animation_interval),
            }
        }
        report("CPU draw", &mut draws);
        report("Active frame submission interval", &mut submissions);
    })
    .detach();
}

fn report(label: &str, samples: &mut [Duration]) {
    let count = samples.len();
    if count == 0 {
        println!("{label}: 0 samples");
        return;
    }
    samples.sort_unstable();
    let milliseconds =
        |percentile: usize| samples[(count * percentile).div_ceil(100) - 1].as_secs_f64() * 1_000.;
    println!(
        "{label}: {count} samples, p50 {:.3} ms, p95 {:.3} ms, p99 {:.3} ms",
        milliseconds(50),
        milliseconds(95),
        milliseconds(99)
    );
}
