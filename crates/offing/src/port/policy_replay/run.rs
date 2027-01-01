//! Port of `src/policy-replay/run.ts`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier, Condvar, Mutex, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde::ser::SerializeMap;
use serde_json::{Value, json};

use crate::port::policy_replay::cache::{ReplayScanCache, replay_scan_key_parts};
use crate::port::policy_replay::contracts::{
    ReplayRevisions, ReplayRunner, ReplaySample, ReplaySampleState, ReplayStopReason, ReplayTiming,
    ReplayUnit,
};
use crate::port::required::{CoreResult, JsError, js_string};

#[derive(Clone, Debug, PartialEq)]
pub enum Scanned<Scan> {
    Scanned(Scan),
    NoData(String),
    Unsupported(String),
    Error(String),
}

impl<Scan> Scanned<Scan> {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Scanned(_) => "scanned",
            Self::NoData(_) => "no-data",
            Self::Unsupported(_) => "unsupported",
            Self::Error(_) => "error",
        }
    }

    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Scanned(_) => None,
            Self::NoData(reason) | Self::Unsupported(reason) | Self::Error(reason) => Some(reason),
        }
    }
}

pub trait ReplayClock {
    fn now_ms(&self) -> f64;
}

impl<F: Fn() -> f64> ReplayClock for F {
    fn now_ms(&self) -> f64 {
        self()
    }
}

pub struct SystemClock;

impl ReplayClock for SystemClock {
    fn now_ms(&self) -> f64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis() as f64)
            .unwrap_or(0.0)
    }
}

pub fn system_clock() -> &'static SystemClock {
    static CLOCK: SystemClock = SystemClock;
    &CLOCK
}

#[derive(Clone, Debug, Default)]
pub struct ReplaySignal {
    aborted: Arc<AtomicBool>,
}

impl ReplaySignal {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_aborted(&self) -> bool {
        self.aborted.load(Ordering::SeqCst)
    }

    pub fn abort(&self) {
        self.aborted.store(true, Ordering::SeqCst);
    }

    pub fn throw_if_aborted(&self) -> CoreResult<()> {
        if self.is_aborted() {
            Err(JsError::new("AbortError", "This operation was aborted"))
        } else {
            Ok(())
        }
    }
}

/// Scan seam. The budget timer aborts the [`ReplaySignal`] at the deadline, and the caller stops
/// waiting even when the scan ignores it: the caller returns with the sample pending while the
/// detached scan finishes on its own. Any late result is discarded without changing outcomes,
/// durations, or the cache. Cooperative scans can poll [`ReplaySignal::is_aborted`] to stop earlier.
pub trait ReplayScan<Scan> {
    fn scan(
        &self,
        revisions: &ReplayRevisions,
        provenance: &Value,
        signal: &ReplaySignal,
    ) -> CoreResult<Scanned<Scan>>;
}

impl<Scan, F> ReplayScan<Scan> for F
where
    F: Fn(&ReplayRevisions, &Value, &ReplaySignal) -> CoreResult<Scanned<Scan>>,
{
    fn scan(
        &self,
        revisions: &ReplayRevisions,
        provenance: &Value,
        signal: &ReplaySignal,
    ) -> CoreResult<Scanned<Scan>> {
        self(revisions, provenance, signal)
    }
}

pub trait ReplayEvaluate<Scan, Decision> {
    fn evaluate(
        &self,
        scan: &Scan,
        policy: &Value,
        provenance: &Value,
        revisions: &ReplayRevisions,
    ) -> CoreResult<Decision>;
}

