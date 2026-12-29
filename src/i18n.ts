// CLI message catalog. The English sentence is the key, so an untranslated message falls back to English.
import { COMMAND_MESSAGES } from "./i18n/commands.js";
import { DOCTOR_MESSAGES } from "./i18n/doctor.js";
import { HELP } from "./i18n/help.js";
import { MESSAGES } from "./i18n/messages.js";
import { SETUP_MESSAGES } from "./i18n/setup.js";

export type Catalog = Readonly<Record<string, string>>;

const entries = Object.entries({ ...HELP, ...MESSAGES, ...COMMAND_MESSAGES, ...SETUP_MESSAGES, ...DOCTOR_MESSAGES });
const column = (index: 0 | 1 | 2 | 3 | 4): Catalog =>
  Object.fromEntries(entries.map(([message, translations]) => [message, translations[index]]));

export const CATALOGS = { zh: column(0), ja: column(1), es: column(2), pt: column(3), fa: column(4) };
export const LANGUAGES = ["en", ...Object.keys(CATALOGS)];

let active: Catalog = {};

const isCatalog = (code: string): code is keyof typeof CATALOGS => Object.hasOwn(CATALOGS, code);

export function setLanguage(code: string): void {
  active = isCatalog(code) ? CATALOGS[code] : {};
}

/** The message in the active language, with `{name}` placeholders filled from `values`. */
export function t(message: string, values: Readonly<Record<string, string | number>> = {}): string {
  return (active[message] ?? message).replace(/\{(\w+)\}/g, (match, name: string) => String(values[name] ?? match));
}

/** The language `LC_ALL`, `LC_MESSAGES` or `LANG` asks for, in the POSIX order; `en` when Offing has no catalog. */
export function environmentLanguage(env: NodeJS.ProcessEnv): string {
  const locale = env.LC_ALL || env.LC_MESSAGES || env.LANG || "";
  const code = locale.split(/[_.@-]/)[0]?.toLowerCase() ?? "";
  return isCatalog(code) ? code : "en";
}

/** Removes `--lang <code>` from the first `limit` arguments. `flag` is "" when the value is missing. */
export function takeLanguageFlag(args: readonly string[], limit: number): { args: string[]; flag: string | undefined } {
  const rest = [...args];
  const at = rest.findIndex((argument, index) => index < limit && /^--lang(=|$)/.test(argument));
  if (at === -1) return { args: rest, flag: undefined };
  const inline = rest[at]?.startsWith("--lang=") === true;
  const flag = inline ? rest[at]?.slice("--lang=".length) : rest[at + 1];
  rest.splice(at, inline || flag === undefined ? 1 : 2);
  return { args: rest, flag: flag ?? "" };
}

/** Commands whose human output is translated. Everything else stays English: agents and files read it. */
const TRANSLATED_COMMANDS = new Set([
  "scan",
  "explain",
  "init",
  "setup",
  "doctor",
  "watch",
  "plan",
  "fleet",
  "receipt",
  "fix",
]);

/** True when the invocation prints for a person: never for `--json` or another `--format`. */
export function isTranslatable(args: readonly string[], known: boolean): boolean {
  const format = args.indexOf("--format");
  if (args.includes("--json") || (format !== -1 && args[format + 1] !== "text")) return false;
  const name = args.find((argument) => argument !== "--debug");
  if (name === undefined || name.startsWith("-") || args.includes("--help") || args.includes("-h")) return true;
  return !known || TRANSLATED_COMMANDS.has(name);
}
