#ifdef HEADLESS
// nfclient (nfclient.c): nfs_file (a bFILE that reads through the file server or a local jFILE), open_nfs_file,
// set_file_server (both overloads) and remove_client. No file server is installed in the self-test (prot is
// NULL, checked and printed), so NF_open_file answers -2 and every file is local. The crc_manager branch is
// driven with a private net_crcs (remote crcs set to the local value, or not) and the global crc_man, which is
// emptied at the end. Covered: writes (local_only by mode), reads and seeks of random files, missing files,
// REGISTER names, "//server/" prefixes, the local/remote crc comparison and the failed crc lookups.
// Not covered (review only): every NF_* path (they need a live protocol), the "write to nfs file" exit and the
// "ooch read too much" message.
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "specs.hpp"
#include "netface.hpp"
#include "cache.hpp"
#include "crc.hpp"
#include "sock.hpp"

extern crc_manager *net_crcs;
extern net_protocol *prot;
bFILE *open_nfs_file(char *filename,char *mode);
int set_file_server(net_address *addr);
int set_file_server(char *name);
void remove_client(int client_number);
char *get_filename_prefix();

#define NFC_FILES 4
static const char *nfc_names[NFC_FILES]={"nfc_a.tmp","nfc_b.tmp","nfc_c.tmp","nfc_empty.tmp"};
static unsigned char nfc_buf[1024];
static unsigned char nfc_data[NFC_FILES][3000];
static int nfc_len[NFC_FILES];

// path of a test file as the file opener sees it (prefix as in get_filename_prefix())
// names starting with "//" are passed through unchanged (the server-prefix form)
static void nfc_path(char *buf,const char *name)
{
  if (name[0]=='/' && name[1]=='/') strcpy(buf,name);
  else sprintf(buf,"%s%s",get_filename_prefix() ? get_filename_prefix() : "",name);
}

static void nfc_write_all(const char *name,unsigned char *data,int n,char *mode)
{
  char p[600];
  nfc_path(p,name);
  bFILE *f=open_nfs_file(p,mode);
  if (n>0) st_out("nfc.write.ret",(unsigned long)(unsigned)f->write(data,n));
  delete f;
}

static void nfc_hash_file(const char *tag,const char *name)
{
  char p[600],key[80];
  FILE *fp;
  unsigned long n=0;
  nfc_path(p,name);
  fp=fopen(p,"rb");
  sprintf(key,"%s.disk",tag);
  if (!fp) { st_out(key,0xffffffffUL); return; }
  memset(nfc_buf,0,sizeof(nfc_buf));
  while (n<sizeof(nfc_buf) && !feof(fp))
  {
    size_t got=fread(nfc_buf+n,1,1,fp);
    if (got!=1) break;
    n++;
  }
  fclose(fp);
  st_out(key,n);
  st_bytes(key,nfc_buf,(unsigned)n);
}

// one read session: random reads (hashed), seeks, tells and the typed readers
static void nfc_session(const char *tag,const char *name,const char *mode)
{
  char p[600],key[96];
  nfc_path(p,name);
  bFILE *f=open_nfs_file(p,(char *)mode);
  int fo=f->open_failure();
  sprintf(key,"%s.open",tag);
  st_out(key,(unsigned long)fo);
  if (fo) { delete f; return; }
  long size=(long)f->file_size();
  sprintf(key,"%s.size",tag);
  st_out(key,(unsigned long)(unsigned)size);
  int ops=2+st_range(8);
  long consumed=0;     // bytes known to be consumed by sequential reads (no seek yet)
  int seeked=0;
  for (int i=0;i<ops;i++)
  {
    int k=st_range(7);
    if (k<=1)
    {
      int n=st_range(700);
      int r;
      memset(nfc_buf,0,sizeof(nfc_buf));
      r=f->read(nfc_buf,n);
      sprintf(key,"%s.read",tag);
      st_out(key,(unsigned long)(unsigned)r);
      if (r>0) st_bytes(key,nfc_buf,(unsigned)r);
      if (!seeked && r>0) consumed+=r;
    }
    else if (k==2)
    {
      long off=(long)st_range(4000)-200;
      int whence=(int)st_range(3);
      sprintf(key,"%s.seek",tag);
      seeked=1;
      st_out(key,(unsigned long)(unsigned)f->seek(off,whence));
    }
    else if (k==3)
    {
      sprintf(key,"%s.tell",tag);
      st_out(key,(unsigned long)(unsigned)f->tell());
    }
    else if (k==4 || k==5)
    {
      // typed readers only on a file position known from the sequential reads, with 4 bytes left: a short
      // read returns uninitialised stack in C++ (bFILE::read_*), and tell() is not trusted after a seek
      if (seeked || size-consumed<4) { sprintf(key,"%s.skip",tag); st_out(key,(unsigned long)seeked); }
      else if (k==4)
      {
        sprintf(key,"%s.typed",tag);
        st_out(key,(unsigned long)f->read_byte()*65536UL+(unsigned long)f->read_short());
        consumed+=3;
      }
      else
      {
        sprintf(key,"%s.long",tag);
        st_out(key,(unsigned long)f->read_long());
        consumed+=4;
      }
    }
  }
  delete f;
}

