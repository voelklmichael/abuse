# Level 6: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (1504 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| switch_once #17 | A29 | nothing |

Never reached: #0 (A26), #7 (A33), #13 (A38), #14 (A24), #15 (A37), #19 (A22), #20 (A21), #21 (A20), #22 (A16), #23 (A13), #24 (A10), #25 (A9), #29 (A15), #30 (A17), #31 (A19), #32 (no floor found), #33 (A7), #34 (no floor found), #35 (A12)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #1 | 35,8 | enemies of #312 killed | A25→A1, A25→A27 |
| door #4 | 55,61 | an odd number of (switch once #14, switch once #13) | A36→A30, A5→A30 |
| door #5 | 52,61 | switch once #14 | A1→A14, A14→A1, A24→A4, A27→A14, A36→A1, A4→A24, A5→A1 |
| door #16 | 83,78 | switch #15 | A36→A37, A37→A36 |
| door #18 | 30,90 | all of (switch #19, switch #20, switch #21, switch #22, switch #23, switch #24, switch #25) — that is, #19 on, #20 on, #21 on, #22 on, #23 on, #24 on, #25 on | A22→A23, A23→A22, A4→A23, A4→A5 |
| door #26 | 31,75 | switch once #14 | A1→A14, A14→A1, A24→A4, A27→A14, A36→A1, A4→A24, A5→A1 |
| door #27 | 32,59 | switch once #14 | A1→A14, A14→A1, A24→A4, A27→A14, A36→A1, A4→A24, A5→A1 |
| door #28 | 12,59 | all of (enemies of #146 killed, enemies of #145 killed) | A14→A3, A3→A14 |
| door #36 | 18,16 | switch once #35 | A12→A19, A12→A2, A17→A12, A17→A19, A19→A12, A2→A12, A7→A12, A7→A2 |
| door #37 | 10,16 | switch once #35 | A12→A19, A12→A2, A17→A12, A17→A19, A19→A12, A2→A12, A7→A12, A7→A2 |
| door #38 | 10,10 | switch once #35 | A12→A19, A12→A2, A17→A12, A17→A19, A19→A12, A2→A12, A7→A12, A7→A2 |
| door #39 | 17,10 | switch once #35 | A12→A19, A12→A2, A17→A12, A17→A19, A19→A12, A2→A12, A7→A12, A7→A2 |
| trap door #84 | 67,77 | enemies of #219 killed | A30→A26 |
| trap door #99 | 15,5 | switch once #35 | A12→A19, A12→A2, A17→A12, A17→A19, A19→A12, A2→A12, A7→A12, A7→A2 |
| trap door #124 | 13,5 | switch once #35 | A12→A19, A12→A2, A17→A12, A17→A19, A19→A12, A2→A12, A7→A12, A7→A2 |
| trap door #128 | 4,43 | switch once #29 | A6→A3, A6→A8 |
| trap door #164 | 1,75 | all of (switch #19, switch #20, switch #21, switch #22, switch #23, switch #24, switch #25) — that is, #19 on, #20 on, #21 on, #22 on, #23 on, #24 on, #25 on | A22→A23, A23→A22, A4→A23, A4→A5 |
| trap door #204 | 49,14 | switch once #17 | A28→A27 |
| lift #285 | 36,86 | switch once #0 | A24→A26, A26→A24 |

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
- lift #208 at 43,48: not (switch once #14)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 33-51, rows 58-66 | start | A27 (lift), A27 (jump and lift) |
| A2 | columns 1-9, rows 16-16 | - | - |
| A3 | columns 1-11, rows 59-59 | - | - |
| A4 | columns 1-30, rows 75-75 | - | A9 (drop), A10 (drop), A13 (drop), A16 (drop), A20 (drop), A21 (drop), A22 (drop) |
| A5 | columns 1-1, rows 85-85 | teleporter #163 | - |
| A6 | columns 2-5, rows 28-28 | teleporter #126 | A11 (teleport) |
| A7 | columns 3-9, rows 4-9 | switch_once #33 | - |
| A8 | columns 3-13, rows 49-50 | - | A3 (drop) |
| A9 | columns 4-5, rows 90-90 | switch #25 | - |
| A10 | columns 8-9, rows 90-90 | switch #24 | - |
| A11 | columns 10-17, rows 24-24 | **exit** | - |
| A12 | columns 11-17, rows 16-16 | switch_once #35 | A11 (drop) |
| A13 | columns 12-13, rows 90-90 | switch #23 | - |
| A14 | columns 13-31, rows 59-59 | - | - |
| A15 | columns 14-24, rows 32-32 | switch_once #29 | A8 (drop) |
| A16 | columns 16-17, rows 90-90 | switch #22 | - |
| A17 | columns 18-24, rows 4-9 | switch_once #30 | - |
| A18 | columns 18-21, rows 43-43 | **exit** | A14 (drop) |
| A19 | columns 19-24, rows 17-20 | switch_once #31 | - |
| A20 | columns 20-21, rows 90-90 | switch #21 | - |
| A21 | columns 24-25, rows 90-90 | switch #20 | - |
| A22 | columns 28-29, rows 90-90 | switch #19 | - |
| A23 | columns 31-31, rows 90-90 | teleporter #167 | A4 (teleport) |
| A24 | columns 32-36, rows 75-75 | switch_once #14 | - |
| A25 | columns 36-65, rows 8-8 | - | A28 (drop), A31 (drop), A33 (drop), A34 (drop) |
| A26 | columns 36-69, rows 75-90 | switch_once #0 | - |
| A27 | columns 38-48, rows 40-48 | - | A1 (lift), A1 (spring), A1 (drop), A28 (spring) |
| A28 | columns 49-64, rows 27-34 | teleporter #66 | A27 (drop), A29 (teleport), A31 (drop) |
| A29 | columns 51-61, rows 42-49 | switch_once #17, teleporter #67 | A28 (teleport) |
| A30 | columns 56-66, rows 61-65 | - | - |
| A31 | columns 59-71, rows 42-57 | - | A28 (spring) |
| A32 | columns 73-91, rows 5-13 | - | A31 (drop), A33 (drop), A34 (drop), A35 (drop) |
| A33 | columns 75-81, rows 57-64 | switch_once #7 | A34 (drop) |
| A34 | columns 76-92, rows 90-90 | - | A38 (lift) |
| A35 | columns 80-90, rows 47-50 | - | A33 (drop) |
| A36 | columns 82-82, rows 78-78 | teleporter #287 | - |
| A37 | columns 84-88, rows 77-78 | switch #15 | - |
| A38 | columns 90-92, rows 65-65 | switch_once #13 | A34 (lift) |
