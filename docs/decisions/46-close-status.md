# 46: close #46 with a status line

## Chosen

Add a status line to `docs/nc-sim.md` and close #46 through a PR with `Fixes #46`.
The owner's real-machine runs move to #99. Steps 3 to 5 become future issues.

## Why

The engine work of steps 1 and 2 is on `main` and green. The rest needs the owner's
machine, not more engine code. #99 lists that work as four items. Issues close only
through a merged PR.

## Dropped

- Keep #46 open until the owner's runs exist. This blocks a closed engine for an
  indefinite time and duplicates #99.
- Close #46 by hand. The repository rule is: close through a merged PR.
