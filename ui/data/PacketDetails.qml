import QtQuick
import QtQuick.Layouts
import "../controls"

Rectangle {
    id: detail
    color: th.surface
    radius: th.space.panel
    border.color: th.line
    clip: true
    property var selected: ({})
    signal picked(var field)
    function showField(f) {
        tree.expandRecursively();
        Qt.callLater(() => {
            for (let row = 0; row < tree.rows; row++) {
                let info = fieldModel.data(tree.index(row, 0), Qt.UserRole + 1);
                if (info && info.title === f.title && info.start === f.start) {
                    tree.positionViewAtRow(row, TableView.Contain);
                    break;
                }
            }
        });
    }
    Connections {
        target: desk
        function onSelectedFrame() {
            Qt.callLater(() => tree.expandRecursively());
        }
    }
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 8
        spacing: 4
        RowLayout {
            Layout.fillWidth: true
            Txt {
                text: desk.trv("Chi tiết gói tin", "Packet details")
                strong: true
                size: 12
                Layout.fillWidth: true
            }
            IconButton {
                glyph: "chevron-down"
                tip: "Expand"
                onClicked: tree.expandRecursively()
            }
            IconButton {
                glyph: "chevron-right"
                tip: "Collapse"
                onClicked: tree.collapseRecursively()
            }
        }
        AdvancedTree {
            id: tree
            Layout.fillWidth: true
            Layout.fillHeight: true
            model: fieldModel
            chosen: detail.selected
            onPicked: field => detail.picked(field)
        }
        Txt {
            Layout.fillWidth: true
            size: 11
            mono: true
            color: th.active
            text: selected.title ? "@" + selected.start + "  ·  " + selected.len + " B   " + (desk.packet.hex || "").slice(selected.start * 2, (selected.start + Math.min(24, selected.len)) * 2) : "—"
        }
    }
}
