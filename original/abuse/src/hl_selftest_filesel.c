#ifdef HEADLESS
// filesel (imlib/filesel.c): file_dialog builds its window (info field, text field, OK and cancel buttons and a
// file_picker); the file_picker is driven through its spicker interface: total, item_width, draw_item (every row,
// random positions and active flags), note_selection (directory navigation into subdirectories and ".", file
// selection into the text field, a directory removed after it was listed, which makes chdir fail), and the
// window's close (the picker's destructor and free_up). Random trees of files and directories are built in the
// private directory "fs" of the cwd (selftest.sh runs in a fresh temp dir); names are at most 11 characters and
// a file selection is skipped when cd + "/" + name would exceed 40 characters, the length above which
// text_field::change_data (input.c) reallocates its buffer one byte short. The window and picker objects are the
// C++ ones in both builds; only the file_picker methods differ.
// Not reached: the picker's internal fields are only observed through the rows drawn and the text field.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <fcntl.h>
#include <dirent.h>
#include <sys/stat.h>
#include "hl_selftest.hpp"
#include "filesel.hpp"
#include "jdir.hpp"
#include "jmalloc.hpp"
#include "jwindow.hpp"
#include "input.hpp"
#include "scroller.hpp"
#include "fonts.hpp"
#include "palette.hpp"
#include "filter.hpp"
#include "image.hpp"

extern palette *pal;                // loader2.c
extern color_filter *color_table;   // loader2.c
extern window_manager *eh;

#define FS_DIR "fs"
#define FS_MAXN 32
#define FS_NAME 64
#define FS_MAXPATH 40
static char fs_nm[FS_MAXN][FS_NAME];   // listing as file_picker orders it: directories, then files
static int fs_isdir[FS_MAXN];
static const char fs_chars[] = "abcdefghijklmnopqrstuvwxyz0123456789_";

static void fs_word(char *out, int len)
{
  for (int i = 0; i < len; i++) out[i] = fs_chars[st_range(37)];
  out[len] = 0;
}

static void fs_touch(const char *path)
{
  int fd = open(path, O_CREAT | O_WRONLY | O_TRUNC, S_IRUSR | S_IWUSR);
  if (fd >= 0) close(fd);
}

// the tree under the cwd: up to 3 directories (each with up to 2 files, maybe a subdirectory s/leaf), up to 4
// files, and sometimes an empty directory "gone" (used by the removed-directory case)
static void fs_make(void)
{
  char nm[64], w[16];
  int nd = (int)st_range(4), nf = (int)st_range(5);
  for (int k = 0; k < nd; k++)
  {
    fs_word(w, 1 + (int)st_range(9));
    sprintf(nm, "d%d%s", k, w);
    mkdir(nm, S_IRWXU);
    int ni = (int)st_range(3);
    for (int j = 0; j < ni; j++)
    {
      fs_word(w, 1 + (int)st_range(8));
      sprintf(nm, "d%d/i%d%s", k, j, w);
      fs_touch(nm);
    }
    if (st_range(2))
    {
      sprintf(nm, "d%d/s", k); mkdir(nm, S_IRWXU);
      sprintf(nm, "d%d/s/leaf", k); fs_touch(nm);
    }
  }
  for (int k = 0; k < nf; k++)
  {
    fs_word(w, 1 + (int)st_range(9));
    sprintf(nm, "f%d%s", k, w);
    fs_touch(nm);
  }
  if (st_range(3) == 0) mkdir("gone", S_IRWXU);
}

// removes path (a file or a directory tree, bounded depth); the directory itself too when self is set
static void fs_rm(const char *path, int depth, int self)
{
  struct stat sb;
  if (lstat(path, &sb) != 0) return;
  if (!S_ISDIR(sb.st_mode) || depth > 4)
  {
    unlink(path);
    return;
  }
  DIR *d = opendir(path);
  if (d)
  {
    struct dirent *de;
    while ((de = readdir(d)) != NULL)
    {
      if (!strcmp(de->d_name, ".") || !strcmp(de->d_name, "..")) continue;
      char p[300];
      sprintf(p, "%s/%s", path, de->d_name);
      fs_rm(p, depth + 1, 1);
    }
    closedir(d);
  }
  if (self) rmdir(path);
}

