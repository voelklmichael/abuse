# Level 14: area plan

Made from the level file by `tools/areaplan.py`; no game was run. Coordinates are tiles.
**data** = read from the level's links and gates. **model** = the approximate movement model says so.

## Order of switches (model)

The exit is reached. Press: #14 → kill #631, then exit.

| To get to | in | press first |
|---|---|---|
| switch_once #14 | A4 | nothing |

## Barriers (condition: data; which areas: model)

| Barrier | at | opens when | connects |
|---|---|---|---|
| door #4 | 26,106 | switch once #14 | A4→A7, A7→A4 |
| door #15 | 50,69 | enemies of #631 killed | A12→A6, A6→A12 |

Controlled, but opening it alone joins no areas in the model:

- door #8 at 83,7: any of (any of (any of (any of (any of (?, sensor #764), sensor #764), sensor #764), sensor #764), sensor #764) (after a delay) (after a delay) (after a delay)
- door #9 at 85,7: any of (any of (any of (any of (any of (any of (?, ?), sensor #764), sensor #764), sensor #764), sensor #764), sensor #764) (after a delay) (after a delay)
- door #10 at 87,7: any of (any of (any of (any of (any of (any of (?, sensor #764), sensor #764), sensor #764), sensor #764), sensor #764), sensor #764) (after a delay)

## Areas

| Area | where | contains | leads to, with all switches off |
|---|---|---|---|
| A1 | columns 88-96, rows 7-7 | start | A22 (lift) |
| A2 | columns 3-10, rows 34-34 | teleporter #623 | - |
| A3 | columns 3-13, rows 51-53 | teleporter #20 | A4 (drop), A5 (teleport) |
| A4 | columns 8-25, rows 101-106 | switch_once #14 | - |
| A5 | columns 12-27, rows 8-8 | teleporter #21, teleporter #22 | A3 (teleport), A10 (teleport) |
| A6 | columns 27-49, rows 66-75 | teleporter #657 | A7 (teleport) |
| A7 | columns 27-28, rows 106-106 | teleporter #658 | A6 (teleport) |
| A8 | columns 35-47, rows 19-21 | - | A10 (drop) |
| A9 | columns 41-52, rows 86-90 | teleporter #19, teleporter #40 | A20 (teleport) |
| A10 | columns 44-53, rows 38-38 | teleporter #23 | A5 (teleport) |
| A11 | columns 48-63, rows 7-14 | teleporter #741 (in the air, by jump) | A8 (drop), A13 (drop), A14 (jump and teleport), A16 (jump and lift), A16 (lift) |
| A12 | columns 51-52, rows 69-69 | teleporter #656 | A9 (teleport) |
| A13 | columns 60-68, rows 22-22 | teleporter #742, teleporter #742 (in the air, by jump), teleporter #743, teleporter #743 (in the air, by jump), teleporter #745 | - |
| A14 | columns 60-71, rows 39-39 | teleporter #740 | A13 (teleport), A15 (drop) |
| A15 | columns 63-68, rows 57-57 | teleporter #730 | A14 (teleport) |
| A16 | columns 67-82, rows 7-7 | teleporter #741 (in the air, by jump) | A11 (drop), A11 (lift), A13 (drop), A14 (jump and teleport) |
| A17 | columns 76-76, rows 97-97 | teleporter #39 (in the air, by jump) | A18 (drop), A20 (drop), A23 (jump and teleport) |
| A18 | columns 76-81, rows 102-102 | teleporter #39 (in the air, by jump) | A20 (drop), A23 (jump and teleport) |
| A19 | columns 77-80, rows 55-55 | teleporter #18 (in the air, by jump) | A9 (jump and teleport), A17 (drop), A18 (drop), A20 (drop), A21 (drop) |
| A20 | columns 78-79, rows 107-107 | teleporter #387, teleporter #39, teleporter #39 (in the air, by jump) | A23 (jump and teleport), A23 (teleport) |
| A21 | columns 81-81, rows 97-97 | teleporter #39 (in the air, by jump) | A18 (drop), A20 (drop), A23 (jump and teleport) |
| A22 | columns 88-96, rows 92-92 | - | A1 (lift) |
| A23 | columns 101-143, rows 63-70 | teleporter #602 | A20 (teleport), A28 (lift) |
| A24 | columns 108-120, rows 87-87 | - | A26 (drop), A26 (jump and lift), A29 (drop), A31 (drop) |
| A25 | columns 108-113, rows 101-101 | teleporter #17 | A26 (drop), A30 (teleport) |
| A26 | columns 108-129, rows 111-111 | - | A27 (drop), A27 (jump and lift) |
| A27 | columns 108-148, rows 113-118 | - | - |
| A28 | columns 109-141, rows 18-26 | - | A23 (drop), A23 (lift), A30 (drop) |
| A29 | columns 119-131, rows 94-94 | - | A26 (drop), A26 (jump and lift), A27 (drop), A33 (drop) |
| A30 | columns 123-141, rows 44-52 | **exit**, teleporter #16 | A23 (drop), A25 (teleport) |
| A31 | columns 125-144, rows 90-90 | - | A26 (drop), A27 (drop), A29 (drop), A33 (drop) |
| A32 | columns 126-151, rows 13-14 | - | - |
| A33 | columns 133-148, rows 109-111 | - | A26 (drop), A27 (drop) |
