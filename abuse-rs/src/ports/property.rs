//! property.c -- literal port. All property_manager members defined in property.c are exported here
//! (no C++ shim: no virtuals, and the ctors are inline in the header). The node class `property`
//! is private to property.c, so it is mirrored only in this file.
use crate::types::property_manager::property_manager;
use core::ffi::c_void;
use core::ptr::null_mut;

/// property.c:8  class property (no vptr). Field order and types as in the C++ class.
#[repr(C)]
struct Property {
    name: *mut u8,
    def_str: *mut u8,
    def_num: f64,
    next: *mut Property,
}

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Znwj"]
    fn operator_new(size: u32) -> *mut c_void;
    #[link_name = "_ZdlPv"]
    fn operator_delete(p: *mut c_void);
    #[link_name = "_Z9open_FILEPcS_"]
    fn open_FILE(filename: *mut u8, mode: *const u8) -> *mut c_void;
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(format: *const u8, ...);
    fn fprintf(fp: *mut c_void, format: *const u8, ...) -> i32;
    fn fclose(fp: *mut c_void) -> i32;
    fn feof(fp: *mut c_void) -> i32;
    fn fgets(buf: *mut u8, n: i32, fp: *mut c_void) -> *mut u8;
    fn sscanf(s: *const u8, format: *const u8, ...) -> i32;
    fn strcmp(a: *const u8, b: *const u8) -> i32;
    fn strcpy(dst: *mut u8, src: *const u8) -> *mut u8;
    fn strlen(s: *const u8) -> u32;
    fn exit(code: i32) -> !;
    static stderr: *mut c_void;
}

/// property.c:13  property(char *Name, double Def)  -- `new property(...)`; ctor inlined here.
unsafe fn property_new_num(name: *mut u8, def: f64) -> *mut Property {
    let p = operator_new(core::mem::size_of::<Property>() as u32) as *mut Property;
    (*p).name = strcpy(jmalloc(strlen(name) as i32 + 1, b"Property Name\0".as_ptr()) as *mut u8, name);
    (*p).def_num = def;
    (*p).def_str = null_mut();
    (*p).next = null_mut();
    p
}

/// property.c:20  property(char *Name, char *Def)  (def_num is left uninitialised, as in C++)
unsafe fn property_new_str(name: *mut u8, def: *mut u8) -> *mut Property {
    let p = operator_new(core::mem::size_of::<Property>() as u32) as *mut Property;
    (*p).name = strcpy(jmalloc(strlen(name) as i32 + 1, b"Property Name\0".as_ptr()) as *mut u8, name);
    (*p).def_str = strcpy(jmalloc(strlen(def) as i32 + 1, b"Property text\0".as_ptr()) as *mut u8, def);
    (*p).next = null_mut();
    p
}

/// property.c:26  void set(double x)
unsafe fn property_set_num(this: *mut Property, x: f64) {
    if !(*this).def_str.is_null() {
        jfree((*this).def_str as *mut c_void);
        (*this).def_str = null_mut();
    }
    (*this).def_num = x;
}

/// property.c:35  void set(char *x)
unsafe fn property_set_str(this: *mut Property, x: *mut u8) {
    if !(*this).def_str.is_null() {
        jfree((*this).def_str as *mut c_void);
        (*this).def_str = null_mut();
    }
    (*this).def_str = strcpy(jmalloc(strlen(x) as i32 + 1, b"Property text\0".as_ptr()) as *mut u8, x);
}

/// property.c:45  ~property()  followed by the `delete` operator call
unsafe fn property_delete(this: *mut Property) {
    if !(*this).def_str.is_null() {
        jfree((*this).def_str as *mut c_void);
    }
    jfree((*this).name as *mut c_void);
    operator_delete(this as *mut c_void);
}

/// property.c:54  property *property_manager::find(char *name)
#[export_name = "_ZN16property_manager4findEPc"]
pub unsafe extern "C" fn property_manager_find(this: *mut property_manager, name: *mut u8) -> *mut Property {
    let mut i = (*this).first as *mut Property;
    while !i.is_null() {
        if strcmp((*i).name, name) == 0 {
            return i;
        }
        i = (*i).next;
    }
    null_mut()
}

/// property.c:63  property_manager::~property_manager()  (D1 and D2 are aliases in the baseline)
#[export_name = "_ZN16property_managerD1Ev"]
pub unsafe extern "C" fn property_manager_dtor_d1(this: *mut property_manager) {
    while !(*this).first.is_null() {
        let i = (*this).first as *mut Property;
        (*this).first = (*i).next as *mut u8;
        property_delete(i);
    }
}

#[export_name = "_ZN16property_managerD2Ev"]
pub unsafe extern "C" fn property_manager_dtor_d2(this: *mut property_manager) {
    property_manager_dtor_d1(this);
}

