// The C++ link's process entry point (build/Makefile, mixed link). The game's main lives in Rust
// (src/ports/game.rs, exported as abuse_game_main so that the Rust bin can own `main`).
extern "C" int abuse_game_main(int argc, char **argv);

int main(int argc, char **argv)
{
  return abuse_game_main(argc, argv);
}
