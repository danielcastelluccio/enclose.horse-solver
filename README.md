# Enclose.horse Puzzle Solver

Uses something that looks like a genetic algorithm to find a solution for problems following the style of the web game `enclose.horse`.
I don't really know how exactly these types of problems are supposed to be solved algorithmically, so there is definitely a better way of doing this.

The game is to find the largest enclosure you can make for the horse without letting the horse escape, with a limited number of walls.

An input looks like this.
```
3
9 9
#########
#..c...W#
#.###.#.#
#b..#..a#
###.#.###
#..H#..p#
#.###.#.#
#W....p.#
#########
1
5 7 7 6
```

The format includes (in this order):
- Max number of walls that can be used
- Number of rows and columns
- The grid
    - `#`: Water
    - `.`: Grass
    - `a`: Apple (+10)
    - `b`: Bee (-5)
    - `c`: Cherry (+3)
    - `p`: Portal
- Number of portals
- Links between (row, col) pairs of two portals

Pipe in the input file to the program to run.
Should be able to find the optimal solution relatively quickly (a few seconds at most) for most of the problems on the website, for larger ones it might not find the solution.
