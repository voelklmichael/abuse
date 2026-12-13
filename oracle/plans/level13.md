# Level 13: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (62 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| switch_once #21 | A12 | nothing |

Never reached: #7 (A9), #17 (A6), #22 (no floor found), #36 (no floor found), #271 (no floor found)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #1 | 30,71 | an odd number of (switch once #21, sensor #75) | A13→A11 |
| door #16 | 7,52 | switch #17 | A6→A7 |
| door #20 | 29,71 | an odd number of (switch once #21, sensor #75) | A13→A11 |

Controlled, but opening it alone joins no areas in the model:

- door #4 at 9,28: switch ball #36
- door #5 at 2,28: switch ball #271
- door #6 at 6,6: switch once #7
- door #13 at 3,28: switch ball #36
- door #14 at 8,28: switch ball #271
- force field #34 at 26,50: sensor #33
- force field #98 at 44,92: sensor #100
- force field #99 at 44,92: sensor #100
- force field #231 at 33,50: switch #22
- trap door #239 at 2,52: not (switch #17)
- trap door #240 at 3,52: not (switch #17)
- trap door #241 at 4,52: not (switch #17)
- trap door #242 at 5,52: not (switch #17)
- trap door #243 at 6,52: not (switch #17)
- trap door #267 at 18,56: not (switch #17)
- trap door #268 at 17,56: not (switch #17)
- trap door #269 at 16,56: not (switch #17)
- trap door #270 at 14,56: not (switch #17)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 1-16, rows 79-89 | start | A11 (spring), A12 (spring) |
| A2 | columns 1-1, rows 28-28 | teleporter #273 | - |
| A3 | columns 1-2, rows 39-39 | teleporter #15, teleporter #15 (in the air, by jump) | A5 (jump and teleport), A5 (teleport) |
| A4 | columns 2-9, rows 20-20 | - | A2 (drop) |
| A5 | columns 4-7, rows 28-28 | teleporter #12, teleporter #12 (in the air, by jump) | A3 (jump and teleport), A3 (teleport) |
| A6 | columns 7-8, rows 39-39 | switch #17 | - |
| A7 | columns 10-20, rows 61-61 | - | - |
| A8 | columns 11-22, rows 6-10 | teleporter #8 | A4 (drop), A9 (drop) |
| A9 | columns 17-22, rows 43-43 | switch_once #7 | - |
| A10 | columns 19-45, rows 53-55 | - | A7 (drop), A15 (drop), A16 (spring) |
| A11 | columns 21-29, rows 77-87 | - | - |
| A12 | columns 21-21, rows 83-83 | switch_once #21 | A11 (drop) |
| A13 | columns 31-38, rows 71-71 | **exit** | - |
| A14 | columns 36-48, rows 95-95 | teleporter #66 | A11 (teleport) |
| A15 | columns 41-47, rows 59-59 | teleporter #145 | A14 (teleport) |
| A16 | columns 46-54, rows 43-43 | - | A10 (drop), A15 (drop) |
