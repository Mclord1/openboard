import AppKit
import CoreText
import OpenBoardCore
import QuartzCore

// The board's pictures. Each item's words, outline or pen line is painted once into a bitmap, which
// its layer then shows while the view pans and zooms. Painting runs off the main thread, so every type
// here is plain data and every function is `nonisolated`.

/// A colour as plain numbers, so it can cross to the painting thread.
nonisolated struct RGBA: Sendable, Equatable {
    var red: Double
    var green: Double
    var blue: Double
    var alpha: Double

    init(_ color: NSColor) {
        let rgb = color.usingColorSpace(.sRGB) ?? NSColor(srgbRed: 0, green: 0, blue: 0, alpha: 1)
        red = rgb.redComponent
        green = rgb.greenComponent
        blue = rgb.blueComponent
        alpha = rgb.alphaComponent
    }

    var cgColor: CGColor { CGColor(srgbRed: red, green: green, blue: blue, alpha: alpha) }

    func with(alpha: Double) -> RGBA {
        var copy = self
        copy.alpha = alpha
        return copy
    }
}

/// What one picture shows. The painter needs nothing else.
nonisolated struct PictureSpec: Sendable, Equatable {
    enum Look: Sendable, Equatable {
        /// A note's or a text item's words, on a clear background. The layer draws a note's fill.
        case words
        /// A shape: fill, outline and words.
        case shape
        /// A section's title, on a clear background.
        case title
        /// An arrow's label, on a small pill.
        case label
        /// A pen line, padded by `penPadding` on every side.
        case pen
    }

    var look: Look
    /// The picture's size in board points.
    var size: CGSize
    var text: String
    var shape: String
    var points: [CGPoint]
    var fill: RGBA
    var ink: RGBA
    var words: RGBA
    var outline: RGBA
    /// Pixels per board point: the zoom step times the screen's backing scale, capped for big items.
    var scale: Double
    var hidesWords: Bool
    /// How far a note's words sit from its edges: 14 points, or 12 on a card that fits its words.
    var wordsInset = PictureSpec.noteInset
    /// A card that fits its words draws them centred across and down (R-WB-11).
    var centred = false
    /// A plain map card draws its words centred across, with the last line this far above the
    /// card's bottom edge: the underline plus 6 points (R-WB-16). Zero for every other item.
    var bottomGap = 0.0

    static let penPadding = 5.0
    static let noteInset = 14.0
    static let maxPixels = 2_600_000.0
    /// The longest side a picture may have. The screen's graphics chip draws nothing past 16,384
    /// pixels on a side, so a long section title or pen line stays well under that.
    static let maxSide = 8_192.0

    /// The pixels per point for a picture of `size` at zoom step `step`, kept under `maxPixels`
    /// in all and under `maxSide` on each side.
    static func scale(for size: CGSize, step: Double, backing: Double) -> Double {
        let wanted = step * backing
        let area = max(1, size.width * size.height)
        let side = max(1, size.width, size.height)
        return min(wanted, (maxPixels / area).squareRoot(), maxSide / side)
    }
}

/// The fonts of the board. Sizes follow the Design Brief.
nonisolated enum BoardFont {
    static func text(_ style: String) -> NSFont {
        let parts = style.split(separator: ":")
        let size = parts.last.flatMap { Double($0) } ?? 18
        let font = NSFont.systemFont(ofSize: size, weight: .bold)
        let design: NSFontDescriptor.SystemDesign = switch parts.first {
        case "serif": .serif
        case "mono": .monospaced
        case "rounded": .rounded
        default: .default
        }
        return font.fontDescriptor.withDesign(design).flatMap { NSFont(descriptor: $0, size: size) } ?? font
    }

    static func words(for look: PictureSpec.Look, kind: BoardItemKind, style: String = "") -> CTFont {
        switch look {
        case .title: NSFont.systemFont(ofSize: 13, weight: .bold) as CTFont
        case .label: NSFont.systemFont(ofSize: 12, weight: .medium) as CTFont
        default:
            kind == .text
                ? text(style) as CTFont
                : NSFont.systemFont(ofSize: 14, weight: .medium) as CTFont
        }
    }
}

