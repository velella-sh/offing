/** The release schedules bound when a matrix survivor is known to be supported. */
export const RUNTIME_RELEASE_LINES: Record<"node" | "python", Readonly<Record<string, readonly [string, string]>>> = {
  // https://github.com/nodejs/Release/blob/main/schedule.json
  node: {
    "18": ["2022-04-19", "2025-04-30"],
    "20": ["2023-04-18", "2026-04-30"],
    "22": ["2024-04-24", "2027-04-30"],
    "24": ["2025-05-06", "2028-04-30"],
    "26": ["2026-05-05", "2029-04-30"],
    "27": ["2027-04-22", "2030-04-30"],
  },
  // https://devguide.python.org/versions/
  python: {
    "3.10": ["2021-10-04", "2026-10-01"],
    "3.11": ["2022-10-24", "2027-10"],
    "3.12": ["2023-10-02", "2028-10"],
    "3.13": ["2024-10-07", "2029-10"],
    "3.14": ["2025-10-07", "2030-10"],
    "3.15": ["2026-10-09", "2031-10"],
    "3.16": ["2027-10-06", "2032-10"],
  },
};
