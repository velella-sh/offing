type Kind = "boolean" | "count" | "text" | "list" | readonly string[];

/** The GitHub Action settings the `action` key of .offing.json accepts. */
export const ACTION_SETTINGS: Readonly<Record<string, Kind>> = {
  "fail-within": "count",
  "min-support-days": "count",
  "baseline-warn-days": "count",
  "on-expired": ["resurface", "fail"],
  annotations: ["changed", "all", "none"],
  "show-all": "boolean",
  forecast: "boolean",
  "forecast-months": "count",
  "upload-badge": "boolean",
  "tracking-issue": "boolean",
  commands: "boolean",
  "upgrade-command": "boolean",
  "fix-pr-labels": "list",
  "fix-runtime": ["node", "python", "go"],
  "suggest-fixes": "boolean",
  "agent-authors": "list",
  "verify-agent-committers": "boolean",
  "agent-review": "boolean",
  "review-event": ["comment", "request-changes"],
  agent: ["claude", "replay"],
  "agent-key-secret": "text",
  "autopilot-recording": "text",
  "autopilot-open-red": "boolean",
};

const text = (value: unknown): value is string => typeof value === "string" && value.trim() !== "";

/** The value as the Action reads it, or undefined when it has the wrong type. */
function read(kind: Kind, value: unknown): string | undefined {
  if (kind === "boolean") return typeof value === "boolean" ? String(value) : undefined;
  if (kind === "count")
    return typeof value === "number" && Number.isSafeInteger(value) && value >= 0 ? String(value) : undefined;
  if (kind === "list" && Array.isArray(value)) return value.every(text) ? value.join(",") : undefined;
  if (!text(value)) return undefined;
  return typeof kind === "string" || kind.includes(value) ? value : undefined;
}

const EXPECTED = { boolean: "true or false", count: "a whole number", text: "text", list: "text or a list of text" };

/** The `action` key of .offing.json: absent stays absent. */
export function parseActionKey(value: unknown, invalid: (message: string) => never) {
  return value === undefined ? {} : { action: parseActionSettings(value, invalid) };
}

/** Validates the `action` object of .offing.json and returns each setting as a string. */
function parseActionSettings(value: unknown, fail: (message: string) => never): Record<string, string> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) fail("expected an object.");
  return Object.fromEntries(
    Object.entries(value).map(([name, raw]) => {
      const kind =
        (Object.hasOwn(ACTION_SETTINGS, name) ? ACTION_SETTINGS[name] : undefined) ??
        fail(`unknown setting "${name}".`);
      const expected = typeof kind === "string" ? EXPECTED[kind] : `one of ${kind.join(", ")}`;
      return [name, read(kind, raw) ?? fail(`"${name}" needs ${expected}.`)];
    }),
  );
}
