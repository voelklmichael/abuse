# Level 21: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (57 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| restart_position #1 | A1 | nothing |

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| trap door #29 | 51,13 | save station #1 | A1→A2 |

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 46-52, rows 12-13 | save station #1, start | - |
| A2 | columns 43-56, rows 32-35 | - | A3 (drop) |
| A3 | columns 48-71, rows 72-72 | teleporter #2 | - |
| A4 | columns 68-75, rows 36-36 | - | - |
| A5 | columns 83-92, rows 36-36 | - | - |
