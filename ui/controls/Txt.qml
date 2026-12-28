import QtQuick

Text {
    property bool mono: false
    property bool strong: false
    property bool secondary: false
    property int size: th.type.body
    font.family: mono ? th.type.mono : th.type.ui
    font.pixelSize: size
    font.weight: strong ? Font.DemiBold : Font.Normal
    color: secondary ? th.muted : th.ink
    textFormat: Text.PlainText
    verticalAlignment: Text.AlignVCenter
    elide: Text.ElideRight
}
