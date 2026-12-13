//! imlib/include/jwindow.hpp: class input_manager (no virtuals; members are private in C++, read here
//! through the layout table in shim/common/layout_input_manager.cc).
use super::image::image;
use super::ifield::ifield;
use super::jwindow::jwindow;
use super::window_manager::window_manager;

#[repr(C)]
pub struct input_manager {
    pub screen: *mut image,
    pub first: *mut ifield,
    pub active: *mut ifield,
    pub grab: *mut ifield,
    pub wm: *mut window_manager,
    pub cur: *mut jwindow,
    pub no_selections_allowed: i32,
}

layout_check!(abuse_layout_input_manager, input_manager,
    [screen, first, active, grab, wm, cur, no_selections_allowed]);
