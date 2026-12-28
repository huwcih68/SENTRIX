import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"

AbstractButton {
    id: b
    property bool primary: false
    property bool plain: false
    property bool active: false
    property string glyph: ""
    property string tip: ""
    property color tint: primary ? th.black : active ? th.active : hovered ? th.ink : th.muted
    implicitHeight: 34
    implicitWidth: Math.max(34, contents.implicitWidth + (text ? 24 : 14))
    hoverEnabled: true
    opacity: enabled ? 1 : 0.42
    scale: pressed ? 0.96 : 1
    Behavior on scale {
        NumberAnimation {
            duration: th.motion.micro
            easing.type: Easing.OutCubic
        }
    }
    background: Rectangle {
        radius: th.space.button
        color: b.primary ? (b.hovered ? th.hover : th.accent) : b.active ? th.selected : b.hovered ? Qt.alpha(th.ink, 0.08) : b.plain ? "transparent" : th.raised
        border.color: b.visualFocus || b.active ? Qt.alpha(th.accent, 0.65) : b.plain || b.primary ? "transparent" : th.line
        Behavior on color {
            ColorAnimation {
                duration: th.motion.hover
            }
        }
        Rectangle {
            anchors.fill: parent
            radius: parent.radius
            color: Qt.alpha(th.white, 0.16)
            opacity: b.pressed ? 1 : 0
            Behavior on opacity {
                NumberAnimation {
                    duration: th.motion.micro
                }
            }
        }
    }
    contentItem: Item {
        implicitWidth: contents.implicitWidth
        implicitHeight: contents.implicitHeight
        RowLayout {
            id: contents
            spacing: 8
            anchors.centerIn: parent
            Glyph {
                visible: !!b.glyph
                name: b.glyph
                color: b.tint
                extent: 16
            }
            Txt {
                visible: !!b.text
                text: b.text
                size: 12
                strong: true
                color: b.primary ? th.black : b.active ? th.active : th.ink
                Layout.maximumWidth: Math.max(0, b.width - (b.glyph ? 42 : 18))
            }
        }
    }
    TooltipControl {
        visible: b.hovered && b.tip !== ""
        text: b.tip
    }
    Accessible.name: tip || text
}
