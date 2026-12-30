# Game engines detector

Detector id: `game-engines` · Parsers: `src/detectors/game-engines/` · Rules: `registry/infrastructure.json` in [Ebb](https://github.com/velella-sh/ebb) · Fixtures: `tests/fixtures/game-engines/`

## What it reads

- `project.godot`: the engine version in `config/features` of the `[application]` section, which Godot 4 writes when it saves a project.
- `ProjectVersion.txt`: the Unity editor version in `m_EditorVersion`.

## Limits

These produce no finding: Godot 3 projects, which record only a `config_version` that names no release line, and a Godot or Unity release line without a rule. The version is the editor that last saved the project. No engine is run.
