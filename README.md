# gray

A flexbox layout engine and renderer for making TUIs, inspired by clay but written in Rust. It's not a UI framework, so it does not provide any way to receive input or reactivity.

## Layout Engine

### Passes

1. Fit sizing widths
2. Grow & shrink sizing widths
3. Text wrapping
4. Fit sizing heights
5. Grow & shrink sizing heights
6. Positions & alignment
7. Draw commands

### High level UI components and parameters

#### Div

- w/h: grow, fit, fixed(num), percent(num)
- max/min-w/h: num
- pt: num
- pb: num
- pr: num
- pl: num
- gap: num
- align: topleft, top, topright, left, center, right, botleft, bot, botright
- dir: horizontal, vertical
- bg: color
- border: single, double, rounded + color

#### Label

- text: string
- overflow: wrap, truncate, ellipsis
- fg: color
- bg: color

