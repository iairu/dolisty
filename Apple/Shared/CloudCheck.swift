import Foundation

/// A check of Dropbox sync in the built app itself, for CI:
/// `-DolistyCloudCheck <file> [-DolistyDropboxServer http://127.0.0.1:<port>]`.
/// It asks the real Dropbox to sign in with a made-up code (Dropbox must
/// answer, which proves the app reaches it securely), then, with the
/// stand-in server, syncs a task from one device to another and back.
/// Writes what happened to `<file>` and quits. Real data is never touched:
/// every device lives in a temporary folder.
enum CloudCheck {
    static func runIfAsked() {
        let args = ProcessInfo.processInfo.arguments
        guard let i = args.firstIndex(of: "-DolistyCloudCheck"), i + 1 < args.count else { return }
        let out = URL(fileURLWithPath: args[i + 1])
        let server = args.firstIndex(of: "-DolistyDropboxServer").flatMap { $0 + 1 < args.count ? args[$0 + 1] : nil }
        DispatchQueue.global(qos: .userInitiated).async {
            var lines: [String] = []
            let passphrase = "maple-otter-42"

            let real = device("real")
            _ = real.dropboxSignInUrl()
            let answer = real.dropboxFinish(code: "dolisty-ci-check", passphrase: passphrase) ?? "signed in"
            lines.append("real-dropbox: " + answer)

            if let server = server {
                setenv("DOLISTY_DROPBOX_TEST_SERVER", server, 1)
                let a = device("a"), b = device("b")
                for core in [a, b] {
                    core.setActive(active: true)
                    _ = core.dropboxSignInUrl()
                    if let problem = core.dropboxFinish(code: "test-code", passphrase: passphrase) {
                        lines.append("sign-in: " + problem)
                    }
                }
                _ = a.add(text: "Synced through Dropbox", listId: "inbox", parentId: nil)
                lines.append("a-to-b: " + (wait(from: a, to: b, title: "Synced through Dropbox") ? "ok" : "FAILED \(b.cloudInfo())"))
                _ = b.add(text: "And back again", listId: "inbox", parentId: nil)
                lines.append("b-to-a: " + (wait(from: b, to: a, title: "And back again") ? "ok" : "FAILED \(a.cloudInfo())"))
            }
            try? (lines.joined(separator: "\n") + "\n").write(to: out, atomically: true, encoding: .utf8)
            exit(0)
        }
    }

    private static func device(_ name: String) -> Dolisty {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("dolisty-cloud-check-\(name)-\(UUID().uuidString)", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return Dolisty.open(dir: dir.path, deviceName: "Check \(name)", discovery: false)
    }

    private static func wait(from: Dolisty, to: Dolisty, title: String) -> Bool {
        for _ in 0..<120 {
            from.cloudSyncNow()
            _ = from.tick()
            to.cloudSyncNow()
            _ = to.tick()
            let rows = to.columns(listId: "inbox", group: "none", sort: "default", showCompleted: false, withEmpty: false)
            if rows.contains(where: { $0.tasks.contains { $0.title == title } }) { return true }
            Thread.sleep(forTimeInterval: 0.25)
        }
        return false
    }
}
