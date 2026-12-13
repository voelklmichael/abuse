# Level 15: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (294 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| switch_once #10 | A3 | nothing |

Never reached: #11 (no floor found), #114 (no floor found), #118 (no floor found), #119 (no floor found)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #6 | 61,34 | switch once #11 | A11→A8, A8→A11 |
| door #7 | 35,34 | enemies of #219 killed | A4→A8, A7→A4, A8→A4, A9→A4 |
| door #8 | 36,34 | enemies of #219 killed | A4→A8, A7→A4, A8→A4, A9→A4 |

Controlled, but opening it alone joins no areas in the model:

- force field #63 at 78,30: all of (switch ball #118, switch ball #119, switch ball #114)
- trap door #244 at 3,34: not (switch once #10)
- trap door #340 at 6,34: an odd number of (not (switch once #10), sensor #207)
- trap door #341 at 5,34: an odd number of (not (switch once #10), sensor #207)
- trap door #342 at 4,34: an odd number of (not (switch once #10), sensor #207)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 1-9, rows 6-6 | start | A2 (drop), A4 (drop) |
| A2 | columns 1-5, rows 20-20 | teleporter #284 | A3 (drop), A4 (drop), A5 (teleport) |
| A3 | columns 2-19, rows 42-45 | switch_once #10 | - |
| A4 | columns 7-34, rows 34-35 | - | A3 (drop) |
| A5 | columns 12-31, rows 11-23 | - | A4 (drop), A7 (lift) |
| A6 | columns 20-20, rows 27-27 | teleporter #229 | A4 (drop) |
| A7 | columns 27-36, rows 11-11 | - | A5 (drop), A5 (lift), A8 (drop) |
| A8 | columns 37-60, rows 34-34 | - | A9 (drop) |
| A9 | columns 46-59, rows 58-58 | teleporter #135 | A8 (teleport) |
| A10 | columns 61-78, rows 24-24 | - | A8 (drop), A11 (drop), A15 (drop) |
| A11 | columns 62-79, rows 34-34 | teleporter #111 | A14 (teleport), A15 (drop) |
| A12 | columns 68-68, rows 19-19 | teleporter #110 | A10 (drop), A11 (teleport) |
| A13 | columns 76-85, rows 4-5 | - | A10 (drop), A10 (lift), A14 (drop), A15 (drop), A16 (drop) |
| A14 | columns 77-77, rows 15-15 | teleporter #109 | A10 (drop), A10 (jump and lift), A10 (lift), A12 (teleport) |
| A15 | columns 80-95, rows 52-52 | - | - |
| A16 | columns 86-96, rows 34-34 | - | A15 (drop), A17 (lift) |
| A17 | columns 92-96, rows 13-13 | **exit** | A16 (lift) |
