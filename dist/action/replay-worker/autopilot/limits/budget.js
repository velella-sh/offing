import { performance } from "node:perf_hooks";
const counters = ["turns", "tokens", "costCents"];
export function createBudget(budget, now = () => performance.now(), started = now(), used = { turns: 0, tokens: 0, costCents: 0 }) {
    const spent = { ...used };
    let active = false;
    let stop = null;
    const timeLeft = () => Math.floor(budget.run.wallTimeMs - (now() - started));
    function begin() {
        if (stop)
            return { stop };
        if (active)
            return { stop: "turn-active" };
        const remaining = { ...budget.run, wallTimeMs: timeLeft() };
        for (const key of counters)
            remaining[key] -= spent[key];
        for (const key of ["wallTimeMs", "turns", "tokens"]) {
            if (remaining[key] <= 0)
                return { stop: (stop = `run.${key}`) };
        }
        const limits = {
            wallTimeMs: Math.min(remaining.wallTimeMs, budget.turn.wallTimeMs),
            turns: Math.min(remaining.turns, budget.turn.turns),
            tokens: Math.min(remaining.tokens, budget.turn.tokens),
            costCents: Math.min(remaining.costCents, budget.turn.costCents),
        };
        const turnStarted = now();
        active = true;
        let closed = false;
        const check = (usage) => checkTurn(usage, timeLeft(), now() - turnStarted, remaining, budget.turn);
        return {
            limits,
            check,
            finish(usage) {
                if (!active || closed)
                    return "invalid-usage";
                closed = true;
                active = false;
                stop = check(usage);
                if (!stop)
                    for (const key of counters)
                        spent[key] += usage[key];
                return stop;
            },
        };
    }
    return { begin };
}
function checkTurn(usage, runTimeLeft, turnElapsed, remaining, turn) {
    if (runTimeLeft < 0)
        return "run.wallTimeMs";
    if (turnElapsed > turn.wallTimeMs)
        return "turn.wallTimeMs";
    if (counters.some((key) => !Number.isSafeInteger(usage[key]) || usage[key] < 0) || usage.turns === 0) {
        return "invalid-usage";
    }
    for (const key of counters) {
        if (usage[key] > remaining[key] && remaining[key] <= turn[key])
            return `run.${key}`;
        if (usage[key] > turn[key])
            return `turn.${key}`;
    }
    return null;
}
