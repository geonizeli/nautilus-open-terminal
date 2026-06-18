// nautilus-open-terminal
//
// Rust and Arch Linux focused implementation based on the behavior and
// configuration model of nautilus-open-any-terminal:
// https://github.com/Stunkymonkey/nautilus-open-any-terminal
//
// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(non_camel_case_types)]

use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void, CStr, CString};
use std::mem;
use std::ptr;

type gboolean = c_int;
type gint = c_int;
type guint16 = u16;
type gsize = usize;
type GType = usize;
type GSpawnFlags = c_int;

const G_TYPE_OBJECT: GType = 20 << 2;
const G_SPAWN_SEARCH_PATH: GSpawnFlags = 1 << 2;
const G_SPAWN_STDOUT_TO_DEV_NULL: GSpawnFlags = 1 << 3;
const G_SPAWN_STDERR_TO_DEV_NULL: GSpawnFlags = 1 << 4;
const SCHEMA_ID: &str = "com.github.geonizeli.nautilus-open-terminal";
const DEFAULT_TERMINAL_ID: &str = "ghostty";

#[repr(C)]
struct GTypeClass {
    g_type: GType,
}

#[repr(C)]
struct GTypeInstance {
    g_class: *mut GTypeClass,
}

#[repr(C)]
struct GTypeInterface {
    g_type: GType,
    g_instance_type: GType,
}

#[repr(C)]
struct GObject {
    g_type_instance: GTypeInstance,
    ref_count: c_uint,
    qdata: *mut c_void,
}

#[repr(C)]
struct GObjectClass {
    g_type_class: GTypeClass,
    construct_properties: *mut c_void,
    constructor: *mut c_void,
    set_property: *mut c_void,
    get_property: *mut c_void,
    dispose: *mut c_void,
    finalize: *mut c_void,
    dispatch_properties_changed: *mut c_void,
    notify: *mut c_void,
    constructed: *mut c_void,
    flags: gsize,
    n_construct_properties: gsize,
    pspecs: *mut c_void,
    n_pspecs: gsize,
    pdummy: [*mut c_void; 3],
}

#[repr(C)]
struct GTypeInfo {
    class_size: guint16,
    base_init: *mut c_void,
    base_finalize: *mut c_void,
    class_init: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    class_finalize: *mut c_void,
    class_data: *const c_void,
    instance_size: guint16,
    n_preallocs: guint16,
    instance_init: *mut c_void,
    value_table: *const c_void,
}

#[repr(C)]
struct GInterfaceInfo {
    interface_init: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    interface_finalize: *mut c_void,
    interface_data: *mut c_void,
}

#[repr(C)]
struct GList {
    data: *mut c_void,
    next: *mut GList,
    prev: *mut GList,
}

#[repr(C)]
struct NautilusOpenTerminal {
    parent: GObject,
}

#[repr(C)]
struct NautilusMenuProviderInterface {
    g_iface: GTypeInterface,
    get_file_items:
        Option<unsafe extern "C" fn(*mut NautilusMenuProvider, *mut GList) -> *mut GList>,
    get_background_items: Option<
        unsafe extern "C" fn(*mut NautilusMenuProvider, *mut NautilusFileInfo) -> *mut GList,
    >,
}

enum NautilusMenuProvider {}
enum NautilusFileInfo {}
enum NautilusMenuItem {}
enum GFile {}
enum GFileInfo {}
enum GSettings {}
enum GSettingsSchemaSource {}
enum GSettingsSchema {}
pub enum GTypeModule {}
enum GClosure {}
enum GError {}
enum GUri {}