static void nfc_fill_inputs()
{
  for (int i=0;i<NFC_FILES;i++)
  {
    int n=(i==3) ? 0 : (int)st_range(3000)+1;
    nfc_len[i]=n;
    for (int j=0;j<n;j++) nfc_data[i][j]=(unsigned char)st_rand();
  }
}

ST_TEST(nfclient)
{
  char p[600],key[96];
  int i,k;
  crc_manager *saved_net_crcs=net_crcs;
  net_protocol *saved_prot=prot;

  st_seed(0x6e6663);
  st_out("nfc.prot_null",prot==NULL);
  st_out("nfc.net_crcs_null",net_crcs==NULL);
  net_crcs=NULL;

  // 1. local writes and reads, no crc manager (every open is local_only or a -2 fallback)
  nfc_fill_inputs();
  for (i=0;i<NFC_FILES;i++)
  {
    nfc_write_all(nfc_names[i],nfc_data[i],nfc_len[i],"wb");
    nfc_hash_file("nfc.w.disk",nfc_names[i]);
  }
  for (k=0;k<120;k++)
  {
    const char *names[6]={"nfc_a.tmp","nfc_b.tmp","nfc_c.tmp","nfc_empty.tmp","nfc_missing.tmp","nfc_register_none.tmp"};
    const char *modes[3]={"rb","r","rb"};
    sprintf(key,"nfc.rd%d",k%7);
    nfc_session(key,names[st_range(6)],modes[st_range(3)]);
  }

  // 2. writes: "w", "a" and "wb" set local_only; an appended file keeps the earlier bytes
  for (k=0;k<6;k++)
  {
    unsigned char extra[64];
    int n=(int)st_range(64)+1;
    for (i=0;i<n;i++) extra[i]=(unsigned char)st_rand();
    nfc_write_all("nfc_w.tmp",extra,n,(k&1) ? "ab" : "wb");
    nfc_hash_file("nfc.append",  "nfc_w.tmp");
  }
  nfc_write_all("nfc_w.tmp",nfc_data[0],nfc_len[0],"wb");
  nfc_session("nfc.wread","nfc_w.tmp","rb");

  // 3. crc manager present: remote crc equal to the local one (local_only), different, or absent
  net_crcs=new crc_manager();
  for (i=0;i<NFC_FILES;i++)
  {
    int fn;
    nfc_path(p,nfc_names[i]);
    fn=net_crcs->get_filenumber((char *)nfc_names[i]);
    if (i==0)
    {
      // matching crc: the file's own crc (computed through a jFILE, like nfs_file does)
      bFILE *fp=new jFILE(p,"rb");
      unsigned long c=crc_file(fp);
      delete fp;
      net_crcs->set_crc(fn,c);
    }
    else if (i==1) net_crcs->set_crc(fn,(unsigned long)st_rand());   // mismatch
    // i==2 and i==3: no remote crc (failed lookup)
  }
  for (k=0;k<80;k++)
  {
    const char *names[6]={"nfc_a.tmp","nfc_b.tmp","nfc_c.tmp","nfc_empty.tmp","nfc_missing.tmp","nfc_a.tmp"};
    int sel=(int)st_range(6);
    char q[700];
    if (sel==5) sprintf(q,"//srv/%s",nfc_names[0]);   // "//server/" prefix: the name after the second '/'
    else strcpy(q,names[sel]);
    sprintf(key,"nfc.crc%d",sel);
    nfc_session(key,q,"rb");
  }
  // remote crc matches the local crc of the same file: a bare name must be recognised as local
  nfc_session("nfc.crcmatch","nfc_a.tmp","rb");
  // crc_man was filled with the local crcs; a second pass uses the cached values
  for (k=0;k<20;k++) nfc_session("nfc.crc2",nfc_names[k%3],"rb");

  // 4. no file server: set_file_server returns 0 and does not touch its argument
  st_out("nfc.sfs.name",set_file_server((char *)"nosuchserver")==0);
  st_out("nfc.sfs.addr",set_file_server((net_address *)0x1000)==0);

  // 5. remove_client is empty
  for (k=0;k<8;k++) remove_client(st_rand());
  st_out("nfc.remove",1);

  // cleanup: drop the private crc manager and empty crc_man (nothing else in the tree depends on it)
  if (net_crcs) { net_crcs->clean_up(); delete net_crcs; }
  net_crcs=saved_net_crcs;
  crc_man.clean_up();
  prot=saved_prot;
  st_out("nfc.done",1);
}
#endif
