import QtQuick
import QtQuick.Controls

Switch {
    id: control
    implicitHeight: 32
    implicitWidth: label.implicitWidth + 22
    indicator: Rectangle {
        width: 36
        height: 20
        radius: 10
        y: (parent.height - height) / 2
        color: control.checked ? th.accent : th.line
        Rectangle {
            x: control.checked ? 18 : 2
            y: 2
            width: 16
            height: 16
            radius: 8
            color: th.white
            Behavior on x {
                NumberAnimation {
                    duration: th.motion.micro
                }
            }
        }
    }
    contentItem: Txt {
        id: label
        leftPadding: 44
        text: control.text
        size: 12
    }
}
