import * as z from "zod/v4";

const packageName = "@velella/offing";
export const NPM_DOWNLOADS = `https://api.npmjs.org/downloads/point/last-week/${packageName}`;
export const NPM_SEARCH = `https://registry.npmjs.org/-/v1/search?text=${encodeURIComponent(packageName)}`;

const weeklyDownloads = z.object({
  package: z.literal(packageName),
  downloads: z.int().nonnegative(),
  start: z.iso.date(),
  end: z.iso.date(),
});

const searchResults = z.object({
  objects: z.array(z.object({ package: z.object({ name: z.string() }), dependents: z.unknown() })),
});
const dependentCount = z.union([z.number(), z.string().regex(/^\d+$/).transform(Number)]).pipe(z.int().nonnegative());

async function collectDownloads(fetchPublic: typeof fetch) {
  const response = await fetchPublic(NPM_DOWNLOADS);
  if (!response.ok) throw new Error(`npm downloads request returned HTTP ${response.status}.`);
  const parsed = weeklyDownloads.safeParse(await response.json());
  if (!parsed.success || parsed.data.end < parsed.data.start) {
    throw new Error("npm returned an invalid count or date range.");
  }
  const { downloads, start, end } = parsed.data;
  return { downloads, start, end };
}

async function collectDependents(fetchPublic: typeof fetch): Promise<number | undefined> {
  const response = await fetchPublic(NPM_SEARCH);
  if (!response.ok) return undefined;
  const results = searchResults.safeParse(await response.json());
  if (!results.success) return undefined;
  const result = results.data.objects.find((item) => item.package.name === packageName);
  return dependentCount.safeParse(result?.dependents).data;
}

export async function collectNpm(fetchPublic: typeof fetch) {
  const [downloads, dependents] = await Promise.all([
    collectDownloads(fetchPublic),
    collectDependents(fetchPublic).catch(() => undefined),
  ]);
  return { ...downloads, ...(dependents === undefined ? {} : { dependents }) };
}
