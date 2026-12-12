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
OUT     := $(ROOT)/build/out$(if $(filter headless,$(BACKEND)),.headless)$(if $(filter-out -O0,$(OPT)),$(OPT))$(if $(COV),-cov)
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
GAME_SRCS += src/hl_trace.c
IMLIB_SRCS := $(filter-out port/unix/sound.c port/unix/joystick.c port/unix/timing.c,$(IMLIB_SRCS)) \
	port/headless/sound.c port/headless/joystick.c port/headless/timing.c
X11_SRCS := port/headless/video.c port/headless/mouse.c port/headless/event.c jwindow.c
endif

GAME_OBJS  := $(patsubst %.c,$(OUT)/abuse/%.o,$(GAME_SRCS))
IMLIB_OBJS := $(patsubst %.c,$(OUT)/imlib/%.o,$(IMLIB_SRCS))
X11_OBJS   := $(patsubst %.c,$(OUT)/imlib/%.o,$(X11_SRCS))

ifneq ($(COV),)
CXXFLAGS += --coverage -DHL_COVERAGE
LDLIBS   += --coverage
endif

.PHONY: all clean run play headless headless-O2 headless-cov oracle oracle-update coverage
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
	$(MAKE) BACKEND=headless OPT=-O2 $(ROOT)/build/out.headless-O2/abuse.headless

# imlib is linked as archives, as in the original build: members are only
# pulled in when referenced (e.g. port/unix/jnet.o's net_uninit is never used,
# innet.c's wins).
$(OUT)/libimlib.a: $(IMLIB_OBJS)
	rm -f $@ && ar rcs $@ $^

$(OUT)/libwinman_x11.a: $(X11_OBJS)
	rm -f $@ && ar rcs $@ $^

$(OUT)/abuse.headless: $(GAME_OBJS) $(OUT)/libimlib.a $(OUT)/libwinman_x11.a
	$(CXX) $(ARCH) -o $@ $(GAME_OBJS) \
	  -Wl,--start-group $(OUT)/libimlib.a $(OUT)/libwinman_x11.a -Wl,--end-group $(LDLIBS)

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

play: $(OUT)/abuse.x11
	Xephyr :5 -screen 320x200x8 -title abuse >/dev/null 2>&1 & XPID=$$!; sleep 1; \
	cd $(DATA) && DISPLAY=:5 $(OUT)/abuse.x11 $(ARGS); kill $$XPID

clean:
	rm -rf $(ROOT)/build/out $(ROOT)/build/out.headless $(ROOT)/build/out.headless-O2 $(ROOT)/build/out.headless-cov