#[link(name = "glib-2.0")]
#[link(name = "gobject-2.0")]
#[link(name = "gio-2.0")]
#[link(name = "nautilus-extension")]
extern "C" {
    fn g_type_module_register_type(
        module: *mut GTypeModule,
        parent_type: GType,
        type_name: *const c_char,
        type_info: *const GTypeInfo,
        flags: c_uint,
    ) -> GType;
    fn g_type_module_add_interface(
        module: *mut GTypeModule,
        instance_type: GType,
        interface_type: GType,
        interface_info: *const GInterfaceInfo,
    );
    fn nautilus_menu_provider_get_type() -> GType;

    fn nautilus_menu_item_new(
        name: *const c_char,
        label: *const c_char,
        tip: *const c_char,
        icon: *const c_char,
    ) -> *mut NautilusMenuItem;

    fn nautilus_file_info_get_name(file_info: *mut NautilusFileInfo) -> *mut c_char;
    fn nautilus_file_info_get_uri(file_info: *mut NautilusFileInfo) -> *mut c_char;
    fn nautilus_file_info_get_uri_scheme(file_info: *mut NautilusFileInfo) -> *mut c_char;
    fn nautilus_file_info_is_directory(file_info: *mut NautilusFileInfo) -> gboolean;
    fn nautilus_file_info_get_location(file_info: *mut NautilusFileInfo) -> *mut GFile;

    fn g_list_append(list: *mut GList, data: *mut c_void) -> *mut GList;
    fn g_signal_connect_data(
        instance: *mut c_void,
        detailed_signal: *const c_char,
        c_handler: Option<unsafe extern "C" fn()>,
        data: *mut c_void,
        destroy_data: Option<unsafe extern "C" fn(*mut c_void, *mut GClosure)>,
        connect_flags: c_int,
    ) -> c_ulong;

    fn g_settings_schema_source_get_default() -> *mut GSettingsSchemaSource;
    fn g_settings_schema_source_lookup(
        source: *mut GSettingsSchemaSource,
        schema_id: *const c_char,
        recursive: gboolean,
    ) -> *mut GSettingsSchema;
    fn g_settings_schema_unref(schema: *mut GSettingsSchema);
    fn g_settings_new(schema_id: *const c_char) -> *mut GSettings;
    fn g_settings_get_string(settings: *mut GSettings, key: *const c_char) -> *mut c_char;
    fn g_settings_get_boolean(settings: *mut GSettings, key: *const c_char) -> gboolean;
    fn g_settings_get_enum(settings: *mut GSettings, key: *const c_char) -> gint;

    fn g_file_new_for_uri(uri: *const c_char) -> *mut GFile;
    fn g_file_get_path(file: *mut GFile) -> *mut c_char;
    fn g_file_query_info(
        file: *mut GFile,
        attributes: *const c_char,
        flags: c_int,
        cancellable: *mut c_void,
        error: *mut *mut GError,
    ) -> *mut GFileInfo;
    fn g_file_info_get_attribute_boolean(
        info: *mut GFileInfo,
        attribute: *const c_char,
    ) -> gboolean;

    fn g_filename_from_uri(
        uri: *const c_char,
        hostname: *mut *mut c_char,
        error: *mut *mut GError,
    ) -> *mut c_char;
    fn g_uri_parse(uri: *const c_char, flags: c_uint, error: *mut *mut GError) -> *mut GUri;
    fn g_uri_get_user(uri: *mut GUri) -> *const c_char;
    fn g_uri_get_host(uri: *mut GUri) -> *const c_char;
    fn g_uri_get_port(uri: *mut GUri) -> gint;
    fn g_uri_get_path(uri: *mut GUri) -> *const c_char;
    fn g_uri_unref(uri: *mut GUri);
    fn g_uri_unescape_string(escaped: *const c_char, illegal: *const c_char) -> *mut c_char;

    fn g_shell_quote(unquoted: *const c_char) -> *mut c_char;
    fn g_shell_parse_argv(
        command_line: *const c_char,
        argc: *mut gint,
        argv: *mut *mut *mut c_char,
        error: *mut *mut GError,
    ) -> gboolean;
    fn g_strfreev(str_array: *mut *mut c_char);
    fn g_find_program_in_path(program: *const c_char) -> *mut c_char;

    fn g_spawn_async(
        working_directory: *const c_char,
        argv: *mut *mut c_char,
        envp: *mut *mut c_char,
        flags: GSpawnFlags,
        child_setup: *mut c_void,
        user_data: *mut c_void,
        child_pid: *mut c_int,
        error: *mut *mut GError,
    ) -> gboolean;

    fn g_object_unref(object: *mut c_void);
    fn g_error_free(error: *mut GError);
    fn g_free(mem: *mut c_void);
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Action {
    OpenLocalDir,
    OpenRemoteDir,
    ExecuteLocal,
    ExecuteRemote,
}

struct Activation {
    action: Action,
    uri: String,
}

#[derive(Clone, Copy)]
struct Terminal {
    id: &'static str,
    workdir_args: &'static [&'static str],
    workdir_inline: bool,
    new_tab_args: &'static [&'static str],
    new_window_args: &'static [&'static str],
    command_args: &'static [&'static str],
    flatpak_package: Option<&'static str>,
}

