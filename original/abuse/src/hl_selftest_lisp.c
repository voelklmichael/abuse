#ifdef HEADLESS
// lisp.c / lisp_gc.c (port/lisp): differential tests of the Lisp core.
//   lisp_tok   : read_ltoken/str_token_len on tricky source, symbol table (make_find_symbol/find_symbol)
//   lisp_prog  : hand-written, well-typed programs (reader, printer, special forms, lists, strings,
//                arrays, user functions, enum, fixed point)
//   lisp_num   : seeded random integer programs, and lisp_atan2/lisp_sin/lisp_cos over grids
//   lisp_gc    : collections at many points: (gc) inside programs, a stress variant that wraps every
//                generated node in (progn (gc) ...), automatic collection on a small tmp space,
//                perm-space collection, and collect_space on registered roots.
// Output of lisp is captured through set_dprinter (dprintf), so the same text is compared in both
// builds. Only the used byte counts of the spaces and the ptr stack depth are observed, never addresses.
// No program here may reach lbreak (it reads stdin in the game): all programs are well typed, and
// every loop has a fixed bound. Error paths are not exercised (review-only).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "lisp.hpp"
#include "lisp_gc.hpp"

void set_dprinter(void (*stat_fun)(char *));
void set_dgetter(void (*stat_fun)(char *, int));
int total_symbols();
void *symbol_name(void *symbol);
// lisp.c defines str_token_len without a header declaration
long str_token_len(char *st);
// lisp_gc.c defines register_pointer(void **) / unregister_pointer(void **), but lisp_gc.hpp
// declares void *&. The defined overloads are the ones with a definition (preserved C++ mismatch,
// see the report), so the test uses the defined signatures.
void register_pointer(void **addr);
void unregister_pointer(void **addr);

static void lt_print(char *s) { printf("%s", s); }

// lbreak asks dgets for input; with no handler the test would loop on EOF. A test program
// that reaches a Lisp error is a bug in the test, so end loudly and bounded instead.
static void lt_dget(char *buf, int size)
{
  (void)size;
  printf("LISP BREAK REACHED: a test program is malformed\n");
  fflush(stdout);
  buf[0] = 0;
  exit(3);
}

static void lt_form(const char *src, int idx)
{
  char buf[8192];
  strncpy(buf, src, sizeof(buf) - 1);
  buf[sizeof(buf) - 1] = 0;
  char *s = buf;
  int k = 0;
  while (!end_of_program(s))
  {
    void *prog = compile(s);
    void *r = eval(prog);
    printf("F%d.%d ", idx, k++);
    lprint(r);
    printf("U %d %d %d\n", space_size[0] - (int)(free_space[0] - space[0]),
           space_size[1] - (int)(free_space[1] - space[1]), (int)l_ptr_stack.son);
  }
}

// ---------------- lisp_tok: tokenizer, string length, symbol table ----------------

static const char *lt_src[] = {
  "(a b  c)", "  ; line comment\n(x)", "/* block */ foo /* nested /* x */ bar", "'quoted",
  "`(a ,b)", "#'fn", "#\\newline", "#\\space", "#\\q", "\"str with \\\"q\\\" x\"", "\"tab\\t\"",
  "-12 +3 1234", "a.b", "(. x)", "nil", "t", "T", "x;trailing", "(((()))) ", "\"\"", "\t\r\nend",
};

static void lt_tokens(const char *src)
{
  char buf[400];
  strncpy(buf, src, sizeof(buf) - 1);
  buf[sizeof(buf) - 1] = 0;
  char *s = buf;
  char tok[256];
  int n = 0;
  printf("src \"%s\"\n", src);
  while (n < 40 && read_ltoken(s, tok))
  {
    printf("  tok [%s] len=%ld\n", tok, (long)strlen(tok));
    n++;
  }
  printf("  end=%d\n", (int)(s - buf));
}

