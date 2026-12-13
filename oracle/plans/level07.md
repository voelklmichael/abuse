# Level 7: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

**The exit is not reached** (864 states searched), so this order is incomplete.

| To get to | in | press first |
|---|---|---|
| switch_once #8 | A10 | nothing |
| switch_once #9 | A14 | #8 |

Never reached: #1 (no floor found), #2 (no floor found), #3 (no floor found), #4 (no floor found), #5 (A5), #6 (A4), #12 (A9), #15 (A6), #16 (A3), #21 (A8)

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #7 | 88,51 | switch once #8 | A11→A13 |
| door #13 | 41,4 | all of (enemies of #165 killed, enemies of #166 killed) | A1→A2 |
| door #14 | 40,4 | all of (enemies of #165 killed, enemies of #166 killed) | A1→A2 |
| trap door #129 | 46,61 | all of (switch once #5, switch once #4, switch once #2, switch once #1, switch once #3) — that is, #1 on, #2 on, #3 on, #4 on, #5 on | A5→A7 |
| step platform #144 | 76,34 | switch once #9 | A14→A13 |
| trap door #162 | 7,55 | an odd number of (switch once #6, sensor #134) | A4→A5 |
| trap door #163 | 7,50 | an odd number of (sensor #145, switch once #16) | A3→A4 |
| trap door #164 | 7,43 | switch once #15 | A2→A3 |
| trap door #193 | 7,5 | all of (enemies of #165 killed, enemies of #166 killed) | A1→A2 |
| trap door #194 | 8,6 | all of (enemies of #165 killed, enemies of #166 killed) | A1→A2 |
| trap door #195 | 4,6 | all of (enemies of #165 killed, enemies of #166 killed) | A1→A2 |
| trap door #196 | 3,6 | all of (enemies of #165 killed, enemies of #166 killed) | A1→A2 |
| trap door #197 | 2,6 | all of (enemies of #165 killed, enemies of #166 killed) | A1→A2 |
| trap door #198 | 5,6 | all of (enemies of #165 killed, enemies of #166 killed) | A1→A2 |

Controlled, but opening it alone joins no areas in the model:

- trap door #182 at 53,11: an odd number of (switch once #12, switch once #21)
- trap door #183 at 52,11: an odd number of (switch once #12, switch once #21)
- trap door #184 at 51,11: an odd number of (switch once #12, switch once #21)
- trap door #185 at 55,11: an odd number of (switch once #12, switch once #21)
- trap door #186 at 56,11: an odd number of (switch once #12, switch once #21)
- trap door #187 at 55,13: an odd number of (switch once #12, switch once #21)
- trap door #199 at 52,13: an odd number of (switch once #12, switch once #21)
- trap door #200 at 53,13: an odd number of (switch once #12, switch once #21)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 1-67, rows 5-44 | start | A11 (lift), A11 (drop) |
| A2 | columns 1-22, rows 39-43 | - | - |
| A3 | columns 1-25, rows 49-50 | switch_once #16 | - |
| A4 | columns 1-26, rows 55-55 | switch_once #6 | - |
| A5 | columns 1-52, rows 61-64 | switch_once #5 | - |
| A6 | columns 27-31, rows 39-39 | switch_once #15 | - |
| A7 | columns 32-56, rows 79-79 | **exit** | - |
| A8 | columns 42-64, rows 10-11 | switch_once #21 | A1 (drop) |
| A9 | columns 61-64, rows 25-26 | switch_once #12 | A1 (drop) |
| A10 | columns 62-64, rows 46-46 | switch_once #8 | A11 (lift) |
| A11 | columns 64-87, rows 43-57 | - | A1 (lift), A10 (lift) |
| A12 | columns 72-93, rows 21-21 | teleporter #224 | A13 (drop), A13 (lift), A16 (teleport) |
| A13 | columns 72-93, rows 30-31 | - | A12 (lift), A14 (drop) |
| A14 | columns 76-86, rows 36-36 | switch_once #9 | - |
| A15 | columns 77-93, rows 11-11 | - | - |
| A16 | columns 77-93, rows 16-16 | teleporter #223 | A15 (teleport) |
