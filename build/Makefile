# Step 0 baseline build of the 1997 Abuse source (replaces autotools).
# 32-bit (-m32) because the code assumes sizeof(long)==sizeof(void*)==4.
#
#   make -C build            -> build/out/abuse.x11
#   make -C build run        -> run it on the shareware data in data/abuse

ROOT    := $(abspath ..)
SRC     := $(ROOT)/original
# BACKEND=x11 (default, human-playable) or BACKEND=headless (no display; see
# PLAN.md step 1).  Each backend gets its own object directory since the game
# sources are compiled with -DHEADLESS for the headless one.
BACKEND ?= x11
OPT     ?= -O0
COV     ?=
# PORTS="jrand ..." replaces those C++ files by their Rust port in abuse-rs/
# (PLAN.md step 3); each gets its own object dir (-rs suffix).
PORTS   ?=
OUT     := $(ROOT)/build/out$(if $(filter headless,$(BACKEND)),.headless)$(if $(filter-out -O0,$(OPT)),$(OPT))$(if $(COV),-cov)$(if $(PORTS),-rs)
DATA    := $(ROOT)/data/abuse

CXX      := g++
ARCH     := -m32
DEFS     := -DMANAGE_MEM -DNO_CHECK -DHAVE_ATEXIT -DNO_XSHM -DDST_USA=1
INCLUDES := -I$(SRC)/abuse/inc -I$(SRC)/imlib/include \
            -I$(SRC)/abuse/src/net/inc -I$(SRC)/abuse/src/net/unix
CXXFLAGS := $(ARCH) -std=gnu++98 $(OPT) -g -fpermissive -fno-exceptions -fno-rtti \
            -fno-strict-aliasing -fwrapv -fno-operator-names -fstrong-eval-order -w
# Needs g++-multilib. jmalloc.c supplies its own operator new/delete.
LDLIBS   := -L/usr/lib/i386-linux-gnu -lX11 -lXext -lm
ifeq ($(BACKEND),headless)
DEFS    += -DHEADLESS
INCLUDES += -I$(SRC)/imlib/port/headless
LDLIBS   := -lm
endif

comma := ,
space :=
space +=
GAME_SRCS := \
	src/net/mac/tcpip.c src/specache.c src/netcfg.c \
	src/text_gui.c src/innet.c src/net/unix/gserver.c \
	src/net/unix/gclient.c src/net/unix/fileman.c src/net/sock.c \
	src/chat.c src/endgame.c src/setup.c src/version.c \
	src/loadgame.c src/profile.c src/cop.c src/statbar.c \
	src/compiled.c src/ant.c src/sensor.c src/lisp_opt.c src/demo.c \
	src/lcache.c src/lisp_gc.c src/nfclient.c src/username.c \
	src/clisp.c src/gui.c src/transp.c src/collide.c src/trig.c \
	src/property.c src/lisp.c src/cache.c src/particle.c \
	src/objects.c src/extend.c src/console.c src/ability.c \
	src/items.c src/dev.c src/chars.c src/level.c src/smallfnt.c \
	src/automap.c src/help.c src/intsect.c src/loader2.c src/seq.c \
	src/points.c src/fnt6x13.c src/morpher.c src/menu.c \
	src/director.c src/view.c src/config.c src/game.c src/light.c \
	src/devsel.c src/crc.c src/gamma.c src/language.c

IMLIB_SRCS := \
	filter.c gifread.c globals.c image.c linked.c \
	input.c mdlread.c palette.c ppmread.c include.c xwdread.c \
	fonts.c decoder.c loader.c glread.c texture.c specs.c \
	supmorph.c image24.c pcxread.c timage.c jmalloc.c jrand.c \
	lbmread.c targa.c keys.c dprint.c status.c visobj.c \
	packet.c \
	pmenu.c scroller.c filesel.c tools.c guistat.c \
	readwav.c \
	sprite.c \
	port/unix/jnet.c port/unix/jdir.c \
	port/unix/sound.c port/unix/joystick.c port/unix/timing.c

