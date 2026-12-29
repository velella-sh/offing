# 0143. Version the files of a single-repository CI adoption proposal

Status: accepted

The JSON files written by `offing setup --proposal` use [adoption proposal v1](../../schemas/adoption-proposal.v1.schema.json). Each carries the same base commit, Offing version and Ebb data version. A ready proposal records the static checks it passed and that no command from the target repository ran. A hosted run stays unverified.

Replay evidence is never an omitted field. `benchmark.json` has `status: "present"` with the replay benchmark, or `status: "absent"` with a `reason` code.

A rerun into the same directory removes the earlier proposal files before it writes, so a refusal never sits beside an older patch. The schema version in `validation.json` or `decision.json` identifies the directory as Offing output. Without it, same-named files make the command stop rather than delete someone's work.
