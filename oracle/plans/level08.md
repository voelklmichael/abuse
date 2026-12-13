# Level 8: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (305 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| switch_ball #322 | A7 | nothing |
| switch_ball #323 | A7 | nothing |
| switch_ball #324 | A7 | nothing |
| switch_ball #325 | A7 | nothing |
| switch #11 | A2 | #322 → #323 → #324 → #325 |
| switch_once #14 | A4 | #322 → #323 → #324 → #325 → #11 |

Never reached: #1 (A15), #2 (A15), #5 (A16), #6 (A5), #7 (A16), #8 (A6), #9 (A17), #16 (no floor found)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #10 | 13,9 | all of (switch ball #323, switch ball #324, switch ball #325, switch ball #322) — that is, #322 on, #323 on, #324 on, #325 on | A7→A2 |
| door #12 | 18,21 | switch #11 | A18→A2, A2→A18 |
| door #13 | 6,263 | switch once #14 | A4→A9, A9→A4 |
| door #15 | 14,9 | all of (switch ball #323, switch ball #324, switch ball #325, switch ball #322) — that is, #322 on, #323 on, #324 on, #325 on | A7→A2 |
| lift #315 | 18,208 | switch once #1 (after a delay) (after a delay) | A12→A9, A9→A12 |
| lift #316 | 12,208 | switch once #1 (after a delay) (after a delay) | A12→A9, A9→A12 |
| lift #336 | 15,213 | switch once #1 (after a delay) (after a delay) | A12→A9, A9→A12 |

Controlled, but opening it alone joins no areas in the model:

- door #3 at 6,293: sensor #254 (after a delay)
- door #4 at 7,293: sensor #254 (after a delay) (after a delay)
- door #17 at 14,76: switch once #16
- trap door #256 at 5,286: an odd number of (all of (switch once #6, switch once #8, switch once #7, switch once #5), sensor #254)
- trap door #307 at 18,216: an odd number of (switch #9, switch once #1)
- trap door #308 at 15,216: an odd number of (switch #9, switch once #1)
- trap door #309 at 14,216: an odd number of (switch #9, switch once #1)
- trap door #310 at 13,216: an odd number of (switch #9, switch once #1)
- trap door #311 at 16,216: an odd number of (switch #9, switch once #1)
- trap door #381 at 16,21: ? (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #382 at 15,21: switch #11 (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #383 at 14,21: switch #11 (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #384 at 13,21: switch #11 (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #385 at 12,21: switch #11 (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #386 at 11,21: switch #11 (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #387 at 10,21: switch #11 (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #388 at 9,21: switch #11 (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #389 at 8,21: switch #11 (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #390 at 7,21: switch #11 (after a delay) (after a delay) (after a delay)
- trap door #391 at 6,21: switch #11 (after a delay) (after a delay)
- trap door #392 at 5,21: switch #11 (after a delay)
- trap door #393 at 4,21: switch #11

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 1-2, rows 4-4 | start | A7 (drop) |
| A2 | columns 1-17, rows 21-21 | switch #11 | A3 (drop) |
| A3 | columns 1-15, rows 26-26 | teleporter #355 | A2 (teleport) |
| A4 | columns 1-5, rows 261-263 | switch_once #14 | - |
| A5 | columns 1-5, rows 268-269 | switch_once #6 | A6 (drop), A8 (lift), A8 (drop) |
| A6 | columns 1-2, rows 273-273 | switch_once #8 | A8 (drop), A8 (lift) |
| A7 | columns 3-12, rows 9-9 | switch_ball #322, switch_ball #323, switch_ball #324, switch_ball #325 | - |
| A8 | columns 5-13, rows 284-288 | teleporter #268 | A16 (spring) |
| A9 | columns 7-18, rows 250-263 | - | - |
| A10 | columns 8-9, rows 293-293 | teleporter #0 | A11 (teleport) |
| A11 | columns 9-13, rows 310-310 | **exit**, teleporter #18 | A10 (teleport) |
| A12 | columns 11-18, rows 241-241 | - | A15 (spring), A17 (spring) |
| A13 | columns 12-20, rows 89-96 | - | A14 (drop) |
| A14 | columns 12-18, rows 103-110 | - | - |
| A15 | columns 12-18, rows 216-216 | switch_delay #2, switch_once #1 | A12 (drop), A12 (spring), A17 (drop), A17 (spring) |
| A16 | columns 12-15, rows 269-269 | switch_once #5, switch_once #7 | A8 (spring), A8 (drop) |
| A17 | columns 17-18, rows 236-236 | switch #9 | A12 (drop) |
| A18 | columns 19-19, rows 21-21 | teleporter #367 | A4 (teleport) |