X11_SRCS := port/x11/video.c port/x11/mouse.c port/x11/event.c jwindow.c
ifeq ($(BACKEND),headless)
GAME_SRCS += src/hl_trace.c src/hl_selftest.c $(patsubst $(SRC)/abuse/%,%,$(wildcard $(SRC)/abuse/src/hl_selftest_*.c))
IMLIB_SRCS := $(filter-out port/unix/sound.c port/unix/joystick.c port/unix/timing.c,$(IMLIB_SRCS)) \
	port/headless/sound.c port/headless/joystick.c port/headless/timing.c
X11_SRCS := port/headless/video.c port/headless/mouse.c port/headless/event.c jwindow.c
endif

# drop the C++ objects of every ported file (matched by basename)
GAME_SRCS  := $(filter-out $(foreach p,$(PORTS),%/$(p).c),$(GAME_SRCS))
IMLIB_SRCS := $(filter-out $(foreach p,$(PORTS),$(p).c %/$(p).c),$(IMLIB_SRCS))
X11_SRCS  := $(filter-out $(foreach p,$(PORTS),$(p).c %/$(p).c),$(X11_SRCS))
# 4.9: the SDL2 frontend (abuse-rs video.rs/event.rs, selected by -sdl) links the i386 runtime library by path
SDL_SO := /usr/lib/i386-linux-gnu/libSDL2-2.0.so.0
RSLIB := $(ROOT)/abuse-rs/target/i686-unknown-linux-gnu/release/libabuse_rs.a

GAME_OBJS  := $(patsubst %.c,$(OUT)/abuse/%.o,$(GAME_SRCS))
# 4.6: the Rust build does not link the C++ differential harness (hl_selftest_*, hl_selftest); the golden build does
ifneq ($(PORTS),)
GAME_OBJS := $(filter-out $(OUT)/abuse/src/hl_selftest%,$(GAME_OBJS))
endif
IMLIB_OBJS := $(patsubst %.c,$(OUT)/imlib/%.o,$(IMLIB_SRCS))
X11_OBJS   := $(patsubst %.c,$(OUT)/imlib/%.o,$(X11_SRCS))

ifneq ($(COV),)
CXXFLAGS += --coverage -DHL_COVERAGE
LDLIBS   += --coverage
endif

.PHONY: selftest oracle-rs oracle-cargo oracle-test oracle-test-run headless-cargo headless-rs FORCE all clean run play headless headless-O2 headless-cov oracle oracle-update coverage
all: $(OUT)/abuse.x11

headless:
	$(MAKE) BACKEND=headless $(ROOT)/build/out.headless/abuse.headless

# instrumented (-O0 --coverage) for tools/coverage.sh
headless-cov:
	$(MAKE) BACKEND=headless COV=1 $(ROOT)/build/out.headless-cov/abuse.headless

ORACLE_DIFF := $(ROOT)/tools/oracle-diff/target/release/oracle-diff
$(ORACLE_DIFF): $(ROOT)/tools/oracle-diff/src/main.rs
	cargo build --release --manifest-path $(ROOT)/tools/oracle-diff/Cargo.toml

# run the whole corpus against the goldens (C++ baseline, -O2 build)
oracle: headless-O2 $(ORACLE_DIFF)
	$(ROOT)/oracle/run.sh

# regenerate goldens -- only ever from the C++ baseline
oracle-update: headless-O2 $(ORACLE_DIFF)
	$(ROOT)/oracle/run.sh --update

coverage: headless-cov
	$(ROOT)/tools/coverage.sh

# same, optimised: used to check that -O0 and -O2 give identical traces
headless-O2:
	$(MAKE) BACKEND=headless OPT=-O2 PORTS= $(ROOT)/build/out.headless-O2/abuse.headless

# O2 headless build with the files in PORTS=... taken from Rust:
#   make -C build headless-rs PORTS="jrand"   ->  build/out.headless-O2-rs/
# run the oracle against the mixed C++/Rust binary, after checking the ABI
oracle-rs: headless-O2 headless-rs $(ORACLE_DIFF)
	$(ROOT)/tools/abi-check $(PORTS)
	$(ROOT)/tools/freeze-layout --check
	BIN=$(ROOT)/build/out.headless-O2-rs/abuse.headless $(ROOT)/oracle/run.sh

selftest:
	$(ROOT)/tools/selftest.sh

