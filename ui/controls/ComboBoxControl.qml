import QtQuick
import QtQuick.Controls
import "../glass"

ComboBox {
    id: box
    implicitHeight: 34
    implicitWidth: 160
    leftPadding: 12
    rightPadding: 28
    contentItem: Txt {
        text: box.displayText
        size: 12
    }
    indicator: Glyph {
        name: "chevron-down"
        extent: 14
        x: parent.width - 23
        y: (parent.height - height) / 2
    }
    background: Rectangle {
        color: th.raised
        border.color: box.activeFocus ? th.accent : th.line
        radius: th.space.button
    }
    delegate: ItemDelegate {
        required property int index
        required property var modelData
        width: ListView.view.width
        height: 34
        contentItem: Txt {
            text: String(modelData)
            size: 12
        }
        background: Rectangle {
            radius: 6
            color: parent.hovered || parent.index === box.highlightedIndex ? th.selected : "transparent"
        }
    }
    popup: Popup {
        y: box.height + 4
        width: Math.max(box.width, 170)
        padding: 6
        implicitHeight: Math.min(contentItem.implicitHeight + 12, 300)
        contentItem: ListView {
            clip: true
            implicitHeight: contentHeight
            model: box.popup.visible ? box.delegateModel : null
            currentIndex: box.highlightedIndex
            ScrollBar.vertical: ScrollBar {}
        }
        background: GlassPanel {}
    }
}
