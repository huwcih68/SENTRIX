import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"

RowLayout {
    spacing: 6
    ListView {
        id: tabsView
        Layout.fillWidth: true
        Layout.fillHeight: true
        orientation: ListView.Horizontal
        spacing: 4
        clip: true
        model: desk.tabs
        currentIndex: desk.tabs.indexOf(s.page)
        onCurrentIndexChanged: Qt.callLater(() => positionViewAtIndex(currentIndex, ListView.Contain))
        delegate: Rectangle {
            required property int modelData
            required property int index
            property bool chosen: s.page === modelData
            height: tabsView.height
            width: Math.min(204, caption.implicitWidth + 74)
            radius: 9
            color: chosen ? th.raised : mouse.containsMouse ? th.surface : "transparent"
            border.color: chosen ? th.line : "transparent"
            Rectangle {
                visible: parent.chosen
                width: parent.width - 28
                height: 2
                anchors.bottom: parent.bottom
                anchors.horizontalCenter: parent.horizontalCenter
                color: th.accent
            }
            MouseArea {
                id: mouse
                anchors.fill: parent
                hoverEnabled: true
                acceptedButtons: Qt.LeftButton | Qt.MiddleButton
                onClicked: function (event) {
                    if (event.button === Qt.MiddleButton)
                        desk.closeTab(modelData);
                    else
                        desk.go(modelData);
                }
                onPositionChanged: function (event) {
                    if (pressed && Math.abs(event.x - pressX) > width * 0.7) {
                        let arr = desk.tabs.slice(), to = index + (event.x > pressX ? 1 : -1);
                        if (to >= 0 && to < arr.length) {
                            arr.splice(to, 0, arr.splice(index, 1)[0]);
                            desk.tabs = arr;
                        }
                    }
                }
                property real pressX
                onPressed: function (event) {
                    pressX = event.x;
                }
            }
            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 12
                anchors.rightMargin: 5
                spacing: 7
                Glyph {
                    name: desk.icons[modelData]
                    color: chosen ? th.active : th.muted
                    extent: 15
                }
                Txt {
                    id: caption
                    text: desk.names[modelData]
                    size: 12
                    strong: chosen
                    secondary: !chosen
                    Layout.fillWidth: true
                }
                IconButton {
                    glyph: "x"
                    Layout.preferredWidth: 23
                    Layout.preferredHeight: 23
                    onClicked: desk.closeTab(modelData)
                }
            }
        }
    }
    IconButton {
        glyph: "plus"
        tip: "Ctrl+K"
        onClicked: paletteBox.open()
    }
    IconButton {
        glyph: "terminal"
        active: s.bottom
        tip: "Ctrl+J"
        onClicked: {
            desk.floatingLog = false;
            s.bottom = !s.bottom;
        }
    }
}
