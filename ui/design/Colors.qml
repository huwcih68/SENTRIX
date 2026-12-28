import QtQuick

QtObject {
    property bool light
    property color bg: light ? "#ECE6DC" : "#000002"
    property color base: light ? "#F5F2EC" : "#0B0D10"
    property color surface: light ? "#FAF8F5" : "#111418"
    property color raised: light ? "#FFFFFF" : "#191D22"
    property color ink: light ? "#050505" : "#FEFEFE"
    property color muted: light ? "#656565" : "#9CA3AF"
    property color accent: light ? "#E65BC4" : "#01B36C"
    property color hover: light ? "#EF75D0" : "#00D982"
    property color line: light ? "#d9d4cd" : "#282D34"
    property color selected: Qt.alpha(accent, 0.15)
    property color active: light ? "#9b227d" : hover
    property color ok: "#22C55E"
    property color info: "#38BDF8"
    property color warn: "#F59E0B"
    property color high: "#F97316"
    property color critical: "#EF4444"
    property color unknown: "#94A3B8"
    property color violet: "#ab93ff"
    property color black: "#04120D"
    property color white: "#FFFFFF"
    readonly property var severities: [critical, high, warn, info, unknown]
    function tone(key) {
        let m = {
            "Critical": critical,
            "High": high,
            "Medium": warn,
            "Low": info,
            "Informational": unknown,
            "Network": info,
            "Wireless": violet,
            "Audit": warn,
            "DNS": violet,
            "UDP": info,
            "HTTP": warn,
            "TLS": hover,
            "TCP": info,
            "ARP": high,
            "ICMP": critical
        };
        return m[key] || accent;
    }
}
