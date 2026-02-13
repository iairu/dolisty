import SwiftUI

struct SettingsView: View {
    @EnvironmentObject var themeManager: ThemeManager
    @AppStorage("startPage") private var startPage: String = "Inbox"
    
    var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            GroupBox(label: Text("General")) {
                Picker("Start Page", selection: $startPage) {
                    Text("Inbox").tag("Inbox")
                    Text("Today").tag("Today")
                }
                .padding()
            }
            
            GroupBox(label: Text("Theme")) {
                Picker("App Theme", selection: Binding(
                    get: { themeManager.currentTheme },
                    set: { themeManager.setTheme($0) }
                )) {
                    ForEach(AppTheme.allThemes) { theme in
                        HStack {
                            Circle()
                                .fill(theme.primary)
                                .frame(width: 20, height: 20)
                            Text(theme.name)
                        }
                        .tag(theme)
                    }
                }
                .pickerStyle(DefaultPickerStyle())
                .padding()
            }
            
            GroupBox(label: Text("About")) {
                HStack {
                    Text("Version")
                    Spacer()
                    Text(Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "1.0")
                        .foregroundColor(.gray)
                }
                .padding()
            }
        }
        .padding()
        .navigationTitle("Settings")
        .frame(minWidth: 300, minHeight: 400)
    }
}
