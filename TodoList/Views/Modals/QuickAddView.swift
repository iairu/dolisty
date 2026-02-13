import SwiftUI
import CoreData

struct QuickAddView: View {
    @StateObject private var viewModel: QuickAddViewModel
    @Environment(\.managedObjectContext) private var viewContext
    @Environment(\.dismiss) private var dismiss
    
    init(context: NSManagedObjectContext) {
        _viewModel = StateObject(wrappedValue: QuickAddViewModel(context: context))
    }
    
    var body: some View {
        VStack(spacing: 12) {
            TextField("Task name @Label #Project p1", text: $viewModel.inputText)
                .textFieldStyle(RoundedBorderTextFieldStyle())
                .onChange(of: viewModel.inputText) { _ in
                    viewModel.processInput()
                }
                .onSubmit {
                    viewModel.addTask()
                    dismiss()
                }
                .padding()
            
            if let result = viewModel.parsedResult {
                HStack {
                    if let date = result.date {
                        Text(date, style: .date).foregroundColor(.red)
                    }
                    if let p = result.priority {
                        Text("P\(p)").foregroundColor(.orange)
                    }
                    if let proj = result.projectQuery {
                        Text("#\(proj)").foregroundColor(.blue)
                    }
                    ForEach(result.labelQueries, id: \.self) { label in
                        Text("@\(label)").foregroundColor(.gray)
                    }
                }
                .font(.caption)
            }
            
            HStack {
                Spacer()
                Button("Add Task") {
                    viewModel.addTask()
                    dismiss()
                }
                .keyboardShortcut(.defaultAction)
            }
            .padding()
        }
        .frame(minWidth: 400)
        .padding()
    }
}
