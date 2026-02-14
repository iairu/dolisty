import SwiftUI
import CoreData
import UniformTypeIdentifiers

struct TaskDetailView: View {
    @ObservedObject var task: TodoItem
    @Environment(\.managedObjectContext) private var viewContext
    @Environment(\.dismiss) private var dismiss
    
    @State private var showFileImporter = false
    
    var body: some View {
        List {
            SwiftUI.Section {
                TextField("Title", text: Binding(
                    get: { task.title ?? "" },
                    set: { task.title = $0 }
                ))
                .font(.headline)
                
                TextEditor(text: Binding(
                    get: { task.notes ?? "" },
                    set: { task.notes = $0 }
                ))
                .frame(minHeight: 100)
                
                Picker("Priority", selection: $task.priority) {
                    Text("P1").tag(Int16(4)).foregroundColor(.red)
                    Text("P2").tag(Int16(3)).foregroundColor(.orange)
                    Text("P3").tag(Int16(2)).foregroundColor(.blue)
                    Text("P4").tag(Int16(1)).foregroundColor(.gray)
                }
                .pickerStyle(SegmentedPickerStyle())
                
                if let date = task.dueDate {
                    DatePicker("Due Date", selection: Binding(
                        get: { date },
                        set: { task.dueDate = $0 }
                    ))
                } else {
                    Button("Add Due Date") {
                        task.dueDate = Date()
                    }
                }
            }
            
            SwiftUI.Section(header: Text("Subtasks")) {
                ForEach(task.childrenSorted) { child in
                    TaskRow(task: child)
                }
                .onDelete(perform: deleteSubtask)
                
                Button(action: addSubtask) {
                    SwiftUI.Label("Add Subtask", systemImage: "plus.circle")
                }
            }
            
            /*
            SwiftUI.Section(header: Text("Attachments")) {
                if task.attachmentBookmark != nil {
                    HStack {
                        Image(systemName: "doc.fill")
                        Text("Attachment Present (Sandbox)")
                        Spacer()
                        Button("Remove") {
                            task.attachmentBookmark = nil
                        }
                    }
                } else {
                    Button("Attach File") {
                        #if os(macOS)
                        attachFileMacOS()
                        #else
                        showFileImporter = true
                        #endif
                    }
                }
            }
            */
        }
        .navigationTitle("Details")
        /*.fileImporter(
            isPresented: $showFileImporter,
            allowedContentTypes: [.item],
            allowsMultipleSelection: false
        ) { result in
            handleFileImport(result)
        }*/
        .onDisappear {
            try? viewContext.save()
            NotificationManager.shared.scheduleNotification(for: task)
        }
    }
    
    private func addSubtask() {
        let newSubtask = TodoItem(context: viewContext)
        newSubtask.id = UUID()
        newSubtask.title = ""
        newSubtask.priority = task.priority
        newSubtask.createdDate = Date()
        newSubtask.parent = task
        newSubtask.project = task.project
        // Focus this new task? For now just add it.
    }
    
    private func deleteSubtask(offsets: IndexSet) {
        let sorted = task.childrenSorted
        offsets.map { sorted[$0] }.forEach(viewContext.delete)
    }
    
    /*
    private func handleFileImport(_ result: Result<[URL], Error>) {
        do {
            let urls = try result.get()
            guard let url = urls.first else { return }
            
            if url.startAccessingSecurityScopedResource() {
                defer { url.stopAccessingSecurityScopedResource() }
                let bookmark = try url.bookmarkData(options: .minimalBookmark, includingResourceValuesForKeys: nil, relativeTo: nil)
                // task.attachmentBookmark = bookmark
            }
        } catch {
            print("File import failed: \(error.localizedDescription)")
        }
    }
    
    #if os(macOS)
    private func attachFileMacOS() {
        let panel = NSOpenPanel()
        panel.allowsMultipleSelection = false
        panel.canChooseDirectories = false
        panel.canChooseFiles = true
        
        panel.begin { response in
            if response == .OK, let url = panel.url {
                do {
                    let bookmark = try url.bookmarkData(options: .withSecurityScope, includingResourceValuesForKeys: nil, relativeTo: nil)
                    // task.attachmentBookmark = bookmark
                } catch {
                    print("Bookmark creation failed: \(error)")
                }
            }
        }
    }
    #endif
    */
}
