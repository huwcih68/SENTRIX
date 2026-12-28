import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"

Rectangle {
    id: traffic
    radius: th.space.panel
    color: th.surface
    border.color: th.line
    property var previous: ({})
    property var current: desk.packet.http || {}
    property int mode: 0
    function body(p) {
        if (!p.no)
            return "—";
        if (mode === 2)
            return (p.hex || "").match(/.{1,32}/g)?.join("\n") || "";
        if (mode === 4)
            return (p.layers || []).map(l => l.title + "\n" + l.fields.map(f => "    " + f.title).join("\n")).join("\n");
        let h = p.http || {};
        if (!h.raw)
            return desk.trv("Gói này không chứa HTTP/1 đã giải mã.", "No decoded HTTP/1 message in this frame.");
        if (mode === 6)
            return h.headers ? [h.first].concat(h.headers).join("\n") : h.message;
        if (mode === 3)
            return h.json || "No complete JSON body";
        if (mode === 0)
            return (h.kind || "") + "   ·   " + p.time + " UTC\n" + (h.first || "") + "\n" + (h.headers || []).join("\n") + "\n\n" + (h.json || h.body || h.message || "");
        return h.raw;
    }
    Connections {
        target: desk
        function onTableUpdated(fresh) {
            if (fresh)
                traffic.previous = {};
        }
    }
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 8
        spacing: 6
        RowLayout {
            Layout.fillWidth: true
            ComboBoxControl {
                model: ["Pretty", "Raw · masked", "HEX", "JSON", "Tree", "Compare", desk.trv("Tiêu đề HTTP", "HTTP headers")]
                Layout.preferredWidth: 145
                onActivated: traffic.mode = currentIndex
            }
            Txt {
                text: (traffic.current.kind || desk.packet.protocol || "") + "   #" + (desk.packet.no || "—")
                Layout.fillWidth: true
                size: 12
            }
            GlassButton {
                glyph: "plus"
                text: traffic.previous.no ? "#" + traffic.previous.no : "A"
                tip: "Pin for comparison"
                onClicked: traffic.previous = desk.packet
            }
            IconButton {
                glyph: "files"
                onClicked: packetModel.copy(traffic.body(desk.packet))
            }
        }
        Txt {
            Layout.fillWidth: true
            visible: !!traffic.current.truncated || (traffic.mode === 5 && !!traffic.previous.http?.truncated)
            color: th.warn
            size: 11
            text: desk.trv("Bản xem trước chưa đầy đủ. Giới hạn 128 KiB và 200 tiêu đề mỗi gói.", "Incomplete preview. Up to 128 KiB and 200 headers per frame.")
            wrapMode: Text.Wrap
        }
        JsonTree {
            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: traffic.mode === 3
            source: visible ? (traffic.current.json || "") : ""
        }
        RowLayout {
            visible: traffic.mode !== 3
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 6
            Repeater {
                model: traffic.mode === 5 ? 2 : 1
                ScrollView {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    Layout.fillHeight: true
                    clip: true
                    TextArea {
                        readOnly: true
                        selectByMouse: true
                        color: th.ink
                        wrapMode: TextEdit.Wrap
                        font.pixelSize: 12
                        font.family: th.type.mono
                        textFormat: TextEdit.PlainText
                        text: {
                            let a = traffic.body(traffic.previous), b = traffic.body(desk.packet);
                            if (traffic.mode !== 5)
                                return b;
                            let x = (index ? b : a).split("\n"), y = (index ? a : b).split("\n");
                            return x.map((l, i) => (l === y[i] ? "  " : index ? "+ " : "- ") + l).join("\n");
                        }
                        background: Rectangle {
                            color: th.base
                            radius: 8
                        }
                    }
                }
            }
        }
    }
}
