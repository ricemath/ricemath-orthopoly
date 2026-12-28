import Foundation
import XCTest

/// The root of the repository, from the place of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

func readText(_ url: URL, file: StaticString = #filePath, line: UInt = #line) -> String {
    do {
        return try String(contentsOf: url, encoding: .utf8)
    } catch {
        XCTFail("cannot read \(url.path): \(error)", file: file, line: line)
        return ""
    }
}

/// The names of the C functions that the three headers declare.
func headerFunctionNames() -> [String] {
    var names: [String] = []
    for file in ["ricemath_orthopoly.h", "ricemath_orthopoly_uncertain.h",
                 "ricemath_orthopoly_measured.h"] {
        let url = repositoryRoot.appendingPathComponent("capi/include/\(file)")
        let text = readText(url)
        let pattern = #"^(?:int32_t|size_t|const char \*)\s*(rm_orthopoly_\w+)\("#
        // swiftlint:disable:next force_try
        let re = try! NSRegularExpression(pattern: pattern, options: [.anchorsMatchLines])
        let whole = NSRange(text.startIndex..., in: text)
        for m in re.matches(in: text, range: whole) {
            names.append(String(text[Range(m.range(at: 1), in: text)!]))
        }
    }
    return names
}
