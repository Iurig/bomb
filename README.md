# Bomb

A physical game *heavily* inspired by [Keep Talking and Nobody Explodes](https://keeptalkinggame.com/)

## Architecture

Each module is a `.wasm` file that the controller loads at the start of the game. Each tick the controller gives the relevant context to each plugin for it to run a single tick and then check if something happened. Use `modules/switches` as a reference on how to implement new modules.
