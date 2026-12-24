// The `pullRequests` block of .offing.json: when Offing may open a pull request, how many, and how they are grouped.
// A limit only stops a new (or reopened) pull request; refreshing or closing an open one always goes ahead.

export const weekDays = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"] as const;

type WeekDay = (typeof weekDays)[number];

export interface PullRequestWindow {
  days?: WeekDay[];
  /** `HH:MM`, inclusive. */
  start?: string;
  /** `HH:MM`, exclusive; `24:00` is the end of the day. */
  end?: string;
  /** IANA time zone; UTC when absent. */
  timezone?: string;
}

export interface PullRequestLimits {
  window?: PullRequestWindow;
  maxOpen?: number;
  groupBy?: "all" | "ecosystem";
}

const START = /^(?:[01]\d|2[0-3]):[0-5]\d$/;
const END = /^(?:(?:[01]\d|2[0-3]):[0-5]\d|24:00)$/;

function clock(window: PullRequestWindow, now: Date): { day: string; time: string } {
  const parts = new Intl.DateTimeFormat("en-US", {
    timeZone: window.timezone ?? "UTC",
    weekday: "short",
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  }).formatToParts(now);
  const part = (type: Intl.DateTimeFormatPartTypes) => parts.find((item) => item.type === type)?.value ?? "";
  return { day: part("weekday").toLowerCase(), time: `${part("hour")}:${part("minute")}` };
}

/** Why `now` is outside the window, or undefined inside it. */
export function windowRefusal(window: PullRequestWindow | undefined, now: Date): string | undefined {
  if (!window) return undefined;
  const { day, time } = clock(window, now);
  const open =
    (window.days ?? weekDays).some((allowed) => allowed === day) &&
    time >= (window.start ?? "00:00") &&
    time < (window.end ?? "24:00");
  return open ? undefined : `it is ${day} ${time} ${window.timezone ?? "UTC"}, outside pullRequests.window.`;
}

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isWeekDay(value: unknown): value is WeekDay {
  return weekDays.some((day) => day === value);
}

/** The head branch of a listed pull request, when it lives in the repository itself. */
function ownBranch(pull: unknown, repository: string): string | undefined {
  if (!isObject(pull) || !isObject(pull.head) || !isObject(pull.head.repo)) return undefined;
  const { ref, repo } = pull.head;
  return repo.full_name === repository && typeof ref === "string" && ref.startsWith("offing/") ? ref : undefined;
}

/** The head branches of the repository's own open `offing/` pull requests. Forks never count. */
export async function openOffingBranches(
  repository: string,
  list: (path: string) => Promise<unknown>,
): Promise<string[]> {
  const branches: string[] = [];
  for (let page = 1; page <= 10; page += 1) {
    const batch = await list(`/repos/${repository}/pulls?state=open&per_page=100&page=${page}`);
    if (!Array.isArray(batch)) throw new Error("GitHub did not list the open pull requests.");
    branches.push(...batch.map((pull: unknown) => ownBranch(pull, repository)).filter((ref) => ref !== undefined));
    if (batch.length < 100) return branches;
  }
  throw new Error("Too many open pull requests to apply pullRequests.maxOpen.");
}

/** Why no pull request may be opened now, or undefined when one may. */
export async function openingRefusal(
  limits: PullRequestLimits | undefined,
  repository: string,
  list: (path: string) => Promise<unknown>,
  now = new Date(),
): Promise<string | undefined> {
  const closed = windowRefusal(limits?.window, now);
  if (closed || limits?.maxOpen === undefined) return closed;
  const open = (await openOffingBranches(repository, list)).length;
  return open < limits.maxOpen
    ? undefined
    : `${open} Offing pull requests are open and pullRequests.maxOpen is ${limits.maxOpen}.`;
}

type Invalid = (key: string, expected: string) => never;

function object(value: unknown, keys: readonly string[], at: string, invalid: Invalid): Record<string, unknown> {
  if (!isObject(value)) return invalid(at, "an object");
  const unknown = Object.keys(value).find((key) => !keys.includes(key));
  if (unknown !== undefined) return invalid(`${at}.${unknown}`, `only ${keys.join(", ")}`);
  return value;
}

function time(value: unknown, pattern: RegExp, at: string, invalid: Invalid): string | undefined {
  if (value === undefined) return undefined;
  return typeof value === "string" && pattern.test(value) ? value : invalid(at, "a 24-hour HH:MM time");
}

function days(value: unknown, invalid: Invalid): WeekDay[] | undefined {
  if (value === undefined) return undefined;
  if (Array.isArray(value) && value.length && value.every(isWeekDay)) return value;
  return invalid("window.days", `a list of ${weekDays.join(", ")}`);
}

function knownZone(zone: string): boolean {
  try {
    new Intl.DateTimeFormat("en-US", { timeZone: zone }).format();
    return true;
  } catch {
    return false;
  }
}

function timezone(value: unknown, invalid: Invalid): string | undefined {
  if (value === undefined) return undefined;
  if (typeof value === "string" && knownZone(value)) return value;
  return invalid("window.timezone", "an IANA time zone such as Europe/Berlin");
}

function window(value: unknown, invalid: Invalid): PullRequestWindow {
  const record = object(value, ["days", "start", "end", "timezone"], "window", invalid);
  const parsed = {
    days: days(record.days, invalid),
    start: time(record.start, START, "window.start", invalid),
    end: time(record.end, END, "window.end", invalid),
    timezone: timezone(record.timezone, invalid),
  };
  if ((parsed.start ?? "00:00") >= (parsed.end ?? "24:00")) invalid("window.end", "a time after window.start");
  return Object.fromEntries(Object.entries(parsed).filter(([, item]) => item !== undefined));
}

/** Validates the raw `pullRequests` value; `invalid` throws the caller's configuration error. */
export function parsePullRequestLimits(value: unknown, invalid: Invalid): PullRequestLimits {
  const record = object(value, ["window", "maxOpen", "groupBy"], "pullRequests", invalid);
  const { maxOpen, groupBy } = record;
  return {
    ...(record.window === undefined ? {} : { window: window(record.window, invalid) }),
    ...(maxOpen === undefined ? {} : { maxOpen: cap(maxOpen, invalid) }),
    ...(groupBy === undefined ? {} : { groupBy: grouping(groupBy, invalid) }),
  };
}

function cap(value: unknown, invalid: Invalid): number {
  if (typeof value === "number" && Number.isInteger(value) && value >= 1) return value;
  return invalid("maxOpen", "a whole number of at least 1");
}

function grouping(value: unknown, invalid: Invalid): "all" | "ecosystem" {
  return value === "all" || value === "ecosystem" ? value : invalid("groupBy", "all or ecosystem");
}