headless-rs:
	$(MAKE) BACKEND=headless OPT=-O2 PORTS="$(PORTS)" $(ROOT)/build/out.headless-O2-rs/abuse.headless

# imlib is linked as archives, as in the original build: members are only
# pulled in when referenced (e.g. port/unix/jnet.o's net_uninit is never used,
# innet.c's wins).
# rebuild the archives/link when the set of ported files changes
$(OUT)/ports.stamp: FORCE
	@mkdir -p $(OUT); echo "$(PORTS)" | cmp -s - $@ || echo "$(PORTS)" > $@

$(OUT)/libimlib.a: $(IMLIB_OBJS) $(OUT)/ports.stamp
	rm -f $@ && ar rcs $@ $(filter-out %.stamp,$^) && ar s $@

$(OUT)/libwinman_x11.a: $(X11_OBJS) $(OUT)/ports.stamp
	rm -f $@ && ar rcs $@ $(filter-out %.stamp,$^) && ar s $@

# FORCE: cargo decides whether the Rust staticlib is stale
$(RSLIB): FORCE
	ABUSE_PORTS="$(PORTS)" cargo build --release --target i686-unknown-linux-gnu \
	  --manifest-path $(ROOT)/abuse-rs/Cargo.toml --lib
FORCE:

SHIM_SRCS := $(wildcard $(ROOT)/abuse-rs/shim/common/*.cc $(ROOT)/abuse-rs/shim/common/*.c) $(wildcard $(foreach p,$(PORTS),$(ROOT)/abuse-rs/shim/$(p).cc))
# 4.7: the Rust build links only shim/common/main.cc and the tramp_*.cc; the layout_*.cc tables are checked
# through src/layout_frozen.rs (tools/freeze-layout), not linked
ifneq ($(PORTS),)
SHIM_SRCS := $(filter-out $(ROOT)/abuse-rs/shim/common/layout%,$(SHIM_SRCS))
endif
SHIM_OBJS := $(patsubst $(ROOT)/abuse-rs/shim/%.cc,$(OUT)/shim/%.o,$(patsubst $(ROOT)/abuse-rs/shim/%.c,$(OUT)/shim/%.o,$(SHIM_SRCS)))
RS_DEP := $(if $(PORTS),$(RSLIB) $(SHIM_OBJS))
RS_LIB := $(if $(PORTS),$(RSLIB))
RS_OBJ := $(if $(PORTS),$(SHIM_OBJS))

$(OUT)/shim/%.o: $(ROOT)/abuse-rs/shim/%.cc
	@mkdir -p $(dir $@)
	$(CXX) -x c++ $(CXXFLAGS) $(DEFS) $(INCLUDES) -c $< -o $@

# C shims (4.7: the Rust build has no C++ shim left): plain C, same -m32 target
$(OUT)/shim/%.o: $(ROOT)/abuse-rs/shim/%.c
	@mkdir -p $(dir $@)
	$(CC) $(ARCH) $(OPT) -g -fno-common -Wall -c $< -o $@

# The C++ baseline has one duplicate definition, net_uninit() in innet.c and in port/unix/jnet.c. jnet.o is only
# pulled in when referenced (nothing built references it, except the jnet selftest), and then innet.o's definition
# (linked first) must win, as the game's link order has it. The flag is therefore on for the baseline only; the
# mixed link keeps the duplicate check.
$(OUT)/abuse.headless: $(OUT)/ports.stamp $(GAME_OBJS) $(OUT)/libimlib.a $(if $(X11_OBJS),$(OUT)/libwinman_x11.a) $(RS_DEP)
	$(if $(PORTS),$(CC),$(CXX)) $(ARCH) -o $@ $(GAME_OBJS) $(RS_OBJ) $(if $(PORTS),,-Wl,--allow-multiple-definition) \
	  -Wl,--start-group $(OUT)/libimlib.a $(if $(X11_OBJS),$(OUT)/libwinman_x11.a) $(RS_LIB) -Wl,--end-group $(LDLIBS) $(if $(PORTS),-ldl -lpthread $(SDL_SO))

# the cargo-built bin (PLAN.md 4.3): rustc links the Rust library with the C/C++ objects of the mixed link
CARGO_BIN := $(ROOT)/abuse-rs/target/i686-unknown-linux-gnu/release/abuse
CARGO_LINK_LIBS := -no-pie -ldl -lpthread -lm $(SDL_SO)
ifneq ($(COV),)
CARGO_LINK_LIBS += --coverage
endif
headless-cargo:
	$(MAKE) BACKEND=headless OPT=-O2 PORTS="$(PORTS)" $(CARGO_BIN)
$(CARGO_BIN): FORCE $(GAME_OBJS) $(SHIM_OBJS) $(OUT)/libimlib.a $(RSLIB)
	ABUSE_PORTS="$(PORTS)" ABUSE_LINK_OBJS="-Wl,--start-group $(GAME_OBJS) $(filter-out %/main.o,$(SHIM_OBJS)) $(OUT)/libimlib.a $(RSLIB) -Wl,--end-group" \
	  ABUSE_LINK_LIBS="$(CARGO_LINK_LIBS)" cargo build --release --target i686-unknown-linux-gnu \
	  --manifest-path $(ROOT)/abuse-rs/Cargo.toml --bin abuse

# the same oracle corpus, against the cargo-built bin
oracle-cargo: headless-cargo $(ORACLE_DIFF)
	$(ROOT)/tools/abi-check $(PORTS)
	BIN=$(CARGO_BIN) $(ROOT)/oracle/run.sh

# 4.8: the oracle as a cargo test (abuse-rs/tests/oracle.rs). The bin is linked by cargo with the same objects as
# headless-cargo; the test runs it against the frozen goldens (never regenerated here).
oracle-test:
	$(MAKE) BACKEND=headless OPT=-O2 PORTS="$(PORTS)" oracle-test-run

oracle-test-run: headless-cargo
	ABUSE_PORTS="$(PORTS)" \
	ABUSE_LINK_OBJS="-Wl,--start-group $(GAME_OBJS) $(filter-out %/main.o,$(SHIM_OBJS)) $(OUT)/libimlib.a $(RSLIB) -Wl,--end-group" \
	  ABUSE_LINK_LIBS="$(CARGO_LINK_LIBS)" cargo test --release --target i686-unknown-linux-gnu \
	  --manifest-path $(ROOT)/abuse-rs/Cargo.toml --test oracle -- --nocapture

$(OUT)/abuse.x11: $(GAME_OBJS) $(OUT)/libimlib.a $(OUT)/libwinman_x11.a
	$(CXX) $(ARCH) -o $@ $(GAME_OBJS) \
	  -Wl,--start-group $(OUT)/libimlib.a $(OUT)/libwinman_x11.a -Wl,--end-group $(LDLIBS)

$(OUT)/abuse/%.o: $(SRC)/abuse/%.c
	@mkdir -p $(dir $@)
	$(CXX) -x c++ $(CXXFLAGS) $(DEFS) $(INCLUDES) -c $< -o $@

$(OUT)/imlib/%.o: $(SRC)/imlib/%.c
	@mkdir -p $(dir $@)
	$(CXX) -x c++ $(CXXFLAGS) $(DEFS) $(INCLUDES) -c $< -o $@

# The X11 port needs an 8-bit PseudoColor visual, which modern X servers lack.
# `make play` runs it inside an 8-bit Xephyr window (display :5).
run: $(OUT)/abuse.x11
	cd $(DATA) && $(OUT)/abuse.x11 $(ARGS)

# the Rust build in an SDL2 window with sound; ARGS e.g. "-scale 3". Only data/abuse-200 has the music files.
play-sdl: DATA := $(ROOT)/data/abuse-200
play-sdl:
	$(MAKE) headless-cargo PORTS="$(shell cat $(ROOT)/abuse-rs/PORTS_DONE)"
	cd $(DATA) && $(CARGO_BIN) -sdl $(ARGS)

play: $(OUT)/abuse.x11
	Xephyr :5 -screen 320x200x8 -title abuse >/dev/null 2>&1 & XPID=$$!; sleep 1; \
	cd $(DATA) && DISPLAY=:5 $(OUT)/abuse.x11 $(ARGS); kill $$XPID

clean:
	rm -rf $(ROOT)/build/out $(ROOT)/build/out.headless $(ROOT)/build/out.headless-O2 $(ROOT)/build/out.headless-cov $(ROOT)/build/out.headless-O2-rs