nonisolated enum BoardPainter {
    /// Paints one picture. Nil when there is nothing to show (an empty note's words).
    static func paint(_ spec: PictureSpec, kind: BoardItemKind) -> CGImage? {
        let width = max(1, Int((spec.size.width * spec.scale).rounded(.up)))
        let height = max(1, Int((spec.size.height * spec.scale).rounded(.up)))
        if spec.look == .words && (spec.text.isEmpty || spec.hidesWords) { return nil }
        guard let context = CGContext(
            data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
            space: CGColorSpace(name: CGColorSpace.sRGB) ?? CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue
        ) else { return nil }
        context.scaleBy(x: spec.scale, y: spec.scale)
        // Board points run downward; a bitmap's run upward. Flip once, then draw as on the board.
        context.translateBy(x: 0, y: spec.size.height)
        context.scaleBy(x: 1, y: -1)
        let box = CGRect(origin: .zero, size: spec.size)
        switch spec.look {
        case .words:
            let inset = kind == .text ? 2.0 : spec.wordsInset
            if spec.bottomGap > 0 {
                drawWords(spec.text, in: box.insetBy(dx: inset, dy: 0), font: BoardFont.words(for: .words, kind: kind, style: spec.shape),
                          color: spec.words.cgColor, centered: true, context: context, bottomGap: spec.bottomGap)
            } else {
                drawWords(spec.text, in: box.insetBy(dx: inset, dy: inset), font: BoardFont.words(for: .words, kind: kind, style: spec.shape),
                          color: spec.words.cgColor, centered: spec.centred, context: context)
            }
        case .shape:
            let path = shapePath(spec.shape, in: box.insetBy(dx: 0.75, dy: 0.75))
            context.addPath(path)
            context.setFillColor(spec.fill.cgColor)
            context.fillPath()
            context.addPath(path)
            context.setStrokeColor(spec.outline.cgColor)
            context.setLineWidth(1.5)
            context.strokePath()
            if !spec.hidesWords && !spec.text.isEmpty {
                let inset = spec.shape == "diamond" ? box.width * 0.2 : PictureSpec.noteInset
                let insetY = spec.shape == "diamond" ? box.height * 0.2 : PictureSpec.noteInset
                drawWords(spec.text, in: box.insetBy(dx: inset, dy: insetY),
                          font: BoardFont.words(for: .words, kind: .shape), color: spec.words.cgColor,
                          centered: true, context: context)
            }
        case .title:
            guard !spec.hidesWords else { return nil }
            drawWords(spec.text, in: box, font: BoardFont.words(for: .title, kind: .section), color: spec.ink.cgColor,
                      centered: false, context: context, singleLine: true)
        case .label:
            let pill = CGPath(roundedRect: box.insetBy(dx: 0.5, dy: 0.5), cornerWidth: box.height / 2,
                              cornerHeight: box.height / 2, transform: nil)
            context.addPath(pill)
            context.setFillColor(spec.fill.cgColor)
            context.fillPath()
            context.addPath(pill)
            context.setStrokeColor(spec.outline.cgColor)
            context.setLineWidth(1)
            context.strokePath()
            drawWords(spec.text, in: box.insetBy(dx: 8, dy: 2), font: BoardFont.words(for: .label, kind: .arrow),
                      color: spec.ink.cgColor, centered: true, context: context, singleLine: true)
        case .pen:
            guard let first = spec.points.first else { return nil }
            let padding = PictureSpec.penPadding
            context.beginPath()
            context.move(to: CGPoint(x: first.x + padding, y: first.y + padding))
            for point in spec.points.dropFirst() {
                context.addLine(to: CGPoint(x: point.x + padding, y: point.y + padding))
            }
            context.setStrokeColor(spec.ink.cgColor)
            context.setLineWidth(penWidth(spec.shape))
            context.setLineCap(.round)
            context.setLineJoin(.round)
            context.strokePath()
        }
        return context.makeImage()
    }

    /// One line of words centred in a small box, such as a collapsed toggle's count.
    static func penWidth(_ style: String) -> CGFloat {
        switch style {
        case "thin": 1.2
        case "thick": 7
        default: 2.4
        }
    }

    static func paintLabel(_ text: String, size: CGSize, font: CTFont, color: RGBA, scale: Double) -> CGImage? {
        let width = max(1, Int((size.width * scale).rounded(.up)))
        let height = max(1, Int((size.height * scale).rounded(.up)))
        guard let context = CGContext(
            data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
            space: CGColorSpace(name: CGColorSpace.sRGB) ?? CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue
        ) else { return nil }
        context.scaleBy(x: scale, y: scale)
        context.translateBy(x: 0, y: size.height)
        context.scaleBy(x: 1, y: -1)
        drawWords(text, in: CGRect(origin: .zero, size: size), font: font, color: color.cgColor, centered: true,
                  context: context, singleLine: true)
        return context.makeImage()
    }

    /// A shape's outline: box, rounded box, circle or diamond.
    static func shapePath(_ shape: String, in rect: CGRect) -> CGPath {
        switch shape {
        case "box": return CGPath(rect: rect, transform: nil)
        case "circle": return CGPath(ellipseIn: rect, transform: nil)
        case "diamond":
            let path = CGMutablePath()
            path.move(to: CGPoint(x: rect.midX, y: rect.minY))
            path.addLine(to: CGPoint(x: rect.maxX, y: rect.midY))
            path.addLine(to: CGPoint(x: rect.midX, y: rect.maxY))
            path.addLine(to: CGPoint(x: rect.minX, y: rect.midY))
            path.closeSubpath()
            return path
        default:
            let radius = min(16, rect.width / 2, rect.height / 2)
            return CGPath(roundedRect: rect, cornerWidth: radius, cornerHeight: radius, transform: nil)
        }
    }

    /// The size words take at `width`, for text items that grow with their words.
    static func measure(_ text: String, font: CTFont, width: CGFloat) -> CGSize {
        let string = attributed(text.isEmpty ? " " : text, font: font, color: CGColor(gray: 0, alpha: 1), centered: false)
        let setter = CTFramesetterCreateWithAttributedString(string)
        return CTFramesetterSuggestFrameSizeWithConstraints(
            setter, CFRange(location: 0, length: 0), nil, CGSize(width: width, height: .greatestFiniteMagnitude), nil
        )
    }

    private static func attributed(_ text: String, font: CTFont, color: CGColor, centered: Bool) -> CFAttributedString {
        var alignment = centered ? CTTextAlignment.center : CTTextAlignment.left
        let style = withUnsafePointer(to: &alignment) { pointer in
            var setting = CTParagraphStyleSetting(spec: .alignment, valueSize: MemoryLayout<CTTextAlignment>.size,
                                                  value: pointer)
            return CTParagraphStyleCreate(&setting, 1)
        }
        let attributes: [CFString: Any] = [
            kCTFontAttributeName: font, kCTForegroundColorAttributeName: color, kCTParagraphStyleAttributeName: style,
        ]
        return CFAttributedStringCreate(nil, text as CFString, attributes as CFDictionary)
    }

    /// Draws words inside `rect`. The context is flipped (board points run downward), so CoreText,
    /// which draws upward, gets its own flip around the box. Centred words sit in the middle of the
    /// box, or with their last line `bottomGap` above its bottom edge when that is given.
    private static func drawWords(
        _ text: String, in rect: CGRect, font: CTFont, color: CGColor, centered: Bool, context: CGContext,
        singleLine: Bool = false, bottomGap: Double? = nil
    ) {
        guard rect.width > 1, rect.height > 1, !text.isEmpty else { return }
        let string = attributed(singleLine ? text.replacingOccurrences(of: "\n", with: " ") : text, font: font,
                                color: color, centered: centered)
        let setter = CTFramesetterCreateWithAttributedString(string)
        var box = rect
        if centered {
            let used = CTFramesetterSuggestFrameSizeWithConstraints(
                setter, CFRange(location: 0, length: 0), nil, CGSize(width: rect.width, height: .greatestFiniteMagnitude), nil
            )
            let height = min(rect.height, ceil(used.height))
            let top = bottomGap.map { max(rect.minY, rect.maxY - $0 - height) } ?? rect.midY - height / 2
            box = CGRect(x: rect.minX, y: top, width: rect.width, height: height)
        }
        context.saveGState()
        context.clip(to: rect.insetBy(dx: -1, dy: -1))
        context.translateBy(x: 0, y: box.minY + box.maxY)
        context.scaleBy(x: 1, y: -1)
        let frame = CTFramesetterCreateFrame(setter, CFRange(location: 0, length: 0), CGPath(rect: box, transform: nil), nil)
        CTFrameDraw(frame, context)
        context.restoreGState()
    }
}

/// Every layer the canvas makes uses this, so nothing glides unless the canvas asks it to. (Layers
/// outside a view's own layer animate every change by default.)
final class QuietLayers: NSObject, CALayerDelegate {
    static let shared = QuietLayers()

    nonisolated func action(for layer: CALayer, forKey event: String) -> (any CAAction)? {
        NSNull()
    }
}

extension CALayer {
    /// A layer that never animates on its own.
    static func quiet() -> CALayer {
        let layer = CALayer()
        layer.delegate = QuietLayers.shared
        return layer
    }
}

extension CAShapeLayer {
    static func quietShape() -> CAShapeLayer {
        let layer = CAShapeLayer()
        layer.delegate = QuietLayers.shared
        return layer
    }
}