ST_TEST(lisp_tok)
{
  lisp_init(0x8000, 0x10000);
  printf("== lisp_tok symbols=%d\n", total_symbols());
  for (unsigned i = 0; i < sizeof(lt_src) / sizeof(lt_src[0]); i++)
    lt_tokens(lt_src[i]);

  // str_token_len counts the characters of a string literal body (+1)
  const char *bodies[] = {"abc\"", "a\\\"b\"", "\"", "xy\\nz\"", "p\"\"q\""};
  for (unsigned i = 0; i < sizeof(bodies) / sizeof(bodies[0]); i++)
  {
    char b[64];
    strcpy(b, bodies[i]);
    printf("strlen %u: %ld\n", i, (long)str_token_len(b));
  }

  // skip_c_comment is reached through read_ltoken; compare the resulting positions
  const char *cm[] = {"/* a */x", "/*/ x */ y", "/**/z"};
  for (unsigned i = 0; i < 3; i++)
  {
    char b[64];
    char tok[64];
    strcpy(b, cm[i]);
    char *s = b;
    read_ltoken(s, tok);
    printf("comment %u: tok=[%s] at=%d\n", i, tok, (int)(s - b));
  }

  // symbol table: intern names from a fixed pool in a seeded order, then look them all up
  static const char *pool[] = {"alpha", "beta", "gamma", "delta", ":kw", "a", "ab", "abc", "zeta", "eta",
                               "theta", "iota", "kappa", "lambda", "mu", "nu", "xi", "omicron"};
  int np = sizeof(pool) / sizeof(pool[0]);
  st_seed(7);
  for (int i = 0; i < 300; i++)
  {
    char nm[32];
    strcpy(nm, pool[st_range(np)]);
    lisp_symbol *s = make_find_symbol(nm);
    lisp_symbol *f = find_symbol(nm);
    if (s != f) printf("symtab MISMATCH %s\n", nm);
  }
  for (int i = 0; i < np; i++)
  {
    char nm[32];
    strcpy(nm, pool[i]);
    lisp_symbol *f = find_symbol(nm);
    printf("sym %s found=%d name=%s\n", pool[i], f != NULL, f ? (char *)lstring_value(symbol_name(f)) : "-");
  }
  char missing[] = "not-interned";
  printf("missing found=%d\n", find_symbol(missing) != NULL);
  printf("symbols=%d\n", total_symbols());
  lisp_uninit();
}

// ---------------- lisp_prog: hand-written typed programs ----------------

