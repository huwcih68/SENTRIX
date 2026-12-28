import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"

Rectangle {
    id: grid
    function scrollToRow(i) {
        table.positionViewAtRow(i, TableView.AlignTop);
    }
    clip: true
    color: th.base
    radius: th.space.panel
    border.color: th.line
    property alias view: table
    property var columns: ["No.", "Time", "Source", "Destination", "Protocol", "Length", "Src Port", "Dst Port", "TTL", "TCP Flags", "Info", "Analysis"]
    property var widths: [78, 116, 154, 154, 94, 78, 92, 92, 58, 132, 240, 118]
    property var hidden: []
    property int pinned: 0
    property var ranges: []
    property int pivot: -1
    property int currentCol: 0
    property int hoverRow: -1
    property string cellText: ""
    property int contextNo: 0
    property int generation: 0
    signal expand
    function containsRow(r) {
        return ranges.some(pair => r >= pair[0] && r <= pair[1]);
    }
    function selectRow(r, mod) {
        if (r < 0 || r >= desk.count)
            return;
        if ((mod & Qt.ShiftModifier) && pivot >= 0)
            ranges = [[Math.min(pivot, r), Math.max(pivot, r)]];
        else if (mod & Qt.ControlModifier) {
            let next = [];
            for (let [a, b] of ranges) {
                if (r < a || r > b)
                    next.push([a, b]);
                else {
                    if (a < r)
                        next.push([a, r - 1]);
                    if (r < b)
                        next.push([r + 1, b]);
                }
            }
            if (!containsRow(r))
                next.push([r, r]);
            ranges = next;
            pivot = r;
        } else {
            ranges = [[r, r]];
            pivot = r;
        }
        desk.select(r);
        table.forceActiveFocus();
    }
    function saveColumns() {
        let order = [], sizes = [];
        for (let i = 0; i < columns.length; i++) {
            order.push(desk.count ? table.index(0, i).column : i);
            sizes.push(table.explicitColumnWidth(i));
        }
        prefs.columns = JSON.stringify({
            hidden: hidden,
            pin: pinned,
            order: order,
            sizes: sizes
        });
    }
    function restoreColumns() {
        let config = prefs.columns ? JSON.parse(prefs.columns) : {};
        hidden = config.hidden || [];
        pinned = config.pin === undefined ? 0 : config.pin;
        table.clearColumnWidths();
        table.clearColumnReordering();
        if (config.order && desk.count) {
            let initial = columns.map((_, i) => i);
            config.order.forEach((n, i) => {
                let j = initial.indexOf(n);
                if (j >= 0 && i !== j) {
                    table.moveColumn(j, i);
                    initial.splice(i, 0, initial.splice(j, 1)[0]);
                }
                if (config.sizes[i] > 0)
                    table.setColumnWidth(i, config.sizes[i]);
            });
        }
        table.forceLayout();
    }
    function orderBy(col, add) {
        let old = desk.sorting.find(x => x[0] === col);
        let next = add ? desk.sorting.filter(x => x[0] !== col) : [];
        if (!old || !old[1])
            next.push([col, !!old]);
        desk.sorting = next;
        desk.filterPackets(desk.applied);
    }
    function selectAll() {
        ranges = desk.count ? [[0, desk.count - 1]] : [];
    }
    function selection(op) {
        if (ranges.length)
            desk.act(op, JSON.stringify(ranges));
    }
    function columnDialog() {
        columnsBox.open();
    }
    function toggleMark(no) {
        let m = Object.assign({}, desk.marks);
        if (m[no])
            delete m[no];
        else
            m[no] = true;
        desk.marks = m;
    }
    Connections {
        target: desk
        function onTableUpdated(fresh) {
            grid.generation++;
            grid.ranges = [];
            grid.pivot = -1;
            Qt.callLater(() => {
                if (fresh)
                    grid.restoreColumns();
                if (desk.count) {
                    grid.pivot = desk.focusRow;
                    grid.ranges = [[desk.focusRow, desk.focusRow]];
                    table.positionViewAtRow(desk.focusRow, TableView.Contain);
                }
            });
        }
    }
    Connections {
        target: th
        function onRowHeightChanged() {
            table.forceLayout();
        }
    }
    HorizontalHeaderView {
        id: header
        x: pin.width
        y: 1
        width: parent.width - x - 1
        height: 32
        syncView: table
        clip: true
        resizableColumns: true
        movableColumns: true
        delegate: Rectangle {
            required property int column
            required property string display
            readonly property int col: grid.columns.indexOf(display)
            readonly property var sort: desk.sorting.find(x => x[0] === col)
            implicitWidth: 100
            implicitHeight: 32
            color: th.raised
            Txt {
                anchors.fill: parent
                anchors.leftMargin: 9
                anchors.rightMargin: 4
                size: 11
                strong: true
                color: parent.sort ? th.active : th.muted
                text: parent.display + (parent.sort ? (parent.sort[1] ? "  ↓" : "  ↑") : "")
            }
            Rectangle {
                width: 1
                height: 16
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                color: th.line
            }
            TapHandler {
                acceptedModifiers: Qt.NoModifier
                onTapped: if (col >= 0)
                    grid.orderBy(col, false)
            }
            TapHandler {
                acceptedModifiers: Qt.ShiftModifier
                onTapped: if (col >= 0)
                    grid.orderBy(col, true)
            }
        }
    }
    Rectangle {
        anchors.left: parent.left
        width: pin.width
        height: 32
        y: 1
        color: th.raised
        Txt {
            x: 10
            anchors.verticalCenter: parent.verticalCenter
            text: grid.pinned >= 0 ? grid.columns[grid.pinned] : "✓"
            size: 11
            strong: true
            color: th.active
        }
        TapHandler {
            onTapped: if (grid.pinned >= 0)
                grid.orderBy(grid.pinned, false)
            else
                grid.selectAll()
        }
    }
    VerticalHeaderView {
        id: pin
        clip: true
        x: 1
        y: 33
        height: table.height
        width: grid.pinned < 0 ? 34 : grid.widths[grid.pinned] + 14
        syncView: table
        resizableRows: false
        delegate: Rectangle {
            required property int row
            readonly property int no: Number(backend.cell(row, 0)) + 0 * grid.generation
            implicitWidth: pin.width
            implicitHeight: th.rowHeight
            color: grid.containsRow(row) ? Qt.tint(th.base, th.selected) : row % 2 ? th.surface : th.base
            Rectangle {
                x: 9
                anchors.verticalCenter: parent.verticalCenter
                width: 12
                height: 12
                radius: 3
                border.color: grid.containsRow(row) ? th.accent : th.muted
                color: grid.containsRow(row) ? th.accent : "transparent"
                Txt {
                    anchors.centerIn: parent
                    text: grid.containsRow(row) ? "✓" : ""
                    size: 10
                    color: th.black
                }
            }
            Txt {
                visible: grid.pinned >= 0
                x: 28
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width - 30
                mono: true
                size: prefs.fontSize
                color: desk.marks[no] ? th.warn : th.muted
                text: (desk.marks[no] ? "★ " : "") + (desk.comments[no] ? "• " : "") + (grid.generation >= 0 ? backend.cell(row, grid.pinned) : "")
            }
            TapHandler {
                onTapped: () => grid.selectRow(row, Qt.ControlModifier)
            }
        }
    }
    TableView {
        id: table
        x: pin.width + 1
        y: 33
        width: Math.max(1, parent.width - x - 1)
        height: Math.max(1, parent.height - y - 1)
        model: packetModel
        clip: true
        reuseItems: true
        boundsBehavior: Flickable.StopAtBounds
        keyNavigationEnabled: false
        pointerNavigationEnabled: false
        columnWidthProvider: function (i) {
            let c = rows > 0 ? index(0, i).column : i;
            if (c === grid.pinned || grid.hidden.includes(c))
                return 0;
            let w = explicitColumnWidth(i);
            return w > 0 ? Math.max(36, w) : c === 1 && prefs.timeMode === 1 ? 220 : grid.widths[c] || 100;
        }
        rowHeightProvider: () => Math.max(prefs.fontSize + 6, th.rowHeight)
        ScrollBar.vertical: ScrollBar {
            policy: ScrollBar.AsNeeded
        }
        ScrollBar.horizontal: ScrollBar {
            policy: ScrollBar.AsNeeded
        }
        Keys.onPressed: function (e) {
            let r = desk.focusRow, k = e.key;
            if (e.modifiers & Qt.ControlModifier && k === Qt.Key_A)
                grid.selectAll();
            else if (e.modifiers & Qt.ControlModifier && k === Qt.Key_C)
                grid.selection("packet-copy");
            else if (k === Qt.Key_Return)
                grid.expand();
            else if ([Qt.Key_Up, Qt.Key_Down, Qt.Key_Home, Qt.Key_End, Qt.Key_PageDown, Qt.Key_PageUp].includes(k)) {
                r = k === Qt.Key_Home ? 0 : k === Qt.Key_End ? desk.count - 1 : r + (k === Qt.Key_Up ? -1 : k === Qt.Key_Down ? 1 : (k === Qt.Key_PageUp ? -1 : 1) * Math.floor(height / th.rowHeight));
                r = Math.max(0, Math.min(desk.count - 1, r));
                grid.selectRow(r, e.modifiers);
                positionViewAtRow(r, TableView.Contain);
            } else if (k === Qt.Key_Left || k === Qt.Key_Right)
                contentX = Math.max(0, Math.min(contentWidth - width, contentX + (k === Qt.Key_Left ? -90 : 90)));
            else
                return;
            e.accepted = true;
        }
        delegate: Rectangle {
            id: cell
            required property int row
            required property int column
            required property string display
            implicitWidth: 100
            implicitHeight: th.rowHeight
            readonly property int logical: table.index(row, column).column
            readonly property int no: Number(backend.cell(row, 0)) + grid.generation * 0
            readonly property bool marked: grid.containsRow(row)
            color: marked ? Qt.tint(th.base, th.selected) : grid.hoverRow === row ? th.raised : row % 2 ? th.surface : th.base
            Txt {
                anchors.fill: parent
                anchors.leftMargin: 9
                anchors.rightMargin: 6
                mono: true
                size: prefs.fontSize
                text: cell.display
                color: cell.logical === 4 && prefs.colors ? (s.light ? Qt.darker(th.tone(text), 1.6) : th.tone(text)) : cell.logical === 11 && text !== "Decoded" ? th.warn : cell.marked ? th.ink : cell.logical === 1 ? th.muted : th.ink
            }
            HoverHandler {
                onHoveredChanged: if (hovered)
                    grid.hoverRow = cell.row
                else if (grid.hoverRow === cell.row)
                    grid.hoverRow = -1
            }
            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.LeftButton | Qt.RightButton
                onClicked: function (ev) {
                    let button = ev.button;
                    if (button !== Qt.RightButton || !cell.marked)
                        grid.selectRow(cell.row, ev.modifiers);
                    else
                        desk.select(cell.row);
                    if (button === Qt.RightButton) {
                        grid.currentCol = cell.logical;
                        grid.cellText = cell.display;
                        grid.contextNo = cell.no;
                        menu.popup();
                    }
                }
                onDoubleClicked: grid.expand()
            }
        }
    }
    GlassMenu {
        id: menu
        Action {
            text: "Copy cell"
            onTriggered: packetModel.copy(grid.cellText)
        }
        Action {
            text: "Copy row"
            onTriggered: desk.act("packet-copy", JSON.stringify([[desk.focusRow, desk.focusRow]]))
        }
        Action {
            text: "Copy selection     Ctrl+C"
            onTriggered: grid.selection("packet-copy")
        }
        Action {
            text: "Export selection · TSV"
            onTriggered: grid.selection("packet-export")
        }
        Action {
            text: "Select all     Ctrl+A"
            onTriggered: grid.selectAll()
        }
        MenuSeparator {}
        Action {
            text: "Bookmark"
            onTriggered: grid.toggleMark(grid.contextNo)
        }
        Action {
            text: "Comment"
            onTriggered: {
                s.draft = desk.comments[grid.contextNo] || "";
                s.dialog = 16;
            }
        }
        Action {
            text: "Filter selected value"
            enabled: ![6,7].includes(grid.currentCol) || desk.packet.no === grid.contextNo
            onTriggered: {
                let key = ["frame.number", "", "ip.src", "ip.dst", "frame.protocol", "frame.len", "", "", "ip.ttl", "tcp.flags", "info", ""][grid.currentCol];
                if ([6, 7].includes(grid.currentCol))
                    key = (desk.packet.transport === "UDP" ? "udp" : "tcp") + (grid.currentCol === 6 ? ".srcport" : ".dstport");
                let expr = key + " == \"" + grid.cellText + "\"";
                desk.filterPackets(!key || backend.validate(expr) ? "frame.number == " + grid.contextNo : expr);
            }
        }
        Action {
            text: "Add summary to AI"
            enabled: desk.packet.no === grid.contextNo
            onTriggered: desk.sendContext(desk.packet.summary)
        }
    }
    GlassDialog {
        id: columnsBox
        width: Math.min(530, desk.width - 48)
        height: Math.min(430, desk.height - 36)
        ColumnLayout {
            anchors.fill: parent
            spacing: 10
            Txt {
                text: desk.trv("Cột và hiển thị", "Columns and display")
                size: 17
                strong: true
            }
            ScrollView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                Grid {
                    columns: 2
                    spacing: 4
                    Repeater {
                        model: grid.columns
                        ToggleSwitch {
                            width: 205
                            text: modelData
                            checked: !grid.hidden.includes(index)
                            enabled: grid.pinned !== index
                            onClicked: {
                                grid.hidden = checked ? grid.hidden.filter(v => v !== index) : grid.hidden.concat([index]);
                                table.forceLayout();
                            }
                        }
                    }
                }
            }
            RowLayout {
                Txt {
                    text: "Pin"
                    secondary: true
                }
                ComboBoxControl {
                    model: ["—"].concat(grid.columns)
                    currentIndex: grid.pinned + 1
                    onActivated: {
                        grid.pinned = currentIndex - 1;
                        grid.hidden = grid.hidden.filter(v => v !== grid.pinned);
                        table.forceLayout();
                    }
                }
                ComboBoxControl {
                    model: ["Relative", "Absolute · UTC", "Delta"]
                    currentIndex: prefs.timeMode
                    onActivated: {
                        prefs.timeMode = currentIndex;
                        desk.filterPackets(desk.applied);
                    }
                }
            }
            RowLayout {
                ComboBoxControl {
                    id: profile
                    model: ["Analyst", "Triage", "Custom"]
                    Layout.preferredWidth: 120
                }
                GlassButton {
                    text: "Load"
                    onClicked: {
                        prefs.columns = JSON.parse(prefs.profiles)[profile.currentText] || "";
                        grid.restoreColumns();
                    }
                }
                GlassButton {
                    text: "Reset"
                    onClicked: {
                        prefs.columns = "";
                        grid.restoreColumns();
                    }
                }
                GlassButton {
                    text: "Save"
                    primary: true
                    onClicked: {
                        grid.saveColumns();
                        let map = JSON.parse(prefs.profiles);
                        map[profile.currentText] = prefs.columns;
                        prefs.profiles = JSON.stringify(map);
                        columnsBox.close();
                    }
                }
            }
        }
    }
    Column {
        anchors.centerIn: parent
        visible: desk.count === 0 && parent.height > 94
        spacing: 8
        Txt {
            anchors.horizontalCenter: parent.horizontalCenter
            text: desk.frames ? desk.trv("Không có gói phù hợp", "No matching packets") : desk.trv("Mở PCAP hoặc PCAPNG để xem từng gói", "Open a PCAP or PCAPNG to inspect frames")
            secondary: true
        }
        GlassButton {
            visible: !desk.frames
            anchors.horizontalCenter: parent.horizontalCenter
            glyph: "file-up"
            text: desk.trv("Nhập tệp", "Import capture")
            onClicked: desk.act("import")
        }
    }
}
