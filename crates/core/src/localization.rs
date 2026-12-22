//! User-facing text in English and Spanish (Mexico).

/// Interface language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    /// English, the default.
    English,
    /// Spanish (Mexico).
    SpanishMexico,
}

impl Language {
    /// Every language, in menu order.
    pub const ALL: [Self; 2] = [Self::English, Self::SpanishMexico];

    /// Stable name used in the stored preferences.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::English => "english",
            Self::SpanishMexico => "spanishMexico",
        }
    }

    /// Parses a stored name.
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.raw_value() == raw)
    }
}

macro_rules! texts {
    ($($key:ident: $english:literal, $spanish:literal;)*) => {
        /// Identifies a user-facing text.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[allow(missing_docs)] // The names mirror the English texts.
        pub enum Text { $($key),* }

        impl Text {
            /// Every text key.
            pub const ALL: &[Self] = &[$(Self::$key),*];

            fn both(self) -> [&'static str; 2] {
                match self { $(Self::$key => [$english, $spanish]),* }
            }
        }
    };
}

texts! {
    Password: "Password", "Contraseña";
    Enter: "Enter", "Entrar";
    Unlock: "Unlock", "Desbloquear";
    WrongPassword: "Wrong password", "Contraseña incorrecta";
    NoLockedApps: "No locked apps yet", "Aún no hay apps bloqueadas";
    AddApp: "Add App", "Agregar app";
    Settings: "Settings", "Configuración";
    About: "About", "Acerca de";
    Quit: "Quit", "Salir";
    Activate: "Activate Lockapp vlv", "Activar Lockapp vlv";
    StartAtLogin: "Start at login", "Abrir al iniciar sesión";
    Security: "Security", "Seguridad";
    General: "General", "General";
    Language: "Language", "Idioma";
    MenuBarIcon: "Menu bar icon", "Icono de barra de menús";
    MenuBarIconHint: "Pick a quieter status icon when you want Lockapp vlv to blend in.", "Elige un icono más discreto cuando quieras que Lockapp vlv pase desapercibida.";
    MasterPassword: "Master password", "Contraseña maestra";
    NewPassword: "New password", "Nueva contraseña";
    ConfirmPassword: "Confirm password", "Confirmar contraseña";
    SavePassword: "Save Password", "Guardar contraseña";
    ResetPassword: "Reset Password", "Restablecer contraseña";
    PasswordSaved: "Password saved", "Contraseña guardada";
    PasswordReset: "Password reset to vlv", "Contraseña restablecida a vlv";
    Mismatch: "Passwords do not match", "Las contraseñas no coinciden";
    EmptyPassword: "Password cannot be empty", "La contraseña no puede estar vacía";
    MonitorHint: "Password screen appears when a protected app becomes active.", "La pantalla de contraseña aparece cuando una app protegida queda activa.";
    ShortcutHint: "Press Shift + Option + Command + Esc to close this app.", "Presiona Shift + Option + Command + Esc para cerrar esta app.";
    Version: "Version", "Versión";
    AboutSummary: "A local-first app blocker for macOS.", "Un bloqueador de apps local para macOS.";
    GithubProfile: "GitHub Profile", "Perfil de GitHub";
    ProjectRepository: "Project Repository", "Repositorio";
    MitLicense: "MIT License", "Licencia MIT";
    Copyright: "Copyright © 2026 VLV. Released under the MIT License.", "Copyright © 2026 VLV. Publicado bajo licencia MIT.";
    IconLock: "Lock", "Candado";
    IconDocument: "Document", "Documento";
    IconFolder: "Folder", "Carpeta";
    IconCalendar: "Calendar", "Calendario";
    IconGrid: "Grid", "Cuadrícula";
    IconGear: "Gear", "Engrane";
    // New in version 2.
    Remove: "Remove", "Quitar";
    Theme: "Theme", "Tema";
    ThemeDark: "Dark", "Oscuro";
    ThemeLight: "Light", "Claro";
    ThemeSystem: "System", "Sistema";
    Appearance: "Appearance", "Apariencia";
    Protection: "Protection", "Protección";
    LockedTitle: "This app is locked", "Esta app está bloqueada";
    LockedHint: "Enter your master password to continue.", "Escribe tu contraseña maestra para continuar.";
    PanelHint: "Enter your master password to see your apps.", "Escribe tu contraseña maestra para ver tus apps.";
    ToCloseApp: "to close this app", "para cerrar esta app";
    ProtectedApps: "Protected apps", "Apps protegidas";
    NoLockedAppsHint: "Add one and it will ask for your password when it opens.", "Agrega una y pedirá tu contraseña al abrirse.";
    ProtectionOff: "Protection is off", "La protección está desactivada";
    StillOpen: "The app is still open. It may be asking to save changes: unlock it to answer.", "La app sigue abierta. Quizá pregunta si quieres guardar cambios: desbloquéala para responder.";
    KeychainDenied: "macOS did not allow reading the password. Try again and choose Always Allow.", "macOS no permitió leer la contraseña. Intenta de nuevo y elige Permitir siempre.";
    LoginApproval: "Allow it in System Settings, under Login Items.", "Permítelo en Ajustes del Sistema, en Ítems de inicio.";
    PasswordHint: "It opens the menu and every protected app. It is stored in your Keychain.", "Abre el menú y todas las apps protegidas. Se guarda en tu Llavero.";
    ResetHint: "Goes back to the initial password, vlv.", "Vuelve a la contraseña inicial, vlv.";
}

impl Text {
    /// Key used by the web interface: the variant name in camel case.
    pub fn key(self) -> String {
        let name = format!("{self:?}");
        name[..1].to_ascii_lowercase() + &name[1..]
    }
}

/// Returns a text in the given language.
///
/// ```
/// use lockapp_core::{text, Language, Text};
/// assert_eq!(text(Language::SpanishMexico, Text::Quit), "Salir");
/// ```
pub fn text(language: Language, key: Text) -> &'static str {
    key.both()[language as usize]
}

/// All texts as JSON, `{ language: { key: text } }`, for `src/lib/texts.json`.
pub fn texts_json() -> String {
    let texts = |l| Text::ALL.iter().map(|k| (k.key(), text(l, *k).into())).collect();
    let all: serde_json::Map<String, serde_json::Value> = Language::ALL
        .iter()
        .map(|l| (l.raw_value().to_owned(), serde_json::Value::Object(texts(*l))))
        .collect();
    serde_json::to_string_pretty(&all).expect("plain strings always serialize") + "\n"
}