// the listing that file_picker would make of path: directories then files; returns the entry count
static int fs_list(const char *path)
{
  char p[300];
  char **files = NULL, **dirs = NULL;
  int tf = 0, td = 0, n = 0;
  strcpy(p, path);
  get_directory(p, files, tf, dirs, td);
  for (int i = 0; i < td && n < FS_MAXN; i++, n++)
  {
    strncpy(fs_nm[n], dirs[i], FS_NAME - 1); fs_nm[n][FS_NAME - 1] = 0; fs_isdir[n] = 1;
  }
  for (int i = 0; i < tf && n < FS_MAXN; i++, n++)
  {
    strncpy(fs_nm[n], files[i], FS_NAME - 1); fs_nm[n][FS_NAME - 1] = 0; fs_isdir[n] = 0;
  }
  for (int i = 0; i < tf; i++) jfree(files[i]);
  for (int i = 0; i < td; i++) jfree(dirs[i]);
  if (tf) jfree(files);
  if (td) jfree(dirs);
  return n;
}

static JCFont *fs_font(void)
{
  int tl = 6 + (int)st_range(4), th = 8 + (int)st_range(4);
  image *letters = new image((short)(tl * 32 - 1), (short)(th * 8 - 1));
  for (int y = 0; y < letters->height(); y++)
    for (int x = 0; x < letters->width(); x++)
      letters->putpixel((short)x, (short)y, st_range(3) == 0 ? 0 : 1 + st_range(255));
  JCFont *f = new JCFont(letters);
  delete letters;
  return f;
}

#define FS_SW 320
#define FS_SH 200

// Hash of the screen without the last line of each scroll arrow of the picker (picker y0: rows y0+12 and y0+81).
// scroller.c show_icon reads the byte after the 80-byte arrow bitmap in that line (undefined in C++; the scroller
// port, abuse-rs/src/ports/scroller.rs, documents it as not reproducible), so those two rows are not observed.
static unsigned char fs_hb[FS_SW * FS_SH];
static void fs_hash_scr(const char *tag, image *im, int y0)
{
  int n = 0;
  for (int y = 0; y < FS_SH; y++)
  {
    if (y == y0 + 12 || y == y0 + 81) continue;
    memcpy(fs_hb + n, im->scan_line((short)y), FS_SW);
    n += FS_SW;
  }
  st_bytes(tag, fs_hb, (unsigned)n);
}