static const char *lp_progs[] = {
  "(+ 1 2 3) (- 10 3 2) (* 2 3 4) (/ 100 7 2) (mod -7 3) (abs -5) (min 3 -2) (max 3 -2)",
  "(bit-and 12 10) (bit-or 12 10) (bit-xor 12 10) (bit-xor 5 5)",
  "(> 3 2) (< 3 2) (>= 2 2) (<= 3 2) (eq0 0) (eq0 1)",
  "(if (> 1 0) 'yes 'no) (if nil 1) (if nil 1 2) (if t 5 6)",
  "(cond (((> 1 2) 'a) ((< 1 2) 'b))) (cond (((> 1 2) 'a))) (cond (((> 1 2) 'a) (t 'z)))",
  "(let ((lx 5) (ly 6)) (+ lx ly)) (let ((lx (list 1 2))) (nconc lx (list 3)))",
  "(progn 1 2 3) (progn) (and 1 2) (and 1 nil) (or nil 3) (or nil nil)",
  "(setf gq 10) (setf gq (+ gq 1)) gq (setf gq 'sym) gq",
  "(list 1 2 3) (car (list 1 2)) (cdr (list 1 2 3)) (cons 1 (list 2)) (cons 1 2)",
  "(length (list 1 2 3 4)) (length \"hello\") (length nil) (nth 2 (list 1 2 3)) (nth 9 (list 1))",
  "(first (list 9 8)) (second (list 9 8)) (third (list 9 8 7)) (fourth (list 1 2 3 4))",
  "(eq 'a 'a) (eq 'a 'b) (eq 3 3) (eq nil nil) (equal (list 1 (list 2)) (list 1 (list 2)))",
  "(equal \"ab\" \"ab\") (equal \"ab\" \"ac\") (equal (list 1) (list 1 2)) (null nil) (not 3) (not nil)",
  "(atom 3) (atom (list 1)) (listp (list 1)) (listp 3) (symbolp 'q) (numberp 3) (numberp (cos 30))",
  "(symbol-name 'hello) (symbolp 3) (numberp nil)",
  "(assoc 2 (list (cons 1 'a) (cons 2 'b))) (assoc 9 (list (cons 1 'a)))",
  "(acons 1 2) (acons (list 1) nil) (acons 'k (acons 1 2))",
  "(concatenate 'string \"ab\" \"cd\" \"\") (concatenate 'string (list #\\x #\\y)) (concatenate 'string)",
  "(substr 1 3 \"abcdef\") (substr 0 2 \"abc\") (search \"cd\" \"abcdef\") (search \"zz\" \"abc\")",
  "(elt \"abc\" 1) (schar \"abc\" 2) (char-code #\\a) (char-code \"A\") (code-char 65)",
  "(num2str -42) (num2str 0) (digstr 42 5) (digstr 0 3)",
  "(make-array 3 :initial-element 7) (aref (make-array 3 :initial-element 7) 1)",
  "(make-array 2 :initial-contents (list 'p 'q)) (aref (make-array 2 :initial-contents (list 'p 'q)) 1)",
  "(progn (setf arrx (make-array 3 :initial-element 0)) (setf (aref arrx 1) 42) (aref arrx 1) arrx)",
  "(progn (setf arrq (make-array 2 :initial-element 1)) (setf (car (list 1)) 3) arrq)",
  "(nconc (list 1 2) (list 3)) (nconc (list 1) (list 2) (list 3 4))",
  "(select 2 (1 'one) (2 'two 'three) (3 'three)) (select 7 (1 'one)) (select 'k ('k 'kk))",
  "(progn (setf gacc2 0) (for xq in (list 1 2 3) do (setf gacc2 (+ gacc2 xq))) gacc2)",
  "(do ((di 0 (setf di (+ di 1)))) ((> di 4) di)) (do ((di 0 (setf di (+ di 1))) (dj 5 (setf dj (- dj 1)))) ((> di 3) (list di dj)))",
  "(enum 'ea 'eb 'ed) (list ea eb ed) (enum 'ef 'eg) (list ef eg)",
  "(cos 0) (sin 90) (cos 90) (sin -90) (atan2 10 10) (atan2 5 -3) (atan2 -4 -4) (atan2 0 0)",
  "(* (cos 30) (cos 30)) (* 2 (sin 45)) (numberp (sin 1)) (listp (cos 1))",
  "(defun dfn (a b) (+ a (* b 2))) (dfn 3 4) (funcall 'dfn 1 2) (dfn (dfn 1 1) (dfn 2 2))",
  "(defun dfact (n) (if (> n 1) (* n (dfact (- n 1))) 1)) (dfact 6) (dfact 1)",
  "(defun dloc (x) (let ((ly2 x)) (+ ly2 1))) (dloc 41) (funcall 'dfn 2 2) (dloc 1)",
  "(quote (a b (c d) . e)) '(1 2 (3)) (list \"str\" #\\c 'sym 12) (list nil t)",
  "`(a ,(+ 1 2) b) `(x ,(list 4 5))",
  "\"a\\nb\" (length \"a\\nb\") \"tab\\there\"",
  "(gc) (progn (gc) 5)",
  "(progn (perm-space) (setf gperm (list 1 2 3)) (tmp-space) (length gperm))",
  "; comment line\n(+ 1 2) /* block */ (+ 3 4)",
  "(eval '(+ 1 2)) (eval (list 'car (list 'quote (list 7 8))))",
  "(trace 0) (untrace) (untrace)",
  "(mod 7 3) (mod 7 -3) (mod -7 -3) (* 4096 4096) (- 0 2147483)",
  "(bit-and 1 3 5) (+ 2147483 1) (- -2147483 1)",
  // lisp.hpp item_type(c) names c twice: listp/numberp/symbolp evaluate their argument again
  "(setf gS 0) (listp (progn (setf gS (+ gS 1)) (list 1))) gS (numberp (progn (setf gS (+ gS 1)) 5)) gS",
  "(symbolp (progn (setf gS (+ gS 1)) 'q)) gS (listp nil) (symbolp nil) (numberp (cos 0))",
};

ST_TEST(lisp_prog)
{
  lisp_init(0x10000, 0x40000);
  set_dprinter(lt_print);
  set_dgetter(lt_dget);
  printf("== lisp_prog\n");
  // defined before the programs, so that setf on these names takes the number path
  lt_form("(setf gacc 0) (setf gS 0) (setf gl nil)", 99);
  int n = sizeof(lp_progs) / sizeof(lp_progs[0]);
  for (int i = 0; i < n; i++)
    lt_form(lp_progs[i], i);
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}

