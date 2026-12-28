import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"

GlassToolbar {
    id: bar
    property string error: ""
    function tokens(text) {
        return text.match(/"[^"]*"|[\w.:]+|\s+|[^\w.:\s"]+|"/gu) || [];
    }
    readonly property var fields: ["tcp", "udp", "dns", "arp", "icmp", "tls", "http", "ip", "ipv6", "icmpv6", "802.11", "ip.addr", "ip.src", "ip.dst", "ip.ttl", "tcp.port", "udp.port", "tcp.srcport", "tcp.dstport", "udp.srcport", "udp.dstport", "frame.len", "frame.number", "frame.protocol", "tcp.flags", "dns.qry.name", "info"]
    readonly property var ops: ["==", "!=", ">", "<", ">=", "<=", "&&", "||", "!", "contains", "matches"]
    readonly property color tone: !editor.text ? th.muted : error.startsWith("Unsupported") ? th.warn : error ? th.critical : th.ok
    function apply() {
        check.stop();
        error = backend.validate(editor.text);
        if (!error) {
            editor.focus = false;
            suggest.close();
            desk.filterPackets(editor.text.trim());
        } else
            s.notice = error;
    }
    function toggleSave() {
        let f = editor.text.trim();
        if (!f || backend.validate(f))
            return;
        desk.saved = desk.saved.includes(f) ? desk.saved.filter(v => v !== f) : desk.saved.concat([f]);
        let map = JSON.parse(prefs.favorites);
        map[s.workspace] = desk.saved;
        prefs.favorites = JSON.stringify(map);
    }
    Connections {
        target: desk
        function onAppliedChanged() {
            editor.text = desk.applied;
        }
        function onSearchRequested() {
            if (s.page === 3)
                editor.forceActiveFocus();
        }
    }
    Timer {
        id: check
        interval: 160
        onTriggered: {
            bar.error = backend.validate(editor.text);
            if (editor.activeFocus && editor.text && hints.count)
                suggest.open();
            else
                suggest.close();
        }
    }
    RowLayout {
        anchors.fill: parent
        anchors.margins: 6
        spacing: 4
        IconButton {
            glyph: "list-filter"
            tip: "Filter builder"
            onClicked: builder.open()
        }
        GlassInput {
            id: editor
            Layout.fillWidth: true
            Layout.minimumWidth: 80
            implicitHeight: 32
            outline: bar.tone
            placeholderText: "tcp && ip.src == 192.168.1.10"
            font.family: th.type.mono
            font.pixelSize: 12
            color: syntax.visible ? "transparent" : th.ink
            rightPadding: 30
            Row {
                id: syntax
                anchors.left: parent.left
                anchors.leftMargin: editor.leftPadding
                anchors.verticalCenter: parent.verticalCenter
                visible: editor.text.length <= 512 && !editor.activeFocus && !bar.error && editor.text.length > 0 && editor.contentWidth < editor.width - editor.leftPadding - editor.rightPadding
                Repeater {
                    model: !editor.activeFocus && editor.text.length <= 512 ? bar.tokens(editor.text) : []
                    Text {
                        text: modelData
                        textFormat: Text.PlainText
                        font: editor.font
                        color: bar.fields.includes(text) ? th.active : bar.ops.includes(text) ? (s.light ? Qt.darker(th.info, 1.8) : th.info) : th.ink
                    }
                }
            }
            onTextChanged: check.restart()
            onAccepted: bar.apply()
            Keys.onDownPressed: if (suggest.opened)
                hints.incrementCurrentIndex()
            Keys.onUpPressed: if (suggest.opened)
                hints.decrementCurrentIndex()
            Keys.onTabPressed: if (suggest.opened && hints.count)
                hints.choose(hints.currentIndex)
            IconButton {
                visible: !!editor.text
                glyph: "x"
                anchors.right: parent.right
                onClicked: {
                    editor.clear();
                    bar.apply();
                }
            }
            TooltipControl {
                visible: editor.hovered && !!bar.error
                text: bar.error
            }
            Popup {
                id: suggest
                y: editor.height + 4
                width: Math.min(340, editor.width)
                height: Math.min(200, hints.contentHeight + 12)
                padding: 6
                focus: false
                background: GlassPanel {}
                contentItem: ListView {
                    id: hints
                    clip: true
                    property string token: editor.text.split(/\s+/).pop()
                    model: bar.fields.concat(bar.ops).filter(v => v.startsWith(token) && v !== token)
                    function choose(i) {
                        if (i < 0)
                            return;
                        editor.text = editor.text.slice(0, editor.text.length - token.length) + model[i] + " ";
                        editor.forceActiveFocus();
                        check.stop();
                        suggest.close();
                    }
                    delegate: GlassButton {
                        width: hints.width
                        plain: true
                        text: modelData
                        active: ListView.isCurrentItem
                        onClicked: hints.choose(index)
                    }
                }
            }
        }
        IconButton {
            glyph: "folder-plus"
            tip: "Save / remove filter"
            active: desk.saved.includes(editor.text.trim())
            onClicked: bar.toggleSave()
        }
        IconButton {
            glyph: "history"
            tip: "Saved filters / History"
            onClicked: history.open()
            Popup {
                id: history
                y: parent.height + 4
                x: parent.width - width
                width: 340
                height: Math.max(50, Math.min(270, list.contentHeight + 12))
                padding: 6
                background: GlassPanel {}
                contentItem: ListView {
                    id: list
                    clip: true
                    model: desk.saved.concat(desk.filterHistory)
                    delegate: GlassButton {
                        width: list.width
                        plain: true
                        text: modelData
                        onClicked: {
                            editor.text = modelData;
                            history.close();
                            bar.apply();
                        }
                    }
                    Txt {
                        visible: !list.count
                        anchors.centerIn: parent
                        text: desk.trv("Chưa có bộ lọc", "No saved filters")
                        secondary: true
                    }
                }
            }
        }
        GlassButton {
            primary: true
            glyph: "arrow-right"
            tip: bar.error || "Apply"
            enabled: !s.busy
            onClicked: bar.apply()
        }
    }
    GlassDialog {
        id: builder
        width: Math.min(580, desk.width - 40)
        height: 170
        ColumnLayout {
            anchors.fill: parent
            Txt {
                text: "Filter builder"
                strong: true
                size: 16
            }
            RowLayout {
                ComboBoxControl {
                    id: key
                    model: bar.fields.slice(11)
                }
                ComboBoxControl {
                    id: op
                    model: ["==", "!=", ">", "<", ">=", "<=", "contains", "matches"]
                    Layout.preferredWidth: 116
                }
                GlassInput {
                    id: value
                    Layout.fillWidth: true
                    placeholderText: "Value"
                }
            }
            GlassButton {
                text: "Apply"
                primary: true
                onClicked: {
                    editor.text = key.currentText + " " + op.currentText + " \"" + value.text + "\"";
                    builder.close();
                    bar.apply();
                }
            }
        }
    }
}
