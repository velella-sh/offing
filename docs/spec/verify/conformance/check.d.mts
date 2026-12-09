// Types for the plain-JavaScript conformance checker, so TypeScript callers (repository scripts) stay typed.
export function validate(document: unknown): void;
export function compareScans(document: unknown, before: unknown, after: unknown): void;
