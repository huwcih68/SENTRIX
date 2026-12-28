import QtQuick
import QtQuick.Controls

Popup {
    modal: true
    focus: true
    padding: 20
    parent: Overlay.overlay
    anchors.centerIn: parent
    background: GlassPanel {
        radius: th.space.dialog
        frost: true
    }
    Overlay.modal: Rectangle {
        color: Qt.alpha(th.black, 0.52)
    }
    enter: Transition {
        NumberAnimation {
            property: "opacity"
            from: 0
            to: 1
            duration: th.motion.modal
        }
        NumberAnimation {
            property: "scale"
            from: 0.965
            to: 1
            duration: th.motion.modal
            easing.type: Easing.OutQuart
        }
    }
    exit: Transition {
        NumberAnimation {
            property: "opacity"
            to: 0
            duration: th.motion.micro
        }
    }
}
