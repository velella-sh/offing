// Shared shapes for the roadmap workstream data.

export interface Extras {
  eco?: string;
  goodFirst?: boolean;
  helpWanted?: boolean;
  blocked?: string;
  tier?: number;
  nonGoals?: string[];
  dont?: string[];
  [extra: string]: unknown;
}

export interface Epic extends Extras {
  key: string;
  kind: "epic";
  month: string;
  title: string;
  areas: string[];
  goal: string;
  scope: string[];
  exit: string[];
}

export interface Task extends Extras {
  epic: string;
  month: string;
  key: string;
  title: string;
  lane: string;
  size: string;
  types: string[];
  areas: string[];
  goal: string;
  files: string[];
  steps: string[];
  done: string[];
  deps: string[];
}

/** Epic or task, as the build and apply scripts see them. */
export interface Item extends Extras {
  key: string;
  kind?: "epic" | "task";
  month: string;
  title: string;
  goal: string;
  areas?: string[];
  epic?: string;
  lane?: string;
  size?: string;
  types?: string[];
  files?: string[];
  steps?: string[];
  done?: string[];
  deps?: string[];
  scope?: string[];
  exit?: string[];
}
