---
name: impeccable
description: "Audit and polish Peel's screens with Impeccable's playbooks (text only: no scripts, no hooks)."
---

# Impeccable, text only

From https://github.com/pbakaus/impeccable, commit `4216d6b1d942f86182a098b63badabaff4019138`
(skill version 4.13.21, Apache 2.0: `LICENSE`, `NOTICE.md`). The three files in `reference/`
are unchanged copies; this file is Peel's own.

Left out on purpose: the launcher in `scripts/` (it downloads a native binary and runs it),
the hooks (they run on session start, on every edit and on stop) and the live-browser scripts.
**Do not fetch or run them**, and skip every step in the playbooks that calls them.

Use: read `reference/audit.md`, then `reference/polish.md`, with `reference/craft-floor.md`
before editing. Check what they ask by reading the code and the screenshots
(`spikes/screens.py`), and by `npm test` and `npm run test:layout` in `app/`.

Peel's design rules and the approved look (`docs/superpowers/specs/`) override these files:
for example the gradient pick name, the translucent panels and the "›" between items stay.