/// property.c:73  double property_manager::get(char *name, double def)
#[export_name = "_ZN16property_manager3getEPcd"]
pub unsafe extern "C" fn property_manager_get_num(this: *mut property_manager, name: *mut u8, def: f64) -> f64 {
    let f = property_manager_find(this, name);
    if f.is_null() || !(*f).def_str.is_null() {
        def
    } else {
        (*f).def_num
    }
}

/// property.c:82  char *property_manager::get(char *name, char *def)
#[export_name = "_ZN16property_manager3getEPcS0_"]
pub unsafe extern "C" fn property_manager_get_str(this: *mut property_manager, name: *mut u8, def: *mut u8) -> *mut u8 {
    let f = property_manager_find(this, name);
    if f.is_null() || (*f).def_str.is_null() {
        def
    } else {
        (*f).def_str
    }
}

/// property.c:91  void property_manager::set(char *name, double def)
#[export_name = "_ZN16property_manager3setEPcd"]
pub unsafe extern "C" fn property_manager_set_num(this: *mut property_manager, name: *mut u8, def: f64) {
    let f = property_manager_find(this, name);
    if !f.is_null() {
        property_set_num(f, def);
    } else {
        let f = property_new_num(name, def);
        (*f).next = (*this).first as *mut Property;
        (*this).first = f as *mut u8;
    }
}

/// property.c:104  void property_manager::set(char *name, char *def)
#[export_name = "_ZN16property_manager3setEPcS0_"]
pub unsafe extern "C" fn property_manager_set_str(this: *mut property_manager, name: *mut u8, def: *mut u8) {
    let f = property_manager_find(this, name);
    if !f.is_null() {
        property_set_str(f, def);
    } else {
        let f = property_new_str(name, def);
        (*f).next = (*this).first as *mut Property;
        (*this).first = f as *mut u8;
    }
}

/// property.c:120  void property_manager::save(char *filename)
#[export_name = "_ZN16property_manager4saveEPc"]
pub unsafe extern "C" fn property_manager_save(this: *mut property_manager, filename: *mut u8) {
    let fp = open_FILE(filename, b"wb\0".as_ptr() as *mut u8);
    if fp.is_null() {
        dprintf(b"Error opening %s to save properties\n\0".as_ptr(), filename);
    } else {
        let mut i = (*this).first as *mut Property;
        while !i.is_null() {
            fprintf(fp, b"%s = \0".as_ptr(), (*i).name);
            if !(*i).def_str.is_null() {
                fprintf(fp, b"\"%s\"\n\0".as_ptr(), (*i).def_str);
            } else {
                fprintf(fp, b"%g\n\0".as_ptr(), (*i).def_num);
            }
            i = (*i).next;
        }
        fclose(fp);
    }
}

/// property.c:140  void property_manager::load(char *filename)
#[export_name = "_ZN16property_manager4loadEPc"]
pub unsafe extern "C" fn property_manager_load(this: *mut property_manager, filename: *mut u8) {
    let mut buf = [0u8; 100];
    let mut name = [0u8; 100];
    let mut str_ = [0u8; 100];
    let mut c1: *mut u8;
    let mut c2: *mut u8;
    let fp = open_FILE(filename, b"rb\0".as_ptr() as *mut u8);
    if !fp.is_null() {
        while feof(fp) == 0 {
            if !fgets(buf.as_mut_ptr(), 100, fp).is_null() {
                c1 = buf.as_mut_ptr();
                c2 = name.as_mut_ptr();
                while *c1 != 0 && *c1 != b'=' {
                    *c2 = *c1;
                    c1 = c1.add(1);
                    c2 = c2.add(1);
                }
                if *c1 == 0 {
                    fprintf(stderr, b"Missing = for property line %s in file %s\n\0".as_ptr(), buf.as_ptr(), filename);
                    exit(1);
                }
                *c2 = b' ';
                while *c2 == b' ' {
                    *c2 = 0;
                    c2 = c2.wrapping_sub(1); // as in C: may step before name (reads whatever is there)
                }
                c1 = c1.add(1);
                while *c1 == b' ' {
                    c1 = c1.add(1);
                }
                if *c1 == b'"' {
                    c1 = c1.add(1);
                    c2 = str_.as_mut_ptr();
                    while *c1 != 0 && *c1 != b'"' {
                        *c2 = *c1;
                        c1 = c1.add(1);
                        c2 = c2.add(1);
                    }
                    *c2 = 0;
                    if *c1 != b'"' {
                        fprintf(stderr, b"Missing \" for property name %s in file %s\n\0".as_ptr(), name.as_ptr(), filename);
                        exit(1);
                    }
                    property_manager_set_str(this, name.as_mut_ptr(), str_.as_mut_ptr());
                } else {
                    let mut x: f64 = 0.0;
                    if sscanf(c1, b"%lg\0".as_ptr(), &mut x as *mut f64) != 0 {
                        property_manager_set_num(this, name.as_mut_ptr(), x);
                    } else {
                        fprintf(stderr, b"Bad number/string for property name %s in file %s\n\0".as_ptr(), name.as_ptr(), filename);
                        exit(1);
                    }
                }
            }
        }
    }
}
