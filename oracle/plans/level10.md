# Level 10: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (403 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| switch #0 | A3 | nothing |
| switch #1 | A3 | nothing |

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| trap door #352 | 7,14 | sensor #392 | A1→A2 |
| trap door #353 | 6,14 | sensor #392 | A1→A2 |
| trap door #354 | 5,14 | sensor #392 | A1→A2 |

Controlled, but opening it alone joins no areas in the model:

- trap door #391 at 17,45: not (an odd number of (any of (sensor #390, sensor #388, sensor #389), all of (enemies of #369 killed, enemies of #370 killed, enemies of #367 killed)))
- force field #393 at 15,4: switch #0
- force field #394 at 14,4: switch #1
- force field #397 at 12,4: switch #0
- force field #398 at 12,4: switch #1
- force field #399 at 10,4: switch #1
- force field #400 at 12,4: switch #0
- force field #401 at 11,4: switch #1
- force field #402 at 11,4: switch #0
- force field #403 at 14,4: switch #0
- force field #404 at 13,4: switch #1

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 1-39, rows 14-16 | start | A4 (drop) |
| A2 | columns 1-16, rows 29-32 | - | A3 (drop) |
| A3 | columns 3-31, rows 65-73 | switch #0, switch #1 | - |
| A4 | columns 24-47, rows 37-37 | - | - |
| A5 | columns 53-91, rows 5-13 | teleporter #7 | A7 (drop) |
| A6 | columns 55-95, rows 73-73 | teleporter #5 | A8 (drop), A9 (teleport) |
| A7 | columns 68-94, rows 31-31 | - | A9 (drop) |
| A8 | columns 69-72, rows 89-89 | **exit** | - |
| A9 | columns 73-96, rows 58-58 | teleporter #6 | A6 (teleport) |
