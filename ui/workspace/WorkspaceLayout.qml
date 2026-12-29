import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../controls"
import "../glass"
import "../data"
import "../pages"

Item {
    id: area
    property alias exposure: exposurePage
    clip: true
    function trafficMode(value) {
        network.showTraffic(value);
    }
    function floatSnapshot(side) {
        return packetModel.snapshot(side ? sideWin : logWin, side ? 70 : 71);
    }
    function scrollToRow(i) {
        network.scrollToRow(i);
    }
    function selectByte(i) {
        network.selectByte(i);
        return network.field;
    }
    function graphMode(i) {
        graphView.selectMode(i);
    }
    function checkEvidenceGraph() {
        const g = graphView;
        const item = g.nodes.find(n => n.kind === "evidence" && n.findings > 0);
        if (!item)
            return false;
        const before = g.nodes.length;
        g.toggleGroup(item.ip);
        const collapsed = g.nodes.length < before && !g.edges.some(e => e[0][0] === item.ip);
        g.toggleGroup(item.ip);
        g.fit();
        const x = g.dx, y = g.dy, z = g.zoom;
        g.zoomAt(30, 20, 2);
        const anchored = Math.abs((30 - g.dx) / g.zoom - (30 - x) / z) < 0.001
                      && Math.abs((20 - g.dy) / g.zoom - (20 - y) / z) < 0.001;
        g.fit();
        return collapsed && g.nodes.length === before && anchored && g.zoom === z
            && g.edges.every(e => e[0].every(id => g.nodes.some(n => n.ip === id)));
    }
    function dimensions() {
        return [side.width, lower.height, network.splitSizes()];
    }
    function resizePanels(a) {
        side.SplitView.preferredWidth = a[0] || 304;
        lower.SplitView.preferredHeight = a[1] || 170;
        network.setSizes(a[2] || []);
    }
    TabManager {
        id: strip
        width: parent.width
        height: desk.height < 540 ? 30 : 36
    }
    SplitContainer {
        orientation: Qt.Vertical
        anchors.fill: parent
        anchors.topMargin: strip.height + 8
        SplitContainer {
            visible: desk.maximizedPanel !== 2
            SplitView.fillHeight: true
            SplitView.minimumHeight: 110
            Item {
                id: center
                clip: true
                SplitView.fillWidth: true
                SplitView.minimumWidth: Math.min(420, area.width)
                visible: desk.maximizedPanel !== 1
                Item {
                    id: stage
                    anchors.fill: parent
                    Network {
                        id: network
                        anchors.fill: parent
                        visible: s.page === 3
                    }
                    Exposure {
                        id: exposurePage
                        anchors.fill: parent
                        visible: s.page === 15
                    }
                    Records {
                        id: records
                        anchors.fill: parent
                        visible: ![1, 3, 12, 13, 14, 15].includes(s.page)
                    }
                    Tasks {
                        anchors.fill: parent
                        visible: s.page === 14
                    }
                    Chat {
                        anchors.fill: parent
                        visible: s.page === 1
                    }
                    Preferences {
                        anchors.fill: parent
                        visible: s.page === 12
                    }
                    Graph {
                        id: graphView
                        anchors.fill: parent
                        visible: s.page === 13
                    }
                    Connections {
                        target: s
                        function onPageChanged() {
                            if (th.motion.page)
                                reveal.restart();
                        }
                    }
                    ParallelAnimation {
                        id: reveal
                        NumberAnimation {
                            target: stage
                            property: "opacity"
                            from: 0.5
                            to: 1
                            duration: th.motion.page
                            easing.type: Easing.OutCubic
                        }
                        NumberAnimation {
                            target: stage
                            property: "scale"
                            from: 0.992
                            to: 1
                            duration: th.motion.page
                            easing.type: Easing.OutQuart
                        }
                    }
                }
            }
            Item {
                id: side
                visible: s.panel && !desk.floating && desk.maximizedPanel !== 2 && (desk.maximizedPanel === 1 || (!desk.narrow && s.page !== 12 && desk.width >= 1000))
                SplitView.preferredWidth: Math.min(312, desk.width * 0.227)
                SplitView.minimumWidth: 230
                SplitView.maximumWidth: desk.maximizedPanel === 1 ? area.width : area.width * 0.43
                SplitView.fillWidth: desk.maximizedPanel === 1
            }
        }
        Item {
            id: lower
            visible: s.bottom && !desk.floatingLog && desk.maximizedPanel !== 1
            SplitView.preferredHeight: Math.min(180, area.height * 0.35)
            SplitView.minimumHeight: 85
            SplitView.fillHeight: desk.maximizedPanel === 2
        }
    }
    Window {
        id: sideWin
        visible: desk.floating
        title: "SENTRIX · Inspector"
        width: 380
        height: 600
        minimumWidth: 260
        minimumHeight: 250
        color: th.bg
        onClosing: desk.floating = false
    }
    Window {
        id: logWin
        visible: desk.floatingLog
        title: "SENTRIX · Logs"
        width: 780
        height: 330
        minimumWidth: 320
        minimumHeight: 140
        color: th.bg
        onClosing: desk.floatingLog = false
    }
    DockPanel {
        parent: desk.floating ? sideWin.contentItem : side
        anchors.fill: parent
        title: s.page === 1 ? desk.trv("Hoạt động AI", "Agent activity") : s.page === 3 ? "AI Inspector" : desk.trv("Chi tiết", "Inspector")
        glyph: s.page === 1 ? "workflow" : "panel-right"
        ExposureInspector {
            anchors.fill: parent
            visible: s.page === 15
            page: exposurePage
        }
        Inspector {
            visible: s.page !== 15
            anchors.fill: parent
        }
    }
    DockPanel {
        slot: 2
        parent: desk.floatingLog ? logWin.contentItem : lower
        anchors.fill: parent
        title: desk.trv("Nhật ký thực thi", "Execution log")
        glyph: "terminal"
        LogViewer {
            anchors.fill: parent
        }
    }
}
