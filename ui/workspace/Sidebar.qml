import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../controls"
import "../glass"

GlassSurface {
    id: rail
    property bool small: s.slim || desk.compact
    property real span: small ? 56 : 214
    Layout.preferredWidth: span
    Layout.minimumWidth: span
    Layout.maximumWidth: span
    Behavior on span {
        NumberAnimation {
            duration: th.motion.sidebar
            easing.type: Easing.OutQuart
        }
    }
    radius: th.space.nav
    frost: true
    clip: true
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 8
        spacing: 6
        GlassButton {
            Layout.fillWidth: true
            Layout.preferredHeight: 38
            primary: true
            glyph: "file-up"
            text: rail.span > 150 ? desk.trv("Nhập tệp", "Import files") : ""
            enabled: !s.busy
            tip: "Ctrl+O"
            onClicked: desk.act("import")
        }
        Flickable {
            id: nav
            Layout.fillHeight: true
            Layout.fillWidth: true
            clip: true
            contentHeight: links.height
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar {
                policy: nav.contentHeight > nav.height ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff
            }
            Rectangle {
                id: pill
                width: nav.width
                height: rail.itemHeight
                radius: 10
                color: th.selected
                border.color: Qt.alpha(th.accent, 0.21)
                visible: s.page !== 12
                y: {
                    let i = rail.order.indexOf(s.page);
                    let labels = rail.order.slice(0, i).filter(n => n < 0).length;
                    return (i - labels) * rail.itemHeight + labels * (rail.small ? 12 : 28) + 2 * i;
                }
                Behavior on y {
                    NumberAnimation {
                        duration: th.motion.sidebar
                        easing.type: Easing.OutCubic
                    }
                }
                Rectangle {
                    x: 0
                    width: 3
                    height: 16
                    radius: 2
                    anchors.verticalCenter: parent.verticalCenter
                    color: th.hover
                }
            }
            Column {
                id: links
                width: nav.width
                spacing: 2
                Repeater {
                    id: navItems
                    model: rail.order
                    Item {
                        required property int modelData
                        required property int index
                        width: links.width
                        height: modelData < 0 ? (rail.small ? 12 : 28) : rail.itemHeight
                        property bool current: s.page === modelData
                        Rectangle {
                            anchors.fill: parent
                            radius: 9
                            color: hover.hovered && modelData >= 0 ? Qt.alpha(th.ink, 0.055) : "transparent"
                        }
                        Txt {
                            visible: modelData < 0 && !rail.small
                            x: 10
                            width: parent.width - 14
                            height: parent.height
                            secondary: true
                            size: 10
                            strong: true
                            font.letterSpacing: 1.25
                            text: modelData === -1 ? desk.trv("KHÔNG GIAN", "WORKSPACE") : modelData === -2 ? desk.trv("PHÂN TÍCH", "ANALYSIS") : desk.trv("DỮ LIỆU", "LIBRARY")
                        }
                        Rectangle {
                            visible: modelData < 0 && rail.small
                            width: parent.width - 16
                            height: 1
                            color: th.line
                            anchors.centerIn: parent
                        }
                        Glyph {
                            visible: modelData >= 0
                            name: desk.icons[modelData] || ""
                            x: 11
                            anchors.verticalCenter: parent.verticalCenter
                            color: parent.current ? th.active : hover.hovered ? th.ink : th.muted
                        }
                        Txt {
                            visible: modelData >= 0
                            anchors.verticalCenter: parent.verticalCenter
                            x: rail.small ? 34 : 40
                            width: Math.max(0, parent.width - 46)
                            text: desk.names[modelData] || ""
                            color: parent.current ? th.active : hover.hovered ? th.ink : Qt.tint(th.ink, Qt.alpha(th.muted, 0.42))
                            strong: parent.current
                            size: 13
                            opacity: rail.small ? 0 : 1
                            Behavior on x {
                                NumberAnimation {
                                    duration: th.motion.sidebar
                                }
                            }
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: th.motion.hover
                                }
                            }
                        }
                        HoverHandler {
                            id: hover
                        }
                        TapHandler {
                            enabled: modelData >= 0
                            onTapped: desk.go(modelData)
                        }
                        TooltipControl {
                            visible: rail.small && hover.hovered && modelData >= 0
                            text: desk.names[modelData] || ""
                        }
                    }
                }
            }
        }
        Rectangle {
            height: 1
            Layout.fillWidth: true
            color: th.line
        }
        GlassButton {
            Layout.fillWidth: true
            active: s.page === 12
            plain: true
            text: rail.small ? "" : desk.names[12]
            glyph: "settings"
            tip: "Ctrl+,"
            onClicked: desk.go(12)
        }
    }
    readonly property var order: [-1, 0, 14, 1, 2, -2, 3, 15, 13, 4, 5, 6, 7, -3, 8, 9, 10, 11]
    readonly property int itemHeight: Math.min(42, Math.max(30, Math.floor((nav.height - (small ? 36 : 84) - 32) / 15)))
}
