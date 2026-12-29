import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"
import "../workspace"
import "../data"

ColumnLayout {
    id: net
    objectName: "networkAnalysis"
    function selectByte(i) {
        hex.picked(i);
        hex.highlight(field);
    }
    function scrollToRow(i) {
        grid.scrollToRow(i);
    }
    spacing: 8
    property var field: ({})
    property bool details: true
    property bool traffic: false
    property bool vertical: false
    property bool tiny: height <= 330
    property bool drill: false
    function showTraffic(flag) {
        traffic = flag;
        details = true;
        drill = tiny;
    }
    onTinyChanged: drill = false
    function splitSizes() {
        return [detailSplit.height, tree.width, details, vertical];
    }
    function setSizes(a) {
        detailSplit.SplitView.preferredHeight = a[0] || Math.max(160, height * 0.43);
        tree.SplitView.preferredWidth = a[1] || width * 0.4;
        details = a[2] ?? true;
        vertical = a[3] || false;
    }
    Connections {
        target: desk
        function onSelectedFrame() {
            net.field = {};
            const packet = desk.packet;
            if (packet.traceField) {
                net.showTraffic(false);
                for (let layer of packet.layers) {
                    const target = layer.fields.find(f => f.name === packet.traceField);
                    if (!target)
                        continue;
                    net.field = target;
                    Qt.callLater(() => {
                        if (desk.packet === packet && net.field === target) {
                            tree.showField(target);
                            hex.highlight(target);
                        }
                    });
                    return;
                }
                s.notice = desk.trv("Không xác định được trường trong gói đã chọn.", "Field unavailable in the selected frame.");
            }
            if (!net.traffic)
                hex.highlight({
                    start: 0
                });
        }
        function onTableUpdated() {
            net.field = {};
        }
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: 6
        visible: net.height > 350 || net.drill
        Glyph {
            name: "activity"
            color: th.active
            Layout.leftMargin: 6
        }
        Txt {
            text: desk.filename || desk.names[3]
            strong: true
            size: 14
            Layout.fillWidth: true
        }
        Txt {
            text: desk.count + " / " + desk.frames
            mono: true
            secondary: true
            size: 11
        }
        IconButton {
            glyph: "scan-line"
            visible: !!desk.packet.src
            tip: "Asset details"
            onClicked: {
                desk.go(15)
                workspace.exposure.related(1,desk.packet.src)
            }
        }
        IconButton {
            glyph: "list-checks"
            tip: "Bookmarks"
            active: desk.marked
            onClicked: {
                desk.marked = !desk.marked;
                desk.filterPackets(desk.applied);
            }
        }
        GlassButton {
            visible: net.width > 520
            text: "HTTP"
            active: net.traffic
            onClicked: {
                net.showTraffic(!net.traffic);
            }
        }
        IconButton {
            glyph: "network"
            tip: desk.names[13]
            onClicked: desk.go(13)
        }
        IconButton {
            glyph: "panels-top-left"
            tip: "Split"
            onClicked: net.vertical = !net.vertical
        }
        IconButton {
            glyph: "chevron-down"
            active: net.details
            tip: "Details"
            onClicked: if (net.tiny)
                net.drill = false
            else
                net.details = !net.details
        }
        IconButton {
            glyph: "settings"
            tip: "Columns"
            onClicked: grid.columnDialog()
        }
        IconButton {
            glyph: "download"
            tip: "Export TSV"
            enabled: grid.ranges.length > 0
            onClicked: grid.selection("packet-export")
        }
        IconButton {
            glyph: "x"
            visible: !!desk.frames
            tip: "Close capture"
            onClicked: desk.act("close-capture")
        }
    }
    RowLayout {
        Layout.fillWidth: true
        visible: !net.drill
        FilterEditor {
            Layout.fillWidth: true
            Layout.preferredHeight: 44
        }
        IconButton {
            visible: net.tiny
            glyph: "file-search"
            tip: "Details"
            enabled: desk.count > 0
            onClicked: {
                net.details = true;
                net.drill = true;
            }
        }
    }
    SplitContainer {
        Layout.fillHeight: true
        Layout.fillWidth: true
        orientation: Qt.Vertical
        AdvancedTable {
            id: grid
            visible: !net.drill
            SplitView.fillHeight: true
            SplitView.minimumHeight: 70
            onExpand: if (net.tiny) {
                net.details = true;
                net.drill = true;
            } else
                net.details = !net.details
        }
        SplitContainer {
            id: detailSplit
            visible: net.details && desk.frames > 0 && (!net.tiny || net.drill)
            SplitView.fillHeight: net.drill
            orientation: net.vertical ? Qt.Vertical : Qt.Horizontal
            SplitView.preferredHeight: net.height * 0.43
            SplitView.minimumHeight: 118
            Traffic {
                visible: net.traffic
                SplitView.fillWidth: true
                SplitView.fillHeight: true
            }
            PacketDetails {
                id: tree
                visible: !net.traffic
                SplitView.preferredWidth: net.width * 0.4
                SplitView.preferredHeight: detailSplit.height / 2
                SplitView.minimumWidth: 148
                SplitView.minimumHeight: 60
                selected: net.field
                onPicked: function (f) {
                    net.field = f;
                    hex.highlight(f);
                }
            }
            HexViewer {
                id: hex
                visible: !net.traffic
                SplitView.fillWidth: !net.vertical
                SplitView.fillHeight: net.vertical
                SplitView.minimumWidth: 240
                SplitView.minimumHeight: 60
                selected: net.field
                onPicked: function (offset) {
                    let best = {
                        start: offset,
                        len: 1,
                        title: "Byte " + offset
                    };
                    let limit = Infinity;
                    for (let l of desk.packet.layers || [])
                        for (let f of [l].concat(l.fields)) {
                            if (offset >= f.start && offset < f.start + f.len && f.len <= limit) {
                                best = f;
                                limit = f.len;
                            }
                        }
                    net.field = best;
                    tree.showField(best);
                }
            }
        }
    }
}
