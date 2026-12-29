const defaultPaths: Readonly<Record<string, string>> = {
  dockerfile: "Dockerfile",
  docker: "Dockerfile",
  json: "package.json",
  jsonc: "package.json",
  "package-json": "package.json",
  "github-actions": ".github/workflows/example.yml",
  kubernetes: "deployment.yaml",
  "gitlab-ci": ".gitlab-ci.yml",
  "requirements.txt": "requirements.txt",
  "go.mod": "go.mod",
  "pom.xml": "pom.xml",
  "build.gradle": "build.gradle",
  toml: "pyproject.toml",
  pyproject: "pyproject.toml",
  javascript: "example.js",
  js: "example.js",
  typescript: "example.ts",
  ts: "example.ts",
  tsx: "example.tsx",
  python: "example.py",
  py: "example.py",
  go: "example.go",
  java: "Example.java",
  csharp: "Example.cs",
  cs: "Example.cs",
};

export function validVirtualPath(path: string): boolean {
  return (
    path.length <= 256 &&
    path
      .split("/")
      .every(
        (part) =>
          /^[\w.-]+$/.test(part) &&
          !part.endsWith(".") &&
          !/^\.git$/i.test(part) &&
          !/^(?:con|prn|aux|nul|com[0-9]|lpt[0-9])(?:\.|$)/i.test(part),
      )
  );
}

function inferYamlPath(content: string): string | undefined {
  if (/^jobs\s*:/m.test(content) && /^\s+(?:-\s+)?(?:uses|runs-on)\s*:/m.test(content))
    return ".github/workflows/example.yml";
  if (/^apiVersion\s*:/m.test(content) && /^kind\s*:/m.test(content)) return "deployment.yaml";
  return undefined;
}

export function virtualPath(language: string, label: string | undefined, content: string) {
  const format = Object.hasOwn(defaultPaths, language) ? defaultPaths[language] : undefined;
  const yaml = language === "yaml" || language === "yml";
  if (!format && !yaml) return { reason: "unsupported-language" } as const;
  if (label !== undefined) {
    const path = label.replace(/^(?:path|file)=/, "");
    return validVirtualPath(path) ? { path } : ({ reason: "invalid-virtual-path" } as const);
  }
  const inferred = format ?? inferYamlPath(content);
  return inferred ? { path: inferred } : ({ reason: "unsupported-language" } as const);
}

/** Use detector-owned staging names. A reported virtual path is only a label. */
export function snippetStagePath(language: string, label: string, content: string): string | undefined {
  if (language === "yaml" || language === "yml") {
    if (/^\.github\/workflows\/[^/]+\.ya?ml$/.test(label)) return ".github/workflows/example.yml";
    if (label === ".gitlab-ci.yml") return ".gitlab-ci.yml";
  }
  const inferred = virtualPath(language, undefined, content);
  return "path" in inferred ? inferred.path : undefined;
}
