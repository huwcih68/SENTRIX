import QtQuick
import QtQuick.Layouts
import QtCore
import QtQuick.Controls
import "../controls"
import "../glass"
import "../charts"

Rectangle {
    id: graph
    property var exposureGraph: null
    signal inspectRow(var row)
    function saveSvg() {
        const b = bounds
        let svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="' + [b.x,b.y,b.width,b.height].join(" ") + '"><rect width="100%" height="100%" x="'+b.x+'" y="'+b.y+'" fill="'+th.surface+'"/>'
        for (const edge of edges) {
            let a = point(nodes.findIndex(v=>v.ip===edge[0][0])), z = point(nodes.findIndex(v=>v.ip===edge[0][1]))
            svg += '<line x1="'+a[0]+'" y1="'+a[1]+'" x2="'+z[0]+'" y2="'+z[1]+'" stroke="'+th.accent+'"/>'
        }
        nodes.forEach((v,i)=>{
            const p=point(i), label=String(v.label||v.ip).replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;")
            svg+='<circle cx="'+p[0]+'" cy="'+p[1]+'" r="12" fill="'+th.accent+'"/><text text-anchor="middle" x="'+p[0]+'" y="'+(p[1]+31)+'" fill="'+th.ink+'" font-size="11">'+label+'</text>'
        })
        desk.act("svg",svg+'</svg>')
    }
    function selectMode(i) {
        mode.currentIndex = i;
    }
    clip: true
    radius: th.space.panel
    color: th.base
    border.color: th.line
    readonly property bool relational: !!exposureGraph || mode.currentIndex >= 10 && mode.currentIndex <= 13
    readonly property bool diagram: mode.currentIndex === 0 || relational
    property var folded: []
    readonly property bool small: view.height < 260
    property bool neighborhood: false
    property var extra: {
        if (exposureGraph) {
            const shown = exposureGraph.nodes.filter(v=>!v.parentId || !folded.includes(v.parentId))
            const keys = new Set(shown.map(n=>n.ip))
            return {nodes: shown, edges: exposureGraph.edges.filter(e=>e[0].every(k=>keys.has(k)))}
        }
        let nodes = [], edges = [], known = new Set();
        function add(k, label, fields) {
            if (!known.has(k) && nodes.length < 48) {
                known.add(k);
                nodes.push(Object.assign({
                    ip: k,
                    label: label
                }, fields));
            }
        }
        function link(a, b) {
            if (known.has(a) && known.has(b))
                edges.push([[a, b], [1, 0]]);
        }
        if (mode.currentIndex === 10 || mode.currentIndex === 11) {
            for (let task of s.tasks.slice(0, 24))
                add(task.id, task.name, {
                    state: task.state,
                    scope: task.scope,
                    created: task.created,
                    kind: "task"
                });
            for (let task of s.tasks.slice(0, 24)) {
                if (mode.currentIndex === 11 && task.parent)
                    link(task.parent, task.id);
                if (mode.currentIndex === 10)
                    for (let a of task.agents) {
                        add(a, a, {
                            kind: "agent"
                        });
                        link(a, task.id);
                    }
            }
        } else if (mode.currentIndex === 12 || mode.currentIndex === 13) {
            let prev = "";
            for (let item of s.relations) {
                if (mode.currentIndex === 12)
                    add(item.id, item.name, {
                        kind: "evidence",
                        hash: item.hash,
                        created: item.created,
                        findings: item.findings.length,
                        key: "r:" + item.id
                    });
                if (mode.currentIndex === 12 && folded.includes(item.id))
                    continue;
                for (let f of item.findings) {
                    add(f.id, f.title, {
                        kind: "finding",
                        state: f.status,
                        severity: f.severity,
                        created: item.created,
                        key: "f:" + f.id
                    });
                    if (mode.currentIndex === 12)
                        link(item.id, f.id);
                    else {
                        if (prev)
                            link(prev, f.id);
                        prev = f.id;
                    }
                }
            }
        }
        return {
            nodes: nodes,
            edges: edges
        };
    }
    property var nodes: relational ? extra.nodes : (desk.stats.nodes || [])
    property var edges: relational ? extra.edges : (desk.stats.links || [])
    property var selected: []
    property real zoom: 1
    property var positions: new Map()
    property real dx: 0
    property real dy: 0
    function reset() {
        selected = [];
        neighborhood = false;
        positions = new Map();
        folded = [];
        desk.node = {};
        Qt.callLater(fit);
    }
    Connections {
        target: s
        function onWorkspaceChanged() {
            find.clear();
            graph.reset();
        }
    }
    onNodesChanged: {
        // Model refreshes can reorder nodes. Never attach an old position to a new ID.
        const ids = new Set(nodes.map(n => n.ip));
        const kept = new Map();
        positions.forEach((p, id) => { if (ids.has(id)) kept.set(id, p); });
        positions = kept;
        selected = selected.filter(id => ids.has(id));
        if (!selected.length)
            neighborhood = false;
        if (desk.node.ip && diagram)
            desk.node = nodes.find(n => n.ip === desk.node.ip) || {};
        if (!kept.size && !selected.length)
            Qt.callLater(fit);
    }
    function toggleGroup(id) {
        folded = folded.includes(id) ? folded.filter(k => k !== id) : folded.concat([id]);
    }
    function point(i) {
        if (i < 0 || i >= nodes.length)
            return [0, 0];
        const saved = positions.get(nodes[i].ip);
        if (saved)
            return saved;
        if (relational || nodes.length > 13 || small) {
            const cols = Math.max(1, Math.ceil(Math.sqrt(nodes.length * 1.3)));
            const row = Math.floor(i / cols);
            const count = Math.min(cols, nodes.length - row * cols);
            return [(i % cols - (count - 1) / 2) * 158, (row - (Math.ceil(nodes.length / cols) - 1) / 2) * 102];
        }
        let a = i === 0 ? 0 : (i - 1) * Math.PI * 2 / Math.max(1, Math.min(12, nodes.length - 1)) - Math.PI / 2;
        let radius = i === 0 ? 0 : i <= 12 ? 0.34 : 0.34 + Math.ceil((i - 12) / 12) * 0.15;
        return [Math.cos(a) * radius * Math.max(620,view.width), Math.sin(a) * radius * Math.max(460,view.height)];
    }
    readonly property var bounds: {
        let left = Infinity, right = -Infinity, top = Infinity, bottom = -Infinity;
        for (let i = 0; i < nodes.length; ++i) {
            if (neighborhood && !isNeighbor(nodes[i].ip))
                continue;
            const p = point(i);
            left = Math.min(left, p[0] - 72);
            right = Math.max(right, p[0] + 72);
            top = Math.min(top, p[1] - 36);
            bottom = Math.max(bottom, p[1] + 56);
        }
        return isFinite(left) ? Qt.rect(left, top, right-left, bottom-top) : Qt.rect(-1,-1,2,2);
    }
    function fit() {
        if (!diagram || view.width <= 0 || view.height <= 0)
            return;
        zoom = Math.min(1, view.width / bounds.width, view.height / bounds.height);
        dx = -(bounds.x + bounds.width / 2) * zoom;
        dy = -(bounds.y + bounds.height / 2) * zoom;
    }
    function zoomAt(x, y, factor) {
        const next = Math.max(0.05, Math.min(5, zoom * factor));
        dx = x - (x - dx) * next / zoom;
        dy = y - (y - dy) * next / zoom;
        zoom = next;
    }
    function isNeighbor(ip) {
        return !selected.length || selected.includes(ip) || edges.some(e => (e[0][0] === ip && selected.includes(e[0][1])) || (e[0][1] === ip && selected.includes(e[0][0])));
    }
    function focusNode(i) {
        if (i < 0)
            return;
        let n = nodes[i], p = point(i);
        selected = [n.ip];
        desk.node = n;
        if(exposureGraph) inspectRow(n.row)
        s.panel = true;
        if (desk.width < 1000)
            desk.floating = true;
        dx = -p[0] * zoom;
        dy = -p[1] * zoom;
    }
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 10
        RowLayout {
            Layout.fillWidth: true
            ComboBoxControl {
                id: mode
                visible: !graph.exposureGraph
                onCurrentIndexChanged: graph.reset()
                Layout.preferredWidth: Math.min(204, graph.width * 0.35)
                model: ["Network topology", "Conversations", "Endpoints", "Protocols", "Traffic timeline", "Bandwidth · B/s", "Packet rate · pps", "DNS queries", "TCP timeline", "Review timeline", "Agent assignments", "Task lineage", "Evidence links", "Finding chronology", "Wireless channels"]
            }
            SearchField {
                id: find
                placeholderText: graph.relational ? desk.trv("Tìm nút", "Find node") : "IP / host"
                Layout.fillWidth: true
                Layout.minimumWidth: 65
                onAccepted: graph.focusNode(graph.nodes.findIndex(n => (n.label || n.ip).toLowerCase().includes(text.toLowerCase())))
            }
            ComboBoxControl {
                id: proto
                visible: graph.width > 620 && !graph.relational
                model: ["All"].concat(Object.keys(desk.stats.protocols || {}))
                Layout.preferredWidth: 100
                onActivated: desk.filterPackets(currentIndex ? "frame.protocol == " + currentText : "")
            }
            IconButton {
                visible: graph.selected.length > 0
                glyph: "list-filter"
                active: graph.neighborhood
                tip: "Related nodes only"
                onClicked: graph.neighborhood = !graph.neighborhood
            }
            IconButton {
                visible: graph.diagram && graph.nodes.length > 0
                glyph: "scan-line"
                tip: desk.trv("Vừa khung", "Fit to view")
                onClicked: graph.fit()
            }
            IconButton {
                glyph: "refresh-cw"
                tip: desk.trv("Đặt lại bố cục", "Reset layout")
                onClicked: graph.reset()
            }
            GlassButton {
                text: "SVG"
                visible: graph.diagram && graph.width > 500
                enabled: graph.nodes.length > 0
                onClicked: graph.saveSvg()
            }
            IconButton {
                glyph: "download"
                tip: "PNG"
                enabled: graph.nodes.length > 0 || desk.frames > 0
                onClicked: plot.grabToImage(img => {
                    if (img.saveToFile(packetModel.local(StandardPaths.writableLocation(StandardPaths.PicturesLocation)) + "/SENTRIX-" + Date.now() + ".png"))
                        s.notice = "PNG saved";
                    else
                        s.notice = "PNG export failed";
                })
            }
        }
        Rectangle {
            id: plot
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: th.surface
            radius: 12
            clip: true

            Item {
                id: view
                anchors.fill: parent
                visible: graph.diagram
                MouseArea {
                    anchors.fill: parent
                    property real px
                    property real py
                    onPressed: function (e) {
                        px = e.x;
                        py = e.y;
                    }
                    onPositionChanged: function (e) {
                        if (pressed) {
                            graph.dx += e.x - px;
                            graph.dy += e.y - py;
                            px = e.x;
                            py = e.y;
                        }
                    }
                    onWheel: function (e) {
                        graph.zoomAt(e.x - width / 2, e.y - height / 2, Math.pow(1.12, e.angleDelta.y / 120));
                    }
                }
                Item {
                    x: view.width / 2 + graph.dx
                    y: view.height / 2 + graph.dy
                    scale: graph.zoom
                    Repeater {
                        model: graph.edges
                        Rectangle {
                            property int a: graph.nodes.findIndex(n => n.ip === modelData[0][0])
                            property int b: graph.nodes.findIndex(n => n.ip === modelData[0][1])
                            property var p: graph.point(a)
                            property var q: graph.point(b)
                            x: p[0]
                            y: p[1]
                            visible: a >= 0 && b >= 0 && (!graph.neighborhood || graph.selected.some(ip => modelData[0].includes(ip)))
                            transformOrigin: Item.Left
                            rotation: Math.atan2(q[1] - y, q[0] - x) * 180 / Math.PI
                            width: Math.hypot(q[1] - y, q[0] - x)
                            height: Math.min(5, 1 + Math.log10(1 + modelData[1][0]))
                            color: graph.selected.some(ip => modelData[0].includes(ip)) ? th.hover : Qt.alpha(th.accent, 0.42)
                        }
                    }
                    Repeater {
                        model: graph.nodes
                        Item {
                            id: host
                            property var pt: graph.point(index)
                            x: pt[0] - width / 2
                            y: pt[1] - height / 2
                            width: graph.small ? 24 : 44
                            height: width
                            visible: !graph.neighborhood || graph.isNeighbor(modelData.ip)
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: th.motion.hover
                                }
                            }
                            Behavior on x {
                                enabled: !dragMouse.pressed
                                NumberAnimation {
                                    duration: th.motion.page
                                    easing.type: Easing.OutCubic
                                }
                            }
                            Behavior on y {
                                enabled: !dragMouse.pressed
                                NumberAnimation {
                                    duration: th.motion.page
                                    easing.type: Easing.OutCubic
                                }
                            }
                            opacity: graph.isNeighbor(modelData.ip) && (modelData.label || modelData.ip).toLowerCase().includes(find.text.toLowerCase()) ? 1 : 0.24
                            Rectangle {
                                anchors.fill: parent
                                radius: 22
                                color: Qt.tint(th.base, th.selected)
                                border.color: graph.selected.includes(modelData.ip) ? th.hover : th.tone(modelData.severity || modelData.state)
                                border.width: 2
                                Glyph {
                                    anchors.centerIn: parent
                                    name: ({
                                            task: "list-checks",
                                            agent: "workflow",
                                            finding: "shield-alert",
                                            evidence: "folder-lock"
                                        })[modelData.kind] || "network"
                                    color: th.active
                                    extent: graph.small ? 13 : 20
                                }
                            }
                            Txt {
                                anchors.horizontalCenter: parent.horizontalCenter
                                y: parent.height + 3
                                size: graph.small ? 10 : 12
                                mono: true
                                width: graph.small ? 94 : 128
                                horizontalAlignment: Text.AlignHCenter
                                text: modelData.label || modelData.ip
                            }
                            MouseArea {
                                id: dragMouse
                                anchors.fill: parent
                                property real px
                                property real py
                                onPressed: function (e) {
                                    px = e.x;
                                    py = e.y;
                                    const id = modelData.ip;
                                    graph.selected = !(e.modifiers & Qt.ControlModifier) ? [id] : graph.selected.includes(id) ? graph.selected.filter(v => v !== id) : graph.selected.concat([id]);
                                    if (!graph.selected.length)
                                        graph.neighborhood = false;
                                    desk.node = graph.nodes.find(n => n.ip === graph.selected[graph.selected.length-1]) || {};
                                    if(graph.exposureGraph) graph.inspectRow(modelData.row)
                                    s.panel = true;
                                    if (desk.width < 1000)
                                        desk.floating = true;
                                }
                                onPositionChanged: function (e) {
                                    if (pressed) {
                                        let m = new Map(graph.positions);
                                        m.set(modelData.ip, [host.pt[0] + e.x - px, host.pt[1] + e.y - py]);
                                        graph.positions = m;
                                    }
                                }
                                onDoubleClicked: graph.focusNode(index)
                            }
                            GlassButton {
                                anchors.left: parent.right
                                anchors.verticalCenter: parent.top
                                visible: modelData.kind === "evidence" && modelData.findings > 0
                                active: graph.folded.includes(modelData.ip)
                                text: visible ? (active ? "+ " : "− ") + modelData.findings : ""
                                implicitHeight: 24
                                tip: desk.trv("Thu gọn / mở phát hiện", "Collapse / expand findings")
                                onClicked: graph.toggleGroup(modelData.ip)
                            }
                        }
                    }
                }
            }
            Rectangle {
                id: overview
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                anchors.margins: 12
                width: 148
                height: 88
                visible: graph.diagram && graph.nodes.length > 1 && view.width > 440 && view.height > 230
                         && (graph.zoom * graph.bounds.width > view.width || graph.zoom * graph.bounds.height > view.height
                             || Math.abs(graph.dx) > 20 || Math.abs(graph.dy) > 20)
                clip: true
                radius: 8
                color: Qt.alpha(th.base, 0.94)
                border.color: th.line
                readonly property real ratio: Math.min((width - 14) / graph.bounds.width, (height - 14) / graph.bounds.height)
                readonly property real ox: width / 2 - (graph.bounds.x + graph.bounds.width / 2) * ratio
                readonly property real oy: height / 2 - (graph.bounds.y + graph.bounds.height / 2) * ratio
                Repeater {
                    model: overview.visible ? graph.nodes : []
                    Rectangle {
                        required property int index
                        required property var modelData
                        visible: !graph.neighborhood || graph.isNeighbor(modelData.ip)
                        x: overview.ox + graph.point(index)[0] * overview.ratio - 2
                        y: overview.oy + graph.point(index)[1] * overview.ratio - 2
                        width: 4
                        height: 4
                        radius: 2
                        color: graph.selected.includes(modelData.ip) ? th.active : th.muted
                    }
                }
                Rectangle {
                    x: overview.ox - (view.width / 2 + graph.dx) * overview.ratio / graph.zoom
                    y: overview.oy - (view.height / 2 + graph.dy) * overview.ratio / graph.zoom
                    width: view.width * overview.ratio / graph.zoom
                    height: view.height * overview.ratio / graph.zoom
                    border.color: th.active
                    color: th.selected
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.CrossCursor
                    function centerAt(e) {
                        graph.dx = (overview.ox - e.x) * graph.zoom / overview.ratio;
                        graph.dy = (overview.oy - e.y) * graph.zoom / overview.ratio;
                    }
                    onPressed: e => centerAt(e)
                    onPositionChanged: e => { if (pressed) centerAt(e); }
                    onWheel: e => graph.zoomAt(0, 0, Math.pow(1.12, e.angleDelta.y / 120))
                }
            }
            ListView {
                anchors.fill: parent
                anchors.margins: 12
                visible: [1, 2, 3, 7, 14].includes(mode.currentIndex)
                clip: true
                model: mode.currentIndex === 14 ? Object.entries(desk.stats.channels || {}) : mode.currentIndex === 1 ? graph.edges : mode.currentIndex === 2 ? graph.nodes : mode.currentIndex === 3 ? Object.entries(desk.stats.protocols || {}) : desk.stats.dns || []
                ScrollBar.vertical: ScrollBar {}
                Txt {
                    anchors.centerIn: parent
                    visible: !parent.count && desk.frames > 0
                    text: desk.trv("Chưa quan sát thấy dữ liệu phù hợp","No matching observations")
                    secondary: true
                }
                delegate: Rectangle {
                    width: ListView.view.width
                    height: 38
                    radius: 7
                    color: index % 2 ? th.raised : "transparent"
                    Txt {
                        x: 10
                        height: parent.height
                        width: parent.width - 145
                        mono: true
                        text: mode.currentIndex === 14 ? "Ch " + modelData[0] : mode.currentIndex === 1 ? modelData[0].join(" → ") : mode.currentIndex === 2 ? modelData.ip : String(modelData[0])
                    }
                    Txt {
                        anchors.right: parent.right
                        anchors.rightMargin: 10
                        height: parent.height
                        mono: true
                        color: th.active
                        text: mode.currentIndex === 1 ? modelData[1][0] + " / " + modelData[1][1] + " B" : mode.currentIndex === 2 ? modelData.packets + " / " + modelData.bytes + " B" : String(modelData[1])
                    }
                    TapHandler {
                        acceptedButtons: Qt.RightButton
                        onTapped: if (mode.currentIndex === 1) flowMenu.popup()
                    }
                    GlassMenu {
                        id: flowMenu
                        Action {
                            text: desk.trv("Đưa luồng vào hội thoại","Add flow to chat")
                            onTriggered: desk.sendContext(modelData[0].join(" → ") + " · " + modelData[1][0] + " packets · " + modelData[1][1] + " B")
                        }
                    }
                    TapHandler {
                        onTapped: {
                            if (mode.currentIndex === 1) {
                                let pair = modelData[0];
                                desk.go(3);
                                desk.filterPackets("ip.src == " + pair[0] + " && ip.dst == " + pair[1]);
                            } else if (mode.currentIndex === 2) {
                                desk.node = modelData;
                                s.panel = true;
                                if (desk.width < 1000)
                                    desk.floating = true;
                            }
                        }
                    }
                }
            }
            Series {
                anchors.fill: parent
                anchors.margins: 24
                visible: [4, 5, 6, 8, 9].includes(mode.currentIndex)
                values: {
                    let i = mode.currentIndex, stats = desk.stats, a = (i === 5 ? stats.volume : i === 8 ? stats.tcp : i === 9 ? stats.alerts : stats.rate) || [];
                    return i === 5 || i === 6 ? (stats.seconds > 0 ? a.map(v => v * 90 / stats.seconds) : []) : a;
                }
            }
            Txt {
                anchors.centerIn: parent
                visible: graph.relational ? !graph.nodes.length : !desk.frames || (!graph.nodes.length && mode.currentIndex === 0)
                text: graph.relational ? desk.trv("Chưa có dữ liệu liên kết", "No records to link") : desk.trv("Chưa có dữ liệu mạng", "No network data")
                secondary: true
            }
        }
        Txt {
            Layout.fillWidth: true
            size: 11
            mono: true
            secondary: true
            text: graph.relational ? graph.nodes.length + " nodes   ·   " + graph.edges.length + " links   ·   max 48" : desk.stats.start ? desk.stats.start + " → " + desk.stats.end + " UTC   ·   " + desk.stats.bytes + " B" : desk.filename
        }
    }
}
