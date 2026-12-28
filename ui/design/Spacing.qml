import QtQuick

QtObject {
    property bool compact
    readonly property int xs: 4
    readonly property int sm: 8
    readonly property int md: 12
    readonly property int lg: 16
    readonly property int xl: 20
    readonly property int xxl: 24
    readonly property int inset: 32
    readonly property int control: compact ? 4 : 6
    readonly property int button: compact ? 6 : 10
    readonly property int panel: compact ? 8 : 12
    readonly property int card: compact ? 10 : 16
    readonly property int dialog: compact ? 14 : 20
    readonly property int nav: compact ? 16 : 24
}
