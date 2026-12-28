import QtQuick

Rectangle {
    property alias text: caption.text
    property color tone: th.tone(text)
    implicitHeight: 23
    implicitWidth: caption.implicitWidth + 28
    radius: 7
    color: Qt.alpha(tone, 0.115)
    Rectangle {
        width: 6
        height: 6
        radius: 3
        color: parent.tone
        x: 8
        anchors.verticalCenter: parent.verticalCenter
    }
    Txt {
        id: caption
        anchors.verticalCenter: parent.verticalCenter
        x: 19
        width: parent.width - 24
        size: 11
        strong: true
        color: s.light ? Qt.darker(parent.tone, 1.65) : Qt.lighter(parent.tone, 1.14)
    }
}
