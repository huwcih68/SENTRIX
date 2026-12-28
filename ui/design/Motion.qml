import QtQuick

QtObject {
    property bool reduced
    readonly property int micro: reduced ? 0 : 120
    readonly property int hover: reduced ? 0 : 160
    readonly property int sidebar: reduced ? 0 : 290
    readonly property int page: reduced ? 0 : 245
    readonly property int modal: reduced ? 0 : 220
    readonly property int panel: reduced ? 0 : 280
    readonly property int theme: reduced ? 0 : 410
}