impl<Scan, Decision, F> ReplayEvaluate<Scan, Decision> for F
where
    F: Fn(&Scan, &Value, &Value, &ReplayRevisions) -> CoreResult<Decision>,
{
    fn evaluate(
        &self,
        scan: &Scan,
        policy: &Value,
        provenance: &Value,
        revisions: &ReplayRevisions,
    ) -> CoreResult<Decision> {
        self(scan, policy, provenance, revisions)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReplayDecision<Decision> {
    pub policy: Value,
    pub decision: Decision,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReplayOutcome<Scan, Decision> {
    Unknown {
        sample: ReplaySample,
    },
    Excluded {
        sample: ReplaySample,
    },
    Pending {
        sample: ReplaySample,
    },
    NoData {
        sample: ReplaySample,
        reason: String,
    },
    Unsupported {
        sample: ReplaySample,
        reason: String,
    },
    Error {
        sample: ReplaySample,
        reason: String,
    },
    Evaluated {
        sample: ReplaySample,
        evidence: Scan,
        decisions: Vec<ReplayDecision<Decision>>,
    },
}

impl<Scan, Decision> ReplayOutcome<Scan, Decision> {
    pub fn state(&self) -> &'static str {
        match self {
            Self::Unknown { .. } => "unknown",
            Self::Excluded { .. } => "excluded",
            Self::Pending { .. } => "pending",
            Self::NoData { .. } => "no-data",
            Self::Unsupported { .. } => "unsupported",
            Self::Error { .. } => "error",
            Self::Evaluated { .. } => "evaluated",
        }
    }

    pub fn sample(&self) -> &ReplaySample {
        match self {
            Self::Unknown { sample }
            | Self::Excluded { sample }
            | Self::Pending { sample }
            | Self::NoData { sample, .. }
            | Self::Unsupported { sample, .. }
            | Self::Error { sample, .. }
            | Self::Evaluated { sample, .. } => sample,
        }
    }
}

impl<Scan: Serialize, Decision: Serialize> Serialize for ReplayOutcome<Scan, Decision> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unknown { sample } => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("state", "unknown")?;
                map.serialize_entry("sample", sample)?;
                map.end()
            }
            Self::Excluded { sample } => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("state", "excluded")?;
                map.serialize_entry("sample", sample)?;
                map.end()
            }
            Self::Pending { sample } => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("state", "pending")?;
                map.serialize_entry("sample", sample)?;
                map.end()
            }
            Self::NoData { sample, reason } => {
                let mut map = serializer.serialize_map(Some(3))?;
                map.serialize_entry("state", "no-data")?;
                map.serialize_entry("reason", reason)?;
                map.serialize_entry("sample", sample)?;
                map.end()
            }
            Self::Unsupported { sample, reason } => {
                let mut map = serializer.serialize_map(Some(3))?;
                map.serialize_entry("state", "unsupported")?;
                map.serialize_entry("reason", reason)?;
                map.serialize_entry("sample", sample)?;
                map.end()
            }
            Self::Error { sample, reason } => {
                let mut map = serializer.serialize_map(Some(3))?;
                map.serialize_entry("state", "error")?;
                map.serialize_entry("reason", reason)?;
                map.serialize_entry("sample", sample)?;
                map.end()
            }
            Self::Evaluated {
                sample,
                evidence,
                decisions,
            } => {
                let mut map = serializer.serialize_map(Some(4))?;
                map.serialize_entry("state", "evaluated")?;
                map.serialize_entry("sample", sample)?;
                map.serialize_entry("evidence", evidence)?;
                map.serialize_entry("decisions", decisions)?;
                map.end()
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayRun<Scan, Decision> {
    pub outcomes: Vec<ReplayOutcome<Scan, Decision>>,
    pub timing: ReplayTiming,
    pub stop_reason: ReplayStopReason,
}

#[derive(Clone, Debug, Default)]
pub struct TimingMetrics {
    pub durations: Vec<f64>,
    pub cache_hits: u64,
}

/// ```typescript
/// timing(metrics: Metrics)
/// ```
pub fn timing(metrics: &TimingMetrics, runner: &Value) -> ReplayTiming {
    let mut values = metrics.durations.clone();
    values.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    let mid = values.len() / 2;
    let upper = values.get(mid).copied();
    let median_ms = match upper {
        None => None,
        Some(upper) if values.len() % 2 == 1 => Some(upper),
        Some(upper) => Some((values.get(mid - 1).copied().unwrap_or(upper) + upper) / 2.0),
    };
    let p95_ms = if values.is_empty() {
        None
    } else {
        let index = ((values.len() as f64 * 0.95).ceil() as isize) - 1;
        usize::try_from(index)
            .ok()
            .and_then(|index| values.get(index).copied())
    };
    let field = |key: &str| {
        runner
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    ReplayTiming {
        scanned: values.len() as u64,
        cache_hits: metrics.cache_hits,
        median_ms,
        p95_ms,
        runner: ReplayRunner {
            platform: field("platform"),
            arch: field("arch"),
            node: field("node"),
        },
    }
}

fn node_platform() -> String {
    match std::env::consts::OS {
        "macos" => "darwin".into(),
        "windows" => "win32".into(),
        other => other.into(),
    }
}

fn node_arch() -> String {
    match std::env::consts::ARCH {
        "x86_64" => "x64".into(),
        "x86" => "ia32".into(),
        "aarch64" => "arm64".into(),
        other => other.into(),
    }
}

pub fn default_runner() -> Value {
    let node = std::env::var("OFFING_NODE_VERSION")
        .ok()
        .or_else(|| option_env!("OFFING_NODE_VERSION").map(str::to_owned))
        .unwrap_or_else(|| "rust".into());
    json!({
        "platform": node_platform(),
        "arch": node_arch(),
        "node": node,
    })
}

/// ```typescript
/// errorMessage(error: unknown): string
/// ```
pub fn error_message(error: &Value) -> String {
    if let Some(message) = error.get("message").and_then(Value::as_str) {
        return message.to_owned();
    }
    js_string(Some(error))
}

pub struct ReplayRunOptions<Scan, Decision> {
    pub provenance: Arc<Value>,
    pub policies: Arc<Vec<Value>>,
    pub budget_ms: f64,
    pub concurrency: f64,
    pub cache: Arc<dyn ReplayScanCache<Scan> + Send + Sync>,
    pub scan: Arc<dyn ReplayScan<Scan> + Send + Sync>,
    pub evaluate: Arc<dyn ReplayEvaluate<Scan, Decision> + Send + Sync>,
    pub clock: Arc<dyn ReplayClock + Send + Sync>,
    pub runner: Option<Value>,
}

impl<Scan, Decision> ReplayRunOptions<Scan, Decision> {
    pub fn new(
        provenance: Value,
        policies: Vec<Value>,
        budget_ms: f64,
        concurrency: f64,
        cache: Arc<dyn ReplayScanCache<Scan> + Send + Sync>,
        scan: Arc<dyn ReplayScan<Scan> + Send + Sync>,
        evaluate: Arc<dyn ReplayEvaluate<Scan, Decision> + Send + Sync>,
    ) -> Self {
        Self {
            provenance: Arc::new(provenance),
            policies: Arc::new(policies),
            budget_ms,
            concurrency,
            cache,
            scan,
            evaluate,
            clock: Arc::new(SystemClock),
            runner: None,
        }
    }

    pub fn with_clock(mut self, clock: Arc<dyn ReplayClock + Send + Sync>) -> Self {
        self.clock = clock;
        self
    }

    pub fn with_runner(mut self, runner: Value) -> Self {
        self.runner = Some(runner);
        self
    }
}

fn is_safe_integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0
}

pub fn validate_options(budget_ms: f64, concurrency: f64) -> CoreResult<()> {
    if !is_safe_integer(budget_ms) || budget_ms < 1.0 || budget_ms > 2_147_483_647.0 {
        return Err(JsError::new(
            "RangeError",
            "Replay budget must be between 1 and 2147483647 milliseconds.",
        ));
    }
    if !is_safe_integer(concurrency) || concurrency < 1.0 {
        return Err(JsError::new(
            "RangeError",
            "Replay concurrency must be a positive integer.",
        ));
    }
    Ok(())
}

pub fn initial_outcome<Scan, Decision>(sample: &ReplaySample) -> ReplayOutcome<Scan, Decision> {
    match sample.state {
        ReplaySampleState::Ready => ReplayOutcome::Pending {
            sample: sample.clone(),
        },
        ReplaySampleState::Unknown => ReplayOutcome::Unknown {
            sample: sample.clone(),
        },
        ReplaySampleState::Excluded => ReplayOutcome::Excluded {
            sample: sample.clone(),
        },
    }
}

/// ```typescript
/// evaluateSample<Scan, Decision>(sample: ReadySample, result: Scanned<Scan> | undefined, options: ReplayRunOptions<Scan, Decision>): Outcome<Scan, Decision>
/// ```
pub fn evaluate_sample<Scan, Decision>(
    sample: &ReplaySample,
    result: Option<Scanned<Scan>>,
    policies: &[Value],
    provenance: &Value,
    evaluate: &dyn ReplayEvaluate<Scan, Decision>,
) -> ReplayOutcome<Scan, Decision> {
    let Some(result) = result else {
        return ReplayOutcome::Pending {
            sample: sample.clone(),
        };
    };
    let value = match result {
        Scanned::Scanned(value) => value,
        Scanned::NoData(reason) => {
            return ReplayOutcome::NoData {
                sample: sample.clone(),
                reason,
            };
        }
        Scanned::Unsupported(reason) => {
            return ReplayOutcome::Unsupported {
                sample: sample.clone(),
                reason,
            };
        }
        Scanned::Error(reason) => {
            return ReplayOutcome::Error {
                sample: sample.clone(),
                reason,
            };
        }
    };
    let revisions = sample.revisions.clone().unwrap_or(ReplayRevisions {
        base: String::new(),
        head: String::new(),
    });
    let mut decisions = Vec::with_capacity(policies.len());
    for policy in policies {
        match evaluate.evaluate(&value, policy, provenance, &revisions) {
            Ok(decision) => decisions.push(ReplayDecision {
                policy: policy.clone(),
                decision,
            }),
            Err(error) => {
                return ReplayOutcome::Error {
                    sample: sample.clone(),
                    reason: error.message,
                };
            }
        }
    }
    ReplayOutcome::Evaluated {
        sample: sample.clone(),
        evidence: value,
        decisions,
    }
}

struct ScanSlot<Scan> {
    result: Mutex<Option<Option<Scanned<Scan>>>>,
    ready: Condvar,
}

impl<Scan> ScanSlot<Scan> {
    fn new() -> Self {
        Self {
            result: Mutex::new(None),
            ready: Condvar::new(),
        }
    }
}

enum ScanPlan<Scan> {
    Immediate(Scanned<Scan>),
    Wait(Arc<ScanSlot<Scan>>),
    Run {
        slot: Arc<ScanSlot<Scan>>,
        key: String,
        revisions: ReplayRevisions,
    },
}

/// ```typescript
/// runReplay<Scan, Decision>(samples: readonly ReplaySample[], options: ReplayRunOptions<Scan, Decision>)
/// ```
pub fn run_replay<Scan, Decision>(
    samples: &[ReplaySample],
    options: &ReplayRunOptions<Scan, Decision>,
) -> CoreResult<ReplayRun<Scan, Decision>>
where
    Scan: Clone + Send + Sync + 'static,
    Decision: Send + 'static,
{
    validate_options(options.budget_ms, options.concurrency)?;
    let started = options.clock.now_ms();
    let deadline = started + options.budget_ms;
    let signal = ReplaySignal::new();
    let runner = options.runner.clone().unwrap_or_else(default_runner);
    let mut initial: Vec<Option<ReplayOutcome<Scan, Decision>>> = samples
        .iter()
        .map(|sample| Some(initial_outcome::<Scan, Decision>(sample)))
        .collect();
    let total = initial.len();
    let mut metrics = TimingMetrics::default();
    if total > 0 {
        let worker_count = ((options.concurrency as usize).max(1)).min(total);
        let (done_tx, done_rx) = mpsc::channel::<()>();
        let timer_signal = signal.clone();
        let budget = Duration::from_secs_f64((options.budget_ms / 1000.0).max(0.0));
        let timer = std::thread::spawn(move || {
            if done_rx.recv_timeout(budget).is_err() {
                timer_signal.abort();
            }
        });
        let outcomes = Mutex::new(initial);
        let metrics_shared = Mutex::new(TimingMetrics::default());
        let active: Mutex<HashMap<String, Arc<ScanSlot<Scan>>>> = Mutex::new(HashMap::new());
        let next_index = Mutex::new(0usize);
        let barrier = Barrier::new(worker_count);
        std::thread::scope(|scope| {
            for _ in 0..worker_count {
                let outcomes = &outcomes;
                let metrics_shared = &metrics_shared;
                let active = &active;
                let next_index = &next_index;
                let barrier = &barrier;
                let signal = &signal;
                scope.spawn(move || {
                    let mut first_iteration = true;
                    loop {
                        let expired = signal.is_aborted() || options.clock.now_ms() >= deadline;
                        if expired {
                            signal.abort();
                        }
                        let mut work: Option<(usize, ReplaySample, ScanPlan<Scan>)> = None;
                        if !expired {
                            let claimed = {
                                let mut next = next_index.lock().unwrap();
                                let mut found = None;
                                while *next < total {
                                    let index = *next;
                                    *next += 1;
                                    let pending = {
                                        let guard = outcomes.lock().unwrap();
                                        matches!(
                                            guard.get(index),
                                            Some(Some(ReplayOutcome::Pending { .. }))
                                        )
                                    };
                                    if pending {
                                        found = Some(index);
                                        break;
                                    }
                                }
                                found
                            };
                            if let Some(index) = claimed {
                                let sample = {
                                    let guard = outcomes.lock().unwrap();
                                    match guard.get(index) {
                                        Some(Some(ReplayOutcome::Pending { sample })) => {
                                            sample.clone()
                                        }
                                        _ => continue,
                                    }
                                };
                                if let Some(revisions) = sample.revisions.clone() {
                                    let plan = match replay_scan_key_parts(
                                        &revisions.base,
                                        &revisions.head,
                                        options.provenance.as_ref(),
                                    ) {
                                        Ok(key) => {
                                            let mut active_guard = active.lock().unwrap();
                                            if let Some(cached) = options.cache.get(&key) {
                                                metrics_shared.lock().unwrap().cache_hits += 1;
                                                ScanPlan::Immediate(Scanned::Scanned(cached))
                                            } else if let Some(slot) = active_guard.get(&key) {
                                                ScanPlan::Wait(slot.clone())
                                            } else {
                                                let slot = Arc::new(ScanSlot::new());
                                                active_guard.insert(key.clone(), slot.clone());
                                                ScanPlan::Run {
                                                    slot,
                                                    key,
                                                    revisions,
                                                }
                                            }
                                        }
                                        Err(error) => {
                                            ScanPlan::Immediate(Scanned::Error(error.message))
                                        }
                                    };
                                    work = Some((index, sample, plan));
                                }
                            }
                        }
                        if first_iteration {
                            barrier.wait();
                            first_iteration = false;
                        }
                        let Some((index, sample, plan)) = work else {
                            break;
                        };
                        let result = match plan {
                            ScanPlan::Immediate(scanned) => Some(scanned),
                            ScanPlan::Wait(slot) => {
                                let mut result = None;
                                loop {
                                    let guard = slot.result.lock().unwrap();
                                    if let Some(value) = guard.as_ref() {
                                        result = value.clone();
                                        break;
                                    }
                                    if signal.is_aborted() || options.clock.now_ms() >= deadline {
                                        signal.abort();
                                        break;
                                    }
                                    let _ = slot
                                        .ready
                                        .wait_timeout(guard, Duration::from_millis(1))
                                        .unwrap();
                                }
                                result
                            }
                            ScanPlan::Run {
                                slot,
                                key,
                                revisions,
                            } => {
                                let scanned = if signal.is_aborted()
                                    || options.clock.now_ms() >= deadline
                                {
                                    signal.abort();
                                    None
                                } else {
                                    let started_scan = options.clock.now_ms();
                                    let (sender, receiver) =
                                        mpsc::channel::<(CoreResult<Scanned<Scan>>, f64)>();
                                    let thread_scan = Arc::clone(&options.scan);
                                    let thread_clock = Arc::clone(&options.clock);
                                    let thread_provenance = Arc::clone(&options.provenance);
                                    let thread_signal = signal.clone();
                                    let thread_revisions = revisions.clone();
                                    std::thread::spawn(move || {
                                        let result = thread_scan.scan(
                                            &thread_revisions,
                                            &thread_provenance,
                                            &thread_signal,
                                        );
                                        let finished = thread_clock.now_ms();
                                        let _ = sender.send((result, finished));
                                    });
                                    let mut received: Option<(CoreResult<Scanned<Scan>>, f64)> =
                                        None;
                                    loop {
                                        match receiver.try_recv() {
                                            Ok(value) => {
                                                received = Some(value);
                                                break;
                                            }
                                            Err(mpsc::TryRecvError::Disconnected) => {
                                                received = Some((
                                                    Err(JsError::error(
                                                        "replay scan worker stopped",
                                                    )),
                                                    options.clock.now_ms(),
                                                ));
                                                break;
                                            }
                                            Err(mpsc::TryRecvError::Empty) => {}
                                        }
                                        if signal.is_aborted() || options.clock.now_ms() >= deadline
                                        {
                                            signal.abort();
                                            break;
                                        }
                                        if let Ok(value) =
                                            receiver.recv_timeout(Duration::from_millis(1))
                                        {
                                            received = Some(value);
                                            break;
                                        }
                                    }
                                    match received {
                                        Some((result, finished_scan))
                                            if !signal.is_aborted()
                                                && options.clock.now_ms() < deadline
                                                && finished_scan < deadline =>
                                        {
                                            let scanned = match result {
                                                Ok(scanned) => scanned,
                                                Err(error) => Scanned::Error(error.message),
                                            };
                                            metrics_shared
                                                .lock()
                                                .unwrap()
                                                .durations
                                                .push(finished_scan - started_scan);
                                            Some(scanned)
                                        }
                                        _ => {
                                            signal.abort();
                                            None
                                        }
                                    }
                                };
                                {
                                    let mut active_guard = active.lock().unwrap();
                                    if let Some(Scanned::Scanned(value)) = &scanned
                                        && !signal.is_aborted()
                                    {
                                        options.cache.set(&key, value);
                                    }
                                    active_guard.remove(&key);
                                }
                                {
                                    let mut guard = slot.result.lock().unwrap();
                                    *guard = Some(scanned.clone());
                                    slot.ready.notify_all();
                                }
                                scanned
                            }
                        };
                        let outcome = evaluate_sample(
                            &sample,
                            result,
                            options.policies.as_slice(),
                            options.provenance.as_ref(),
                            options.evaluate.as_ref(),
                        );
                        outcomes.lock().unwrap()[index] = Some(outcome);
                    }
                });
            }
        });
        let _ = done_tx.send(());
        let _ = timer.join();
        initial = outcomes.into_inner().unwrap();
        metrics = metrics_shared.into_inner().unwrap();
    }
    let outcomes: Vec<ReplayOutcome<Scan, Decision>> = initial
        .into_iter()
        .map(|outcome| {
            outcome.unwrap_or_else(|| ReplayOutcome::Pending {
                sample: ReplaySample::ready(
                    String::new(),
                    ReplayUnit::Commit {
                        head: String::new(),
                    },
                    ReplayRevisions {
                        base: String::new(),
                        head: String::new(),
                    },
                ),
            })
        })
        .collect();
    let stop_reason = if outcomes
        .iter()
        .any(|outcome| matches!(outcome, ReplayOutcome::Pending { .. }))
    {
        ReplayStopReason::TimeBudget
    } else {
        ReplayStopReason::Complete
    };
    Ok(ReplayRun {
        outcomes,
        timing: timing(&metrics, &runner),
        stop_reason,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::policy_replay::contracts::{ReplayRevisions, ReplaySampleReason, ReplayUnit};
    use serde_json::json;
    use std::collections::HashMap;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::Duration;

    struct FakeClock {
        now: Mutex<f64>,
    }

    impl FakeClock {
        fn new(start: f64) -> Self {
            Self {
                now: Mutex::new(start),
            }
        }

        fn advance(&self, milliseconds: f64) {
            *self.now.lock().unwrap() += milliseconds;
        }
    }

    impl ReplayClock for FakeClock {
        fn now_ms(&self) -> f64 {
            *self.now.lock().unwrap()
        }
    }

    struct MemoryCache {
        values: Mutex<HashMap<String, Value>>,
        sets: AtomicUsize,
    }

    impl MemoryCache {
        fn new() -> Self {
            Self {
                values: Mutex::new(HashMap::new()),
                sets: AtomicUsize::new(0),
            }
        }
    }

    impl ReplayScanCache<Value> for MemoryCache {
        fn get(&self, key: &str) -> Option<Value> {
            self.values.lock().unwrap().get(key).cloned()
        }

        fn set(&self, key: &str, value: &Value) {
            self.sets.fetch_add(1, Ordering::SeqCst);
            self.values
                .lock()
                .unwrap()
                .insert(key.to_owned(), value.clone());
        }
    }

    fn provenance() -> Value {
        json!({
            "evaluatedAt": "2026-12-28T00:00:00Z",
            "engineVersion": "0.1.9",
            "ebbDataVersion": "ebb",
            "scanConfigDigest": "cfg",
            "selection": {"kind": "local", "tip": "b".repeat(40), "last": 5}
        })
    }

    fn ready(id: &str, base: &str, head: &str) -> ReplaySample {
        ReplaySample::ready(
            id,
            ReplayUnit::Commit { head: head.into() },
            ReplayRevisions {
                base: base.into(),
                head: head.into(),
            },
        )
    }

    #[test]
    fn validates_budget_and_concurrency_ranges() {
        let budget = validate_options(0.0, 2.0).unwrap_err();
        assert_eq!(budget.name, "RangeError");
        assert_eq!(
            budget.message,
            "Replay budget must be between 1 and 2147483647 milliseconds."
        );
        assert!(validate_options(2_147_483_648.0, 1.0).is_err());
        let concurrency = validate_options(1000.0, 0.0).unwrap_err();
        assert_eq!(concurrency.name, "RangeError");
        assert_eq!(
            concurrency.message,
            "Replay concurrency must be a positive integer."
        );
        assert!(validate_options(1000.0, 2.0).is_ok());
    }

    #[test]
    fn runs_evaluates_and_reuses_cache_through_injected_seams() {
        let provenance = provenance();
        let policies = vec![
            json!({"id": "observe", "mode": "observe"}),
            json!({"id": "protect", "mode": "protect"}),
        ];
        let cache = Arc::new(MemoryCache::new());
        let clock = Arc::new(FakeClock::new(1000.0));
        let scanned = Arc::new(Mutex::new(0usize));
        let scan_clock = Arc::clone(&clock);
        let scan_scanned = Arc::clone(&scanned);
        let scan = move |revisions: &ReplayRevisions,
                         _provenance: &Value,
                         _signal: &ReplaySignal|
              -> CoreResult<Scanned<Value>> {
            *scan_scanned.lock().unwrap() += 1;
            scan_clock.advance(10.0);
            Ok(Scanned::Scanned(json!({"head": revisions.head})))
        };
        let evaluate = |scan: &Value,
                        policy: &Value,
                        _provenance: &Value,
                        revisions: &ReplayRevisions|
         -> CoreResult<Value> {
            Ok(json!({
                "policy": policy.get("id").cloned().unwrap_or(Value::Null),
                "value": scan.get("head").cloned().unwrap_or(Value::Null),
                "head": revisions.head,
            }))
        };
        let samples = vec![
            ready("s1", &"a".repeat(40), &"b".repeat(40)),
            ready("s2", &"a".repeat(40), &"b".repeat(40)),
        ];
        let cache_ref: Arc<dyn ReplayScanCache<Value> + Send + Sync> = cache.clone();
        let clock_ref: Arc<dyn ReplayClock + Send + Sync> = clock.clone();
        let options = ReplayRunOptions::new(
            provenance,
            policies,
            10_000.0,
            2.0,
            cache_ref,
            Arc::new(scan),
            Arc::new(evaluate),
        )
        .with_clock(clock_ref)
        .with_runner(json!({"platform": "linux", "arch": "x64", "node": "v24"}));
        let run = run_replay(&samples, &options).unwrap();
        assert_eq!(*scanned.lock().unwrap(), 1);
        assert_eq!(run.timing.scanned, 1);
        assert_eq!(run.timing.cache_hits, 0);
        assert_eq!(run.timing.median_ms, Some(10.0));
        assert_eq!(run.stop_reason, ReplayStopReason::Complete);
        assert!(
            run.outcomes
                .iter()
                .all(|outcome| outcome.state() == "evaluated")
        );
        let value = serde_json::to_value(&run).unwrap();
        assert_eq!(value["stopReason"], json!("complete"));
        assert_eq!(value["outcomes"][0]["state"], json!("evaluated"));
        assert_eq!(
            value["outcomes"][0]["decisions"][1]["decision"]["policy"],
            json!("protect")
        );
    }

    #[test]
    fn records_scan_and_evaluate_errors_per_sample() {
        let provenance = provenance();
        let policies = vec![json!({"id": "observe", "mode": "observe"})];
        let cache = Arc::new(MemoryCache::new());
        let clock = Arc::new(FakeClock::new(0.0));
        let scan = |revisions: &ReplayRevisions,
                    _provenance: &Value,
                    _signal: &ReplaySignal|
         -> CoreResult<Scanned<Value>> {
            match revisions.head.as_str() {
                head if head.starts_with('b') => Err(JsError::error("scan failed")),
                head if head.starts_with('c') => Ok(Scanned::Unsupported("no runner".into())),
                _ => Ok(Scanned::Scanned(json!({"head": revisions.head}))),
            }
        };
        let evaluate = |_scan: &Value,
                        _policy: &Value,
                        _provenance: &Value,
                        _revisions: &ReplayRevisions|
         -> CoreResult<Value> { Err(JsError::error("evaluate failed")) };
        let samples = vec![
            ready("s1", &"a".repeat(40), &"b".repeat(40)),
            ready("s2", &"b".repeat(40), &"c".repeat(40)),
            ready("s3", &"c".repeat(40), &"d".repeat(40)),
        ];
        let cache_ref: Arc<dyn ReplayScanCache<Value> + Send + Sync> = cache.clone();
        let clock_ref: Arc<dyn ReplayClock + Send + Sync> = clock.clone();
        let options = ReplayRunOptions::new(
            provenance,
            policies,
            10_000.0,
            2.0,
            cache_ref,
            Arc::new(scan),
            Arc::new(evaluate),
        )
        .with_clock(clock_ref)
        .with_runner(json!({"platform": "linux", "arch": "x64", "node": "v24"}));
        let run = run_replay(&samples, &options).unwrap();
        assert_eq!(run.outcomes[0].state(), "error");
        assert_eq!(
            serde_json::to_value(&run.outcomes[0]).unwrap()["reason"],
            json!("scan failed")
        );
        assert_eq!(run.outcomes[1].state(), "unsupported");
        assert_eq!(
            serde_json::to_value(&run.outcomes[1]).unwrap()["reason"],
            json!("no runner")
        );
        assert_eq!(run.outcomes[2].state(), "error");
        assert_eq!(
            serde_json::to_value(&run.outcomes[2]).unwrap()["reason"],
            json!("evaluate failed")
        );
        assert_eq!(run.stop_reason, ReplayStopReason::Complete);
    }

    #[test]
    fn time_budget_leaves_later_samples_pending() {
        let provenance = provenance();
        let policies = vec![json!({"id": "observe", "mode": "observe"})];
        let cache = Arc::new(MemoryCache::new());
        let clock = Arc::new(FakeClock::new(1000.0));
        let scan_clock = Arc::clone(&clock);
        let scan = move |_revisions: &ReplayRevisions,
                         _provenance: &Value,
                         _signal: &ReplaySignal|
              -> CoreResult<Scanned<Value>> {
            scan_clock.advance(300.0);
            Ok(Scanned::Scanned(json!({"ok": true})))
        };
        let evaluate = |_scan: &Value,
                        _policy: &Value,
                        _provenance: &Value,
                        _revisions: &ReplayRevisions|
         -> CoreResult<Value> { Ok(json!(true)) };
        let samples = vec![
            ready("s1", &"a".repeat(40), &"b".repeat(40)),
            ready("s2", &"b".repeat(40), &"c".repeat(40)),
        ];
        let cache_ref: Arc<dyn ReplayScanCache<Value> + Send + Sync> = cache.clone();
        let clock_ref: Arc<dyn ReplayClock + Send + Sync> = clock.clone();
        let options = ReplayRunOptions::new(
            provenance,
            policies,
            30.0,
            1.0,
            cache_ref,
            Arc::new(scan),
            Arc::new(evaluate),
        )
        .with_clock(clock_ref)
        .with_runner(json!({"platform": "linux", "arch": "x64", "node": "v24"}));
        let run = run_replay(&samples, &options).unwrap();
        assert_eq!(run.stop_reason, ReplayStopReason::TimeBudget);
        assert_eq!(run.outcomes[0].state(), "pending");
        assert_eq!(run.outcomes[0].state(), "pending");
        assert_eq!(run.timing.scanned, 0);
    }

    #[test]
    fn sequential_duplicates_use_the_cache_after_the_scan() {
        let provenance = provenance();
        let policies = vec![json!({"id": "observe", "mode": "observe"})];
        let cache = Arc::new(MemoryCache::new());
        let clock = Arc::new(FakeClock::new(1000.0));
        let scan = |_revisions: &ReplayRevisions,
                    _provenance: &Value,
                    _signal: &ReplaySignal|
         -> CoreResult<Scanned<Value>> {
            Ok(Scanned::Scanned(json!({"ok": true})))
        };
        let evaluate = |_scan: &Value,
                        _policy: &Value,
                        _provenance: &Value,
                        _revisions: &ReplayRevisions|
         -> CoreResult<Value> { Ok(json!(true)) };
        let samples = vec![
            ready("s1", &"a".repeat(40), &"b".repeat(40)),
            ready("s2", &"a".repeat(40), &"b".repeat(40)),
        ];
        let cache_ref: Arc<dyn ReplayScanCache<Value> + Send + Sync> = cache.clone();
        let clock_ref: Arc<dyn ReplayClock + Send + Sync> = clock.clone();
        let options = ReplayRunOptions::new(
            provenance,
            policies,
            10_000.0,
            1.0,
            cache_ref,
            Arc::new(scan),
            Arc::new(evaluate),
        )
        .with_clock(clock_ref)
        .with_runner(json!({"platform": "linux", "arch": "x64", "node": "v24"}));
        let run = run_replay(&samples, &options).unwrap();
        assert_eq!(run.stop_reason, ReplayStopReason::Complete);
        assert_eq!(run.timing.scanned, 1);
        assert_eq!(run.timing.cache_hits, 1);
    }

    #[test]
    fn time_budget_returns_before_a_blocked_scan_releases_and_discards_its_late_result() {
        let provenance = provenance();
        let policies = vec![json!({"id": "observe", "mode": "observe"})];
        let cache = Arc::new(MemoryCache::new());
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel::<()>();
        let release_rx = Mutex::new(release_rx);
        let (done_tx, done_rx) = mpsc::channel();
        let finished = Arc::new(AtomicBool::new(false));
        let scan_finished = Arc::clone(&finished);
        let scan = move |_revisions: &ReplayRevisions,
                         _provenance: &Value,
                         _signal: &ReplaySignal|
              -> CoreResult<Scanned<Value>> {
            let _ = started_tx.send(());
            let _ = release_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(5));
            scan_finished.store(true, Ordering::SeqCst);
            let _ = done_tx.send(());
            Ok(Scanned::Scanned(json!({"late": true})))
        };
        let evaluated = Arc::new(AtomicUsize::new(0));
        let evaluate_counter = Arc::clone(&evaluated);
        let evaluate = move |_scan: &Value,
                             _policy: &Value,
                             _provenance: &Value,
                             _revisions: &ReplayRevisions|
              -> CoreResult<Value> {
            evaluate_counter.fetch_add(1, Ordering::SeqCst);
            Ok(json!(true))
        };
        let samples = vec![ready("s1", &"a".repeat(40), &"b".repeat(40))];
        let cache_ref: Arc<dyn ReplayScanCache<Value> + Send + Sync> = cache.clone();
        let options = ReplayRunOptions::new(
            provenance.clone(),
            policies,
            200.0,
            1.0,
            cache_ref,
            Arc::new(scan),
            Arc::new(evaluate),
        )
        .with_runner(json!({"platform": "linux", "arch": "x64", "node": "v24"}));
        let run = run_replay(&samples, &options).unwrap();
        assert_eq!(run.stop_reason, ReplayStopReason::TimeBudget);
        assert_eq!(run.outcomes[0].state(), "pending");
        assert_eq!(run.timing.scanned, 0);
        assert_eq!(run.timing.cache_hits, 0);
        assert_eq!(evaluated.load(Ordering::SeqCst), 0);
        assert!(
            started_rx.try_recv().is_ok(),
            "scan started before the deadline"
        );
        assert!(
            !finished.load(Ordering::SeqCst),
            "run returned while the scan was still blocked"
        );
        assert_eq!(cache.sets.load(Ordering::SeqCst), 0);
        release_tx.send(()).unwrap();
        done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(finished.load(Ordering::SeqCst));
        std::thread::sleep(Duration::from_millis(20));
        let key = replay_scan_key_parts(&"a".repeat(40), &"b".repeat(40), &provenance).unwrap();
        assert!(cache.get(&key).is_none());
        assert_eq!(cache.sets.load(Ordering::SeqCst), 0);
        assert_eq!(run.timing.scanned, 0);
        assert_eq!(run.outcomes[0].state(), "pending");
    }

    #[test]
    fn concurrent_distinct_scans_overlap() {
        let provenance = provenance();
        let policies = vec![json!({"id": "observe", "mode": "observe"})];
        let cache = Arc::new(MemoryCache::new());
        let clock = Arc::new(FakeClock::new(1000.0));
        let active = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let scan = {
            let active = Arc::clone(&active);
            let peak = Arc::clone(&peak);
            move |revisions: &ReplayRevisions,
                  _provenance: &Value,
                  _signal: &ReplaySignal|
                  -> CoreResult<Scanned<Value>> {
                let current = active.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(current, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(20));
                active.fetch_sub(1, Ordering::SeqCst);
                Ok(Scanned::Scanned(json!({"head": revisions.head})))
            }
        };
        let evaluate = |_scan: &Value,
                        _policy: &Value,
                        _provenance: &Value,
                        _revisions: &ReplayRevisions|
         -> CoreResult<Value> { Ok(json!(true)) };
        let samples = vec![
            ready("s1", &"a".repeat(40), &"b".repeat(40)),
            ready("s2", &"b".repeat(40), &"c".repeat(40)),
        ];
        let cache_ref: Arc<dyn ReplayScanCache<Value> + Send + Sync> = cache.clone();
        let clock_ref: Arc<dyn ReplayClock + Send + Sync> = clock.clone();
        let options = ReplayRunOptions::new(
            provenance,
            policies,
            10_000.0,
            2.0,
            cache_ref,
            Arc::new(scan),
            Arc::new(evaluate),
        )
        .with_clock(clock_ref)
        .with_runner(json!({"platform": "linux", "arch": "x64", "node": "v24"}));
        let run = run_replay(&samples, &options).unwrap();
        assert_eq!(run.stop_reason, ReplayStopReason::Complete);
        assert_eq!(run.timing.scanned, 2);
        assert_eq!(peak.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn aborting_timer_interrupts_a_waiting_scan() {
        let provenance = provenance();
        let policies = vec![json!({"id": "observe", "mode": "observe"})];
        let cache = Arc::new(MemoryCache::new());
        let scan = |_revisions: &ReplayRevisions,
                    _provenance: &Value,
                    signal: &ReplaySignal|
         -> CoreResult<Scanned<Value>> {
            let deadline = std::time::Instant::now() + Duration::from_millis(250);
            while !signal.is_aborted() && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(1));
            }
            Ok(Scanned::Scanned(json!({"ok": true})))
        };
        let evaluate = |_scan: &Value,
                        _policy: &Value,
                        _provenance: &Value,
                        _revisions: &ReplayRevisions|
         -> CoreResult<Value> { Ok(json!(true)) };
        let samples = vec![ready("s1", &"a".repeat(40), &"b".repeat(40))];
        let cache_ref: Arc<dyn ReplayScanCache<Value> + Send + Sync> = cache.clone();
        let options = ReplayRunOptions::new(
            provenance,
            policies,
            25.0,
            1.0,
            cache_ref,
            Arc::new(scan),
            Arc::new(evaluate),
        )
        .with_runner(json!({"platform": "linux", "arch": "x64", "node": "v24"}));
        let run = run_replay(&samples, &options).unwrap();
        assert_eq!(run.stop_reason, ReplayStopReason::TimeBudget);
        assert_eq!(run.outcomes[0].state(), "pending");
        assert_eq!(run.timing.scanned, 0);
    }

    #[test]
    fn initial_outcomes_keep_unknown_and_excluded_samples_unscanned() {
        let provenance = provenance();
        let policies = vec![json!({"id": "observe", "mode": "observe"})];
        let cache = Arc::new(MemoryCache::new());
        let clock = Arc::new(FakeClock::new(0.0));
        let scan = |_revisions: &ReplayRevisions,
                    _provenance: &Value,
                    _signal: &ReplaySignal|
         -> CoreResult<Scanned<Value>> {
            panic!("should not scan non-ready samples")
        };
        let evaluate = |_scan: &Value,
                        _policy: &Value,
                        _provenance: &Value,
                        _revisions: &ReplayRevisions|
         -> CoreResult<Value> { Ok(json!(true)) };
        let samples = vec![
            ReplaySample::unknown(
                "s0",
                ReplayUnit::Commit {
                    head: "a".repeat(40),
                },
                ReplaySampleReason::RootCommit,
            ),
            ReplaySample::excluded(
                "x",
                ReplayUnit::PullRequest { number: 1 },
                ReplaySampleReason::DuplicateRequest,
            ),
        ];
        let cache_ref: Arc<dyn ReplayScanCache<Value> + Send + Sync> = cache.clone();
        let clock_ref: Arc<dyn ReplayClock + Send + Sync> = clock.clone();
        let options = ReplayRunOptions::new(
            provenance,
            policies,
            10_000.0,
            2.0,
            cache_ref,
            Arc::new(scan),
            Arc::new(evaluate),
        )
        .with_clock(clock_ref)
        .with_runner(json!({"platform": "linux", "arch": "x64", "node": "v24"}));
        let run = run_replay(&samples, &options).unwrap();
        assert_eq!(run.outcomes[0].state(), "unknown");
        assert_eq!(run.outcomes[1].state(), "excluded");
        assert_eq!(run.stop_reason, ReplayStopReason::Complete);
        assert_eq!(run.timing.scanned, 0);
        assert_eq!(run.timing.median_ms, None);
        assert_eq!(run.timing.p95_ms, None);
    }

    #[test]
    fn timing_median_and_p95_follow_baseline_sorting() {
        let runner = json!({"platform": "linux", "arch": "x64", "node": "v24"});
        let metrics = TimingMetrics {
            durations: vec![10.0, 20.0, 30.0, 40.0],
            cache_hits: 3,
        };
        let result = timing(&metrics, &runner);
        assert_eq!(result.scanned, 4);
        assert_eq!(result.cache_hits, 3);
        assert_eq!(result.median_ms, Some(25.0));
        assert_eq!(result.p95_ms, Some(40.0));
        let single = timing(
            &TimingMetrics {
                durations: vec![12.5],
                cache_hits: 0,
            },
            &runner,
        );
        assert_eq!(single.median_ms, Some(12.5));
        assert_eq!(single.p95_ms, Some(12.5));
    }
}
