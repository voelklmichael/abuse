# Level 1: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

The exit is reached. Press: #9 → #11, then exit.

| To get to | in | press first |
|---|---|---|
| switch #9 | A2 | nothing |
| switch #8 | A3 | #9 |
| switch_once #11 | A14 | #9 |

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #7 | 19,25 | an odd number of (switch #9, switch #8) | A2→A3, A3→A2 |
| trap door #48 | 56,97 | switch once #11 (after a delay) (after a delay) | A5→A13 |

Controlled, but opening it alone joins no areas in the model:

- door #3 at 70,38: sensor #90 (after a delay) (after a delay) (after a delay) (after a delay)
- door #4 at 66,38: sensor #90 (after a delay) (after a delay) (after a delay)
- door #5 at 62,38: sensor #90 (after a delay) (after a delay)
- door #6 at 58,38: sensor #90 (after a delay)
- trap door #157 at 66,48: switch once #11
- trap door #158 at 65,48: switch once #11
- trap door #159 at 63,48: switch once #11
- force field #171 at 20,95: sensor #176 (after a delay) (after a delay)
- force field #172 at 21,95: sensor #176 (after a delay)
- force field #175 at 22,95: sensor #176
- lift #217 at 11,44: not (sensor #216)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 2-22, rows 5-8 | start | A2 (drop) |
| A2 | columns 1-18, rows 25-25 | switch #9 | - |
| A3 | columns 11-42, rows 24-44 | switch #8 | A4 (lift) |
| A4 | columns 11-30, rows 56-56 | - | A3 (lift), A7 (drop) |
| A5 | columns 14-74, rows 95-97 | - | A14 (lift) |
| A6 | columns 17-26, rows 83-84 | - | A5 (drop) |
| A7 | columns 18-38, rows 74-74 | - | A5 (drop), A6 (drop) |
| A8 | columns 36-57, rows 38-43 | teleporter #103 | A10 (teleport) |
| A9 | columns 46-47, rows 61-61 | teleporter #14 | A10 (drop), A13 (teleport) |
| A10 | columns 46-51, rows 70-70 | teleporter #104 | A8 (teleport) |
| A11 | columns 52-91, rows 18-21 | **exit** | - |
| A12 | columns 56-57, rows 11-11 | teleporter #13 | A11 (drop), A15 (teleport) |
| A13 | columns 56-79, rows 110-110 | teleporter #15 | A9 (teleport) |
| A14 | columns 63-74, rows 48-48 | switch_once #11 | A5 (drop), A5 (lift) |
| A15 | columns 71-72, rows 38-38 | teleporter #12 | A12 (teleport) |
