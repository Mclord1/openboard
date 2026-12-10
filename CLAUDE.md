# OpenBoard (Mclord's fork)

## Documentation Structure

- Project map: `documents/PROJECT_MAP.md`. Read it first.
- All our docs live in `documents/`. Feature docs go in `documents/features/{module}/{sub-feature}/`.
- `AGENTS.md` is Igor's guide to the code. Its rules still apply here.

## Rules for this repo

- Work on a `feature/`, `bugfix/`, `chore/` or `docs/` branch cut from `develop`. Never on `main` or `develop`.
- `origin` is our fork. `upstream` is Igor's original. Never push to `upstream`.
- New rules and data go in the Rust core (`core/`) with a test.
- A change is done when `cd core && cargo test` passes and `./build.sh` builds with no warnings.
- After a screen change, run `tools/snap.sh` and check the light and dark shots.
- Never touch the real data file. Tests use a store in `/tmp`.
