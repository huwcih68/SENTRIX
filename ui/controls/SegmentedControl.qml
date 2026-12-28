import QtQuick
import "../glass"

Row {
    id: bar
    property var options: []
    property int current: 0
    signal chosen(int value)
    spacing: 4
    Repeater {
        model: bar.options
        GlassButton {
            text: modelData
            active: index === bar.current
            plain: true
            onClicked: bar.chosen(index)
        }
    }
}
