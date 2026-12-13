# Level 16: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (1885 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| switch_once #11 | A20 | kill #358 |

Never reached: #6 (A23), #7 (no floor found), #8 (no floor found), #9 (no floor found), #10 (A26), #12 (A21)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #5 | 77,114 | enemies of #73 killed | A24→A9, A8→A24, A9→A24 |
| door #13 | 36,102 | switch once #12 | A12→A21, A21→A12 |
| force field #98 | 29,15 | switch once #6 | A13→A17, A19→A17 |
| force field #99 | 26,15 | switch once #6 | A13→A17, A19→A17 |
| trap door #308 | 62,94 | sensor #310 | A20→A8 |
| trap door #309 | 62,93 | sensor #310 | A20→A8 |
| trap door #453 | 46,102 | not (switch once #12) (after a delay) (after a delay) (after a delay) | A8→A21 |
| trap door #515 | 16,70 | enemies of #358 killed | A6→A14 |
| trap door #607 | 27,23 | switch once #6 | A13→A17, A19→A17 |

Controlled, but opening it alone joins no areas in the model:

- trap door #138 at 104,71: not (an odd number of (enemies of #143 killed, sensor #140))
- trap door #139 at 102,71: not (an odd number of (enemies of #143 killed, sensor #140))
- force field #147 at 112,14: not (switch #9)
- force field #148 at 110,14: not (switch #10)
- force field #149 at 111,14: not (switch #8)
- force field #154 at 109,14: not (switch #7)
- force field #159 at 102,33: sensor #160
- trap door #167 at 85,70: not (sensor #228)
- trap door #168 at 83,70: not (sensor #228)
- lift #351 at 59,93: switch once #11
- lift #352 at 53,93: switch once #11
- lift #353 at 56,93: switch once #11
- trap door #449 at 50,102: not (switch once #12) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #450 at 49,102: not (switch once #12) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #451 at 48,102: not (switch once #12) (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #452 at 47,102: not (switch once #12) (after a delay) (after a delay) (after a delay) (after a delay)
- trap door #454 at 45,102: not (switch once #12) (after a delay) (after a delay)
- trap door #458 at 44,102: not (switch once #12) (after a delay)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 50-55, rows 12-12 | start, teleporter #14 | A13 (teleport) |
| A2 | columns 1-23, rows 12-20 | - | A3 (lift), A10 (jump and lift), A10 (lift) |
| A3 | columns 1-15, rows 29-29 | - | A2 (lift), A11 (lift) |
| A4 | columns 1-15, rows 43-49 | - | A5 (drop) |
| A5 | columns 2-12, rows 56-56 | - | A6 (drop) |
| A6 | columns 2-30, rows 70-70 | - | - |
| A7 | columns 2-8, rows 85-87 | teleporter #17 (in the air, by jump) | A8 (drop), A17 (jump and teleport) |
| A8 | columns 2-105, rows 86-110 | - | A9 (drop) |
| A9 | columns 2-76, rows 114-117 | - | - |
| A10 | columns 3-19, rows 7-7 | - | A2 (lift), A2 (drop), A3 (drop) |
| A11 | columns 4-15, rows 37-37 | - | A3 (lift), A4 (drop), A5 (drop) |
| A12 | columns 9-35, rows 102-102 | - | A8 (drop) |
| A13 | columns 13-43, rows 23-25 | - | A3 (drop), A15 (drop), A15 (lift) |
| A14 | columns 16-16, rows 90-90 | teleporter #357 | A18 (teleport) |
| A15 | columns 20-38, rows 40-44 | - | A13 (lift), A16 (drop) |
| A16 | columns 20-38, rows 48-56 | - | A6 (drop) |
| A17 | columns 24-70, rows 32-60 | teleporter #16, teleporter #16 (in the air, by jump) | A8 (teleport), A8 (jump and teleport) |
| A18 | columns 24-49, rows 81-90 | teleporter #356 | A14 (teleport), A20 (drop) |
| A19 | columns 28-31, rows 8-8 | **exit**, teleporter #15 (in the air, by jump) | A1 (jump and teleport), A13 (drop) |
| A20 | columns 37-62, rows 90-93 | switch_once #11 | - |
| A21 | columns 37-42, rows 102-102 | switch_once #12 | A8 (drop), A9 (drop) |
| A22 | columns 59-72, rows 4-4 | - | A17 (drop), A23 (drop) |
| A23 | columns 71-71, rows 36-36 | switch_once #6 | A17 (drop) |
| A24 | columns 78-112, rows 114-114 | teleporter #262 | A8 (teleport) |
| A25 | columns 79-88, rows 62-65 | - | A8 (drop) |
| A26 | columns 89-109, rows 37-46 | switch #10 | A25 (drop) |
| A27 | columns 99-113, rows 58-61 | - | A8 (drop), A29 (drop) |
| A28 | columns 103-113, rows 10-14 | - | A26 (drop) |
| A29 | columns 104-114, rows 69-71 | - | A8 (drop) |
| A30 | columns 113-113, rows 19-19 | teleporter #146 | A18 (teleport) |
