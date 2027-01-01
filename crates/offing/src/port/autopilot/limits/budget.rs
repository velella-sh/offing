//! Port of `src/autopilot/limits/budget.ts`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::Instant;

use serde_json::{Value, json};
use velella_ebb::validate::js::number as js_number;

pub const COUNTERS: [&str; 3] = ["turns", "tokens", "costCents"];

/// The counters a turn spends from the run budget.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BudgetUsage {
    pub turns: f64,
    pub tokens: f64,
    pub cost_cents: f64,
}

impl BudgetUsage {
    pub fn from_value(value: Option<&Value>) -> Self {
        let number = |key: &str| {
            value
                .and_then(|value| value.get(key))
                .and_then(Value::as_f64)
                .unwrap_or(f64::NAN)
        };
        Self {
            turns: number("turns"),
            tokens: number("tokens"),
            cost_cents: number("costCents"),
        }
    }

    pub fn to_value(&self) -> Value {
        json!({
            "turns": js_number(self.turns),
            "tokens": js_number(self.tokens),
            "costCents": js_number(self.cost_cents),
        })
    }
}

/// The four ceilings of a run or a turn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Limits {
    pub wall_time_ms: f64,
    pub turns: f64,
    pub tokens: f64,
    pub cost_cents: f64,
}

impl Limits {
    pub fn from_value(value: &Value) -> Self {
        let number = |key: &str| value.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN);
        Self {
            wall_time_ms: number("wallTimeMs"),
            turns: number("turns"),
            tokens: number("tokens"),
            cost_cents: number("costCents"),
        }
    }

    pub fn to_value(&self) -> Value {
        json!({
            "wallTimeMs": js_number(self.wall_time_ms),
            "turns": js_number(self.turns),
            "tokens": js_number(self.tokens),
            "costCents": js_number(self.cost_cents),
        })
    }
}

/// `performance.now()`: milliseconds since the first call in this process.
pub fn performance_now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    let start = START.get_or_init(Instant::now);
    start.elapsed().as_secs_f64() * 1000.0
}

fn js_min(left: f64, right: f64) -> f64 {
    if left.is_nan() || right.is_nan() {
        f64::NAN
    } else if left < right {
        left
    } else {
        right
    }
}

fn is_safe_integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0
}

/// ```typescript
/// checkTurn(usage: BudgetUsage, runTimeLeft: number, turnElapsed: number, remaining: Limits, turn: Limits): Stop | null
/// ```
pub fn check_turn(
    usage: &BudgetUsage,
    run_time_left: f64,
    turn_elapsed: f64,
    remaining: &Limits,
    turn: &Limits,
) -> Option<String> {
    if run_time_left < 0.0 {
        return Some("run.wallTimeMs".into());
    }
    if turn_elapsed > turn.wall_time_ms {
        return Some("turn.wallTimeMs".into());
    }
    let counters = [usage.turns, usage.tokens, usage.cost_cents];
    if counters
        .iter()
        .any(|value| !is_safe_integer(*value) || *value < 0.0)
        || usage.turns == 0.0
    {
        return Some("invalid-usage".into());
    }
    let entries = [
        ("turns", usage.turns, remaining.turns, turn.turns),
        ("tokens", usage.tokens, remaining.tokens, turn.tokens),
        (
            "costCents",
            usage.cost_cents,
            remaining.cost_cents,
            turn.cost_cents,
        ),
    ];
    for (key, spent, left, limit) in entries {
        if spent > left && left <= limit {
            return Some(format!("run.{key}"));
        }
        if spent > limit {
            return Some(format!("turn.{key}"));
        }
    }
    None
}

struct BudgetState {
    spent: BudgetUsage,
    active: bool,
    stop: Option<String>,
}

type NowFn = Rc<dyn Fn() -> f64>;

#[derive(Clone)]
pub struct Budget {
    run: Limits,
    turn: Limits,
    now: NowFn,
    started: f64,
    state: Rc<RefCell<BudgetState>>,
}

