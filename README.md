# deeds

Repo-local task graph for one human and his coding agents. One markdown
file per issue in `.deeds/`; the VCS is the database, the merge engine, and
the archive. See `docs/design.md` for rationale.

```
deeds init               # create .deeds/
deeds skill              # print the agent guide; fails with no tracker
deeds new                # mint an issue from the file on stdin, print its path
deeds note <id>          # append stdin to the issue's ## Log, dated
deeds jot                # append stdin to the untriaged list, dated
deeds ready              # open issues with no open blockers, then a line of counts
deeds waiting            # what open issues ask of the human (## For you)
deeds show <id> [--tree] # body + both edge directions
deeds close <id> -m "…"  # log the outcome, move to closed/
deeds list / check       # inventory / lint
deeds commit             # standalone: commit pending edits
deeds tui                # browse: blocker tree, ready, recently closed
```

Issues are markdown with optional frontmatter (`blocked-by: [id, …]`,
`tier: objective|baseline|nit|freezer`). Location is status: `.deeds/*.md`
open, `.deeds/closed/*.md` closed. One edge type; a milestone is an issue
blocked by its parts. Query commands take a global `--json`.

`.deeds/untriaged.md` is not an issue: it holds what was noticed and not yet
judged, one dated entry per `deeds jot`, until a triage empties it. `ready`
ends with its count and age.

Standalone trackers live outside any project, in a git repo of their own:
`DEEDS_DIR=/abs/path deeds init` creates one, and with `DEEDS_DIR` set every
call uses it over any `.deeds/` (saying so on stderr). A tracker that is the
root of its own repo commits itself: each write first commits pending direct
edits as a snapshot, then its change with the command line (for `new`, plus
the title) as message; `deeds commit` does just the snapshot. `deeds skill`
adapts to the mode.

Agents learn about deeds from your user-level agent config, not from the
project: `deeds init` writes no AGENTS.md or skill. A rule like this is enough,
since `deeds skill` prints the guide or fails where there is no tracker:

> My projects often use the deeds tool for task tracking. Before starting,
> finishing or filing work, run `deeds skill` to see if it's enabled.

Build: `nix build`, or `cargo build` in the devshell.
