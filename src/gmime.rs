#![allow(
    non_upper_case_globals,
    non_camel_case_types,
    non_snake_case,
    dead_code
)]
#![allow(unsafe_op_in_unsafe_fn, clippy::all)]

mod ffi {
    include!(concat!(env!("OUT_DIR"), "/gmime.rs"));
}

use std::ffi::CStr;
use std::os::raw::{c_int, c_void};
use std::sync::Once;

static INIT: Once = Once::new();

unsafe fn is_a(obj: *mut ffi::InternetAddress, gtype: ffi::GType) -> bool {
    ffi::g_type_check_instance_is_a(obj as *mut ffi::GTypeInstance, gtype) != 0
}

unsafe fn collect(list: *mut ffi::InternetAddressList, out: &mut Vec<String>) {
    let len = ffi::internet_address_list_length(list);
    for i in 0..len {
        let ia = ffi::internet_address_list_get_address(list, i as c_int);
        if ia.is_null() {
            continue;
        }

        if is_a(ia, ffi::internet_address_mailbox_get_type()) {
            let addr =
                ffi::internet_address_mailbox_get_addr(ia as *mut ffi::InternetAddressMailbox);
            if !addr.is_null() {
                out.push(CStr::from_ptr(addr).to_string_lossy().into_owned());
            }
        } else if is_a(ia, ffi::internet_address_group_get_type()) {
            let members =
                ffi::internet_address_group_get_members(ia as *mut ffi::InternetAddressGroup);
            if !members.is_null() {
                collect(members, out);
            }
        }
    }
}

/// Parses an eMail and returns the addresses in its From: header.
/// Returns None if the eMail is malformed.
pub(crate) fn from_addresses(mail: &[u8]) -> Option<Vec<String>> {
    INIT.call_once(|| unsafe { ffi::g_mime_init() });

    unsafe {
        let stream =
            ffi::g_mime_stream_mem_new_with_buffer(mail.as_ptr() as *const _, mail.len() as _);
        let parser = ffi::g_mime_parser_new_with_stream(stream);
        let message = ffi::g_mime_parser_construct_message(parser, std::ptr::null_mut());

        let result = if message.is_null() {
            None
        } else {
            let mut out = Vec::new();
            let from = ffi::g_mime_message_get_from(message);
            if !from.is_null() {
                collect(from, &mut out);
            }
            ffi::g_object_unref(message as *mut c_void);
            Some(out)
        };

        ffi::g_object_unref(parser as *mut c_void);
        ffi::g_object_unref(stream as *mut c_void);

        result
    }
}
