# 0122: Wait before selecting a new release

## Context

A release that is a few days old has had little use. `fix`, `upgrade` and Autopilot choose targets, and `.offing.json`
is a public contract.

## Decision

`cooldown` in `.offing.json` is a whole number of days from 0 to 3650. Absent or 0 changes nothing. Otherwise a target
is selected only when Ebb dates its release at least that many days before the run. A target Ebb does not date is not
selected, and the refusal says so. No date is read from a package registry or another network source.

Ebb dates Node.js and Python release lines, and the versions in its release table for the npm packages it covers
(the source of [decision 0120](0120-merge-confidence-signals.md)). It does not date runtime patch releases, Go or Java
releases, image tags or action releases, so a cooldown holds all of those back. For a dated line the age is that of the
line, not of the newest patch in it. A version a fixer leaves to the package manager, or writes for a replacement
package, is held back too. Autopilot checks a requested `--to` target and the fixers it runs; it does not inspect the
versions an agent writes by itself.

## Consequences

With a cooldown set, `fix --json` also carries an optional `note` saying why; `schemas/fix.v1.schema.json` lists it.
The schema changes are additive. Older releases reject a config that uses the new key. A repository that sets a
cooldown gets fewer automatic fixes until Ebb dates more releases, most npm packages included.
