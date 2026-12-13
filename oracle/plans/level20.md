# Level 20: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (291 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|

Controlled, but opening it alone joins no areas in the model:

- force field #160 at 41,35: sensor #163
- force field #161 at 41,35: sensor #163
- force field #162 at 40,35: sensor #163
- force field #234 at 29,22: sensor #267

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 3-5, rows 6-6 | start | A2 (drop) |
| A2 | columns 1-48, rows 5-26 | - | A4 (drop), A8 (lift) |
| A3 | columns 1-30, rows 67-67 | teleporter #1 | A5 (drop), A10 (teleport) |
| A4 | columns 13-48, rows 39-42 | teleporter #421 | A9 (teleport) |
| A5 | columns 30-58, rows 77-79 | - | A6 (drop) |
| A6 | columns 30-53, rows 114-114 | - | - |
| A7 | columns 37-46, rows 136-136 | - | - |
| A8 | columns 48-83, rows 4-33 | - | A2 (lift), A9 (drop) |
| A9 | columns 84-135, rows 31-41 | - | A10 (drop) |
| A10 | columns 112-136, rows 71-71 | teleporter #2 | A3 (teleport) |