impl Budget {
    fn time_left(&self) -> f64 {
        (self.run.wall_time_ms - ((self.now)() - self.started)).floor()
    }

    /// ```typescript
    /// begin(): Admission
    /// ```
    pub fn begin(&self) -> Admission {
        {
            let state = self.state.borrow();
            if let Some(stop) = &state.stop {
                return Admission::Stop(stop.clone());
            }
            if state.active {
                return Admission::Stop("turn-active".into());
            }
        }
        let mut remaining = self.run.clone();
        remaining.wall_time_ms = self.time_left();
        let spent = self.state.borrow().spent.clone();
        remaining.turns -= spent.turns;
        remaining.tokens -= spent.tokens;
        remaining.cost_cents -= spent.cost_cents;
        for (key, value) in [
            ("wallTimeMs", remaining.wall_time_ms),
            ("turns", remaining.turns),
            ("tokens", remaining.tokens),
        ] {
            if value <= 0.0 {
                let stop = format!("run.{key}");
                self.state.borrow_mut().stop = Some(stop.clone());
                return Admission::Stop(stop);
            }
        }
        let limits = Limits {
            wall_time_ms: js_min(remaining.wall_time_ms, self.turn.wall_time_ms),
            turns: js_min(remaining.turns, self.turn.turns),
            tokens: js_min(remaining.tokens, self.turn.tokens),
            cost_cents: js_min(remaining.cost_cents, self.turn.cost_cents),
        };
        let turn_started = (self.now)();
        self.state.borrow_mut().active = true;
        Admission::Active(ActiveAdmission {
            budget: self.clone(),
            limits,
            remaining,
            turn_started,
            closed: Cell::new(false),
        })
    }
}

pub enum Admission {
    Stop(String),
    Active(ActiveAdmission),
}

impl Admission {
    pub fn stop_reason(&self) -> Option<&str> {
        match self {
            Self::Stop(stop) => Some(stop),
            Self::Active(_) => None,
        }
    }
}

pub struct ActiveAdmission {
    budget: Budget,
    limits: Limits,
    remaining: Limits,
    turn_started: f64,
    closed: Cell<bool>,
}

impl ActiveAdmission {
    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    /// ```typescript
    /// check(usage: BudgetUsage)
    /// ```
    pub fn check(&self, usage: &BudgetUsage) -> Option<String> {
        check_turn(
            usage,
            self.budget.time_left(),
            (self.budget.now)() - self.turn_started,
            &self.remaining,
            &self.budget.turn,
        )
    }

    /// ```typescript
    /// finish(usage)
    /// ```
    pub fn finish(&self, usage: &BudgetUsage) -> Option<String> {
        if !self.budget.state.borrow().active || self.closed.get() {
            return Some("invalid-usage".into());
        }
        self.closed.set(true);
        self.budget.state.borrow_mut().active = false;
        let stop = self.check(usage);
        let mut state = self.budget.state.borrow_mut();
        if let Some(reason) = &stop {
            state.stop = Some(reason.clone());
        } else {
            state.spent.turns += usage.turns;
            state.spent.tokens += usage.tokens;
            state.spent.cost_cents += usage.cost_cents;
        }
        stop
    }
}

/// ```typescript
/// createBudget(budget: AutopilotConfig["budget"], now, started, used): { begin(): Admission }
/// ```
pub fn create_budget<F>(
    budget: &Value,
    now: F,
    started: Option<f64>,
    used: Option<BudgetUsage>,
) -> Budget
where
    F: Fn() -> f64 + 'static,
{
    let now: NowFn = Rc::new(now);
    let started = started.unwrap_or_else(|| now());
    let run = Limits::from_value(budget.get("run").unwrap_or(&Value::Null));
    let turn = Limits::from_value(budget.get("turn").unwrap_or(&Value::Null));
    Budget {
        run,
        turn,
        now,
        started,
        state: Rc::new(RefCell::new(BudgetState {
            spent: used.unwrap_or_default(),
            active: false,
            stop: None,
        })),
    }
}

