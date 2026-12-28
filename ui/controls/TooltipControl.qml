import QtQuick
import QtQuick.Controls

ToolTip {
    id: tipControl
    delay: 450
    timeout: 5000
    contentItem: Text {
        text: tipControl.text
        color: th.ink
        font.pixelSize: 12
        textFormat: Text.PlainText
    }
    background: Rectangle {
        radius: th.space.control
        color: th.raised
        border.color: th.line
    }
}
