# S6: the cut of `picture.rs` (3,017 lines, read whole on 2026-12-27, commit 68c746e)

## Contents

- [Open issues](#open-issues)
- [What was done](#what-was-done)
- [The plan as it was](#the-plan-as-it-was)
- [Agreed with the main chat](#agreed-with-the-main-chat)

## Open issues

- `Scene` still has about 100 fields; grouping them would change code. Nobody has that job.
- The show's half of `step` can go to `plays.rs`.

## What was done

**DONE, 2026-12-28:** the cut is merged (c65059a; read by `checks`: whole functions moved only, 425 tests, the camera lines the same). This file stays as the record of who owns which file under `rust/app/src/picture/`.

**Done, 2026-12-28.** As in the table of the plan, by whole functions (3,059 lines became `picture.rs` with about 750 and eleven files in `picture/`). Two things are not as
planned: `step` and `sees` were not cut in themselves, so that nothing but whole functions moved; the show's half of `step` can go to `plays.rs` later.
`thread.rs` took no line of others along, `Same` and `Holds` are in `opened.rs`.

## The plan as it was

Replaced 2026-12-28 by what was done; the line numbers are those of commit 68c746e.

**How it can be cut without changing what it does.** `picture.rs` stays as the head of a folder `picture/`. A module inside it sees the
private fields of `Scene`, so each part becomes an `impl Scene` block in a file of its own and nothing has to be made public for the fields.
Only functions that one part calls in another get `pub(super)`. So each file is one move of whole functions, one commit, and the program after
it is the same (proof: `cargo test`, and one `--check` picture and one `--strip` before and after with no pixel different).

| New file | What it does | Functions of today (lines) | About | Owner |
|---|---|---|---|---|
| `picture.rs` | the struct, how one is made, one step in time as a list of calls | `Scene`, `new`, `sees`, `takes_wish`, `step`, `lives`, `lived`, `lives_at` (195-635, 1698-1890) | 750 | shows |
| `picture/thread.rs` | the thread that draws: the loop, the orders of the window, handing one model over to the next | `Timed`, `TOO_FAR`, `run`, `shows`, `Before`, `goes_on` (133-145, 844-862, 2646-3017) | 420 | **window** |
| `picture/draws.rs` | one picture, pass after pass | `draw_in_window`, `draw`, `draws`, `bends`, `floor`, `level`, `is_over_time`, `joins`, `prepares`, `draw_settled` (2029-2062, 2111-2443, 2486-2516, 2615-2645) | 460 | **drawing** |
| `picture/lines.rs` | what is drawn over it: frames, names' lines, cut edge, bones, markers | `surrounds`, `frames_around`, `box_around` (1248-1270, 2538-2613) | 110 | **drawing** |
| `picture/hour.rs` | the light goes to the hour that was picked | the hour's part of `sees`, `glides`, `goes_to_hour`, `holds_sun` (581-663, 2045) | 90 | **drawing** |
| `picture/limit.rs` | what holds the pictures up | `finds_limit` (2518-2536) | 25 | **drawing** |
| `picture/mouse.rs` | clicks, double clicks, pulling, hovering | `takes` ... `pulled`, `clicks`, `is_again`, `hovers` ... `looks_under`, `place_at`, `near_middle` (666-842, 1143-1246, 1272-1286) | 330 | **window** |
| `picture/opened.rs` | the open model: what is alone, clicked, chosen; the tree and the card told of it | `Same`, `Holds`, `opens_alone` ... `goes_to`, `names`, `frames`, `does`, `opens`, `lets_go` (865-1141, 1392-1411, 1573-1636) | 400 | **window** (its parts `opening.rs`, `same_piece.rs`, `hand.rs` are shows' today) |
| `picture/plays.rs` | a show begins, goes on, ends; holograms, plans, the film camera | `comes`, `looks_for_way` ... `plays`, `skips` ... `collides`, and the show's half of `step` (1413-1572, 1638-1686, 1793-1868) | 330 | shows |
| `picture/feels.rs` | what a show does to all else: wind, cloth, dust, the shake | `flutters`, `takes_wind`, `settles`, `crumbles`, `feels`, `air` (1893-2027, 2444-2485) | 190 | shows |
| `picture/hole.rs` | the slicing plane, the burning hole and the archers | `slices`, `calls_archers`, `shoots`, `cut`, `burns`, `waits_for_fire` (1288-1390) | 105 | shows |
| `picture/asked.rs` | what only the checks ask | `hangs`, `people`, `gun`, `draws_on`, `place_of`, `looks_again`, the `cfg(test)` ones (374-381, 2064-2109, 2140-2151) | 80 | shows |

**Order**, least risk first: `limit`, `asked`, `lines`, `thread`, `draws`, `hour`, `mouse`, `opened`, `hole`, `feels`, `plays`; `step` last: it is the
only function that is cut in itself (the show's half goes to `plays`), all others move whole.
**Who does it:** one helper in one go, while nobody else has open lines in `picture.rs`; two hands on it at once is what the new order is meant to end.
**Not solved by it:** `Scene` keeps about 100 fields. Grouping them (mouse and choice; the show; the finish) is a second step and does change code.
**Found on the way** (nothing done): doc comments that lost their function: line 122 (`TIMELINE_FPS`), 1573 area, and "Go on to that second" etc. to be put back
when the parts move.

## Agreed with the main chat

2026-12-27; all of it has happened. Owners as in the table (`thread.rs`, `mouse.rs`, `opened.rs`: `window`; `draws.rs`, `lines.rs`, `hour.rs`, `limit.rs`: `drawing`; the rest: `shows`).
Not before v0.0.15 is installed. Every helper with open lines in `picture.rs` hands them in and has them merged first (D2 and D3 of `drawing`, F2 of `files`); then the
main chat says "picture.rs is closed", `shows` cuts it in one commit that changes no behaviour (tests and `--ways` on three objects before and after, equal),
`checks` reads it, the main chat merges it, and everybody takes `main` in before touching the new files.
