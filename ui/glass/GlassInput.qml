import QtQuick
import QtQuick.Controls

TextField {
    id: field
    property color outline: activeFocus ? th.accent : th.line
    color: th.ink
    placeholderTextColor: th.muted
    selectionColor: th.accent
    selectedTextColor: th.black
    leftPadding: 12
    rightPadding: 12
    implicitHeight: 36
    font.family: th.type.ui
    font.pixelSize: 13
    selectByMouse: true
    background: Rectangle {
        radius: th.space.button
        color: th.solid ? th.raised : Qt.alpha(th.raised, 0.83)
        border.color: field.outline
        Behavior on border.color {
            ColorAnimation {
                duration: th.motion.hover
            }
        }
    }
}
