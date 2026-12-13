# Level 9: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

The exit is reached. Press: #2 → #8 → #13 → #1 → kill #113 → #0, then exit.

| To get to | in | press first |
|---|---|---|
| switch #2 | A5 | nothing |
| switch #8 | A7 | #2 |
| restart_position #13 | A11 | #2 → #8 |
| switch_once #1 | A12 | #2 → #8 → #13 |
| switch_once #0 | A10 | #2 → #8 → #13 → #1 → kill #113 |

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #3 | 90,19 | save station #13 | A11→A15, A15→A11 |
| door #4 | 50,36 | switch #8 | A7→A8, A8→A7 |
| door #5 | 74,70 | switch once #0 | A10→A14 |
| door #7 | 68,54 | an odd number of (sensor #108, switch once #1) | A12→A9, A9→A12 |
| door #9 | 30,22 | switch #2 | A4→A6 |
| door #10 | 69,54 | an odd number of (sensor #108, switch once #1) | A12→A9, A9→A12 |
| trap door #67 | 63,54 | enemies of #113 killed | A9→A10 |

Controlled, but opening it alone joins no areas in the model:

- force field #55 at 60,69: not (switch once #0)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 1-4, rows 6-8 | start | A2 (drop) |
| A2 | columns 2-11, rows 12-15 | - | A4 (drop) |
| A3 | columns 10-30, rows 29-29 | - | - |
| A4 | columns 12-29, rows 22-22 | - | A5 (lift) |
| A5 | columns 22-29, rows 4-4 | switch #2 | A4 (lift), A4 (drop) |
| A6 | columns 32-43, rows 28-28 | - | A7 (drop) |
| A7 | columns 44-49, rows 34-36 | switch #8 | - |
| A8 | columns 51-69, rows 36-36 | - | A11 (lift) |
| A9 | columns 59-67, rows 54-54 | teleporter #109, teleporter #112 | - |
| A10 | columns 61-73, rows 70-75 | switch_once #0 | - |
| A11 | columns 69-89, rows 18-27 | save station #13 | A8 (lift), A8 (drop) |
| A12 | columns 70-94, rows 48-54 | switch_once #1 | A13 (lift) |
| A13 | columns 75-94, rows 41-42 | - | A12 (lift), A12 (drop) |
| A14 | columns 82-98, rows 75-75 | **exit** | - |
| A15 | columns 91-93, rows 19-19 | teleporter #131 | A13 (teleport) |