#[derive(Debug)]
struct Settings {
    terminal: String,
    new_tab: bool,
    custom_local_command: String,
    custom_remote_command: String,
    flatpak: FlatpakMode,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FlatpakMode {
    Off,
    System,
    User,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            terminal: DEFAULT_TERMINAL_ID.to_string(),
            new_tab: false,
            custom_local_command: String::new(),
            custom_remote_command: String::new(),
            flatpak: FlatpakMode::Off,
        }
    }
}

impl Settings {
    unsafe fn load() -> Self {
        if !schema_exists() {
            return Self::default();
        }

        let schema = cstring(SCHEMA_ID);
        let settings = g_settings_new(schema.as_ptr());
        if settings.is_null() {
            return Self::default();
        }

        let loaded = Self {
            terminal: settings_string(settings, "terminal")
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_TERMINAL_ID.to_string()),
            new_tab: settings_bool(settings, "new-tab"),
            custom_local_command: settings_string(settings, "custom-local-command")
                .unwrap_or_default(),
            custom_remote_command: settings_string(settings, "custom-remote-command")
                .unwrap_or_default(),
            flatpak: match settings_enum(settings, "flatpak") {
                1 => FlatpakMode::System,
                2 => FlatpakMode::User,
                _ => FlatpakMode::Off,
            },
        };
        g_object_unref(settings.cast());
        loaded
    }
}

const EMPTY: &[&str] = &[];
const DASH_E: &[&str] = &["-e"];
const DOUBLE_DASH: &[&str] = &["--"];
const BLACKBOX_WORKDIR: &[&str] = &["--working-directory"];
const BLACKBOX_COMMAND: &[&str] = &["-c"];
const GHOSTTY_WORKDIR: &[&str] = &["--working-directory"];
const GNOME_TAB: &[&str] = &["--tab"];
const KGX_TAB: &[&str] = &["--tab"];
const KONSOLE_TAB: &[&str] = &["--new-tab"];
const PTYXIS_WORKDIR: &[&str] = &["-d"];
const PTYXIS_TAB: &[&str] = &["--tab"];
const PTYXIS_WINDOW: &[&str] = &["--new-window"];
const TERMINATOR_TAB: &[&str] = &["--new-tab"];
const WEZTERM_WORKDIR: &[&str] = &["--cwd"];
const WEZTERM_TAB: &[&str] = &["start", "--new-tab"];
const WEZTERM_WINDOW: &[&str] = &["start"];
const XFCE_TAB: &[&str] = &["--tab"];

fn terminal_by_id(id: &str) -> Option<Terminal> {
    let terminal = match id {
        "alacritty" => Terminal::new("alacritty", "Alacritty"),
        "blackbox" => Terminal {
            id: "blackbox",
            workdir_args: BLACKBOX_WORKDIR,
            command_args: BLACKBOX_COMMAND,
            flatpak_package: Some("com.raggesilver.BlackBox"),
            ..Terminal::new("blackbox", "Black Box")
        },
        "foot" => Terminal::new("foot", "Foot"),
        "footclient" => Terminal::new("footclient", "FootClient"),
        "ghostty" => Terminal {
            id: "ghostty",
            workdir_args: GHOSTTY_WORKDIR,
            workdir_inline: true,
            ..Terminal::new("ghostty", "Ghostty")
        },
        "gnome-terminal" => Terminal {
            id: "gnome-terminal",
            new_tab_args: GNOME_TAB,
            command_args: DOUBLE_DASH,
            ..Terminal::new("gnome-terminal", "Terminal")
        },
        "kgx" => Terminal {
            id: "kgx",
            new_tab_args: KGX_TAB,
            ..Terminal::new("kgx", "Console")
        },
        "kitty" => Terminal::new("kitty", "Kitty"),
        "konsole" => Terminal {
            id: "konsole",
            new_tab_args: KONSOLE_TAB,
            ..Terminal::new("konsole", "Konsole")
        },
        "ptyxis" => Terminal {
            id: "ptyxis",
            workdir_args: PTYXIS_WORKDIR,
            new_tab_args: PTYXIS_TAB,
            new_window_args: PTYXIS_WINDOW,
            command_args: DOUBLE_DASH,
            flatpak_package: Some("app.devsuite.Ptyxis"),
            ..Terminal::new("ptyxis", "Ptyxis")
        },
        "terminator" => Terminal {
            id: "terminator",
            new_tab_args: TERMINATOR_TAB,
            ..Terminal::new("terminator", "Terminator")
        },
        "tilix" => Terminal {
            id: "tilix",
            flatpak_package: Some("com.gexperts.Tilix"),
            ..Terminal::new("tilix", "Tilix")
        },
        "wezterm" => Terminal {
            id: "wezterm",
            workdir_args: WEZTERM_WORKDIR,
            new_tab_args: WEZTERM_TAB,
            new_window_args: WEZTERM_WINDOW,
            flatpak_package: Some("org.wezfurlong.wezterm"),
            ..Terminal::new("wezterm", "WezTerm")
        },
        "xfce4-terminal" => Terminal {
            id: "xfce4-terminal",
            new_tab_args: XFCE_TAB,
            ..Terminal::new("xfce4-terminal", "Xfce Terminal")
        },
        "xterm" => Terminal::new("xterm", "XTerm"),
        "custom" => Terminal {
            id: "custom",
            command_args: EMPTY,
            ..Terminal::new("custom", "Terminal")
        },
        _ => return None,
    };
    Some(terminal)
}

