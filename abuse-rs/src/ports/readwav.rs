//! imlib/readwav.c -- literal port.
use crate::types::bfile::bFILE;

extern "C" {
    fn printf(fmt: *const u8, ...) -> i32;
    fn exit(code: i32) -> !;
    fn memcmp(a: *const u8, b: *const u8, n: u32) -> i32;
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, tag: *const u8) -> *mut u8;
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(filename: *mut u8, mode: *const u8) -> *mut bFILE;
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(f: *mut bFILE, buf: *mut u8, count: u32) -> i32;
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bfile_write(f: *mut bFILE, buf: *const u8, count: u32) -> i32;
    #[link_name = "_ZN5bFILE4seekEli"]
    fn bfile_seek(f: *mut bFILE, off: i32, whence: i32) -> i32;
    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn read_short(f: *mut bFILE) -> u16;
    #[link_name = "_ZN5bFILE9read_longEv"]
    fn read_long(f: *mut bFILE) -> u32;
    #[link_name = "_ZN5bFILE11write_shortEt"]
    fn write_short(f: *mut bFILE, x: u16);
    #[link_name = "_ZN5bFILE10write_longEm"]
    fn write_long(f: *mut bFILE, x: u32);
    fn abuse_bfile_open_failure(f: *mut bFILE) -> i32;
    fn abuse_bfile_delete(f: *mut bFILE);
}

const SEEK_CUR: i32 = 1;

#[repr(C)]
pub struct wav_chunk { id: [u8; 4], size: u32, typ: [u8; 4] }
#[repr(C)]
pub struct wav_tag { id: [u8; 4], size: u32 }
#[repr(C)]
pub struct wav_format { fmt_tag: u16, channels: u16, samplesps: u32, avg_bytesps: u32, align: u16 }
#[repr(C)]
pub struct pcm_wave { wf: wav_format, bitsps: u16 }
const _: () = assert!(core::mem::size_of::<wav_chunk>() == 12);
const _: () = assert!(core::mem::size_of::<wav_tag>() == 8);
const _: () = assert!(core::mem::size_of::<wav_format>() == 16);
const _: () = assert!(core::mem::size_of::<pcm_wave>() == 20);

// ERROR(x,st) failure path; __FILE__ is build dependent in C++ (text only differs)
unsafe fn error_fail(line: i32, st: &[u8]) -> ! {
    printf(b"Error on line %d of %s : %s\n\0".as_ptr(), line, b"original/imlib/readwav.c\0".as_ptr(), st.as_ptr());
    exit(1)
}

// readwav.c:30
#[export_name = "_Z10read_chunkR9wav_chunkP5bFILE"]
pub unsafe extern "C" fn read_chunk(chunk: *mut wav_chunk, fp: *mut bFILE) {
    bfile_read(fp, (*chunk).id.as_mut_ptr(), 4);
    (*chunk).size = read_long(fp);
    bfile_read(fp, (*chunk).typ.as_mut_ptr(), 4);
}

// readwav.c:37
#[export_name = "_Z8read_tagR7wav_tagP5bFILE"]
pub unsafe extern "C" fn read_tag(tag: *mut wav_tag, fp: *mut bFILE) {
    bfile_read(fp, (*tag).id.as_mut_ptr(), 4);
    (*tag).size = read_long(fp);
}

// readwav.c:43
#[export_name = "_Z15read_wav_formatR10wav_formatP5bFILE"]
pub unsafe extern "C" fn read_wav_format(fmt: *mut wav_format, fp: *mut bFILE) {
    (*fmt).fmt_tag = read_short(fp);
    (*fmt).channels = read_short(fp);
    (*fmt).samplesps = read_long(fp);
    (*fmt).avg_bytesps = read_long(fp);
    (*fmt).align = read_short(fp);
}

