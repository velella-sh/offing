/* eslint-disable local/kebab-case-filename -- the kebab-case check cannot read the .d.ts suffix of an ambient declaration */
// @vercel/ncc ships no declarations; this is the part of its API the Action build uses.
declare module "@vercel/ncc" {
  interface NccAsset {
    source: string | Buffer;
    permissions?: number;
  }

  interface NccOptions {
    minify?: boolean;
    filterAssetBase?: string;
  }

  interface NccResult {
    code: string;
    assets: Record<string, NccAsset>;
  }

  export default function ncc(input: string, options?: NccOptions): Promise<NccResult>;
}