// ---------------- lisp_num: seeded integer programs, atan/sin/cos grids ----------------

static char gbuf[8192];
static int glen;

static void put(const char *s)
{
  int n = strlen(s);
  if (glen + n < (int)sizeof(gbuf) - 1)
  {
    memcpy(gbuf + glen, s, n);
    glen += n;
    gbuf[glen] = 0;
  }
}

static void puti(int v)
{
  char t[24];
  sprintf(t, "%d", v);
  put(t);
}

// random integer expression. stress=1 wraps each node in (progn (gc) ...)
static void gen_int(int d, int stress)
{
  if (stress) put("(progn (gc) ");
  if (glen > 5000) d = 0;                       // keep every program well inside the buffers
  if (d <= 0 || st_range(3) == 0)
  {
    puti((int)st_range(201) - 100);
  }
  else
  {
    switch (st_range(14))
    {
    case 0: put("(+ "); gen_int(d - 1, stress); put(" "); gen_int(d - 1, stress); put(")"); break;
    case 1: put("(- "); gen_int(d - 1, stress); put(" "); gen_int(d - 1, stress); put(")"); break;
    case 2: put("(* "); gen_int(d - 1, stress); put(" "); gen_int(d - 1, stress); put(")"); break;
    case 3: put("(/ "); gen_int(d - 1, stress); put(" (+ 2 (abs ");
            gen_int(d - 1, stress); put(")))"); break;
    case 4: put("(mod "); gen_int(d - 1, stress); put(" (+ 2 (abs ");
            gen_int(d - 1, stress); put(")))"); break;
    case 5: put("(min "); gen_int(d - 1, stress); put(" "); gen_int(d - 1, stress); put(")"); break;
    case 6: put("(max "); gen_int(d - 1, stress); put(" "); gen_int(d - 1, stress); put(")"); break;
    case 7: put("(bit-xor "); gen_int(d - 1, stress); put(" "); gen_int(d - 1, stress); put(")"); break;
    case 8: put("(bit-and "); gen_int(d - 1, stress); put(" "); gen_int(d - 1, stress); put(")"); break;
    case 9: put("(bit-or "); gen_int(d - 1, stress); put(" "); gen_int(d - 1, stress); put(")"); break;
    case 10: put("(if (> "); gen_int(d - 1, stress); put(" "); gen_int(d - 1, stress); put(") ");
             gen_int(d - 1, stress); put(" "); gen_int(d - 1, stress); put(")"); break;
    case 11: put("(cond (((< "); gen_int(d - 1, stress); put(" "); gen_int(d - 1, stress); put(") ");
             gen_int(d - 1, stress); put(") (t ");
             gen_int(d - 1, stress); put(")))"); break;
    case 12: put("(let ((lx "); gen_int(d - 1, stress); put(")) (+ lx "); gen_int(d - 1, stress); put("))");
             break;
    case 13: put("(progn (setf gS "); gen_int(d - 1, stress); put(") (+ gS "); gen_int(d - 1, stress);
             put("))"); break;
    }
  }
  if (stress) put(")");
}

static void lnum_run(int seed, int depth, int stress)
{
  st_seed(seed);
  glen = 0;
  gbuf[0] = 0;
  put("(mod ");                                 // keeps the printed value short (num[10] in lprint)
  gen_int(depth, stress);
  put(" 1000003)");
  printf("expr %d d=%d s=%d: ", seed, depth, stress);
  lt_form(gbuf, seed);
}

