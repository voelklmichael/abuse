# Level 19: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (249 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|

Never reached: #6 (no floor found), #7 (no floor found), #8 (no floor found)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| trap door #218 | 116,41 | all of (switch once #7, switch once #8, switch once #6) — that is, #6 on, #7 on, #8 on | A12→A11 |
| trap door #219 | 115,41 | all of (switch once #7, switch once #8, switch once #6) — that is, #6 on, #7 on, #8 on | A12→A11 |
| trap door #220 | 114,41 | all of (switch once #7, switch once #8, switch once #6) — that is, #6 on, #7 on, #8 on | A12→A11 |
| trap door #221 | 113,41 | all of (switch once #7, switch once #8, switch once #6) — that is, #6 on, #7 on, #8 on | A12→A11 |
| trap door #222 | 112,41 | all of (switch once #7, switch once #8, switch once #6) — that is, #6 on, #7 on, #8 on | A12→A11 |
| trap door #223 | 111,41 | all of (switch once #7, switch once #8, switch once #6) — that is, #6 on, #7 on, #8 on | A12→A11 |
| trap door #224 | 109,41 | all of (switch once #7, switch once #8, switch once #6) — that is, #6 on, #7 on, #8 on | A12→A11 |

Controlled, but opening it alone joins no areas in the model:

- trap door #32 at 102,66: not (sensor #58)
- trap door #33 at 100,66: not (sensor #58)
- force field #189 at 80,1: sensor #190
- trap door #314 at 2,13: not (sensor #317)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 8-11, rows 63-63 | start | A4 (drop) |
| A2 | columns 1-43, rows 11-13 | teleporter #4 | A3 (drop), A4 (lift), A5 (teleport) |
| A3 | columns 1-9, rows 49-49 | - | A1 (drop) |
| A4 | columns 10-36, rows 31-94 | - | A2 (lift) |
| A5 | columns 51-89, rows 21-57 | teleporter #5 | A2 (teleport), A6 (drop) |
| A6 | columns 58-88, rows 67-67 | teleporter #253, teleporter #254, teleporter #255, teleporter #256, teleporter #257, teleporter #258, teleporter #259, teleporter #260 | A5 (teleport) |
| A7 | columns 77-95, rows 7-7 | - | A5 (drop), A8 (drop) |
| A8 | columns 96-115, rows 41-41 | - | A11 (drop) |
| A9 | columns 100-114, rows 82-88 | - | A10 (drop) |
| A10 | columns 101-143, rows 93-95 | **exit** | - |
| A11 | columns 102-115, rows 56-60 | - | A9 (drop), A10 (drop) |
| A12 | columns 116-128, rows 26-34 | - | A8 (drop) |
