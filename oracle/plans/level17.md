# Level 17: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

The exit is reached. Press: kill #273 → #3, then exit.

| To get to | in | press first |
|---|---|---|
| switch #3 | A5 | kill #273 |
| restart_position #0 | A10 | kill #273 → #3 |

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #4 | 43,20 | switch #3 | A5→A6, A6→A5 |
| trap door #30 | 79,20 | save station #0 | A6→A8 |
| trap door #31 | 77,20 | save station #0 | A6→A8 |
| trap door #265 | 41,13 | all of (enemies of #274 killed, enemies of #273 killed) | A4→A5 |

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 1-25, rows 6-12 | start | A4 (lift) |
| A2 | columns 1-14, rows 43-43 | **exit** | - |
| A3 | columns 15-89, rows 93-95 | teleporter #6 | A2 (lift), A11 (teleport) |
| A4 | columns 29-50, rows 7-13 | - | - |
| A5 | columns 38-42, rows 20-21 | switch #3 | - |
| A6 | columns 44-75, rows 8-20 | - | A10 (drop) |
| A7 | columns 53-69, rows 62-62 | **exit** | A9 (lift) |
| A8 | columns 66-101, rows 37-37 | - | A13 (lift) |
| A9 | columns 69-82, rows 72-72 | - | A7 (lift) |
| A10 | columns 76-80, rows 19-20 | save station #0, teleporter #184 | A8 (drop), A12 (teleport) |
| A11 | columns 80-109, rows 62-65 | teleporter #5, teleporter #7 | A3 (teleport), A9 (drop), A14 (teleport) |
| A12 | columns 91-100, rows 17-20 | teleporter #140 | A10 (teleport) |
| A13 | columns 101-122, rows 30-30 | - | A8 (drop), A8 (lift), A14 (drop) |
| A14 | columns 123-137, rows 76-76 | teleporter #8 | A11 (teleport) |