impl Terminal {
    const fn new(id: &'static str, _name: &'static str) -> Self {
        Self {
            id,
            workdir_args: EMPTY,
            workdir_inline: false,
            new_tab_args: EMPTY,
            new_window_args: EMPTY,
            command_args: DASH_E,
            flatpak_package: None,
        }
    }
}

static mut EXTENSION_TYPE: GType = 0;
static mut EXTENSION_TYPES: [GType; 1] = [0];

#[no_mangle]
pub unsafe extern "C" fn nautilus_module_initialize(module: *mut GTypeModule) {
    let type_name = cstring("NautilusOpenTerminalExtension");
    let type_info = GTypeInfo {
        class_size: mem::size_of::<GObjectClass>() as guint16,
        base_init: ptr::null_mut(),
        base_finalize: ptr::null_mut(),
        class_init: None,
        class_finalize: ptr::null_mut(),
        class_data: ptr::null(),
        instance_size: mem::size_of::<NautilusOpenTerminal>() as guint16,
        n_preallocs: 0,
        instance_init: ptr::null_mut(),
        value_table: ptr::null(),
    };

    EXTENSION_TYPE =
        g_type_module_register_type(module, G_TYPE_OBJECT, type_name.as_ptr(), &type_info, 0);

    let interface_info = GInterfaceInfo {
        interface_init: Some(menu_provider_interface_init),
        interface_finalize: ptr::null_mut(),
        interface_data: ptr::null_mut(),
    };
    g_type_module_add_interface(
        module,
        EXTENSION_TYPE,
        nautilus_menu_provider_get_type(),
        &interface_info,
    );
    EXTENSION_TYPES = [EXTENSION_TYPE];
}

#[no_mangle]
pub unsafe extern "C" fn nautilus_module_shutdown() {}

#[no_mangle]
pub unsafe extern "C" fn nautilus_module_list_types(
    types: *mut *const GType,
    num_types: *mut c_int,
) {
    if !types.is_null() {
        *types = ptr::addr_of!(EXTENSION_TYPES).cast::<GType>();
    }
    if !num_types.is_null() {
        *num_types = 1;
    }
}

unsafe extern "C" fn menu_provider_interface_init(iface: *mut c_void, _data: *mut c_void) {
    let iface = iface.cast::<NautilusMenuProviderInterface>();
    (*iface).get_file_items = Some(get_file_items);
    (*iface).get_background_items = Some(get_background_items);
}

unsafe extern "C" fn get_file_items(
    _provider: *mut NautilusMenuProvider,
    files: *mut GList,
) -> *mut GList {
    if files.is_null() || !(*files).next.is_null() {
        return ptr::null_mut();
    }

    let file = (*files).data.cast::<NautilusFileInfo>();
    if file.is_null() {
        return ptr::null_mut();
    }

    if nautilus_file_info_is_directory(file) != 0 {
        return directory_items(file, true);
    }

    if file_is_executable(file) {
        return executable_items(file);
    }

    ptr::null_mut()
}

unsafe extern "C" fn get_background_items(
    _provider: *mut NautilusMenuProvider,
    folder: *mut NautilusFileInfo,
) -> *mut GList {
    if folder.is_null() {
        return ptr::null_mut();
    }
    directory_items(folder, false)
}