/// The production budget clock, using `performance.now()`.
pub fn create_budget_default(budget: &Value) -> Budget {
    create_budget(budget, performance_now, None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_defaults(value: Value, defaults: Value) -> Value {
        let mut output = defaults.as_object().cloned().unwrap_or_default();
        if let Some(overrides) = value.as_object() {
            for (key, value) in overrides {
                output.insert(key.clone(), value.clone());
            }
        }
        Value::Object(output)
    }

    fn limits_budget(run: Value, turn: Value) -> Value {
        json!({
            "run": with_defaults(run, json!({"wallTimeMs": 300000, "turns": 3, "tokens": 30000, "costCents": 100})),
            "turn": with_defaults(turn, json!({"wallTimeMs": 120000, "turns": 1, "tokens": 10000, "costCents": 50})),
        })
    }

    fn clock_budget(run: Value, turn: Value) -> (Budget, Rc<Cell<f64>>) {
        let clock = Rc::new(Cell::new(0.0));
        let observed = Rc::clone(&clock);
        let budget = create_budget(
            &limits_budget(run, turn),
            move || observed.get(),
            None,
            None,
        );
        (budget, clock)
    }

    #[test]
    fn budget_limits_and_finish_once_match_the_contract() {
        let (budget, clock) = clock_budget(
            json!({"wallTimeMs": 700, "turns": 2, "tokens": 30, "costCents": 60}),
            json!({"wallTimeMs": 600, "turns": 1, "tokens": 20, "costCents": 50}),
        );
        let first = match budget.begin() {
            Admission::Active(active) => active,
            Admission::Stop(stop) => panic!("unexpected stop {stop}"),
        };
        assert_eq!(
            first.limits().to_value(),
            json!({"wallTimeMs": 600, "turns": 1, "tokens": 20, "costCents": 50})
        );
        assert!(matches!(budget.begin(), Admission::Stop(stop) if stop == "turn-active"));
        clock.set(450.0);
        assert_eq!(
            first.finish(&BudgetUsage {
                turns: 1.0,
                tokens: 17.0,
                cost_cents: 49.0
            }),
            None
        );
        assert_eq!(
            first.finish(&BudgetUsage::default()).as_deref(),
            Some("invalid-usage")
        );
        let next = match budget.begin() {
            Admission::Active(active) => active,
            Admission::Stop(stop) => panic!("unexpected stop {stop}"),
        };
        assert_eq!(
            next.limits().to_value(),
            json!({"wallTimeMs": 250, "turns": 1, "tokens": 13, "costCents": 11})
        );
        assert_eq!(
            next.finish(&BudgetUsage {
                turns: 1.0,
                tokens: 13.0,
                cost_cents: 11.0
            }),
            None
        );
        assert!(matches!(budget.begin(), Admission::Stop(stop) if stop == "run.turns"));
    }

    #[test]
    fn budget_reports_wall_time_and_usage_stops() {
        let (budget, clock) = clock_budget(json!({"wallTimeMs": 10}), json!({}));
        clock.set(10.0);
        assert!(matches!(budget.begin(), Admission::Stop(stop) if stop == "run.wallTimeMs"));

        for (run, turn, elapsed, expected) in [
            (json!({"wallTimeMs": 10}), json!({}), 11.0, "run.wallTimeMs"),
            (
                json!({}),
                json!({"wallTimeMs": 10}),
                11.0,
                "turn.wallTimeMs",
            ),
        ] {
            let (budget, clock) = clock_budget(run, turn);
            let permit = match budget.begin() {
                Admission::Active(active) => active,
                Admission::Stop(stop) => panic!("unexpected stop {stop}"),
            };
            clock.set(elapsed);
            assert_eq!(
                permit.finish(&BudgetUsage {
                    turns: 1.0,
                    ..BudgetUsage::default()
                }),
                Some(expected.to_string())
            );
            assert!(matches!(budget.begin(), Admission::Stop(stop) if stop == expected));
        }

        for key in ["turns", "tokens", "costCents"] {
            let usage = |value: f64| {
                let mut usage = BudgetUsage {
                    turns: 1.0,
                    ..BudgetUsage::default()
                };
                match key {
                    "turns" => usage.turns = value,
                    "tokens" => usage.tokens = value,
                    _ => usage.cost_cents = value,
                }
                usage
            };
            let run_budget = create_budget(
                &limits_budget(json!({ key: 1 }), json!({})),
                || 0.0,
                None,
                None,
            );
            let run_permit = match run_budget.begin() {
                Admission::Active(active) => active,
                Admission::Stop(stop) => panic!("unexpected stop {stop}"),
            };
            assert_eq!(run_permit.finish(&usage(2.0)), Some(format!("run.{key}")));
            let turn_budget = create_budget(
                &limits_budget(json!({}), json!({ key: 1 })),
                || 0.0,
                None,
                None,
            );
            let turn_permit = match turn_budget.begin() {
                Admission::Active(active) => active,
                Admission::Stop(stop) => panic!("unexpected stop {stop}"),
            };
            assert_eq!(turn_permit.finish(&usage(2.0)), Some(format!("turn.{key}")));
        }

        let token_limit = create_budget(
            &limits_budget(json!({"tokens": 2}), json!({})),
            || 0.0,
            None,
            None,
        );
        let permit = match token_limit.begin() {
            Admission::Active(active) => active,
            Admission::Stop(stop) => panic!("unexpected stop {stop}"),
        };
        assert_eq!(
            permit.finish(&BudgetUsage {
                turns: 1.0,
                tokens: 2.0,
                cost_cents: 0.0
            }),
            None
        );
        assert!(matches!(token_limit.begin(), Admission::Stop(stop) if stop == "run.tokens"));

        let no_paid = create_budget(
            &limits_budget(json!({"costCents": 0}), json!({})),
            || 0.0,
            None,
            None,
        );
        let permit = match no_paid.begin() {
            Admission::Active(active) => active,
            Admission::Stop(stop) => panic!("unexpected stop {stop}"),
        };
        assert_eq!(permit.limits().cost_cents, 0.0);
        assert_eq!(
            permit.finish(&BudgetUsage {
                turns: 1.0,
                ..BudgetUsage::default()
            }),
            None
        );

        let invalid = create_budget(&limits_budget(json!({}), json!({})), || 0.0, None, None);
        let permit = match invalid.begin() {
            Admission::Active(active) => active,
            Admission::Stop(stop) => panic!("unexpected stop {stop}"),
        };
        assert_eq!(
            permit.finish(&BudgetUsage {
                turns: 0.0,
                ..BudgetUsage::default()
            }),
            Some("invalid-usage".into())
        );
    }

    #[test]
    fn budget_uses_initial_usage_and_floors_remaining_time() {
        let budget = create_budget(
            &limits_budget(json!({"wallTimeMs": 100, "turns": 5}), json!({"turns": 5})),
            || 1000.0,
            Some(1000.0),
            Some(BudgetUsage {
                turns: 2.0,
                tokens: 1.0,
                cost_cents: 2.0,
            }),
        );
        let active = match budget.begin() {
            Admission::Active(active) => active,
            Admission::Stop(stop) => panic!("unexpected stop {stop}"),
        };
        assert_eq!(active.limits().turns, 3.0);
        assert_eq!(active.limits().wall_time_ms, 100.0);

        let budget = create_budget(
            &limits_budget(json!({"wallTimeMs": 1000}), json!({})),
            || 1000.5,
            Some(1000.0),
            None,
        );
        let active = match budget.begin() {
            Admission::Active(active) => active,
            Admission::Stop(stop) => panic!("unexpected stop {stop}"),
        };
        assert_eq!(active.limits().wall_time_ms, 999.0);
    }
}
