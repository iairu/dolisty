import SwiftUI

/// The Dolisty mark from the brand book: a ring with a gap and the tick
/// that leaves through it, drawn in the SVG's 120-unit box.
struct DolistyMark: View {
    var color: Color = .white

    var body: some View {
        Canvas { context, size in
            let k = min(size.width, size.height) / 120
            func point(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: x * k, y: y * k) }
            context.drawLayer { layer in
                let ring = Path(ellipseIn: CGRect(x: 22 * k, y: 36 * k, width: 68 * k, height: 68 * k))
                layer.stroke(ring, with: .color(color), lineWidth: 12 * k)
                // The gap the tick leaves through.
                var gap = Path()
                gap.move(to: point(64, 66))
                gap.addLine(to: point(98, 4.8))
                layer.blendMode = .clear
                layer.stroke(gap, with: .color(.black), lineWidth: 23 * k)
            }
            var tick = Path()
            tick.move(to: point(40, 63))
            tick.addLine(to: point(54, 84))
            tick.addLine(to: point(94, 12))
            context.stroke(tick, with: .color(color), style: StrokeStyle(lineWidth: 12 * k, lineCap: .round, lineJoin: .round))
        }
        .accessibilityHidden(true)
    }
}

/// The app icon in small: the white mark on the brand's red.
struct DolistyIcon: View {
    var size: CGFloat = 24

    var body: some View {
        RoundedRectangle(cornerRadius: size * 0.24, style: .continuous)
            .fill(LinearGradient(
                colors: [Color(red: 241 / 255, green: 78 / 255, blue: 58 / 255), Color(red: 214 / 255, green: 40 / 255, blue: 22 / 255)],
                startPoint: .top,
                endPoint: .bottom
            ))
            // The icon's mark: translate(19 17) scale(.7) in the 120 box.
            .overlay(
                DolistyMark()
                    .frame(width: size * 0.7, height: size * 0.7)
                    .offset(x: size * (19.0 / 120 - 0.15), y: size * (17.0 / 120 - 0.15)),
                alignment: .center
            )
            .frame(width: size, height: size)
            .accessibilityHidden(true)
    }
}

/// The logo, for the top of the lists: the mark in Tick Red, then
/// "dolisty" in lower case with "do" heavy and "listy" light.
struct BrandHeader: View {
    var size: CGFloat = 24

    var body: some View {
        HStack(spacing: size * 0.3) {
            DolistyMark(color: Color(red: 232 / 255, green: 50 / 255, blue: 31 / 255))
                .frame(width: size, height: size)
            (Text("do").fontWeight(.heavy) + Text("listy").fontWeight(.light))
                .font(.system(size: size * 0.85))
                .foregroundColor(.primary)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(L("app_name"))
    }
}
