const drivers = ["replay", "command", "claude", "codex", "gemini", "aider"];
const budgetBounds = {
    wallTimeMs: 2_147_483_647,
    turns: 1_000,
    tokens: 1_000_000_000,
    costCents: 1_000_000,
};
export const limitKeys = ["wallTimeMs", "turns", "tokens", "costCents"];
const defaultRun = {
    wallTimeMs: 300_000,
    turns: 3,
    tokens: 30_000,
    costCents: 100,
};
const defaultTurn = {
    wallTimeMs: 120_000,
    turns: 1,
    tokens: 10_000,
    costCents: 50,
};
const envPattern = /^[A-Za-z_][A-Za-z0-9_]*(?![\s\S])/;
export function isAutopilotPath(path) {
    return (/\S/.test(path) &&
        !/[:\\]/.test(path) &&
        ![...path].some((character) => character.charCodeAt(0) < 32) &&
        path.split("/").every((part) => part !== "" && part !== "." && part !== ".."));
}
function invalid(location) {
    throw new Error("Invalid autopilot configuration at " + location + ".");
}
function section(value, keys, location) {
    if (value === undefined)
        return {};
    if (!value || typeof value !== "object" || Array.isArray(value))
        invalid(location);
    if (Object.keys(value).some((key) => !keys.some((allowed) => allowed === key)))
        invalid(location);
    return value;
}
function limit(value, defaultValue, max, location, min = 1) {
    if (value === undefined)
        return defaultValue;
    if (typeof value !== "number" || !Number.isInteger(value) || value < min || value > max)
        invalid(location);
    return value;
}
function limits(value, defaults, location) {
    const fields = section(value, limitKeys, location);
    return {
        wallTimeMs: limit(fields.wallTimeMs, defaults.wallTimeMs, budgetBounds.wallTimeMs, location + ".wallTimeMs"),
        turns: limit(fields.turns, defaults.turns, budgetBounds.turns, location + ".turns"),
        tokens: limit(fields.tokens, defaults.tokens, budgetBounds.tokens, location + ".tokens"),
        costCents: limit(fields.costCents, defaults.costCents, budgetBounds.costCents, location + ".costCents", 0),
    };
}
/** Workflow inputs can reduce committed limits for one run. */
export function capAutopilotBudget(budget, requested) {
    const run = { ...budget.run };
    for (const key of limitKeys)
        run[key] = Math.min(run[key], requested[key] ?? run[key]);
    return { run, turn: budget.turn };
}
function list(value, valid, location) {
    if (!Array.isArray(value))
        invalid(location);
    return value.map((entry) => {
        if (typeof entry !== "string" || !valid(entry))
            invalid(location);
        return entry;
    });
}
function testCommands(value) {
    if (value === undefined)
        return [];
    if (!Array.isArray(value))
        invalid("autopilot.tests");
    return value.map((command) => {
        const [executable, ...args] = list(command, (arg) => /\S/.test(arg) && !arg.includes("\0"), "autopilot.tests");
        if (executable === undefined)
            invalid("autopilot.tests");
        return [executable, ...args];
    });
}
export function parseAutopilotConfig(value) {
    const fields = section(value, ["driver", "budget", "allowedPaths", "deniedPaths", "tests", "testRuntime", "secretEnv"], "autopilot");
    const budget = section(fields.budget, ["run", "turn"], "autopilot.budget");
    const driver = fields.driver === undefined ? "replay" : fields.driver;
    if (!drivers.includes(driver))
        invalid("autopilot.driver");
    if (fields.testRuntime !== undefined && fields.testRuntime !== "container")
        invalid("autopilot.testRuntime");
    return {
        driver,
        budget: {
            run: limits(budget.run, defaultRun, "autopilot.budget.run"),
            turn: limits(budget.turn, defaultTurn, "autopilot.budget.turn"),
        },
        ...(fields.allowedPaths === undefined
            ? {}
            : {
                allowedPaths: list(fields.allowedPaths, isAutopilotPath, "autopilot.allowedPaths"),
            }),
        deniedPaths: list(fields.deniedPaths === undefined ? [] : fields.deniedPaths, isAutopilotPath, "autopilot.deniedPaths"),
        tests: testCommands(fields.tests),
        ...(fields.testRuntime === undefined ? {} : { testRuntime: fields.testRuntime }),
        secretEnv: list(fields.secretEnv === undefined ? [] : fields.secretEnv, (name) => envPattern.test(name), "autopilot.secretEnv"),
    };
}