unsafe fn directory_items(file: *mut NautilusFileInfo, foreground: bool) -> *mut GList {
    let uri = take_glib_string(nautilus_file_info_get_uri(file)).unwrap_or_default();
    if uri.is_empty() {
        return ptr::null_mut();
    }

    let name = take_glib_string(nautilus_file_info_get_name(file)).unwrap_or_default();
    let remote = file_is_remote(file);
    let mut items = ptr::null_mut();

    if remote {
        let label = if foreground {
            "Open in Remote Terminal".to_string()
        } else {
            "Open Remote Terminal Here".to_string()
        };
        let tip = if foreground {
            format!("Open Remote Terminal in {name}")
        } else {
            "Open Remote Terminal in This Directory".to_string()
        };
        items = append_menu_item(
            items,
            "open_remote_directory",
            &label,
            &tip,
            Action::OpenRemoteDir,
            &uri,
        );
    }

    let label = if foreground {
        "Open in Terminal".to_string()
    } else {
        "Open Terminal Here".to_string()
    };
    let tip = if foreground {
        format!("Open Terminal in {name}")
    } else {
        "Open Terminal in This Directory".to_string()
    };
    append_menu_item(
        items,
        "open_local_directory",
        &label,
        &tip,
        Action::OpenLocalDir,
        &uri,
    )
}

unsafe fn executable_items(file: *mut NautilusFileInfo) -> *mut GList {
    let uri = take_glib_string(nautilus_file_info_get_uri(file)).unwrap_or_default();
    let name = take_glib_string(nautilus_file_info_get_name(file)).unwrap_or_default();
    if uri.is_empty() {
        return ptr::null_mut();
    }

    let remote = file_is_remote(file);
    let action = if remote {
        Action::ExecuteRemote
    } else {
        Action::ExecuteLocal
    };
    let label = if remote {
        "Execute in Remote Terminal".to_string()
    } else {
        "Execute in Terminal".to_string()
    };
    let tip = if remote {
        format!("Execute {name} in Terminal via SSH")
    } else {
        format!("Execute {name} in Terminal")
    };
    append_menu_item(ptr::null_mut(), "execute_file", &label, &tip, action, &uri)
}

unsafe fn append_menu_item(
    list: *mut GList,
    id: &str,
    label: &str,
    tip: &str,
    action: Action,
    uri: &str,
) -> *mut GList {
    let name = cstring(&format!("NautilusOpenTerminal::{id}"));
    let label = cstring(label);
    let tip = cstring(tip);
    let item = nautilus_menu_item_new(name.as_ptr(), label.as_ptr(), tip.as_ptr(), ptr::null());
    if item.is_null() {
        return list;
    }

    let signal = cstring("activate");
    let activation = Box::new(Activation {
        action,
        uri: uri.to_string(),
    });
    let handler: Option<unsafe extern "C" fn()> = Some(mem::transmute(
        on_menu_item_activate as unsafe extern "C" fn(*mut NautilusMenuItem, *mut c_void),
    ));
    g_signal_connect_data(
        item.cast(),
        signal.as_ptr(),
        handler,
        Box::into_raw(activation).cast(),
        Some(drop_activation),
        0,
    );

    g_list_append(list, item.cast())
}

unsafe extern "C" fn on_menu_item_activate(_item: *mut NautilusMenuItem, data: *mut c_void) {
    if data.is_null() {
        return;
    }
    let activation = &*(data.cast::<Activation>());
    match activation.action {
        Action::OpenLocalDir => open_local_terminal_in_uri(&activation.uri),
        Action::OpenRemoteDir => open_remote_terminal_in_uri(&activation.uri),
        Action::ExecuteLocal => execute_local_file_in_uri(&activation.uri),
        Action::ExecuteRemote => execute_remote_file_in_uri(&activation.uri),
    }
}

unsafe extern "C" fn drop_activation(data: *mut c_void, _closure: *mut GClosure) {
    if !data.is_null() {
        drop(Box::from_raw(data.cast::<Activation>()));
    }
}

fn open_local_terminal_in_uri(uri: &str) {
    let settings = unsafe { Settings::load() };
    let terminal = select_terminal(&settings);

    if uri.starts_with("admin:") {
        if let Some(path) = uri_path(uri) {
            run_command_in_terminal(
                &["sudo".to_string(), "-s".to_string()],
                Some(&path),
                &settings,
                &terminal,
            );
        }
        return;
    }

    let path = if is_remote_uri(uri) {
        gvfs_path_from_uri(uri)
    } else {
        filename_from_uri(uri).or_else(|| uri_path(uri))
    };

    if let Some(path) = path {
        if terminal.id == "custom" {
            spawn_custom(
                &settings.custom_local_command,
                &[path.as_str()],
                Some(&path),
            );
        } else {
            let mut cmd = base_terminal_command(&settings, &terminal);
            append_workdir_args(&mut cmd, &path, &terminal);
            spawn(&cmd, Some(&path));
        }
    }
}