ST_TEST(lisp_num)
{
  lisp_init(0x10000, 0x40000);
  set_dprinter(lt_print);
  set_dgetter(lt_dget);
  printf("== lisp_num\n");
  lt_form("(setf gS 0)", 98);
  for (int s = 1; s <= 120; s++)
    lnum_run(s, 1 + s % 5, 0);
  // the cos/sin/atan2 tables (lisp.c:676-776) on a grid, hashed per row
  for (int dy = -40; dy <= 40; dy += 4)
  {
    unsigned h = 2166136261u;
    for (int dx = -40; dx <= 40; dx += 4)
    {
      long a = lisp_atan2(dy, dx);
      h = (h ^ (unsigned)a) * 16777619u;
    }
    printf("atan2 row dy=%d h=%08x\n", dy, h);
  }
  unsigned hs = 2166136261u;
  for (long x = -1000; x <= 1000; x++)
  {
    hs = (hs ^ (unsigned)lisp_sin(x)) * 16777619u;
    hs = (hs ^ (unsigned)lisp_cos(x)) * 16777619u;
  }
  printf("sincos h=%08x\n", hs);
  // random 16-bit deltas, including the atan-table overflow thresholds (a >= TBS)
  unsigned ha = 2166136261u;
  st_seed(99);
  for (int i = 0; i < 2000; i++)
  {
    long dy = (long)st_range(200000) - 100000;
    long dx = (long)st_range(200000) - 100000;
    if (i % 7 == 0) dx = dy / 1000 + (long)st_range(5);
    if (i % 11 == 0) dy = 0;
    ha = (ha ^ (unsigned)lisp_atan2(dy, dx)) * 16777619u;
  }
  printf("atan2 random h=%08x\n", ha);
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}

// ---------------- lisp_gc: collections at many points ----------------

static void lg_check_roots(const char *tag, void **root)
{
  printf("%s: ", tag);
  lprint(*root);
  printf("U %d %d %d\n", space_size[0] - (int)(free_space[0] - space[0]),
         space_size[1] - (int)(free_space[1] - space[1]), (int)l_ptr_stack.son);
}

ST_TEST(lisp_gc)
{
  lisp_init(0x8000, 0x4000);     // small tmp space: lmalloc collects by itself when it fills
  set_dprinter(lt_print);
  set_dgetter(lt_dget);
  printf("== lisp_gc\n");
  lt_form("(setf gl nil) (setf gS 0) (setf gacc 0)", 97);

  // 1. automatic collections of TMP space: keep only the last list, sum a counter
  lt_form("(do ((i 0 (setf i (+ i 1)))) ((> i 300) i) (setf gl (list i (list i i) \"s\")))", 1);
  lt_form("gl (length gl) (car gl) (nth 1 gl)", 2);

  // 2. explicit (gc) between dependent steps: the values must survive every move
  lt_form("(setf gl2 (list 1 (list 2 3) (list (list 4)))) (gc) gl2 (gc) (car (cdr gl2))", 3);
  lt_form("(setf gl2 (cons (gc) (list 9))) (length gl2)", 4);
  lt_form("(progn (setf gz 1) (gc) (setf gz (+ gz 1)) (gc) (+ gz 1))", 5);

  // 3. user functions and let across collections (eval_user_fun restores its saved values)
  lt_form("(defun gf (a) (progn (gc) (cons a (list a)))) (gf 1) (gf (gf 2)) (mapcar 'gf (list 3 4))", 6);
  lt_form("(let ((lx (list 1 2))) (gc) (let ((ly (list lx lx))) (gc) (length ly)))", 7);
  lt_form("(setf gacc2 0) (do ((di 0 (setf di (+ di 1)))) ((> di 5) gacc2) (progn (gc) (setf gacc2 (+ gacc2 di))))", 8);

  // 4. stress: every node of random integer programs is wrapped in (progn (gc) ...)
  for (int s = 200; s < 212; s++)
    lnum_run(s, 2 + s % 3, 1);

  // 5. perm space: objects defined while collecting PERM, then read back in TMP
  lisp_uninit();
  lisp_init(0x4000, 0x8000);
  lt_form("(setf gl nil) (setf gS 0)", 300);
  lt_form("(perm-space) (setf gpl nil) (do ((i 0 (setf i (+ i 1)))) ((> i 600) i) (setf gpl (list i (+ i 1)))) (tmp-space)", 301);
  lt_form("(list (length gpl) (car gpl) (nth 1 gpl))", 302);

  // 6. register_pointer / collect_space on C-level roots (the same mechanism p_ref uses)
  void *root = NULL;
  void *other = NULL;
  register_pointer(&root);
  register_pointer(&other);
  char rsrc[] = "(list 1 (list 2 3) \"abc\")";
  char *rsp = rsrc;
  root = eval(compile(rsp));
  other = NULL;
  lg_check_roots("root before", &root);
  for (int k = 0; k < 4; k++)
  {
    collect_space(TMP_SPACE);
    lg_check_roots("root after", &root);
  }
  unregister_pointer(&other);
  unregister_pointer(&root);
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}




#endif
