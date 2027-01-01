//! Port of `src/detectors/game-engines.ts`.

use crate::port::detectors::declaration_detector::{DeclarationKind, scan_kinds};
use crate::port::detectors::game_engines::parse_godot::parse_godot_project;
use crate::port::detectors::game_engines::parse_unity::parse_unity_version;
use crate::port::required::CoreResult;
use crate::port::version_ceiling::containing_rule;
use crate::types::{DetectorContext, DetectorFinding};
use serde_json::Value;

pub mod parse_godot;
pub mod parse_unity;

fn judge(rules: &[Value], value: &str) -> CoreResult<Option<Value>> {
    containing_rule(rules, value)
}

fn judge_godot(rules: &[Value], value: &str) -> CoreResult<Option<Value>> {
    containing_rule(rules, &format!("{value}.0"))
}

fn declares_godot(value: &str) -> String {
    format!("was saved with Godot {value}")
}
fn declares_unity(value: &str) -> String {
    format!("was saved with Unity {value}")
}

pub fn scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    let kinds = vec![
        DeclarationKind {
            name: "project.godot",
            purl: "pkg:github/godotengine/godot",
            registry: None,
            parse: parse_godot_project,
            judge: judge_godot,
            declares: declares_godot,
        },
        DeclarationKind {
            name: "ProjectVersion.txt",
            purl: "pkg:chocolatey/unity",
            registry: None,
            parse: parse_unity_version,
            judge,
            declares: declares_unity,
        },
    ];
    scan_kinds(context, &kinds)
}
