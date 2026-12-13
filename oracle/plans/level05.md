# Level 5: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (2040 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| switch_once #9 | A11 | nothing |
| switch_once #10 | A7 | nothing |
| switch_once #12 | A10 | nothing |
| switch_once #20 | A16 | nothing |

Never reached: #2 (no floor found), #6 (no floor found), #7 (A9), #14 (no floor found), #15 (no floor found)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #5 | 61,30 | switch once #6 (after a delay) | A15→A19 |
| door #8 | 40,4 | switch once #7 | A8→A12 |
| door #11 | 15,44 | switch once #10 | A2→A3, A3→A11 |
| door #16 | 78,60 | all of (switch #14, switch #15) — that is, #14 on, #15 on | A21→A20, A21→A22 |
| door #17 | 81,60 | all of (switch #14, switch #15) — that is, #14 on, #15 on | A21→A20, A21→A22 |
| door #18 | 49,79 | switch once #12 | A10→A17, A17→A10 |
| trap door #136 | 32,51 | switch once #20 | A13→A14, A13→A6, A2→A14, A2→A6 |
| trap door #152 | 29,23 | switch once #7 | A8→A12 |

Controlled, but opening it alone joins no areas in the model:

- door #0 at 74,25: switch once #2
- door #1 at 73,25: switch once #2
- door #3 at 9,93: not (sensor #70)
- door #4 at 56,30: sensor #203
- door #13 at 71,92: not (enemies of #226 killed)
- door #19 at 10,63: not (switch once #12)
- trap door #88 at 29,24: not (sensor #155)
- trap door #89 at 29,25: not (sensor #155)
- trap door #90 at 29,26: not (sensor #155)
- force field #91 at 25,30: switch once #9
- force field #92 at 19,30: switch once #9
- trap door #195 at 29,27: not (sensor #155)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 1-4, rows 9-10 | start | A2 (drop), A2 (lift) |
| A2 | columns 2-31, rows 37-38 | - | A1 (lift), A3 (spring), A11 (drop), A13 (drop) |
| A3 | columns 3-14, rows 44-51 | - | A7 (drop) |
| A4 | columns 3-45, rows 93-93 | - | A10 (lift) |
| A5 | columns 9-19, rows 25-28 | - | A2 (drop) |
| A6 | columns 9-32, rows 63-68 | - | A4 (drop), A14 (lift) |
| A7 | columns 10-12, rows 57-57 | switch_once #10 | A4 (drop), A6 (drop) |
| A8 | columns 11-35, rows 21-23 | - | A5 (drop) |
| A9 | columns 12-13, rows 13-14 | switch_once #7 | - |
| A10 | columns 15-48, rows 79-84 | switch_once #12 | A4 (lift) |
| A11 | columns 17-27, rows 60-63 | switch_once #9 | - |
| A12 | columns 29-55, rows 30-31 | - | - |
| A13 | columns 32-65, rows 51-53 | - | A16 (lift) |
| A14 | columns 32-65, rows 61-65 | - | A6 (lift) |
| A15 | columns 38-56, rows 21-21 | - | A12 (drop) |
| A16 | columns 42-65, rows 42-43 | switch_once #20 | A13 (lift) |
| A17 | columns 50-65, rows 79-87 | - | A18 (drop) |
| A18 | columns 58-90, rows 92-92 | - | - |
| A19 | columns 62-90, rows 30-30 | - | - |
| A20 | columns 68-77, rows 70-74 | - | A18 (drop) |
| A21 | columns 79-80, rows 60-60 | teleporter #234 | A4 (teleport) |
| A22 | columns 81-90, rows 74-74 | - | A18 (drop) |
