import AVFoundation
import Foundation
import Speech

/// Voice capture, recognised on the iPhone itself (no audio leaves it).
/// Languages without an on-device model say so instead of going online.
final class Voice: ObservableObject {
    @Published var listening = false
    private let engine = AVAudioEngine()
    private var request: SFSpeechAudioBufferRecognitionRequest?
    private var task: SFSpeechRecognitionTask?

    enum Failure { case denied, unavailable, notOnDevice, failed }

    func start(partial: @escaping (String) -> Void, done: @escaping (String?) -> Void, failed: @escaping (Failure) -> Void) {
        SFSpeechRecognizer.requestAuthorization { status in
            DispatchQueue.main.async {
                guard status == .authorized else { return failed(.denied) }
                // AVAudioApplication's version needs iOS 17.
                AVAudioSession.sharedInstance().requestRecordPermission { granted in
                    DispatchQueue.main.async {
                        guard granted else { return failed(.denied) }
                        self.begin(partial: partial, done: done, failed: failed)
                    }
                }
            }
        }
    }

    private func begin(partial: @escaping (String) -> Void, done: @escaping (String?) -> Void, failed: @escaping (Failure) -> Void) {
        guard let recognizer = SFSpeechRecognizer(locale: Locale.current) ?? SFSpeechRecognizer(), recognizer.isAvailable else {
            return failed(.unavailable)
        }
        guard recognizer.supportsOnDeviceRecognition else { return failed(.notOnDevice) }
        stop()
        let request = SFSpeechAudioBufferRecognitionRequest()
        request.requiresOnDeviceRecognition = true
        request.shouldReportPartialResults = true
        if #available(iOS 16.0, *) {
            request.addsPunctuation = false
        }
        self.request = request
        do {
            let session = AVAudioSession.sharedInstance()
            try session.setCategory(.record, mode: .measurement, options: .duckOthers)
            try session.setActive(true, options: .notifyOthersOnDeactivation)
            let input = engine.inputNode
            let format = input.outputFormat(forBus: 0)
            input.removeTap(onBus: 0)
            input.installTap(onBus: 0, bufferSize: 1024, format: format) { buffer, _ in
                request.append(buffer)
            }
            engine.prepare()
            try engine.start()
        } catch {
            stop()
            return failed(.failed)
        }
        listening = true
        task = recognizer.recognitionTask(with: request) { result, error in
            DispatchQueue.main.async {
                if let result = result {
                    let text = result.bestTranscription.formattedString
                    if result.isFinal {
                        self.stop()
                        done(text)
                    } else {
                        partial(text)
                    }
                } else if error != nil {
                    let wasListening = self.listening
                    self.stop()
                    if wasListening { done(nil) }
                }
            }
        }
    }

    /// Stop listening; what was heard so far still comes through as final.
    func finish() {
        request?.endAudio()
        engine.stop()
        engine.inputNode.removeTap(onBus: 0)
    }

    func stop() {
        if engine.isRunning {
            engine.stop()
            engine.inputNode.removeTap(onBus: 0)
        }
        request?.endAudio()
        task?.cancel()
        task = nil
        request = nil
        listening = false
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    }
}