fn open_remote_terminal_in_uri(uri: &str) {
    if let Some(cmd) = ssh_command_from_uri(uri, true) {
        let settings = unsafe { Settings::load() };
        let terminal = select_terminal(&settings);
        run_command_in_terminal(&cmd, None, &settings, &terminal);
    }
}

fn execute_local_file_in_uri(uri: &str) {
    let Some(path) = filename_from_uri(uri).or_else(|| uri_path(uri)) else {
        return;
    };
    let settings = unsafe { Settings::load() };
    let terminal = select_terminal(&settings);

    if uri.starts_with("admin:") {
        run_command_in_terminal(&["sudo".to_string(), path], None, &settings, &terminal);
    } else {
        run_command_in_terminal(&[path], None, &settings, &terminal);
    }
}

fn execute_remote_file_in_uri(uri: &str) {
    if let Some(cmd) = ssh_command_from_uri(uri, false) {
        let settings = unsafe { Settings::load() };
        let terminal = select_terminal(&settings);
        run_command_in_terminal(&cmd, None, &settings, &terminal);
    }
}

fn run_command_in_terminal(
    command: &[String],
    cwd: Option<&str>,
    settings: &Settings,
    terminal: &Terminal,
) {
    if terminal.id == "custom" {
        let command_refs = command.iter().map(String::as_str).collect::<Vec<_>>();
        spawn_custom(&settings.custom_remote_command, &command_refs, cwd);
        return;
    }

    let mut cmd = base_terminal_command(settings, terminal);
    if let Some(cwd) = cwd {
        append_workdir_args(&mut cmd, cwd, terminal);
    }
    cmd.extend(terminal.command_args.iter().map(|arg| (*arg).to_string()));
    cmd.extend(command.iter().cloned());
    spawn(&cmd, cwd);
}

fn base_terminal_command(settings: &Settings, terminal: &Terminal) -> Vec<String> {
    let mut cmd = if settings.flatpak != FlatpakMode::Off {
        if let Some(package) = terminal.flatpak_package {
            let mode = match settings.flatpak {
                FlatpakMode::System => "--system",
                FlatpakMode::User => "--user",
                FlatpakMode::Off => unreachable!(),
            };
            vec![
                "flatpak".to_string(),
                "run".to_string(),
                mode.to_string(),
                package.to_string(),
            ]
        } else {
            vec![terminal.id.to_string()]
        }
    } else {
        vec![terminal.id.to_string()]
    };

    if settings.new_tab && !terminal.new_tab_args.is_empty() {
        cmd.extend(terminal.new_tab_args.iter().map(|arg| (*arg).to_string()));
    } else if !terminal.new_window_args.is_empty() {
        cmd.extend(
            terminal
                .new_window_args
                .iter()
                .map(|arg| (*arg).to_string()),
        );
    }

    cmd
}

fn append_workdir_args(cmd: &mut Vec<String>, path: &str, terminal: &Terminal) {
    if terminal.workdir_args.is_empty() {
        return;
    }
    if terminal.workdir_inline {
        cmd.extend(
            terminal
                .workdir_args
                .iter()
                .map(|arg| format!("{arg}={path}")),
        );
    } else {
        cmd.extend(terminal.workdir_args.iter().map(|arg| (*arg).to_string()));
        cmd.push(path.to_string());
    }
}

fn spawn_custom(command_template: &str, data: &[&str], cwd: Option<&str>) {
    if command_template.trim().is_empty() {
        eprintln!("nautilus-open-terminal: custom command is empty");
        return;
    }
    let replacement = shell_join(data);
    let command = command_template.replace("%s", &replacement);
    if let Some(argv) = shell_parse(&command) {
        spawn(&argv, cwd);
    }
}

