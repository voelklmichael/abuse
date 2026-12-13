# Level 4: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (12322 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| switch #7 | A15 | nothing |
| switch_once #20 | A6 | nothing |
| switch_once #8 | A12 | #20 |
| switch_once #9 | A12 | #20 |
| switch_once #10 | A21 | kill #301 |

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #12 | 28,16 | an odd number of (sensor #251, enemies of #260 killed) | A13→A8, A8→A13 |
| door #13 | 90,27 | sensor #250 (after a delay) (after a delay) (after a delay) (after a delay) (after a delay) | A18→A22 |
| door #14 | 73,86 | switch once #10 | A20→A21, A21→A20 |
| door #16 | 68,75 | enemies of #301 killed | A17→A19, A19→A17 |
| door #17 | 26,26 | all of (switch once #9, switch once #10, any of (any of (any of (any of (any of (any of (?, tele2 #187), tele2 #187), tele2 #187), tele2 #187), tele2 #187), tele2 #187)) | A11→A5, A5→A11 |
| door #18 | 69,75 | enemies of #301 killed | A17→A19, A19→A17 |
| door #19 | 25,26 | all of (switch once #9, switch once #10, any of (any of (any of (any of (any of (any of (?, tele2 #187), tele2 #187), tele2 #187), tele2 #187), tele2 #187), tele2 #187)) | A11→A5, A5→A11 |
| lift #222 | 49,76 | switch once #9 | A12→A16, A16→A12 |
| lift #232 | 24,82 | switch once #20 | A10→A6, A6→A10 |

Controlled, but opening it alone joins no areas in the model:

- door #6 at 59,52: switch #7
- door #11 at 55,26: not (enemies of #260 killed)
- door #15 at 32,75: switch once #8

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 1-4, rows 7-7 | start | A5 (drop) |
| A2 | columns 1-17, rows 34-46 | teleporter #211, teleporter #212, teleporter #213 | A3 (teleport), A7 (lift), A17 (teleport) |
| A3 | columns 1-34, rows 46-63 | teleporter #210 | A2 (teleport), A14 (drop) |
| A4 | columns 1-14, rows 75-77 | - | A6 (drop), A6 (lift), A6 (jump and lift) |
| A5 | columns 5-24, rows 21-26 | teleporter #21 | A7 (teleport) |
| A6 | columns 11-24, rows 81-85 | switch_once #20 | A4 (jump and lift), A4 (lift) |
| A7 | columns 12-24, rows 38-38 | teleporter #22 | A2 (drop), A2 (lift), A5 (teleport) |
| A8 | columns 14-27, rows 16-16 | - | - |
| A9 | columns 15-32, rows 4-12 | - | A8 (drop), A13 (drop) |
| A10 | columns 19-26, rows 75-75 | - | A6 (drop), A12 (drop) |
| A11 | columns 27-79, rows 26-26 | - | A18 (lift) |
| A12 | columns 27-49, rows 65-89 | switch_once #8, switch_once #9 | - |
| A13 | columns 29-65, rows 16-17 | - | A9 (spring), A18 (drop) |
| A14 | columns 35-43, rows 46-51 | - | A15 (drop) |
| A15 | columns 42-93, rows 47-60 | switch #7, teleporter #187 | A2 (teleport) |
| A16 | columns 48-51, rows 65-65 | teleporter #207 | A2 (teleport) |
| A17 | columns 59-67, rows 74-75 | teleporter #206 | A2 (teleport) |
| A18 | columns 65-90, rows 16-22 | - | A11 (jump and lift), A11 (drop), A11 (lift) |
| A19 | columns 70-85, rows 69-75 | - | A21 (drop) |
| A20 | columns 72-72, rows 86-86 | teleporter #309 | A2 (teleport) |
| A21 | columns 74-92, rows 92-92 | switch_once #10 | - |
| A22 | columns 86-89, rows 27-30 | **exit** | A18 (spring) |
