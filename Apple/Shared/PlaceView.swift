import CoreLocation
import MapKit
import SwiftUI

/// Pick the place a task reminds at: move the map under the pin, search,
/// or use where you are. Location access is asked for here, the first
/// time, and not before.
struct PlaceView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    let task: TaskDetail
    @State private var name = ""
    @State private var radius = 150.0
    @State private var onLeave = false
    @State private var searching = false
    @State private var picked = false
    @State private var region = MKCoordinateRegion(
        center: CLLocationCoordinate2D(latitude: 48.1486, longitude: 17.1077),
        latitudinalMeters: 1200, longitudinalMeters: 1200
    )

    var body: some View {
        SheetContainer {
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
                    map
                        .frame(height: 260)
                        .listRowInsets(EdgeInsets())
                    VStack(alignment: .leading) {
                        Text(L("radius", String(Int(radius))))
                        Slider(value: $radius, in: 100...1000, step: 25)
                    }
                }
            }
            .groupedForm()
            .themedBackground()
            .navigationTitle(L("place_title"))
            .inlineTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(L("cancel")) { dismiss() } }
                ToolbarItem(placement: .confirmationAction) { Button(L("save"), action: save) }
            }
            .onAppear {
                if let p = task.location {
                    name = p.name
                    radius = p.radius
                    onLeave = p.onLeave
                    pick(CLLocationCoordinate2D(latitude: p.latitude, longitude: p.longitude))
                } else if LocationAccess.canWatch {
                    locate()
                }
            }
        }
        #if os(macOS)
        .frame(width: 480, height: 620)
        #endif
    }

    /// The place is the map's centre, under the pin; the ring shows the radius.
    private var map: some View {
        GeometryReader { geo in
            ZStack {
                Map(coordinateRegion: $region, showsUserLocation: LocationAccess.canWatch)
                let metresPerPoint = region.span.latitudeDelta * 111_000 / max(geo.size.height, 1)
                let ring = CGFloat(radius / max(metresPerPoint, 0.01)) * 2
                Circle()
                    .fill(Color.brand.opacity(0.15))
                    .overlay(Circle().stroke(Color.brand, lineWidth: 1.5))
                    .frame(width: ring, height: ring)
                    .allowsHitTesting(false)
                Image(systemName: "mappin")
                    .font(.system(size: 30, weight: .semibold))
                    .foregroundColor(.brand)
                    .offset(y: -15)
                    .allowsHitTesting(false)
            }
        }
    }

    private func pick(_ c: CLLocationCoordinate2D) {
        picked = true
        region = MKCoordinateRegion(center: c, latitudinalMeters: 1200, longitudinalMeters: 1200)
    }

    private func locate() {
        LocationAccess.shared.current { location in
            DispatchQueue.main.async {
                if let location = location {
                    pick(location.coordinate)
                } else {
                    model.toast(LocationAccess.shared.denied ? L("location_denied") : L("no_location_fix"))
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
        request.region = region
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
        let c = region.center
        let place = Place(name: name.trimmingCharacters(in: .whitespaces), latitude: c.latitude, longitude: c.longitude, radius: radius, onLeave: onLeave)
        // The first location reminder is when Dolisty asks for location access.
        LocationAccess.shared.request { ok in
            DispatchQueue.main.async {
                _ = model.core.setLocation(id: task.id, place: place)
                #if os(iOS)
                if !ok { model.toast(L("location_denied")) }
                #endif
                model.changed()
                dismiss()
            }
        }
    }
}
