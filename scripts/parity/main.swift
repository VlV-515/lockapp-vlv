// Runs the original Swift logic with the same data as `src-tauri/src/parity.rs`.
import AppKit

/// Replaces the Keychain store: the comparison never touches a real password.
struct KeychainPasswordStore {
    enum Kind { case master }
    func ensureDefaults() {}
    func resetDefaults() {}
    func set(_ password: String, for kind: Kind) throws {}
    func verify(_ password: String, for kind: Kind) -> Bool { false }
}
enum PreferencesTab { case general }

struct Running: Decodable { var bundleIdentifier: String?; var name: String?; var path: String? }
struct Cases: Decodable { var applications: [LockedApplication]; var running: [Running] }

@MainActor func json(_ value: some Encodable) -> String {
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
    return String(decoding: try! encoder.encode(value), as: UTF8.self)
}

@MainActor func settings(_ domain: String) -> AppSettings {
    AppSettings(defaults: UserDefaults(suiteName: domain)!, passwordStore: KeychainPasswordStore())
}

@MainActor func run(_ arguments: [String]) {
    switch arguments[1] {
    case "match":
        let cases = try! JSONDecoder().decode(Cases.self, from: Data(contentsOf: URL(fileURLWithPath: arguments[2])))
        for (i, application) in cases.applications.enumerated() {
            for (j, running) in cases.running.enumerated() {
                print(i, j, application.matches(
                    bundleIdentifier: running.bundleIdentifier, localizedName: running.name, bundleURLPath: running.path))
            }
        }
    case "describe":
        let state = AppState(settings: settings(arguments[2]))
        for path in arguments.dropFirst(3) { state.addApplication(from: URL(fileURLWithPath: path)) }
        for a in state.lockedApplications { print(a.displayName, a.bundleIdentifier ?? "-", a.path ?? "-", separator: "\t") }
    case "write":
        let s = settings(arguments[2])
        s.isLockingEnabled = false
        s.launchAtLoginEnabled = true
        s.appLanguage = .spanishMexico
        s.menuBarIcon = .gear
        s.lockedApplications = try! JSONDecoder().decode(Cases.self, from: Data(contentsOf: URL(fileURLWithPath: arguments[3]))).applications
        fallthrough
    case "read":
        let s = settings(arguments[2])
        print(s.isLockingEnabled, s.launchAtLoginEnabled, s.appLanguage.rawValue, s.menuBarIcon.rawValue, json(s.lockedApplications), separator: "\t")
    case "texts":
        var all: [String: [String: String]] = [:]
        for language in AppLanguage.allCases {
            let c = AppCopy(language: language)
            var texts = [
                "password": c.masterPasswordPlaceholder, "enter": c.enter, "unlock": c.unlock,
                "wrongPassword": c.wrongPassword, "noLockedApps": c.noLockedApps, "addApp": c.addApp,
                "settings": c.preferences, "about": c.about, "quit": c.quit, "activate": c.activate,
                "startAtLogin": c.startAtLogin, "security": c.security, "general": c.general,
                "language": c.languageLabel, "menuBarIcon": c.menuBarIconLabel, "menuBarIconHint": c.menuBarIconHint,
                "masterPassword": c.masterPassword, "newPassword": c.newPassword, "confirmPassword": c.confirmPassword,
                "savePassword": c.savePassword, "resetPassword": c.resetPasswords, "passwordSaved": c.passwordsSaved,
                "passwordReset": c.passwordsReset, "mismatch": c.mismatch, "emptyPassword": c.emptyPassword,
                "monitorHint": c.monitorHint, "shortcutHint": c.shortcutHint, "version": c.version,
                "aboutSummary": c.aboutSummary, "githubProfile": c.githubProfile,
                "projectRepository": c.projectRepository, "mitLicense": c.mitLicense, "copyright": c.aboutCopyright,
            ]
            for icon in MenuBarIcon.allCases { texts["icon" + icon.rawValue.capitalized] = c.menuBarIconTitle(for: icon) }
            all[language.rawValue] = texts
        }
        print(json(all))
    default: fatalError("unknown command")
    }
}

MainActor.assumeIsolated { run(CommandLine.arguments) }