fn spawn(argv: &[String], cwd: Option<&str>) {
    if argv.is_empty() {
        return;
    }

    let c_argv = argv.iter().map(|arg| cstring(arg)).collect::<Vec<_>>();
    let mut ptrs = c_argv
        .iter()
        .map(|arg| arg.as_ptr().cast_mut())
        .collect::<Vec<_>>();
    ptrs.push(ptr::null_mut());

    let cwd_c = cwd.map(cstring);
    let cwd_ptr = cwd_c.as_ref().map_or(ptr::null(), |cwd| cwd.as_ptr());
    let mut error = ptr::null_mut();
    let ok = unsafe {
        g_spawn_async(
            cwd_ptr,
            ptrs.as_mut_ptr(),
            ptr::null_mut(),
            G_SPAWN_SEARCH_PATH | G_SPAWN_STDOUT_TO_DEV_NULL | G_SPAWN_STDERR_TO_DEV_NULL,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            &mut error,
        )
    };
    if ok == 0 {
        eprintln!("nautilus-open-terminal: failed to spawn {}", argv[0]);
        unsafe {
            if !error.is_null() {
                g_error_free(error);
            }
        }
    }
}

fn shell_parse(command: &str) -> Option<Vec<String>> {
    let command = cstring(command);
    let mut argc = 0;
    let mut argv = ptr::null_mut();
    let mut error = ptr::null_mut();
    let ok = unsafe { g_shell_parse_argv(command.as_ptr(), &mut argc, &mut argv, &mut error) };
    if ok == 0 {
        eprintln!("nautilus-open-terminal: could not parse custom command");
        unsafe {
            if !error.is_null() {
                g_error_free(error);
            }
        }
        return None;
    }

    let mut result = Vec::new();
    for idx in 0..argc {
        let ptr = unsafe { *argv.add(idx as usize) };
        if !ptr.is_null() {
            result.push(
                unsafe { CStr::from_ptr(ptr) }
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
    unsafe { g_strfreev(argv) };
    Some(result)
}

fn shell_join(values: &[&str]) -> String {
    values
        .iter()
        .map(|value| {
            let value = cstring(value);
            let quoted = unsafe { g_shell_quote(value.as_ptr()) };
            unsafe { take_glib_string(quoted) }.unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn ssh_command_from_uri(uri: &str, directory: bool) -> Option<Vec<String>> {
    let parsed = ParsedUri::parse(uri)?;
    let host = parsed.host?;
    let mut cmd = vec!["ssh".to_string(), "-t".to_string()];
    if let Some(user) = parsed.user {
        cmd.push(format!("{user}@{host}"));
    } else {
        cmd.push(host);
    }
    if let Some(port) = parsed.port {
        cmd.push("-p".to_string());
        cmd.push(port.to_string());
    }

    let path = shell_quote(&parsed.path.unwrap_or_else(|| "/".to_string()));
    if directory {
        cmd.extend([
            "cd".to_string(),
            path,
            ";".to_string(),
            "exec".to_string(),
            "${SHELL:-/bin/sh}".to_string(),
            "-l".to_string(),
        ]);
    } else {
        cmd.extend(["exec".to_string(), path]);
    }
    Some(cmd)
}

struct ParsedUri {
    user: Option<String>,
    host: Option<String>,
    port: Option<i32>,
    path: Option<String>,
}

impl ParsedUri {
    fn parse(uri: &str) -> Option<Self> {
        let uri_c = cstring(uri);
        let mut error = ptr::null_mut();
        let parsed = unsafe { g_uri_parse(uri_c.as_ptr(), 0, &mut error) };
        if parsed.is_null() {
            unsafe {
                if !error.is_null() {
                    g_error_free(error);
                }
            }
            return None;
        }

        let user = unsafe { borrowed_string(g_uri_get_user(parsed)) };
        let host = unsafe { borrowed_string(g_uri_get_host(parsed)) };
        let path =
            unsafe { borrowed_string(g_uri_get_path(parsed)) }.and_then(|path| uri_unescape(&path));
        let port = unsafe { g_uri_get_port(parsed) };
        unsafe { g_uri_unref(parsed) };

        Some(Self {
            user,
            host,
            port: (port >= 0).then_some(port),
            path,
        })
    }
}

fn filename_from_uri(uri: &str) -> Option<String> {
    let uri = cstring(uri);
    let mut error = ptr::null_mut();
    let path = unsafe { g_filename_from_uri(uri.as_ptr(), ptr::null_mut(), &mut error) };
    if path.is_null() {
        unsafe {
            if !error.is_null() {
                g_error_free(error);
            }
        }
        return None;
    }
    unsafe { take_glib_string(path) }
}

fn gvfs_path_from_uri(uri: &str) -> Option<String> {
    let uri = cstring(uri);
    let file = unsafe { g_file_new_for_uri(uri.as_ptr()) };
    if file.is_null() {
        return None;
    }
    let path = unsafe { g_file_get_path(file) };
    unsafe { g_object_unref(file.cast()) };
    unsafe { take_glib_string(path) }
}

fn uri_path(uri: &str) -> Option<String> {
    ParsedUri::parse(uri).and_then(|parsed| parsed.path)
}

fn uri_unescape(value: &str) -> Option<String> {
    let value = cstring(value);
    let unescaped = unsafe { g_uri_unescape_string(value.as_ptr(), ptr::null()) };
    unsafe { take_glib_string(unescaped) }
}

fn shell_quote(value: &str) -> String {
    let value = cstring(value);
    let quoted = unsafe { g_shell_quote(value.as_ptr()) };
    unsafe { take_glib_string(quoted) }.unwrap_or_default()
}

unsafe fn file_is_remote(file: *mut NautilusFileInfo) -> bool {
    let scheme = take_glib_string(nautilus_file_info_get_uri_scheme(file)).unwrap_or_default();
    matches!(scheme.as_str(), "ftp" | "sftp")
}

fn is_remote_uri(uri: &str) -> bool {
    uri.starts_with("ftp:") || uri.starts_with("sftp:")
}

unsafe fn file_is_executable(file_info: *mut NautilusFileInfo) -> bool {
    let file = nautilus_file_info_get_location(file_info);
    if file.is_null() {
        return false;
    }

    let attrs = cstring("access::can-execute");
    let mut error = ptr::null_mut();
    let info = g_file_query_info(file, attrs.as_ptr(), 0, ptr::null_mut(), &mut error);
    g_object_unref(file.cast());

    if info.is_null() {
        if !error.is_null() {
            g_error_free(error);
        }
        return false;
    }

    let attr = cstring("access::can-execute");
    let executable = g_file_info_get_attribute_boolean(info, attr.as_ptr()) != 0;
    g_object_unref(info.cast());
    executable
}

unsafe fn schema_exists() -> bool {
    let source = g_settings_schema_source_get_default();
    if source.is_null() {
        return false;
    }
    let schema_id = cstring(SCHEMA_ID);
    let schema = g_settings_schema_source_lookup(source, schema_id.as_ptr(), 1);
    if schema.is_null() {
        return false;
    }
    g_settings_schema_unref(schema);
    true
}

unsafe fn settings_string(settings: *mut GSettings, key: &str) -> Option<String> {
    let key = cstring(key);
    take_glib_string(g_settings_get_string(settings, key.as_ptr()))
}

unsafe fn settings_bool(settings: *mut GSettings, key: &str) -> bool {
    let key = cstring(key);
    g_settings_get_boolean(settings, key.as_ptr()) != 0
}

unsafe fn settings_enum(settings: *mut GSettings, key: &str) -> i32 {
    let key = cstring(key);
    g_settings_get_enum(settings, key.as_ptr())
}

fn select_terminal(settings: &Settings) -> Terminal {
    if let Some(terminal) = terminal_by_id(&settings.terminal) {
        if terminal.id == "custom" || terminal_available(settings, &terminal) {
            return terminal;
        }
    }

    for id in [
        DEFAULT_TERMINAL_ID,
        "ptyxis",
        "kgx",
        "gnome-terminal",
        "kitty",
        "wezterm",
        "alacritty",
        "foot",
        "konsole",
        "xfce4-terminal",
        "xterm",
    ] {
        if let Some(terminal) = terminal_by_id(id) {
            if terminal_available(settings, &terminal) {
                return terminal;
            }
        }
    }

    terminal_by_id(DEFAULT_TERMINAL_ID).expect("default terminal must exist")
}

fn terminal_available(settings: &Settings, terminal: &Terminal) -> bool {
    if settings.flatpak != FlatpakMode::Off && terminal.flatpak_package.is_some() {
        return program_exists("flatpak");
    }
    program_exists(terminal.id)
}

fn program_exists(program: &str) -> bool {
    let program = cstring(program);
    let path = unsafe { g_find_program_in_path(program.as_ptr()) };
    if path.is_null() {
        return false;
    }
    unsafe { g_free(path.cast()) };
    true
}

unsafe fn take_glib_string(ptr: *mut c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    let value = CStr::from_ptr(ptr).to_string_lossy().into_owned();
    g_free(ptr.cast());
    Some(value)
}

unsafe fn borrowed_string(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        None
    } else {
        Some(CStr::from_ptr(ptr).to_string_lossy().into_owned())
    }
}

fn cstring(value: &str) -> CString {
    CString::new(value.replace('\0', "")).expect("interior NULs are stripped")
}