// readwav.c:53
#[export_name = "_Z8read_pcmR8pcm_waveP5bFILE"]
pub unsafe extern "C" fn read_pcm(pcm: *mut pcm_wave, fp: *mut bFILE) {
    read_wav_format(&mut (*pcm).wf, fp);
    (*pcm).bitsps = read_short(fp);
}

// readwav.c:62
#[export_name = "_Z9write_wavPcllPh"]
pub unsafe extern "C" fn write_wav(filename: *mut u8, sample_rate: i32, data_size: i32, data: *mut u8) {
    let fp = open_file(filename, b"wb\0".as_ptr());
    if abuse_bfile_open_failure(fp) != 0 {
        // C++ passes no argument for %s (preserved bug)
        printf(b"Unable to open %s for writing\n\0".as_ptr());
        abuse_bfile_delete(fp);
        exit(1);
    }

    bfile_write(fp, b"RIFF".as_ptr(), 4);
    write_long(fp, data_size.wrapping_add(36) as u32);
    bfile_write(fp, b"WAVE".as_ptr(), 4);

    bfile_write(fp, b"fmt ".as_ptr(), 4);
    write_long(fp, 16);

    write_short(fp, 1);
    write_short(fp, 1);
    write_long(fp, sample_rate as u32);
    write_long(fp, sample_rate as u32);
    write_short(fp, 1);
    write_short(fp, 8);

    bfile_write(fp, b"data".as_ptr(), 4);
    write_long(fp, data_size as u32);

    bfile_write(fp, data, data_size as u32);

    abuse_bfile_delete(fp);
}

// readwav.c:114
#[export_name = "_Z8read_wavPcRlS0_"]
pub unsafe extern "C" fn read_wav(filename: *mut u8, sample_rate: *mut i32, data_size: *mut i32) -> *mut u8 {
    let mut chunk: wav_chunk = core::mem::zeroed();
    let mut tag: wav_tag = core::mem::zeroed();
    let mut pcm: pcm_wave = core::mem::zeroed();

    let fp = open_file(filename, b"rb\0".as_ptr());
    if abuse_bfile_open_failure(fp) != 0 {
        abuse_bfile_delete(fp);
        return core::ptr::null_mut();
    }
    read_chunk(&mut chunk, fp);
    if memcmp(chunk.typ.as_ptr(), b"WAVE".as_ptr(), 4) != 0 {
        printf(b"Bad WAV file (chunk) %s\n\0".as_ptr(), filename);
        abuse_bfile_delete(fp);
        return core::ptr::null_mut();
    }

    read_tag(&mut tag, fp);
    if memcmp(tag.id.as_ptr(), b"fmt ".as_ptr(), 4) != 0 {
        printf(b"fmt tag missing, bad file (%s)\n\0".as_ptr(), filename);
        abuse_bfile_delete(fp);
        return core::ptr::null_mut();
    }

    read_pcm(&mut pcm, fp);

    bfile_seek(fp, tag.size.wrapping_sub(16) as i32, SEEK_CUR);

    read_tag(&mut tag, fp);

    if memcmp(tag.id.as_ptr(), b"data".as_ptr(), 4) != 0 {
        printf(b"Bad Wav file (tag), %s\n\0".as_ptr(), filename);
        abuse_bfile_delete(fp);
        return core::ptr::null_mut();
    }

    *data_size = tag.size as i32;
    let data = jmalloc(tag.size as i32, b"WAV data\0".as_ptr());
    if data.is_null() { error_fail(156, b"Malloc error\0"); }

    *sample_rate = pcm.wf.samplesps as i32;
    if bfile_read(fp, data, tag.size) as u32 != tag.size { error_fail(159, b"Premature end of file\0"); }
    if pcm.bitsps != 8 { error_fail(160, b"Only 8-bit samples supported\0"); }
    if pcm.wf.channels != 1 { error_fail(161, b"Only mono samples supported\0"); }
    if pcm.wf.align != 1 { error_fail(162, b"Bad block allignment\0"); }
    abuse_bfile_delete(fp);
    data
}
