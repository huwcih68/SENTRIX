import QtQuick
import QtQuick.Controls
import "../controls"

TreeView {
    id: tree
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    property var chosen: ({})
    signal picked(var field)
    columnWidthProvider: () => Math.max(1, width - 10)
    ScrollBar.vertical: ScrollBar {}
    delegate: Rectangle {
        id: branch
        required property int row
        required property int column
        required property int depth
        required property bool expanded
        required property bool hasChildren
        required property bool isTreeNode
        required property var treeView
        required property string display
        readonly property var info: fieldModel.data(tree.index(row, column), Qt.UserRole + 1) || {}
        implicitWidth: tree.width
        implicitHeight: Math.max(23, th.rowHeight - 2)
        color: tree.chosen.title === info.title && tree.chosen.start === info.start ? th.selected : hover.hovered ? th.raised : "transparent"
        Glyph {
            visible: branch.hasChildren
            name: "chevron-right"
            extent: 14
            x: 6
            anchors.verticalCenter: parent.verticalCenter
            rotation: branch.expanded ? 90 : 0
            Behavior on rotation {
                NumberAnimation {
                    duration: th.motion.micro
                }
            }
        }
        Txt {
            x: 24 + branch.depth * 13
            width: parent.width - x - 6
            anchors.verticalCenter: parent.verticalCenter
            text: branch.display
            strong: branch.depth === 0
            mono: branch.depth > 0
            size: prefs.fontSize
            secondary: branch.depth > 0
        }
        HoverHandler {
            id: hover
        }
        TooltipControl {
            visible: hover.hovered && !!branch.info.description
            text: (branch.info.description || "") + "  ·  @" + branch.info.start + "  ·  " + branch.info.len + " B"
        }
        TapHandler {
            onTapped: function (event) {
                if (branch.hasChildren && event.position.x < 28)
                    tree.toggleExpanded(branch.row);
                else
                    tree.picked(branch.info);
            }
            onDoubleTapped: if (branch.hasChildren)
                tree.toggleExpanded(branch.row)
        }
    }
}
