import { versContains, type VersRange } from "@velella/ebb/purl";

export function compareText(left: string, right: string): number {
  return left < right ? -1 : left > right ? 1 : 0;
}

/** The element at `index`; a miss is a bug in the engine, not a query error. */
export function at<T>(list: readonly T[], index: number): T {
  const value = list[index];
  if (value === undefined) throw new RangeError(`No element at index ${index}.`);
  return value;
}

export function isNonEmptyList(value: unknown): boolean {
  return Array.isArray(value) && value.length > 0;
}

/** `versContains` that treats an unreadable version as outside the range. */
export function rangeMatches(range: VersRange | string, version: string): boolean {
  try {
    return versContains(range, version);
  } catch {
    return false;
  }
}

export function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
