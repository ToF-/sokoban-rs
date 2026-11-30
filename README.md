
# Sokoban-rs

Implement a Sokoban game in rust with gtk4, one step at a time.

##  Todo List

- [ ] store the highest level unlocked, and the current level being played
- [ ] interrupt an auto sequence with any key
- [x] display level on left of ground 
- [x] include tiles for numbers so that level number is part of the drawing
- [ ] sounds
- [x] store levels done and the score (minimum moves to win)
- [x] when the puzzle is solved for a level save moves in a history file that can be replayed
- [x] goto to a marked floor square  (g followed by a b c d or e) if it's on the puzzle and reachable without pushing any crate
- [x] mark the floor square (m followed by a b c d or e) where sokoban is located
- [x] count moves 
- [x] chain the levels
- [x] undo moves and restart level
- [x] have a star covering the crates when puzzle is solved
- [x] detect when puzzle is solved
- [x] have the sokoban character blocked by blocked crates
- [x] have the sokoban character push crates, making them move
- [x] have the sokoban character blocked by walls
- [x] have the sokoban character move in the level
- [x] darken tiles that are outside the walls
- [x] given a level map with floors, walls, store locations, crates, and sokoban, draw the map in the window
- [x] several graphical elements are drawn, not just the logo
- [x] keys can move the logo up,down,left,right
- [x] display the logo at a fixed point inside a window larger than the logo
- [x] on key 'q', exit the app
- [x] show a logo
- [x] show a hello world gtk app

## Design items

### Graphics

Tile : a 32x32 pixels picture representing a piece

Sprite : a graphic entity formed with a tile that can placed and moved on a drawing area

Background : A drawing area that was built with tiles of all the fixed pieces and snaphot

Game : the main process of the application:
- build the level
- listen to keyboard strokes
- process keyboard strokes:
    - up,right,down,left, (or d,r,s,t on my keyboard)
    - u for undo, * for restart
    - n for next level, p for previous level
    - q for quitting

### Features

- animated set up of level
- undo, restart
- set a mark, go to a mark
- save level score


