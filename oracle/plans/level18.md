# Level 18: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (4784 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| restart_position #3 | A6 | nothing |

Never reached: #6 (A9)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #4 | 144,81 | all of (enemies of #67 killed, switch once #6) | A10→A9, A9→A10 |
| trap door #23 | 36,36 | save station #3 | A1→A3, A1→A4, A5→A3, A5→A4 |
| lift #155 | 35,52 | enemies of #154 killed | A3→A4, A4→A3 |

Controlled, but opening it alone joins no areas in the model:

- force field #37 at 85,21: enemies of #36 killed
- force field #105 at 38,49: enemies of #108 killed
- force field #106 at 38,48: enemies of #108 killed
- force field #107 at 39,48: enemies of #108 killed
- lift #117 at 75,91: enemies of #93 killed

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 32-42, rows 8-8 | start | A5 (drop), A6 (drop) |
| A2 | columns 1-13, rows 31-36 | - | A3 (drop) |
| A3 | columns 1-35, rows 47-53 | - | A4 (drop) |
| A4 | columns 2-68, rows 47-66 | - | A3 (jump and lift), A7 (drop) |
| A5 | columns 24-52, rows 28-29 | - | A6 (drop) |
| A6 | columns 36-36, rows 36-36 | save station #3 | - |
| A7 | columns 69-81, rows 67-71 | - | - |
| A8 | columns 84-140, rows 24-24 | - | A7 (drop), A9 (drop) |
| A9 | columns 107-143, rows 77-81 | switch_once #6 | - |
| A10 | columns 145-152, rows 81-81 | - | A11 (drop) |
| A11 | columns 153-160, rows 86-86 | - | A12 (drop) |
| A12 | columns 153-164, rows 91-96 | **exit** | - |
| A13 | columns 157-164, rows 78-78 | - | A10 (drop), A11 (drop) |
