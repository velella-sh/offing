export const MAXIMUM_INPUT_BYTES = 1024 * 1024;
export const MAXIMUM_LINE_LENGTH = 4096;

export interface CiReference {
  value: string;
  line: number;
  /** The image `value` stands for, when the file states a runtime version and not an image. */
  image?: string;
}

export interface CiParseResult {
  declarations: CiReference[];
  unclassified: (CiReference & { reason: "dynamic" | "floating" })[];
}

/** Sort references into the judgeable ones and the ones no version can be read from, in line order. */
export function classifyReferences(references: readonly CiReference[]): CiParseResult {
  const result: CiParseResult = { declarations: [], unclassified: [] };
  for (const reference of [...references].sort((left, right) => left.line - right.line)) {
    const value = reference.image ?? reference.value;
    if (value.length > MAXIMUM_LINE_LENGTH) continue;
    if (value.includes("$") || value.includes("<<")) result.unclassified.push({ ...reference, reason: "dynamic" });
    else if (value === "latest" || value.endsWith("-latest") || value.endsWith(":latest"))
      result.unclassified.push({ ...reference, reason: "floating" });
    else result.declarations.push(reference);
  }
  return result;
}
