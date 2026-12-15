# Issue tracker: Local Markdown

Issues and specs live as Markdown files in `.scratch/`.

## Conventions

- One feature per directory: `.scratch/<feature-slug>/`
- Spec: `.scratch/<feature-slug>/spec.md`
- Issues: `.scratch/<feature-slug>/issues/<NN>-<slug>.md`
- Number issues from `01`, one file per ticket.
- Record triage state using a `Status:` line near the top.
  See `triage-labels.md` for valid labels.
- Append conversation history under `## Comments`.

## Publishing

Create a new file under the corresponding feature directory.
Create the directory if needed.

## Fetching

Read the referenced ticket by path or issue number.

## Wayfinding operations

- Map: `.scratch/<effort>/map.md`, containing Notes,
  Decisions-so-far and Fog.
- Child tickets: `.scratch/<effort>/issues/NN-<slug>.md`,
  numbered from `01`, with the question in the body.
- Type: `research`, `prototype`, `grilling` or `task`.
- Status: `claimed` or `resolved`.
- Dependencies: `Blocked by: NN, NN`.
- A ticket is unblocked when all dependencies are resolved.
- Select the lowest-numbered open, unblocked, unclaimed ticket.
- Set `Status: claimed` before starting work.
- On completion, append an `## Answer` section, set
  `Status: resolved`, and add a summary and link to
  Decisions-so-far in `map.md`.
