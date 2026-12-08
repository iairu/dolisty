import CoreLocation
import MapKit
import SwiftUI

/// Pick the place a task reminds at: tap the map, search, or use where you
/// are. Location access is asked for here, the first time, and not before.
struct PlaceView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let task: TaskDetail
    @State private var name = ""
    @State private var coordinate: CLLocationCoordinate2D?
    @State private var radius = 150.0
    @State private var onLeave = false
    @State private var camera: MapCameraPosition = .userLocation(fallback: .automatic)
    @State private var searching = false

    var body: some View {
        NavigationStack {
            Form {
                Picker(L("place_title"), selection: $onLeave) {
                    Text(L("when_arriving")).tag(false)
                    Text(L("when_leaving")).tag(true)
                }
                .pickerStyle(.segmented)
                Section {
                    HStack {
                        TextField(L("place_name_hint"), text: $name)
                            .submitLabel(.search)
                            .onSubmit(find)
                        if searching { ProgressView() }
                        Button(action: find) { Image(systemName: "magnifyingglass") }
                            .disabled(name.trimmingCharacters(in: .whitespaces).isEmpty)
                            .accessibilityLabel(L("find_address"))
                    }
                    Button { locate() } label: { Label(L("use_my_location"), systemImage: "location.fill") }
                    let recent = model.core.recentPlaces()
                    if !recent.isEmpty {
                        ScrollView(.horizontal, showsIndicators: false) {
                            HStack {
                                ForEach(Array(recent.enumerated()), id: \.offset) { _, p in
                                    Button(p.name.isEmpty ? String(format: "%.3f, %.3f", p.latitude, p.longitude) : p.name) {
                                        name = p.name
                                        radius = p.radius
                                        pick(CLLocationCoordinate2D(latitude: p.latitude, longitude: p.longitude))
                                    }
                                    .buttonStyle(.bordered)
                                }
                            }
                        }
                    }
                }
                Section {
                    MapReader { proxy in
                        Map(position: $camera) {
                            UserAnnotation()
                            if let c = coordinate {
                                Marker(name.isEmpty ? L("place_name") : name, coordinate: c).tint(Color.brand)
                                MapCircle(center: c, radius: radius)
                                    .foregroundStyle(Color.brand.opacity(0.15))
                                    .stroke(Color.brand, lineWidth: 1)
                            }
                        }
                        .onTapGesture { point in
                            if let c = proxy.convert(point, from: .local) { coordinate = c }
                        }
                    }
                    .frame(height: 260)
                    .listRowInsets(EdgeInsets())
                    VStack(alignment: .leading) {
                        Text(L("radius", String(Int(radius))))
                        Slider(value: $radius, in: 100...1000, step: 25)
                    }
                }
            }
            .navigationTitle(L("place_title"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(L("cancel")) { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(L("save"), action: save).disabled(coordinate == nil)
                }
            }
            .onAppear {
                if let p = task.location {
                    name = p.name
                    radius = p.radius
                    onLeave = p.onLeave
                    pick(CLLocationCoordinate2D(latitude: p.latitude, longitude: p.longitude))
                }
            }
        }
    }

    private func pick(_ c: CLLocationCoordinate2D) {
        coordinate = c
        camera = .region(MKCoordinateRegion(center: c, latitudinalMeters: 1200, longitudinalMeters: 1200))
    }

    private func locate() {
        LocationAccess.shared.current { location in
            DispatchQueue.main.async {
                if let location {
                    pick(location.coordinate)
                } else {
                    model.toast(LocationAccess.shared.status == .denied ? L("location_denied") : L("no_location_fix"))
                }
            }
        }
    }

    private func find() {
        let query = name.trimmingCharacters(in: .whitespaces)
        guard !query.isEmpty else { return }
        searching = true
        let request = MKLocalSearch.Request()
        request.naturalLanguageQuery = query
        MKLocalSearch(request: request).start { response, _ in
            DispatchQueue.main.async {
                searching = false
                if let item = response?.mapItems.first {
                    pick(item.placemark.coordinate)
                } else {
                    model.toast(L("address_not_found"))
                }
            }
        }
    }

    private func save() {
        guard let c = coordinate else { return }
        let place = Place(name: name.trimmingCharacters(in: .whitespaces), latitude: c.latitude, longitude: c.longitude, radius: radius, onLeave: onLeave)
        // The first location reminder is when Dolisty asks for location access.
        LocationAccess.shared.request { ok in
            DispatchQueue.main.async {
                _ = model.core.setLocation(id: task.id, place: place)
                if !ok { model.toast(L("location_denied")) }
                model.changed()
                dismiss()
            }
        }
    }
}
