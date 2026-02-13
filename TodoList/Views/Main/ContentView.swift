import SwiftUI
import CoreData

struct ContentView: View {
    @Environment(\.managedObjectContext) private var viewContext
    @State private var showQuickAdd = false
    @State private var searchText = ""
    
    var body: some View {
        NavigationView {
            SidebarView()
            
            // Default Project View
            ProjectListView(project: nil, searchText: searchText) // Nil = Inbox or Global Search
        }
        .searchable(text: $searchText) 
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button(action: { showQuickAdd = true }) {
                    SwiftUI.Label("Quick Add", systemImage: "plus")
                }
            }
        }
        .sheet(isPresented: $showQuickAdd) {
            QuickAddView(context: viewContext)
        }
        .onReceive(NotificationCenter.default.publisher(for: NSNotification.Name("OpenQuickAdd"))) { _ in
            showQuickAdd = true
        }
    }
}

struct SidebarView: View {
    var body: some View {
        List {
            NavigationLink(destination: ProjectListView(project: nil)) {
                SwiftUI.Label("Inbox", systemImage: "tray")
            }
            NavigationLink(destination: Text("Today")) {
                SwiftUI.Label("Today", systemImage: "calendar")
            }
            NavigationLink(destination: CalendarView()) {
                SwiftUI.Label("Calendar", systemImage: "calendar.badge.clock")
            }
            // Add Project fetch request here later
        }
        .listStyle(SidebarListStyle())
        .navigationTitle("Menu")
    }
}
