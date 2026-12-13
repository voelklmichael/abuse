# Level 2: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

The exit is reached. Press: #28 → #32 → #15 → #34 → #23 → #18 → #20 → #26 → #7 → #31 → #30 → #2, then exit.

| To get to | in | press first |
|---|---|---|
| switch_once #28 | A1 | nothing |
| switch_once #32 | A2 | #28 |
| switch_once #15 | A11 | #28 → #32 |
| switch_once #23 | A24 | #28 → #32 → #15 |
| switch_once #34 | A19 | #28 → #32 → #15 |
| switch #18 | A22 | #28 → #32 → #15 → #34 → #23 |
| switch #19 | A22 | #28 → #32 → #15 → #34 → #23 |
| switch #20 | A22 | #28 → #32 → #15 → #34 → #23 |
| switch_once #26 | A26 | #28 → #32 → #15 → #34 → #23 → #18 → #20 |
| switch_once #7 | A23 | #28 → #32 → #15 → #34 → #23 → #18 → #20 → #26 |
| switch #22 | A8 | #28 → #32 → #15 → #34 → #23 → #18 → #20 → #26 → #7 |
| switch #31 | A17 | #28 → #32 → #15 → #34 → #23 → #18 → #20 → #26 → #7 |
| switch #30 | A9 | #28 → #32 → #15 → #34 → #23 → #18 → #20 → #26 → #7 → #31 |
| restart_position #2 | A6 | #28 → #32 → #15 → #34 → #23 → #18 → #20 → #26 → #7 → #31 → #30 |
| switch_once #27 | A5 | #28 → #32 → #15 → #34 → #23 → #18 → #20 → #26 → #7 → #31 → #30 → #2 |

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #6 | 23,26 | all of (switch once #32, sensor #77) | A10→A2, A2→A10 |
| door #8 | 15,47 | switch once #28 | A1→A2, A2→A1 |
| door #9 | 37,66 | an odd number of (sensor #254, switch once #15) | A11→A16, A16→A11 |
| door #10 | 64,42 | switch once #7 | A18→A20, A20→A18 |
| door #11 | 30,87 | switch #31 | A13→A9, A17→A9, A9→A13, A9→A17 |
| door #12 | 11,84 | save station #2 | A6→A5, A7→A5 |
| door #16 | 38,66 | an odd number of (sensor #254, switch once #15) | A11→A16, A16→A11 |
| door #24 | 16,47 | switch once #28 | A1→A2, A2→A1 |
| door #25 | 100,75 | switch once #26 | A26→A27, A27→A26 |
| door #33 | 66,68 | switch once #34 | A21→A24, A24→A21 |
| step platform #80 | 27,79 | switch #30 | A9→A7 |
| trap door #87 | 77,79 | all of (any of (switch #18, switch #19), not (switch #19), all of (switch #20, switch #18)) — that is, #18 on, #19 off, #20 on | A22→A26 |
| step platform #99 | 29,82 | switch #30 | A9→A7 |
| trap door #250 | 59,68 | switch once #23 | A19→A22, A21→A22 |

Controlled, but opening it alone joins no areas in the model:

- door #13 at 35,61: all of (sensor #264, switch once #15) (after a delay) (after a delay)
- door #14 at 32,61: all of (sensor #264, switch once #15) (after a delay) (after a delay)
- door #21 at 53,76: switch #22
- lift #104 at 3,83: switch once #27
- trap door #259 at 33,53: all of (sensor #264, switch once #15) (after a delay)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 1-14, rows 37-48 | start, switch_once #28 | - |
| A2 | columns 1-22, rows 20-26 | switch_once #32 | - |
| A3 | columns 1-5, rows 57-58 | **exit** | - |
| A4 | columns 1-1, rows 61-68 | - | - |
| A5 | columns 2-10, rows 91-91 | switch_once #27 | A4 (spring) |
| A6 | columns 12-17, rows 84-84 | save station #2 | - |
| A7 | columns 13-26, rows 60-73 | - | A6 (drop), A9 (drop) |
| A8 | columns 23-25, rows 60-60 | switch #22, teleporter #38 | A17 (teleport) |
| A9 | columns 23-29, rows 84-87 | switch #30 | - |
| A10 | columns 24-28, rows 26-26 | teleporter #36 | A12 (teleport) |
| A11 | columns 30-36, rows 53-66 | switch_once #15 | - |
| A12 | columns 31-32, rows 45-45 | teleporter #35 | A10 (teleport), A11 (drop) |
| A13 | columns 31-66, rows 93-93 | teleporter #43 | A17 (spring), A20 (teleport) |
| A14 | columns 35-40, rows 78-78 | teleporter #37 (in the air, by jump) | A8 (jump and teleport), A17 (drop) |
| A15 | columns 36-46, rows 27-27 | - | A18 (drop), A18 (jump and lift), A18 (lift) |
| A16 | columns 39-45, rows 66-66 | teleporter #279 | A19 (teleport) |
| A17 | columns 39-49, rows 87-87 | switch #31, teleporter #37 (in the air, by spring) | A8 (spring and teleport), A13 (drop), A13 (lift), A14 (spring) |
| A18 | columns 45-103, rows 31-42 | - | A15 (jump and lift), A15 (lift), A23 (drop), A23 (jump and lift), A23 (lift) |
| A19 | columns 52-58, rows 61-61 | switch_once #34 | A21 (drop) |
| A20 | columns 55-63, rows 42-42 | teleporter #44 | A13 (teleport) |
| A21 | columns 56-65, rows 68-68 | - | A19 (spring), A24 (spring) |
| A22 | columns 62-77, rows 79-79 | switch #18, switch #19, switch #20 | - |
| A23 | columns 66-68, rows 38-38 | switch_once #7 | A18 (lift) |
| A24 | columns 67-76, rows 62-62 | switch_once #23 | - |
| A25 | columns 77-102, rows 52-61 | - | - |
| A26 | columns 80-103, rows 74-93 | switch_once #26 | - |
| A27 | columns 101-102, rows 72-75 | teleporter #177 | A18 (teleport) |
