use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=wrapper.h");

    let lib = pkg_config::Config::new()
        .atleast_version("3.0")
        .probe("gmime-3.0")
        .expect("gmime-3.0 not found via pkg-config");

    let mut builder = bindgen::Builder::default()
        .header("wrapper.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .allowlist_function("g_mime_init")
        .allowlist_function("g_mime_stream_mem_new_with_buffer")
        .allowlist_function("g_mime_parser_new_with_stream")
        .allowlist_function("g_mime_parser_construct_message")
        .allowlist_function("g_mime_message_get_from")
        .allowlist_function("g_object_unref")
        .allowlist_function("g_type_check_instance_is_a")
        .allowlist_function("internet_address_list_length")
        .allowlist_function("internet_address_list_get_address")
        .allowlist_function("internet_address_mailbox_get_type")
        .allowlist_function("internet_address_mailbox_get_addr")
        .allowlist_function("internet_address_group_get_type")
        .allowlist_function("internet_address_group_get_members");

    for path in &lib.include_paths {
        builder = builder.clang_arg(format!("-I{}", path.display()));
    }

    builder
        .generate()
        .expect("unable to generate gmime bindings")
        .write_to_file(PathBuf::from(env::var("OUT_DIR").unwrap()).join("gmime.rs"))
        .expect("unable to write gmime bindings");
}
