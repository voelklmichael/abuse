// Differential self-tests (PLAN.md step 3, "tests first"): the same test drivers are compiled
// into the C++ baseline and into the mixed C++/Rust binary; `abuse.headless -selftest [names]`
// prints one deterministic line per observation and exits.  tools/selftest.sh diffs the two outputs.
// A test must be deterministic and must not print pointers, heap garbage or uninitialised bytes.
#ifndef HL_SELFTEST_HPP_
#define HL_SELFTEST_HPP_
void st_seed(unsigned s);                  // reset the test RNG (LCG, independent of jrand())
unsigned st_rand();                        // next 32 random bits
unsigned st_range(unsigned n);             // 0..n-1
void st_out(const char *test, unsigned long v);          // emit "test: %08lx"
void st_bytes(const char *test, const void *p, unsigned n); // emit FNV-1a hash of a byte range
void st_register(const char *name, void (*fn)());
void hl_selftest_run(int argc, char **argv);             // called from main for -selftest

// ST_TEST(name) { ... }  defines and self-registers a test group.
#define ST_TEST(name) \
  static void st_fn_##name(); \
  static struct st_reg_##name { st_reg_##name() { st_register(#name, st_fn_##name); } } st_reg_obj_##name; \
  static void st_fn_##name()
#endif
