import QtQuick
import QtQuick.Controls
import "../controls"

Menu {
    id: menu
    padding: 6
    implicitWidth: 224
    background: GlassPanel {
        frost: true
    }
    delegate: MenuItem {
        id: entry
        implicitHeight: 34
        contentItem: Txt {
            text: entry.text
            size: 12
        }
        background: Rectangle {
            radius: 6
            color: entry.highlighted ? th.selected : "transparent"
        }
    }
}
