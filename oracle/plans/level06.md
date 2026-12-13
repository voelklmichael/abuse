# Level 6: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (1472 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| switch_once #17 | A27 | nothing |

Never reached: #0 (A24), #7 (A31), #13 (A36), #14 (A22), #15 (A35), #19 (A20), #20 (A19), #21 (A18), #22 (A15), #23 (A12), #24 (A9), #25 (A8), #29 (A14), #30 (no floor found), #31 (A17), #32 (no floor found), #33 (no floor found), #34 (no floor found), #35 (A11)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #1 | 35,8 | enemies of #312 killed | A23→A1, A23→A25 |
| door #4 | 55,61 | an odd number of (switch once #14, switch once #13) | A34→A28, A5→A28 |
| door #5 | 52,61 | switch once #14 | A1→A13, A13→A1, A22→A4, A34→A1, A4→A22, A5→A1 |
| door #16 | 83,78 | switch #15 | A34→A35, A35→A34 |
| door #18 | 30,90 | all of (switch #19, switch #20, switch #21, switch #22, switch #23, switch #24, switch #25) — that is, #19 on, #20 on, #21 on, #22 on, #23 on, #24 on, #25 on | A20→A21, A21→A20, A4→A5 |
| door #26 | 31,75 | switch once #14 | A1→A13, A13→A1, A22→A4, A34→A1, A4→A22, A5→A1 |
| door #27 | 32,59 | switch once #14 | A1→A13, A13→A1, A22→A4, A34→A1, A4→A22, A5→A1 |
| door #28 | 12,59 | all of (enemies of #146 killed, enemies of #145 killed) | A13→A3, A3→A13 |
| door #36 | 18,16 | switch once #35 | A11→A17, A11→A2, A17→A11, A2→A11 |
| door #37 | 10,16 | switch once #35 | A11→A17, A11→A2, A17→A11, A2→A11 |
| door #38 | 10,10 | switch once #35 | A11→A17, A11→A2, A17→A11, A2→A11 |
| door #39 | 17,10 | switch once #35 | A11→A17, A11→A2, A17→A11, A2→A11 |
| trap door #84 | 67,77 | enemies of #219 killed | A28→A24 |
| trap door #99 | 15,5 | switch once #35 | A11→A17, A11→A2, A17→A11, A2→A11 |
| trap door #124 | 13,5 | switch once #35 | A11→A17, A11→A2, A17→A11, A2→A11 |
| trap door #128 | 4,43 | switch once #29 | A6→A7 |
| trap door #164 | 1,75 | all of (switch #19, switch #20, switch #21, switch #22, switch #23, switch #24, switch #25) — that is, #19 on, #20 on, #21 on, #22 on, #23 on, #24 on, #25 on | A20→A21, A21→A20, A4→A5 |
| lift #285 | 36,86 | switch once #0 | A22→A24, A24→A22 |

Controlled, but opening it alone joins no areas in the model:

- door #2 at 64,8: not (sensor #281)
- door #3 at 31,59: not (sensor #282)
- door #6 at 82,58: switch once #7
- door #8 at 89,65: switch once #13 (after a delay) (after a delay) (after a delay) (after a delay) (after a delay)
- door #9 at 88,65: switch once #13 (after a delay) (after a delay) (after a delay) (after a delay)
- door #10 at 87,65: switch once #13 (after a delay) (after a delay) (after a delay)
- door #11 at 86,65: switch once #13 (after a delay) (after a delay)
- door #12 at 85,65: switch once #13 (after a delay)
- trap door #89 at 15,16: all of (switch once #31, switch once #32, switch once #30, switch once #33, switch once #34)
- trap door #90 at 13,16: all of (switch once #31, switch once #32, switch once #30, switch once #33, switch once #34)
- trap door #204 at 49,14: switch once #17
- lift #208 at 43,48: not (switch once #14)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 33-51, rows 58-66 | start | A25 (jump and lift), A25 (lift) |
| A2 | columns 1-9, rows 16-16 | - | - |
| A3 | columns 1-11, rows 59-59 | - | - |
| A4 | columns 1-30, rows 75-75 | - | A8 (drop), A9 (drop), A12 (drop), A15 (drop), A18 (drop), A19 (drop), A20 (drop) |
| A5 | columns 1-1, rows 85-85 | teleporter #163 | - |
| A6 | columns 2-5, rows 28-28 | teleporter #126 | A10 (teleport) |
| A7 | columns 3-13, rows 49-50 | - | A3 (drop) |
| A8 | columns 4-5, rows 90-90 | switch #25 | - |
| A9 | columns 8-9, rows 90-90 | switch #24 | - |
| A10 | columns 10-17, rows 24-24 | **exit** | - |
| A11 | columns 11-17, rows 16-16 | switch_once #35 | A10 (drop) |
| A12 | columns 12-13, rows 90-90 | switch #23 | - |
| A13 | columns 13-31, rows 59-59 | - | - |
| A14 | columns 14-24, rows 32-32 | switch_once #29 | A7 (drop) |
| A15 | columns 16-17, rows 90-90 | switch #22 | - |
| A16 | columns 18-21, rows 43-43 | **exit** | A13 (drop) |
| A17 | columns 19-24, rows 17-20 | switch_once #31 | - |
| A18 | columns 20-21, rows 90-90 | switch #21 | - |
| A19 | columns 24-25, rows 90-90 | switch #20 | - |
| A20 | columns 28-29, rows 90-90 | switch #19 | - |
| A21 | columns 31-31, rows 90-90 | teleporter #167 | A4 (teleport) |
| A22 | columns 32-36, rows 75-75 | switch_once #14 | - |
| A23 | columns 36-65, rows 8-8 | - | A29 (drop) |
| A24 | columns 36-69, rows 75-90 | switch_once #0 | - |
| A25 | columns 38-48, rows 40-48 | - | A1 (lift), A1 (spring), A1 (drop), A26 (spring) |
| A26 | columns 49-64, rows 27-34 | teleporter #66 | A25 (drop), A27 (teleport), A29 (drop) |
| A27 | columns 51-61, rows 42-49 | switch_once #17, teleporter #67 | A26 (teleport) |
| A28 | columns 56-66, rows 61-65 | - | - |
| A29 | columns 59-71, rows 42-57 | - | A26 (spring) |
| A30 | columns 73-91, rows 5-13 | - | A31 (drop), A32 (drop), A33 (drop) |
| A31 | columns 75-81, rows 57-64 | switch_once #7 | A32 (drop) |
| A32 | columns 76-92, rows 90-90 | - | A36 (lift) |
| A33 | columns 80-90, rows 47-50 | - | A31 (drop) |
| A34 | columns 82-82, rows 78-78 | teleporter #287 | - |
| A35 | columns 84-88, rows 77-78 | switch #15 | - |
| A36 | columns 90-92, rows 65-65 | switch_once #13 | A32 (lift) |