ST_TEST(filesel)
{
  char top[512], base[512], cur[512], abs[600], rel[256], fname[16], prompt[32], def[32], text[300];
  if (!getcwd(top, sizeof(top))) return;
  fs_rm(FS_DIR, 0, 1);
  if (mkdir(FS_DIR, S_IRWXU) != 0 || chdir(FS_DIR) != 0) return;
  if (!getcwd(base, sizeof(base))) return;
  int blen = (int)strlen(base);

  palette *p = new palette(256);
  for (int i = 0; i < 256; i++) p->set(i, st_range(101), st_range(101), st_range(101));
  color_filter *cf = new color_filter(p);
  palette *old_pal = pal;
  color_filter *old_ct = color_table;
  pal = p;
  color_table = cf;

  JCFont *font = fs_font();
  image *big = new image((short)640, (short)480);
  window_manager *wm = new window_manager(big, p, 1 + (int)st_range(255), 1 + (int)st_range(255),
                                          1 + (int)st_range(255), font);
  window_manager *old_eh = eh;
  eh = wm;
  image *scr = new image((short)FS_SW, (short)FS_SH);
  big->clear(0);                      // the window manager's screen is not otherwise initialised

  for (int it = 0; it < 40; it++)
  {
    // a fresh tree in base (the cwd, which is restored after every operation)
    fs_rm(".", 0, 0);
    fs_make();
    strcpy(rel, "");
    int ok_id = 10 + (int)st_range(5), cancel_id = 20 + (int)st_range(5), fid = 30 + (int)st_range(5);
    fs_word(prompt, (int)st_range(20));
    fs_word(def, (int)st_range(20));
    strcpy(fname, "fsel");
    char ok_name[8], cancel_name[8];
    strcpy(ok_name, "OK");
    strcpy(cancel_name, "Cancel");

    jwindow *j = (jwindow *)file_dialog(wm, prompt, def, ok_id, ok_name, cancel_id, cancel_name, fname, fid);
    input_manager *inm = j->inm;
    ifield *txt = inm->get(fid);
    spicker *pk = (spicker *)txt->next->next->next;   // text field, OK, cancel, picker
    // file_picker passes 0 to the spicker ctor (its own id is 0; the field id is filename_id, kept in sid)
    st_out("fs.chain", (unsigned long)(pk->id == 0 && txt->id == fid && txt->next->id == ok_id &&
                                       txt->next->next->id == cancel_id));
    st_out("fs.iw", (unsigned long)pk->item_width(wm));
    st_out("fs.ih", (unsigned long)pk->item_height(wm));

    for (int op = 0; op < 8; op++)
    {
      sprintf(abs, "%s%s", base, rel);
      int n = fs_list(abs);
      int ntd = 0;
      for (int i = 0; i < n; i++) ntd += fs_isdir[i];
      st_out("fs.n", (unsigned long)n);
      int kind = (int)st_range(10);
      if (kind < 3)
      {
        // draw every row (directories and files), with random positions and active flags
        scr->clear(0);
        for (int num = 0; num < pk->total(); num++)
          pk->draw_item(wm, scr, (int)st_range(60), (int)st_range(40), num, (int)st_range(2));
        st_bytes("fs.draw", scr->scan_line(0), FS_SW * FS_SH);
        st_out("fs.total", (unsigned long)pk->total());
        continue;
      }
      if (n == 0) continue;
      int x = (int)st_range(n);
      int quirk = (kind == 9);
      if (quirk)
      {
        // a directory whose removal happens after the listing: chdir fails and cd becomes the process cwd
        int g = -1;
        for (int i = 0; i < ntd; i++) if (!strcmp(fs_nm[i], "gone")) g = i;
        if (g < 0 || rel[0]) continue;
        x = g;
        rmdir("gone");
      }
      else if (x < ntd && !strcmp(fs_nm[x], ".."))
      {
        if (rel[0] == 0) continue;     // never leave base: the parent directory is not ours
      }
      else if (x >= ntd && (blen + (int)strlen(rel) + 1 + (int)strlen(fs_nm[x])) > FS_MAXPATH)
        continue;                       // would hit the change_data realloc bug (input.c), see the header

      scr->clear(0);                    // note_selection paints only part of the screen: start from a known one
      pk->note_selection(wm, scr, inm, x);
      st_out("fs.sel", (unsigned long)x);
      st_out("fs.quirk", (unsigned long)quirk);
      st_out("fs.total_after", (unsigned long)pk->total());
      st_out("fs.sx", (unsigned long)pk->sx);
      if (!getcwd(cur, sizeof(cur))) cur[0] = 0;
      st_out("fs.cwd_kept", (unsigned long)!strcmp(cur, base));
      if (x >= ntd)
      {
        // the picked file name, relative to base (the text field keeps the path that cd gave)
        strcpy(text, txt->read());
        const char *t = text;
        if (!strncmp(t, base, blen)) t += blen;
        st_bytes("fs.text", t, (unsigned)strlen(t) + 1);
      }
      else
      {
        fs_hash_scr("fs.scr", scr, pk->y);
        if (!strcmp(fs_nm[x], ".")) { /* same directory */ }
        else if (!strcmp(fs_nm[x], ".."))
        {
          char *slash = strrchr(rel, '/');
          if (slash) *slash = 0;
        }
        else if (quirk) strcpy(rel, "");
        else
        {
          strcat(rel, "/");
          strcat(rel, fs_nm[x]);
        }
      }
    }
    wm->close_window(j);   // deletes the window, its fields and the picker (free_up)
    if (chdir(base) != 0) break;
  }

  eh = old_eh;
  pal = old_pal;
  color_table = old_ct;
  chdir(top);
  fs_rm(FS_DIR, 0, 1);
}
#endif
