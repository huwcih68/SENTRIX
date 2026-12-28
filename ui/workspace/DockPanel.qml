import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"

Rectangle {
    id: panel
    property string title
    property string glyph
    property int slot: 1
    property bool detached: slot === 1 ? desk.floating : desk.floatingLog
    default property alias content: host.data
    function floatPanel() {
        if (slot === 1)
            desk.floating = !desk.floating;
        else
            desk.floatingLog = !desk.floatingLog;
        desk.maximizedPanel = 0;
    }
    radius: th.space.panel
    color: th.surface
    border.color: th.line
    clip: true
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 1
        spacing: 0
        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 38
            Layout.leftMargin: 12
            Layout.rightMargin: 4
            spacing: 5
            Glyph {
                name: panel.glyph
                extent: 15
                color: th.active
            }
            Txt {
                Layout.fillWidth: true
                strong: true
                size: 12
                text: panel.title
                MouseArea {
                    anchors.fill: parent
                    property real start
                    onPressed: function (e) {
                        start = e.y;
                    }
                    onPositionChanged: function (e) {
                        if (pressed && !panel.detached && Math.abs(e.y - start) > 24)
                            panel.floatPanel();
                    }
                    onDoubleClicked: panel.floatPanel()
                }
            }
            IconButton {
                glyph: panel.detached ? "panel-left" : "arrow-up-right"
                tip: panel.detached ? "Dock" : "Undock"
                onClicked: panel.floatPanel()
            }
            IconButton {
                visible: !panel.detached
                glyph: "square"
                tip: "Maximize / Restore"
                onClicked: desk.maximizedPanel = desk.maximizedPanel === panel.slot ? 0 : panel.slot
            }
            IconButton {
                glyph: "x"
                tip: "Close"
                onClicked: {
                    if (panel.detached)
                        panel.floatPanel();
                    if (panel.slot === 1)
                        s.panel = false;
                    else
                        s.bottom = false;
                    desk.maximizedPanel = 0;
                }
            }
        }
        Rectangle {
            Layout.fillWidth: true
            height: 1
            color: th.line
        }
        Item {
            id: host
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
        }
    }
}
