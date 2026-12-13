# Level 3: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

The exit is reached. Press: #14 → #9 → #13 → #10, then exit.

| To get to | in | press first |
|---|---|---|
| switch_once #12 | A9 | nothing |
| switch_once #14 | A5 | nothing |
| switch #9 | A6 | #14 |
| switch_once #13 | A14 | #14 → #9 |
| switch #10 | A13 | #14 → #9 → #13 |
| switch #11 | A10 | #14 → #9 → #13 → #10 |

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #8 | 56,24 | switch #10 | A13→A10, A16→A10 |
| door #15 | 62,54 | switch once #13 | A11→A15, A15→A11 |
| door #16 | 57,24 | switch #10 | A13→A10, A16→A10 |
| door #18 | 13,47 | switch #9 | A2→A3, A2→A7, A3→A6, A4→A6, A6→A4 |
| door #19 | 18,47 | switch #9 | A2→A3, A2→A7, A3→A6, A4→A6, A6→A4 |
| door #20 | 8,67 | switch #9 | A2→A3, A2→A7, A3→A6, A4→A6, A6→A4 |
| trap door #101 | 87,75 | sensor #126 (after a delay) | A12→A18 |
| trap door #105 | 15,26 | switch once #14 | A5→A2, A5→A6 |
| lift #221 | 30,32 | switch once #12 | A1→A5, A1→A8, A5→A8, A8→A5 |

Controlled, but opening it alone joins no areas in the model:

- door #7 at 50,13: any of (not (sensor #93), sensor #24)
- door #17 at 49,13: any of (not (sensor #93), sensor #24)
- trap door #114 at 14,47: not (switch #9)
- trap door #115 at 17,47: not (switch #9)
- trap door #243 at 15,47: not (switch #9)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 20-30, rows 8-12 | start | A5 (drop), A5 (jump and lift), A8 (drop) |
| A2 | columns 1-14, rows 35-43 | - | A6 (drop) |
| A3 | columns 1-12, rows 47-57 | - | A4 (drop), A4 (lift) |
| A4 | columns 1-7, rows 62-67 | - | A3 (jump and lift), A3 (lift) |
| A5 | columns 8-42, rows 19-26 | switch_once #14 | A8 (drop) |
| A6 | columns 9-33, rows 62-67 | switch #9 | - |
| A7 | columns 21-23, rows 54-54 | teleporter #5 | A11 (teleport) |
| A8 | columns 28-40, rows 36-36 | - | A5 (jump and lift), A9 (lift) |
| A9 | columns 28-39, rows 45-45 | switch_once #12 | A8 (lift) |
| A10 | columns 38-48, rows 10-17 | switch #11, teleporter #77 | A12 (teleport) |
| A11 | columns 41-61, rows 51-54 | teleporter #6 | A7 (teleport), A14 (jump and lift), A14 (lift) |
| A12 | columns 53-88, rows 75-83 | - | - |
| A13 | columns 58-68, rows 24-30 | switch #10 | A16 (lift) |
| A14 | columns 59-70, rows 38-46 | switch_once #13 | A11 (drop), A11 (lift) |
| A15 | columns 63-93, rows 47-54 | teleporter #235 | A16 (teleport), A17 (drop) |
| A16 | columns 68-93, rows 16-16 | - | A13 (drop), A13 (jump and lift), A13 (lift), A13 (spring) |
| A17 | columns 76-93, rows 58-58 | teleporter #162 | A16 (teleport) |
| A18 | columns 80-88, rows 86-86 | **exit** | - |
