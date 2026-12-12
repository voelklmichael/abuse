//! imlib/include/tools.hpp: tail members of tool_picker (after the spicker base), reached via abuse_tools_tail().
#[repr(C)]
pub struct tool_picker_tail {
    pub map: *mut u8,       // filter*
    pub icons: *mut *mut u8, // visual_object**
    pub ids: *mut i32,
    pub total_icons: i32,
    pub iw: i32,
    pub ih: i32,
    pub old_pal: *mut u8, // palette*
}
layout_check!(abuse_layout_tool_picker, tool_picker_tail, [map, icons, ids, total_icons, iw, ih, old_pal]);
