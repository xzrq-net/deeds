# deeds

<!-- inline -->

Work is a graph of markdown files: one issue per file at `.deeds/<id>.md`,
closed issues at `.deeds/closed/<id>.md`. An issue's location is its status;
there is no status field.

<!-- standalone -->

Work is a graph of markdown files in a tracker outside the project, a git repo
of its own (`$DEEDS_DIR`): one issue per file at `<id>.md`, closed issues at
`closed/<id>.md`. An issue's location is its status; there is no status field.

<!-- end -->

The `deeds` CLI answers graph questions, creates and closes issues, and appends
entries. For everything else, read and edit the files.

## Issues

A `# Title` heading, then the body. Frontmatter is optional, for blockers and a
non-default tier.

```
deeds new <<'EOF'
---
blocked-by: [x9f2mk]
tier: objective
---
# Reload the config without a restart

The config is read once, at startup. Watch the file and swap in the new version;
if it doesn't parse, keep the old one and log the error.

## For you

- [ ] Should a changed listen address rebind the port, or be refused?
EOF
```

- The body is the current state: what, why, decisions so far. Rewrite it as
  things change, by editing the file.
- `## Log` is the last section, append-only. `deeds note <id> <<'EOF'` adds a
  dated entry stamped with the checkout it came from.
- Write for a reader with none of this session's context: self-contained
  statements, no transcripts, no "as discussed above".
- A milestone is an ordinary issue blocked by its parts. Split parts off as they
  become clear, not up front.

## Tiers

Tier is attention, not urgency: how prominent the issue should be to whoever
reads `ready` next.

- `objective`: the user asked for it (requests, bugs they reported). It carries
  the user's words; don't reinterpret them without asking.
- `baseline`: everything else the project needs. The default. File and adjust
  freely, but raise big changes of scope with the user.
- `nit`: drive-by nits and nice-to-haves. Yours to file, retier and consolidate.
- `freezer`: parked. Yours to manage like nits, but don't start on one
  unprompted.

Pick work from the top tier down, passing over issues that can't move until the
user answers; `ready` lists those too. Order within a tier means nothing. Tiers
never constrain edges: anything may block anything.

## "For you"

What an issue needs from the user that the current exchange won't settle
(decisions, actions, reviews) goes in its `## For you` section, as `- [ ]`
checkboxes. `deeds waiting` and similar tools show these sections to the user,
who answers in the conversation or in the file. Once an item is settled, work
the answer into the body and delete the item; a checked box still counts as
waiting.

## Filing

- File what the work needs and jot what you merely noticed (see Untriaged), as
  soon as it comes up; don't carry either in the conversation.
- If you can state the scope in a title, file without asking. Ask first about
  fuzzy or strategic scope, or a pile of related findings.
- An issue is roughly a commit or a PR in size. Distinct pieces of work get
  separate issues, and work that may be handed to another session gets one.
- Parallel agents don't pick their own work or triage: whoever spawns them
  assigns specific issues, and does the triage.

## Untriaged

What you notice outside the task at hand (a smell, a flaky test, an idea) goes
on a list, so that a busy turn doesn't have to stop and judge it.

```
deeds jot <<'EOF'
src/store.rs:412 reads the row twice; the second read can see a later write.
EOF
```

`jot` appends a dated entry to `untriaged.md`, beside the open issues. `ready`
shows the list's size and age. Entries aren't work to pick up until triaged.

Triage the list yourself when you have a quiet moment: a task just wrapped up, a
light turn, a wait on something in the background. Don't wait to be asked, and
don't hold up anything the user is waiting for. Read the whole list first, since
entries may be related. Then settle each one: drop it, add it to an existing
issue, file it, or fix it if the fix is small and safe, as a change of its own.
If it hinges on the user, file the question as an issue with a `## For you`.
Remove entries as you settle them, until the list is empty, and tell the user
briefly what became of the batch.

## Commands

```
deeds ready              # unblocked open issues in tier order, then a line of counts
deeds waiting            # open issues' `## For you` sections
deeds new                # mint an issue from the file on stdin; print its path
deeds note <id>          # append stdin to its ## Log
deeds jot                # append stdin to the untriaged list
deeds show <id>          # body plus blocked-by and blocks; --tree for the DAG
deeds close <id> -m "…"  # log "Closed: …", move to closed/
deeds list               # open issues; --closed to include closed
deeds check              # lint: parse errors, duplicate ids, cycles, unknown blockers
```

<!-- inline -->

Close an issue in the same VCS change as the work that satisfies it.

<!-- standalone -->

- deeds commits the tracker itself. Your direct edits go in with its next write,
  or with `deeds commit`. Issues never go in project commits.
- Where feasible, include a durable commit ID (CL, main branch git rev; not
  git-colocated jj rev) in a closing note.
- References run one way: the tracker names project commits and files; the
  project's code, docs and commit messages never name an issue.

<!-- end -->

## Where writing goes

<!-- inline -->

- `.deeds/`: anything that changes what to do next. An issue's progress goes in
  its `## Log`.

<!-- standalone -->

- The tracker: anything that changes what to do next. An issue's progress goes
  in its `## Log`. The rest below belongs to the project you are working in.

<!-- end -->

- `docs/log.md`: the project's append-only narrative of what happened and why,
  for its later readers. An issue's `## Log` leaves with the issue; what the
  project should keep goes here. When it grows long, switch to one file per
  entry under `docs/log/`.
- `docs/`: timeless reference. Follow the project's layout; propose before
  adding a new one.
- `temp/` and harness task lists: scratch for the current session, disposable.
  Move anything durable to an issue or the docs.
