# The loom files

**File > Save for Loom** writes two files. Nothing has been woven with either yet.

## Passes (JSON)

What to weave, with nothing about motors in it.

```json
{
  "format": "bunch-a-knots-loom",
  "version": 4,
  "name": "Desert sunset hanging",
  "cords_used": 24,
  "rows": 46,
  "passes": 74,
  "yarn_mm": 2,
  "row_mm": 4,
  "length_mm": 201.4,
  "above_mm": 0.0,
  "warnings": [],
  "colors": [
    {"color": 1, "name": "navy", "hex": "30426E", "yarn_m": 12.0}
  ],
  "yarn_changes": 0,
  "arms_at_start": [
    {"arm": 1, "color": 1}
  ],
  "steps": [
    {"pass": 1, "row": 1, "color": 1, "arm": 1, "cords": [1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1,0]},
    {"stop": "By hand: 2 rows of soumak in cream yarn", "kind": "hand", "where": "between", "height_mm": 17.4},
    {"stop": "Change yarn on arm 2: take off gold, put on teal", "kind": "yarn", "arm": 2, "remove": 2, "load": 5, "yarn_m": 6.4, "where": "between", "height_mm": 0}
  ]
}
```

- **steps** are in the order they're done, from the top of the hanging down. Each is a pass or a stop.
- **cords** always has 24 values, cord 1 (far left, from the front) first. 1 is ON: push the cord back, so the yarn shows in front. 0 is OFF: the yarn goes behind it.
- **row**: a row in two colors is two passes with the same row number. The lift goes down one row only when the row number changes.
- **color** is the yarn, and **arm** is the wheel arm that holds it. The wheel angles belong to the arm. With four colors or fewer they're the same number.
- **stop** with `"kind": "hand"`: a person does something by hand. **where** is `before` the first row, `between` rows, or `after` the last. **height_mm** is how much of the cords it takes up: estimated from the drawing, or as measured if it's been typed in. It's 0 after the last row, where nothing has to move.
- **stop** with `"kind": "yarn"`: a person changes the yarn on an arm. **remove** is the color that comes off (`null` if the arm was empty), **load** the one that goes on, and **yarn_m** how much is needed until it comes off again, with 0.5 m for tying on. It takes up no height.
- **length_mm** is from the first row to the last, with the handwork between. **above_mm** is the handwork above the first row. What's more than the 20 mm of bare cord there starts the lift lower, and comes off the 220 mm.

## G-code

**Starting:** pause to unhook the rod line, home, needle to 0, wheel clear, lift to the start height, pause to hook the line up again. The edge rod hangs from the lift, so homing with the line hooked would pull the rod into the needle's path.

**Each pass:**

1. Needle to 0. Wheel to the arm's clear angle.
2. For each ON cord, from 24 down to 1: needle to 216 - 8.4 x (cord - 1), finger out, wait, finger in, wait.
3. Needle fully left. Wheel to the arm's pick angle. Needle to 0.
4. Wheel back to clear.
5. Lift up to pack the row, then down: to one row lower, or to where it was if the row has another color to come. A setting adds a little for each extra color.

**Handwork between rows:** the lift goes down by its height first, and then the loom pauses. Nothing moves down when it goes on.

**Yarn changes:** a design can have any number of colors, but no more than four in one row. The first four go on arms 1 to 4. After that the program takes off a color that's finished with, or else the one needed again last. The change always comes between two rows, after any handwork there: needle to 0, wheel to that arm's clear angle, wait for the moves to finish, pause. The lift stays where it is, and nothing homes. The steps for changing a yarn are at the top of the file. In parts, each part starts with the yarns the part before left on the arms.

**In parts:** a G-code file can't ask for a height, so it can be saved a part at a time instead. Weave the first part, do the handwork, measure it, type its height into Save for Loom, and save the next part. The next part goes on without homing, so the loom must stay switched on in between.

It's refused if the lift or wheel would go past its limits.

**Commands** are all settings, with `|` between two. They start as guesses for a Smoothieboard:

| Setting | Starts as | Notes |
|---|---|---|
| Homing | `G28` | `$H` if the board is set up as a CNC machine, where G28 parks instead. To home one axis at a time, give each its own command. |
| Finger | `M400 \| M280 S{n}` | `{n}` is the number for out or in, found by testing. They start at 10 and 5. |
| Wait | `G4 P{ms}` | `G4 P{s}` on a CNC setup. |
| Finish moving | `M400` | Before the pause for a yarn change. |
| Pause | `M600` | Goes on after `M601` or `resume`. |
| Message | nothing | Shown at each pause if the controller has a command for it, with `{text}` for the words. They're always in the file as a comment. |

The wheel's speed is written as degrees a minute.
