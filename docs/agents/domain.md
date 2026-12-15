# Domain Docs

This repository uses a single-context layout.

## Before exploring

- Read `GLOSSARY.md` at the repository root.
- Read relevant architecture decision records in `docs/adr/`.

If these files do not exist, proceed silently.
Do not suggest creating them upfront.

The domain-modeling skill creates them as terminology
and architectural decisions are established.

## File structure

- `GLOSSARY.md` — shared domain vocabulary.
- `docs/adr/NNNN-<slug>.md` — architecture decision records.

## Use the glossary's vocabulary

Use the terms defined in `GLOSSARY.md` consistently in
issues, proposals, hypotheses and test names.

Avoid synonyms explicitly discouraged by the glossary.

If a concept is missing, reconsider the terminology or
identify the gap for domain-modeling.

## Flag ADR conflicts

Explicitly identify any conflict with an existing ADR.
Reference the decision and explain why it should be
reconsidered.
