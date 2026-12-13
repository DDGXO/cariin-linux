use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void};

pub(super) const GTK_ORIENTATION_HORIZONTAL: c_int = 0;
pub(super) const GTK_ORIENTATION_VERTICAL: c_int = 1;
pub(super) const WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION: c_int = 0;

extern "C" {
    pub(super) fn gtk_init(argc: *mut c_int, argv: *mut *mut *mut c_char);
    pub(super) fn gtk_window_new(window_type: c_int) -> *mut c_void;
    pub(super) fn gtk_window_set_title(window: *mut c_void, title: *const c_char);
    pub(super) fn gtk_window_set_default_size(window: *mut c_void, width: c_int, height: c_int);
    pub(super) fn gtk_box_new(orientation: c_int, spacing: c_int) -> *mut c_void;
    pub(super) fn gtk_box_pack_start(box_: *mut c_void, child: *mut c_void, expand: c_int, fill: c_int, padding: c_uint);
    pub(super) fn gtk_container_add(container: *mut c_void, widget: *mut c_void);
    pub(super) fn gtk_stack_new() -> *mut c_void;
    pub(super) fn gtk_stack_add_named(stack: *mut c_void, child: *mut c_void, name: *const c_char);
    pub(super) fn gtk_stack_set_visible_child_name(stack: *mut c_void, name: *const c_char);
    pub(super) fn gtk_widget_set_size_request(widget: *mut c_void, width: c_int, height: c_int);
    pub(super) fn gtk_widget_show_all(widget: *mut c_void);
    pub(super) fn gtk_widget_show(widget: *mut c_void);
    pub(super) fn gtk_widget_hide(widget: *mut c_void);
    pub(super) fn gtk_main();
    pub(super) fn gtk_main_quit();
    pub(super) fn gtk_widget_get_window(widget: *mut c_void) -> *mut c_void;
    pub(super) fn gtk_widget_get_scale_factor(widget: *mut c_void) -> c_int;
    pub(super) fn gtk_widget_event(widget: *mut c_void, event: *mut c_void) -> c_int;
    pub(super) fn gtk_widget_grab_focus(widget: *mut c_void);
    pub(super) fn gdk_display_get_default() -> *mut c_void;
    pub(super) fn gdk_display_get_default_seat(display: *mut c_void) -> *mut c_void;
    pub(super) fn gdk_seat_get_pointer(seat: *mut c_void) -> *mut c_void;
    pub(super) fn gdk_event_new(event_type: c_int) -> *mut c_void;
    pub(super) fn gdk_event_free(event: *mut c_void);
    pub(super) fn gdk_window_get_origin(window: *mut c_void, x: *mut c_int, y: *mut c_int) -> c_int;
    pub(super) fn gdk_atom_intern(atom_name: *const c_char, only_if_exists: c_int) -> *mut c_void;
    pub(super) fn gtk_clipboard_get(selection: *mut c_void) -> *mut c_void;
    pub(super) fn gtk_clipboard_set_text(clipboard: *mut c_void, text: *const c_char, len: c_int);
    pub(super) fn gtk_clipboard_store(clipboard: *mut c_void);

    pub(super) fn g_free(mem: *mut c_void);
    pub(super) fn g_object_unref(object: *mut c_void);
    pub(super) fn g_object_ref(object: *mut c_void) -> *mut c_void;
    pub(super) fn g_error_free(error: *mut c_void);
    pub(super) fn g_signal_connect_data(
        instance: *mut c_void,
        detailed_signal: *const c_char,
        c_handler: *const c_void,
        data: *mut c_void,
        destroy_data: *const c_void,
        connect_flags: c_int,
    ) -> c_ulong;
    pub(super) fn g_timeout_add(interval: c_uint, function: extern "C" fn(*mut c_void) -> c_int, data: *mut c_void) -> c_uint;

    pub(super) fn webkit_web_view_new() -> *mut c_void;
    pub(super) fn webkit_web_view_new_with_context(context: *mut c_void) -> *mut c_void;
    pub(super) fn webkit_web_context_new_ephemeral() -> *mut c_void;
    pub(super) fn webkit_web_view_load_uri(web_view: *mut c_void, uri: *const c_char);
    pub(super) fn webkit_web_view_load_html(web_view: *mut c_void, content: *const c_char, base_uri: *const c_char);
    pub(super) fn webkit_web_view_go_back(web_view: *mut c_void);
    pub(super) fn webkit_web_view_go_forward(web_view: *mut c_void);
    pub(super) fn webkit_web_view_reload(web_view: *mut c_void);
    pub(super) fn webkit_web_view_can_go_back(web_view: *mut c_void) -> c_int;
    pub(super) fn webkit_web_view_can_go_forward(web_view: *mut c_void) -> c_int;
    pub(super) fn webkit_web_view_get_uri(web_view: *mut c_void) -> *const c_char;
    pub(super) fn webkit_web_view_get_title(web_view: *mut c_void) -> *const c_char;
    pub(super) fn webkit_web_view_evaluate_javascript(
        web_view: *mut c_void,
        script: *const c_char,
        length: isize,
        world_name: *const c_char,
        source_uri: *const c_char,
        cancellable: *mut c_void,
        callback: *const c_void,
        user_data: *mut c_void,
    );
    pub(super) fn webkit_web_view_evaluate_javascript_finish(
        web_view: *mut c_void,
        result: *mut c_void,
        error: *mut *mut c_void,
    ) -> *mut c_void;
    pub(super) fn webkit_web_view_get_user_content_manager(web_view: *mut c_void) -> *mut c_void;
    pub(super) fn webkit_user_content_manager_register_script_message_handler(manager: *mut c_void, name: *const c_char) -> c_int;
    pub(super) fn webkit_web_view_get_settings(web_view: *mut c_void) -> *mut c_void;
    pub(super) fn webkit_settings_set_enable_mediasource(settings: *mut c_void, enabled: c_int);
    pub(super) fn webkit_settings_set_enable_media_stream(settings: *mut c_void, enabled: c_int);
    pub(super) fn webkit_settings_set_media_playback_requires_user_gesture(settings: *mut c_void, enabled: c_int);
    pub(super) fn webkit_web_view_get_find_controller(web_view: *mut c_void) -> *mut c_void;
    pub(super) fn webkit_find_controller_search(find_controller: *mut c_void, search_text: *const c_char, find_options: u32, max_match_count: u32);

    pub(super) fn webkit_policy_decision_ignore(decision: *mut c_void);
    pub(super) fn webkit_navigation_policy_decision_get_navigation_action(decision: *mut c_void) -> *mut c_void;
    pub(super) fn webkit_navigation_action_get_request(navigation: *mut c_void) -> *mut c_void;
    pub(super) fn webkit_uri_request_get_uri(request: *mut c_void) -> *const c_char;

    pub(super) fn webkit_javascript_result_get_js_value(js_result: *mut c_void) -> *mut c_void;
    pub(super) fn webkit_javascript_result_unref(js_result: *mut c_void);
    pub(super) fn jsc_value_to_string(value: *mut c_void) -> *mut c_char;

    pub(super) fn webkit_web_view_get_snapshot(
        web_view: *mut c_void,
        region: c_int,
        options: c_int,
        cancellable: *mut c_void,
        callback: *const c_void,
        user_data: *mut c_void,
    );
    pub(super) fn webkit_web_view_get_snapshot_finish(
        web_view: *mut c_void,
        result: *mut c_void,
        error: *mut *mut c_void,
    ) -> *mut c_void;

    pub(super) fn cairo_surface_write_to_png(surface: *mut c_void, filename: *const c_char) -> c_int;
    pub(super) fn cairo_image_surface_get_width(surface: *mut c_void) -> c_int;
    pub(super) fn cairo_image_surface_get_height(surface: *mut c_void) -> c_int;
    pub(super) fn cairo_surface_destroy(surface: *mut c_void);
}
