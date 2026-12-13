# Level 0: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

The exit is reached. Press: kill #200 → #2, then exit.

| To get to | in | press first |
|---|---|---|
| switch #2 | A7 | kill #200 |

Never reached: #186 (no floor found)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #1 | 43,20 | switch #2 | A7→A8, A8→A7 |
| trap door #172 | 41,13 | all of (enemies of #201 killed, enemies of #200 killed) | A5→A7 |

Controlled, but opening it alone joins no areas in the model:

- door #0 at 48,37: switch ball #186
- door #3 at 49,37: switch ball #186
- door #4 at 56,37: an odd number of (all of (enemies of #191 killed, enemies of #190 killed, enemies of #189 killed, enemies of #188 killed), sensor #185)
- force field #48 at 76,34: all of (enemies of #191 killed, enemies of #190 killed, enemies of #189 killed, enemies of #188 killed)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 1-25, rows 6-12 | start | A5 (lift) |
| A2 | columns 1-11, rows 40-43 | **exit** | - |
| A3 | columns 12-47, rows 33-47 | - | A2 (drop) |
| A4 | columns 15-89, rows 95-95 | **exit** | - |
| A5 | columns 29-50, rows 7-13 | - | - |
| A6 | columns 32-79, rows 37-46 | - | A10 (spring) |
| A7 | columns 38-42, rows 20-21 | switch #2 | - |
| A8 | columns 44-59, rows 20-20 | teleporter #164 | A12 (teleport) |
| A9 | columns 53-69, rows 62-62 | **exit**, teleporter #5 | A10 (teleport) |
| A10 | columns 54-73, rows 28-28 | teleporter #6 | A6 (drop), A9 (teleport) |
| A11 | columns 69-75, rows 6-6 | teleporter #71 | A6 (drop), A12 (drop) |
| A12 | columns 72-80, rows 19-20 | teleporter #163 | A6 (drop), A8 (teleport) |
