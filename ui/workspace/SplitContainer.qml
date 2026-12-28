import QtQuick
import QtQuick.Controls

SplitView {
    id: split
    handle: Rectangle {
        implicitWidth: 8
        implicitHeight: 8
        color: "transparent"
        Rectangle {
            anchors.centerIn: parent
            width: split.orientation === Qt.Horizontal ? 2 : Math.min(56, parent.width)
            height: split.orientation === Qt.Horizontal ? Math.min(56, parent.height) : 2
            radius: 1
            color: parent.SplitHandle.pressed || parent.SplitHandle.hovered ? th.accent : th.line
            Behavior on color {
                ColorAnimation {
                    duration: th.motion.micro
                }
            }
        }
    }
}
