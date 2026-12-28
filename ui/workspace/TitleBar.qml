import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"

GlassSurface {
    radius: 0
    frost: true
    tint: th.base
    function maximize() {
        if (desk.visibility === Window.Maximized)
            desk.showNormal();
        else
            desk.showMaximized();
    }
    MouseArea {
        anchors.fill: parent
        onPressed: desk.startSystemMove()
        onDoubleClicked: parent.maximize()
    }
    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 8
        spacing: 6
        Image {
            source: "qrc:/assets/logo.svg"
            sourceSize: Qt.size(27, 27)
            Layout.rightMargin: 4
        }
        Txt {
            visible: !desk.narrow
            text: "SENTRIX"
            strong: true
            size: 16
            font.letterSpacing: 2
            Layout.rightMargin: 14
        }
        IconButton {
            glyph: "panel-left"
            tip: "Sidebar   Ctrl+B"
            onClicked: s.slim = !s.slim
        }
        GlassButton {
            glyph: "chevron-down"
            text: s.workspace
            plain: true
            Layout.maximumWidth: desk.narrow ? 112 : 170
            onClicked: s.dialog = 1
        }
        Item {
            Layout.fillWidth: true
        }
        GlassButton {
            Layout.preferredWidth: Math.min(390, desk.width * 0.29)
            Layout.minimumWidth: 100
            Layout.preferredHeight: 31
            onClicked: paletteBox.open()
            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 12
                anchors.rightMargin: 8
                spacing: 8
                Glyph {
                    name: "search"
                    extent: 14
                }
                Txt {
                    size: 12
                    text: desk.trv("Tìm kiếm hoặc chạy lệnh", "Search or run a command")
                    secondary: true
                    Layout.fillWidth: true
                }
                Txt {
                    mono: true
                    text: "Ctrl K"
                    size: 11
                    secondary: true
                    visible: parent.width > 172
                }
            }
        }
        Item {
            Layout.fillWidth: true
        }
        StatusBadge {
            text: s.offline ? desk.trv("Ngoại tuyến", "Offline") : "AI"
            tone: s.offline ? th.accent : th.warn
            visible: desk.width > 1030
        }
        IconButton {
            glyph: s.light ? "moon" : "sun"
            tip: "Theme"
            onClicked: s.light = !s.light
        }
        IconButton {
            glyph: "panels-top-left"
            tip: "Layout"
            onClicked: layoutMenu.popup()
            GlassMenu {
                id: layoutMenu
                Repeater {
                    model: desk.layouts
                    MenuItem {
                        text: (modelData === desk.layoutName ? "✓  " : "") + modelData
                        onTriggered: desk.restoreLayout(modelData, false)
                    }
                }
                MenuSeparator {}
                Action {
                    text: desk.trv("Lưu bố cục riêng", "Save custom layout")
                    onTriggered: desk.saveLayout("Custom Layout")
                }
                Action {
                    text: desk.trv("Đặt lại bố cục", "Reset layout")
                    onTriggered: desk.restoreLayout(desk.layoutName, true)
                }
            }
        }
        IconButton {
            glyph: "panel-right"
            tip: "Inspector"
            active: desk.floating || s.panel && desk.width >= 1000
            onClicked: {
                if (desk.width < 1000) {
                    desk.floating = !desk.floating;
                    s.panel = true;
                } else {
                    desk.floating = false;
                    s.panel = !s.panel;
                }
            }
        }
        Rectangle {
            Layout.leftMargin: 4
            Layout.rightMargin: 4
            width: 1
            height: 18
            color: th.line
        }
        IconButton {
            tip: "Minimize"
            onClicked: desk.showMinimized()
            Rectangle {
                width: 11
                height: 1
                color: th.muted
                anchors.centerIn: parent
            }
        }
        IconButton {
            tip: "Maximize"
            glyph: "square"
            onClicked: parent.parent.maximize()
        }
        IconButton {
            tip: "Close"
            glyph: "x"
            onClicked: desk.close()
        }
    }
}
