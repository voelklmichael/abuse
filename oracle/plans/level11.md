# Level 11: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (82 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|

Never reached: #4 (A5), #7 (A19), #9 (A10), #10 (A10), #11 (A10), #14 (A2), #15 (A7), #16 (A7), #17 (A7), #18 (A17), #19 (A15), #20 (no floor found)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #1 | 15,18 | all of (switch #15, switch #17) — that is, #15 on, #17 on | A7→A9, A9→A7 |
| door #5 | 3,85 | switch once #4 | A6→A5 |
| door #6 | 66,19 | switch once #7 | A15→A18, A18→A15 |
| door #8 | 90,5 | all of (switch once #20, switch #19, switch once #7) — that is, #7 on, #19 on, #20 on | A21→A19 |
| door #22 | 99,90 | switch once #4 | A6→A5 |
| lift #253 | 63,75 | enemies of #252 killed | A14→A16, A16→A14 |
| force field #446 | 73,16 | switch once #7 | A15→A18, A18→A15 |
| force field #447 | 72,16 | switch once #7 | A15→A18, A18→A15 |
| trap door #492 | 43,22 | all of (switch once #9, switch once #10, switch once #11) — that is, #9 on, #10 on, #11 on | A10→A12 |
| trap door #546 | 29,7 | not (sensor #545) | A9→A1, A9→A2 |
| trap door #547 | 26,7 | not (sensor #545) | A9→A1, A9→A2 |
| trap door #548 | 27,7 | not (sensor #545) | A9→A1, A9→A2 |

Controlled, but opening it alone joins no areas in the model:

- door #0 at 5,18: all of (switch #15, switch #16)
- door #2 at 2,85: not (sensor #154)
- door #3 at 53,66: not (sensor #280)
- door #12 at 30,7: switch once #14
- force field #471 at 89,37: not (switch once #18)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 7-35, rows 35-35 | start | A3 (drop), A11 (drop) |
| A2 | columns 1-23, rows 8-13 | switch_once #14 | A7 (drop) |
| A3 | columns 1-10, rows 42-42 | - | A1 (spring) |
| A4 | columns 1-18, rows 57-57 | - | A6 (drop), A8 (drop) |
| A5 | columns 1-98, rows 90-92 | switch_once #4, teleporter #24 | A21 (teleport) |
| A6 | columns 2-11, rows 69-69 | - | A8 (drop) |
| A7 | columns 6-14, rows 18-18 | switch #15, switch #16, switch #17 | - |
| A8 | columns 8-46, rows 75-76 | - | - |
| A9 | columns 16-23, rows 18-18 | teleporter #510 | - |
| A10 | columns 31-45, rows 22-22 | switch_once #10, switch_once #11, switch_once #9 | - |
| A11 | columns 36-37, rows 48-48 | teleporter #185 | A3 (teleport) |
| A12 | columns 43-64, rows 35-40 | - | A17 (drop) |
| A13 | columns 47-55, rows 66-66 | - | A8 (drop), A14 (drop) |
| A14 | columns 53-65, rows 71-75 | teleporter #249, teleporter #251 | A16 (jump and lift) |
| A15 | columns 57-65, rows 19-19 | switch #19 | - |
| A16 | columns 63-91, rows 64-67 | **exit** | A14 (drop) |
| A17 | columns 65-91, rows 39-53 | switch_once #18 | - |
| A18 | columns 67-79, rows 19-26 | - | A17 (drop) |
| A19 | columns 72-88, rows 14-14 | switch_once #7 | A18 (drop) |
| A20 | columns 80-91, rows 75-75 | - | A5 (drop) |
| A21 | columns 91-93, rows 5-6 | teleporter #25 | A5 (teleport) |
