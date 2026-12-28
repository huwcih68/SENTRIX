import QtQuick
import "../glass"

GlassInput {
    leftPadding: 36
    rightPadding: 32
    Glyph {
        x: 12
        extent: 15
        anchors.verticalCenter: parent.verticalCenter
        name: "search"
    }
    IconButton {
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        glyph: "x"
        visible: !!parent.text
        onClicked: {
            parent.clear();
            parent.accepted();
        }
    }
}
