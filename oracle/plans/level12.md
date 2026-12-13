# Level 12: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

The exit is reached. Press: #534 → #535 → #7 → #8 → #6 → #2, then exit.

| To get to | in | press first |
|---|---|---|
| switch_ball #534 | A8 | nothing |
| switch_ball #535 | A8 | nothing |
| switch #7 | A11 | #534 → #535 |
| switch #8 | A11 | #534 → #535 |
| switch_once #6 | A13 | #534 → #535 → #7 → #8 |
| switch_once #2 | A6 | #534 → #535 → #7 → #8 → #6 |

Never reached: #5 (no floor found)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| lift #156 | 99,93 | switch once #2 (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) | A6→A9, A9→A6 |
| lift #399 | 80,61 | switch once #6 | A13→A14, A14→A13 |
| trap door #408 | 72,33 | all of (switch #7, switch #8) (after a delay) (after a delay) | A11→A12 |

Controlled, but opening it alone joins no areas in the model:

- door #3 at 49,49: switch ball #535
- door #4 at 48,49: switch ball #534
- door #9 at 15,34: not (switch once #5)
- door #10 at 16,34: not (switch once #5)
- force field #257 at 78,120: sensor #266
- force field #258 at 74,120: sensor #266 (after a delay) (after a delay) (after a delay) (after a delay)
- force field #259 at 75,120: sensor #266 (after a delay) (after a delay) (after a delay)
- force field #260 at 76,120: sensor #266 (after a delay) (after a delay)
- force field #261 at 77,120: sensor #266 (after a delay)
- trap door #276 at 38,92: sensor #275 (after a delay)
- trap door #277 at 36,92: sensor #275 (after a delay)
- lift #542 at 53,49: not (an odd number of (enemies of #538 killed, sensor #541))

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 50-53, rows 49-49 | start | A8 (lift), A8 (jump and lift) |
| A2 | columns 1-13, rows 55-55 | teleporter #0 | A5 (teleport) |
| A3 | columns 14-36, rows 28-34 | teleporter #385 | A2 (drop), A14 (teleport) |
| A4 | columns 20-47, rows 49-49 | teleporter #450 | A7 (teleport) |
| A5 | columns 34-39, rows 79-81 | teleporter #1 | A2 (teleport), A6 (drop) |
| A6 | columns 36-100, rows 120-123 | switch_once #2 | - |
| A7 | columns 42-58, rows 20-32 | teleporter #449 | A4 (teleport), A10 (drop) |
| A8 | columns 53-63, rows 43-43 | switch_ball #534, switch_ball #535 | A1 (lift) |
| A9 | columns 53-100, rows 93-93 | **exit** | - |
| A10 | columns 56-69, rows 23-26 | - | A11 (drop) |
| A11 | columns 70-74, rows 32-33 | switch #7, switch #8 | - |
| A12 | columns 72-83, rows 47-47 | - | A13 (drop) |
| A13 | columns 80-101, rows 61-61 | switch_once #6 | - |
| A14 | columns 80-101, rows 70-70 | teleporter #386 | A3 (teleport) |
| A15 | columns 93-101, rows 47-47 | - | A13 (drop) |
