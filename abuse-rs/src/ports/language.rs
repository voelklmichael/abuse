//! abuse/src/language.c -- literal port of lang_string.
use core::ffi::{c_char, c_void};

extern "C" {
    static mut l_undefined: *mut c_void;
    #[link_name = "_Z11find_symbolPc"]
    fn find_symbol(symbol: *mut c_char) -> *mut c_void;
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(v: *mut c_void) -> *mut c_void;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(v: *mut c_void) -> *mut c_char;
}

/// `char *lang_string(char *symbol)`  // language.c:3
#[export_name = "_Z11lang_stringPc"]
pub unsafe extern "C" fn lang_string(symbol: *mut c_char) -> *mut c_char {
    let v = find_symbol(symbol);
    // DEFINEDP(x) is (x!=l_undefined) (lisp.hpp:25)
    if v.is_null() || symbol_value(v) == l_undefined {
        return b"Language symbol missing!\0".as_ptr() as *mut c_char;
    }
    lstring_value(symbol_value(v))
}
