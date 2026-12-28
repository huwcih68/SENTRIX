import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"

Rectangle {
    id: hex
    clip: true
    color: th.surface
    radius: th.space.panel
    border.color: th.line
    property var selected: ({})
    property string raw: desk.packet.hex || ""
    property int bytes: width < 540 && prefs.bytesPerLine === 16 ? 8 : prefs.bytesPerLine
    property int pitch: Math.round(prefs.fontSize * 1.67)
    signal picked(int offset)
    function highlight(f) {
        if (f.start !== undefined) {
            const first = Math.floor(f.start / bytes);
            const last = Math.floor((f.start + Math.max(1, f.len || 1) - 1) / bytes);
            // Keep a short, multi-line field fully visible. For long payloads, prefer its start.
            if (last > first && (last - first + 1) * Math.max(22, prefs.fontSize + 9) <= rows.height)
                rows.positionViewAtIndex(last, ListView.Contain);
            rows.positionViewAtIndex(first, ListView.Contain);
            const x = 60 + (f.start % bytes) * pitch;
            if (x < rows.contentX || x + pitch > rows.contentX + rows.width)
                rows.contentX = Math.max(0, Math.min(rows.contentWidth - rows.width, x - rows.width / 2));
        }
    }
    function ascii(v) {
        let num = parseInt(v, 16);
        return num >= 32 && num < 127 ? String.fromCharCode(num) : ".";
    }
    function copy(asciiOnly) {
        let a = selected.start || 0, b = selected.len || raw.length / 2;
        let val = raw.slice(2 * a, 2 * (a + b)).match(/../g) || [];
        packetModel.copy(asciiOnly ? val.map(ascii).join("") : val.join(" "));
    }
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 8
        spacing: 4
        RowLayout {
            Layout.fillWidth: true
            spacing: 4
            Txt {
                text: "HEX"
                strong: true
                size: 12
            }
            GlassInput {
                id: search
                Layout.fillWidth: true
                Layout.minimumWidth: 45
                implicitHeight: 28
                placeholderText: "AB FF / @0x10"
                font.family: th.type.mono
                font.pixelSize: 11
                onAccepted: {
                    let str = text.trim().replace(/ /g, "").toUpperCase(), pos = -1;
                    if (str.startsWith("@"))
                        pos = Number(str.slice(1));
                    else if (/^([0-9A-F]{2})+$/.test(str)) {
                        let i = hex.raw.indexOf(str);
                        while (i % 2 === 1)
                            i = hex.raw.indexOf(str, i + 1);
                        pos = i / 2;
                    }
                    if (Number.isInteger(pos) && pos >= 0 && pos < hex.raw.length / 2) {
                        hex.picked(pos);
                        rows.positionViewAtIndex(Math.floor(pos / hex.bytes), ListView.Center);
                    } else
                        s.notice = desk.trv("Không tìm thấy byte", "Byte range not found");
                }
            }
            ComboBoxControl {
                Layout.preferredWidth: 62
                implicitHeight: 28
                model: ["8", "16", "32"]
                currentIndex: model.indexOf(String(hex.bytes))
                onActivated: prefs.bytesPerLine = Number(currentText)
            }
            IconButton {
                glyph: "files"
                tip: "Copy"
                onClicked: copyMenu.popup()
                GlassMenu {
                    id: copyMenu
                    Action {
                        text: "Copy HEX"
                        onTriggered: hex.copy(false)
                    }
                    Action {
                        text: "Copy ASCII"
                        onTriggered: hex.copy(true)
                    }
                }
            }
        }
        ListView {
            id: rows
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            reuseItems: true
            boundsBehavior: Flickable.StopAtBounds
            model: Math.ceil(hex.raw.length / 2 / hex.bytes)
            contentWidth: 70 + hex.bytes * (hex.pitch + 9)
            flickableDirection: Flickable.AutoFlickDirection
            ScrollBar.vertical: ScrollBar {}
            ScrollBar.horizontal: ScrollBar {}
            delegate: Item {
                required property int index
                property int from: index * hex.bytes
                width: rows.contentWidth
                height: Math.max(22, prefs.fontSize + 9)
                Txt {
                    width: 60
                    height: parent.height
                    text: parent.from.toString(16).toUpperCase().padStart(6, "0")
                    mono: true
                    secondary: true
                    size: prefs.fontSize
                }
                Repeater {
                    model: Math.min(hex.bytes, Math.max(0, hex.raw.length / 2 - parent.from))
                    Item {
                        property int pos: parent.from + index
                        property string val: hex.raw.slice(pos * 2, pos * 2 + 2)
                        property bool onRange: pos >= hex.selected.start && pos < hex.selected.start + hex.selected.len
                        x: 60 + index * hex.pitch
                        width: hex.pitch
                        height: parent.height
                        Rectangle {
                            anchors.fill: parent
                            color: parent.onRange ? th.selected : "transparent"
                            border.color: parent.pos === hex.selected.start ? th.accent : "transparent"
                            radius: 3
                        }
                        Txt {
                            anchors.centerIn: parent
                            text: parent.val
                            mono: true
                            size: prefs.fontSize
                            color: parent.onRange ? th.active : th.ink
                        }
                        TapHandler {
                            onTapped: hex.picked(parent.pos)
                        }
                        Txt {
                            x: hex.bytes * hex.pitch + 8 + index * (9 - hex.pitch)
                            width: 9
                            height: parent.height
                            mono: true
                            size: prefs.fontSize
                            text: hex.ascii(parent.val)
                            color: parent.onRange ? th.active : th.muted
                            TapHandler {
                                onTapped: hex.picked(parent.parent.pos)
                            }
                        }
                    }
                }
            }
        }
    }
}
