/* The process entry point of the Rust build (build/Makefile). The game's main lives in Rust
   (src/ports/game.rs, exported as abuse_game_main). Plain C: the Rust build has no C++ (PLAN 4.7). */
int abuse_game_main(int argc, char **argv);

int main(int argc, char **argv)
{
  return abuse_game_main(argc, argv);
}
