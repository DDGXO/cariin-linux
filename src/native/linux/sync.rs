use std::ffi::c_int;

use crate::engine;
use crate::model::{ActiveSurface, SidebarMode, ToolSlot};

use super::ffi::{
    gdk_atom_intern, gtk_clipboard_get, gtk_clipboard_set_text, gtk_clipboard_store,
    gtk_stack_set_visible_child_name, gtk_widget_hide, gtk_widget_set_size_request,
    gtk_widget_show, webkit_find_controller_search, webkit_web_view_get_find_controller,
    webkit_web_view_go_back, webkit_web_view_go_forward, webkit_web_view_load_uri,
    webkit_web_view_reload,
};
use super::shell::{cstr, eval_js, NativeShell};

pub(super) fn sync_ui(shell: &mut NativeShell) {
    let json_state = engine::project_state_json(&shell.state);
    let script = format!("if (window.__cariinUpdate) window.__cariinUpdate({json_state});");
    eval_js(shell.sidebar_wv, &script);
    eval_js(shell.topbar_wv, &script);
    eval_js(shell.stage_wv, &script);
    eval_js(shell.toolslot_wv, &script);
    eval_js(shell.statusbar_wv, &script);

    unsafe {
        // Only touch widget visibility on change: show/hide churn on
        // every sync crashes media playback in the web process.
        let sidebar_mode = match shell.state.sidebar_mode {
            SidebarMode::Hidden => 0,
            SidebarMode::Compact => 1,
            SidebarMode::Expanded => 2,
        };
        if sidebar_mode != shell.last_sidebar_mode {
            shell.last_sidebar_mode = sidebar_mode;
            match shell.state.sidebar_mode {
                SidebarMode::Hidden => gtk_widget_hide(shell.sidebar_wv),
                SidebarMode::Compact => {
                    gtk_widget_set_size_request(shell.sidebar_wv, 64, -1);
                    gtk_widget_show(shell.sidebar_wv);
                }
                SidebarMode::Expanded => {
                    gtk_widget_set_size_request(shell.sidebar_wv, shell.state.sidebar_width as c_int, -1);
                    gtk_widget_show(shell.sidebar_wv);
                }
            }
        }

        let toolslot_visible = shell.state.tool_slot != ToolSlot::None;
        if toolslot_visible != shell.last_toolslot_visible {
            shell.last_toolslot_visible = toolslot_visible;
            if toolslot_visible {
                gtk_widget_set_size_request(shell.toolslot_wv, 340, -1);
                gtk_widget_show(shell.toolslot_wv);
            } else {
                gtk_widget_hide(shell.toolslot_wv);
            }
        }

        let active_url = shell.state.active_tab().map(|t| t.url.clone()).unwrap_or_else(|| "cariin://newtab".into());
        // The split view can hold a real page (the agent tab) while
        // the user's active tab is still the new tab page, so the
        // web stack must show in that case too.
        let split_real = shell
            .state
            .split_tab_id
            .as_ref()
            .and_then(|id| shell.state.tabs.iter().find(|t| &t.id == id))
            .is_some_and(|t| t.url != "cariin://newtab");
        let is_real_web = shell.state.active_surface == ActiveSurface::Web
            && (active_url != "cariin://newtab" || split_real);
        if is_real_web != shell.last_stack_web {
            shell.last_stack_web = is_real_web;
            let stack_name = if is_real_web { cstr("web") } else { cstr("internal") };
            gtk_stack_set_visible_child_name(shell.stack, stack_name.as_ptr());
        }

        let private_visible = shell.state.is_private();
        if private_visible != shell.last_private_visible {
            shell.last_private_visible = private_visible;
            if private_visible {
                gtk_widget_hide(shell.content_wv);
                gtk_widget_show(shell.private_wv);
            } else {
                gtk_widget_hide(shell.private_wv);
                gtk_widget_show(shell.content_wv);
            }
            // Force the primary pane visibility check below to run
            // again for the newly shown web view.
            shell.last_content_visible = true;
        }
        let active_wv = if private_visible { shell.private_wv } else { shell.content_wv };

        // Hide the blank primary pane when only the split (agent)
        // page is real, so the agent page gets the full width.
        let content_visible = active_url != "cariin://newtab" || !split_real;
        if content_visible != shell.last_content_visible {
            shell.last_content_visible = content_visible;
            if content_visible {
                gtk_widget_show(active_wv);
            } else {
                gtk_widget_hide(active_wv);
            }
        }

        // A nav_seq bump with the same URL must not reload: calling
        // load_uri again mid-load interrupts media loads and crashes
        // the web process (YouTube watch pages segfaulted the shell).
        if is_real_web && active_url != shell.last_loaded_url {
            shell.last_nav_seq = shell.state.nav_seq;
            shell.last_loaded_url = active_url.clone();
            let cu = cstr(&active_url);
            if std::env::var_os("CARIIN_DEBUG").is_some() { eprintln!("[dbg] load_uri {active_url}"); }
            webkit_web_view_load_uri(active_wv, cu.as_ptr());
        } else if !is_real_web {
            shell.last_nav_seq = shell.state.nav_seq;
        }

        if shell.state.reload_seq != shell.last_reload_seq {
            shell.last_reload_seq = shell.state.reload_seq;
            webkit_web_view_reload(active_wv);
        }
        if shell.state.back_seq != shell.last_back_seq {
            shell.last_back_seq = shell.state.back_seq;
            webkit_web_view_go_back(active_wv);
        }
        if shell.state.forward_seq != shell.last_forward_seq {
            shell.last_forward_seq = shell.state.forward_seq;
            webkit_web_view_go_forward(active_wv);
        }
        if shell.state.clipboard_seq != shell.last_clipboard_seq {
            shell.last_clipboard_seq = shell.state.clipboard_seq;
            let atom_name = cstr("CLIPBOARD");
            let atom = gdk_atom_intern(atom_name.as_ptr(), 0);
            let cb = gtk_clipboard_get(atom);
            if !cb.is_null() {
                let txt = cstr(&shell.state.clipboard_text);
                gtk_clipboard_set_text(cb, txt.as_ptr(), -1);
                gtk_clipboard_store(cb);
            }
        }

        if let Some(split_id) = &shell.state.split_tab_id {
            if let Some(st) = shell.state.tabs.iter().find(|t| &t.id == split_id) {
                if st.url != "cariin://newtab" {
                    // sync runs on every load event; only load the
                    // split view when its URL actually changed.
                    if shell.last_split_url != st.url {
                        shell.last_split_url = st.url.clone();
                        let cu = cstr(&st.url);
                        webkit_web_view_load_uri(shell.split_wv, cu.as_ptr());
                    }
                    if !shell.last_split_visible {
                        shell.last_split_visible = true;
                        gtk_widget_show(shell.split_wv);
                    }
                } else if shell.last_split_visible {
                    shell.last_split_visible = false;
                    gtk_widget_hide(shell.split_wv);
                }
            } else if shell.last_split_visible {
                shell.last_split_visible = false;
                gtk_widget_hide(shell.split_wv);
            }
        } else if shell.last_split_visible {
            shell.last_split_visible = false;
            gtk_widget_hide(shell.split_wv);
        }

        if shell.state.find_query != shell.last_find {
            shell.last_find = shell.state.find_query.clone();
            let fc = webkit_web_view_get_find_controller(active_wv);
            let q = cstr(&shell.last_find);
            webkit_find_controller_search(fc, q.as_ptr(), 1, 100);
        }
    }
}
