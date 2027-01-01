//! Port of `src/detectors/more-languages.ts`.

use crate::port::detectors::declaration_detector::{DeclarationKind, scan_kinds};
use crate::port::detectors::more_languages::parse::{
    parse_cabal, parse_cpanfile, parse_julia_manifest, parse_julia_project, parse_rockspec,
    parse_stack_yaml,
};
use crate::port::required::CoreResult;
use crate::port::version_ceiling::{ceiling_rule, containing_rule};
use crate::types::{DetectorContext, DetectorFinding};
use serde_json::Value;

pub mod parse;

fn judge_lua(rules: &[Value], value: &str) -> CoreResult<Option<Value>> {
    ceiling_rule(rules, value, 1.0, None)
}

fn judge_perl(rules: &[Value], value: &str) -> CoreResult<Option<Value>> {
    let step = Value::from(2);
    ceiling_rule(rules, value, 1.0, Some(&step))
}

fn judge_containing(rules: &[Value], value: &str) -> CoreResult<Option<Value>> {
    containing_rule(rules, value)
}

fn judge_julia(rules: &[Value], value: &str) -> CoreResult<Option<Value>> {
    ceiling_rule(rules, value, 1.0, None)
}

fn declares_lua(value: &str) -> String {
    format!("requires Lua {value}")
}
fn declares_perl(value: &str) -> String {
    format!("requires Perl {value}")
}
fn declares_ghc_pin(value: &str) -> String {
    format!("pins GHC {value}")
}
fn declares_cabal(value: &str) -> String {
    format!("is tested with GHC {value}")
}
fn declares_julia(value: &str) -> String {
    format!("allows Julia {value}")
}
fn declares_julia_manifest(value: &str) -> String {
    format!("was resolved with Julia {value}")
}

pub fn kinds() -> Vec<DeclarationKind> {
    vec![
        DeclarationKind {
            name: "*.rockspec",
            purl: "pkg:generic/lua",
            registry: None,
            parse: parse_rockspec,
            judge: judge_lua,
            declares: declares_lua,
        },
        DeclarationKind {
            name: "cpanfile",
            purl: "pkg:generic/perl",
            registry: None,
            parse: parse_cpanfile,
            judge: judge_perl,
            declares: declares_perl,
        },
        DeclarationKind {
            name: "stack.yaml",
            purl: "pkg:generic/ghc",
            registry: Some("registry/haskell.json"),
            parse: parse_stack_yaml,
            judge: judge_containing,
            declares: declares_ghc_pin,
        },
        DeclarationKind {
            name: "*.cabal",
            purl: "pkg:generic/ghc",
            registry: Some("registry/haskell.json"),
            parse: parse_cabal,
            judge: judge_perl,
            declares: declares_cabal,
        },
        DeclarationKind {
            name: "Project.toml",
            purl: "pkg:github/julialang/julia",
            registry: None,
            parse: parse_julia_project,
            judge: judge_julia,
            declares: declares_julia,
        },
        DeclarationKind {
            name: "Manifest.toml",
            purl: "pkg:github/julialang/julia",
            registry: None,
            parse: parse_julia_manifest,
            judge: judge_containing,
            declares: declares_julia_manifest,
        },
    ]
}

pub fn scan(context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
    scan_kinds(context, &kinds())
}
