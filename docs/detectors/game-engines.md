# Game engines detector

Detector id: `game-engines` · Parser: `src/detectors/game-engines/parse-godot.ts` · Rules: `registry/infrastructure.json` in [Ebb](https://github.com/velella-sh/ebb) · Fixtures: `tests/fixtures/game-engines/`

## What it reads

- `project.godot`: the engine version in `config/features` of the `[application]` section, which Godot 4 writes when it saves a project.

## Limits

These produce no finding: Godot 3 projects, which record only a `config_version` that names no release line, and a Godot release line without a rule. The version is the editor that last saved the project. Godot is never run.
