import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtCore
import "design"
import "controls"
import "glass"
import "workspace"
import "pages"
import "dialogs"

ApplicationWindow {
    id: desk
    title: "SENTRIX   ·   " + s.workspace
    visible: true
    width: qaSize ? Number(qaSize.split("x")[0]) : Math.min(Screen.desktopAvailableWidth, 1520)
    height: qaSize ? Number(qaSize.split("x")[1]) : Math.min(Screen.desktopAvailableHeight, 960)
    minimumWidth: 640
    minimumHeight: 360
    flags: Qt.Window | Qt.FramelessWindowHint | Qt.WindowMinMaxButtonsHint | Qt.WindowSystemMenuHint
    color: th.bg
    property bool minimized: visibility === Window.Minimized || !visible
    property bool software: graphics.GraphicsInfo.api === GraphicsInfo.Software || graphics.GraphicsInfo.api === GraphicsInfo.Unknown
    property bool overloaded: parseFloat(s.cpu) > 86
    property bool compact: width < 1100 || height < 620
    property bool narrow: width < 870
    property bool ready: false
    property bool activityOpen: false
    property int count: 0
    property int frames: 0
    property string filename: ""
    property var stats: ({})
    property var node: ({})
    property var packet: ({})
    property int focusRow: -1
    property var marks: ({})
    property var comments: ({})
    property string applied: ""
    property var sorting: []
    property bool marked: false
    property bool floating: false
    property bool floatingLog: false
    property int maximizedPanel: 0
    property var names: s.vi ? ["Tổng quan", "Hội thoại AI", "Điều phối", "Phân tích mạng", "Wi-Fi", "Mối đe dọa", "Kiểm tra cấu hình", "Điều tra số", "Kho tri thức", "Bằng chứng", "Báo cáo", "Lịch sử", "Cài đặt", "Đồ thị mạng", "Tác vụ", "Network Exposure"] : ["Overview", "AI workspace", "Agents", "Network analysis", "Wireless", "Threats", "Security audit", "Forensics", "Knowledge", "Evidence", "Reports", "History", "Settings", "Network graph", "Tasks", "Network Exposure"]
    readonly property var icons: ["layout-dashboard", "messages-square", "workflow", "activity", "wifi", "shield-alert", "shield-check", "fingerprint", "library", "folder-lock", "file-text", "history", "settings", "network", "list-checks", "scan-line"]
    readonly property var layouts: ["Default", "AI Workspace", "Network Analyst", "Wireless Analyst", "Security Monitoring", "Forensics", "Custom Layout"]
    property var tabs: [0, 3, 1]
    property var scrolls: ({})
    property var searches: ({})
    property var recent: []
    property var filterHistory: []
    property var saved: []
    property string layoutName: "Default"
    signal selectedFrame
    signal tableUpdated(bool fresh)
    signal searchRequested
    signal workspaceChangedByUser
    function trv(vi, en) {
        return s.vi ? vi : en;
    }
    Session {
        id: s
    }
    Theme {
        id: th
    }
    Settings {
        id: prefs
        category: "Desktop_v2"
        property int density: 1
        property int quality: 1
        property int fontSize: 12
        property int rowHeight: 0
        property int bytesPerLine: 16
        property int timeMode: 0
        property bool colors: true
        property string columns: ""
        property string profiles: "{}"
        property string layoutsJson: "{}"
        property string lastLayout: "Default"
        property string favorites: "{}"
        property int winWidth: 0
        property int winHeight: 0
        property bool full: false
    }
    palette.window: th.base
    palette.text: th.ink
    palette.windowText: th.ink
    palette.buttonText: th.ink
    palette.base: th.surface
    palette.button: th.raised
    palette.highlight: th.accent
    palette.highlightedText: th.black
    function act(op, arg = "") {
        if (!ready && op !== "cancel")
            return;
        let msg = {
            op: op,
            arg: String(arg),
            kind: s.provider,
            provider_slot: s.provider_slot
        };
        if (op === "profile")
            msg.agent_config = s.agent_config;
        for (let field of ["workspace", "page", "offset", "query", "filter", "vi", "light", "motion", "slim", "panel", "bottom", "offline", "endpoint", "model_id", "live", "options", "billing", "role", "rag", "profile_id", "base_role", "custom_model", "prompt", "embedding", "semantic"])
            msg[field] = s[field];
        if (op === "note")
            msg.memory = s.memory;
        if (op === "settings" || op === "models") {
            msg.secret = s.secret;
            if (op === "settings")
                s.secret = "";
            s.provider_check = {};
            s.models = "";
        }
        backend.dispatch(JSON.stringify(msg));
    }
    function go(page) {
        if (page < 0 || page >= names.length)
            return;
        if (s.dialog !== 0)
            s.dialog = 0;
        if (s.page !== page) {
            if (s.page === 12 && s.secret) {
                s.secret = "";
                s.models = "";
                s.provider_check = {};
            }
            searches[s.page] = [s.query, s.offset, s.filter];
            let last = searches[page] || ["", 0, "All"];
            s.query = last[0];
            s.offset = last[1];
            s.filter = last[2];
            s.page = page;
            s.rows = [];
            s.total = 0;
            maximizedPanel = 0;
            recent = [page].concat(recent.filter(n => n !== page)).slice(0, 6);
        }
        if (!tabs.includes(page))
            tabs = tabs.concat([page]);
        act("view");
        if (page === 13 || page === 2)
            act("review", JSON.stringify({
                action: "list"
            }));
    }
    function closeTab(n) {
        tabs = tabs.filter(k => k !== n);
        if (s.page === n)
            go(tabs.length ? tabs[tabs.length - 1] : 0);
    }
    function sendContext(text) {
        if (!text)
            return;
        s.question = (s.question ? s.question + "\n" : "") + text.slice(0, 8000) + "\n";
        go(1);
    }
    function select(row) {
        if (row < 0 || row >= count)
            return;
        focusRow = row;
        choose.restart();
    }
    Timer {
        id: choose
        interval: 45
        onTriggered: desk.act("packet", desk.focusRow)
    }
    function filterPackets(expression) {
        if (backend.validate(expression))
            return;
        if (expression)
            filterHistory = [expression].concat(filterHistory.filter(f => f !== expression)).slice(0, 20);
        applied = expression;
        act("filter-packets", JSON.stringify({
            expr: expression,
            sort: sorting,
            mode: prefs.timeMode,
            follow: packet.no || 0,
            bookmarks: Object.keys(marks).map(Number),
            marked: marked
        }));
    }
    function patch(obj) {
        if (obj.showExposure) { go(15); return; }
        if (obj.for_page !== undefined && obj.for_page !== s.page)
            return;
        if (obj.table !== undefined) {
            node = {};
            count = obj.table;
            frames = obj.frames;
            stats = obj.stats;
            filename = obj.filename;
            choose.stop();
            focusRow = -1;
            packet = {};
            packetModel.fields([]);
            if (obj.fresh) {
                marks = {};
                comments = {};
                applied = "";
                sorting = [];
                marked = false;
                prefs.timeMode = 0;
            }
            if (obj.trace) {
                go(3);
                maximizedPanel = 0;
                marked = false;
                sorting = [];
                let ids = obj.trace.previous ? [obj.trace.previous, obj.trace.number] : [obj.trace.number];
                applied = ids.map(n => "frame.number == " + n).join(" || ");
            }
            packetModel.refresh(count);
            tableUpdated(obj.fresh);
            if (count)
                select(obj.focusRow || 0);
            return;
        }
        if (obj.openCapture) {
            go(3);
            marked = false;
            filterPackets("");
            return;
        }
        if (obj.selection) {
            if (obj.selection.row === focusRow) {
                packet = obj.selection;
                packetModel.fields(packet.layers);
                selectedFrame();
            }
            return;
        }
        if (obj.clipboard) {
            packetModel.copy(obj.clipboard);
            s.notice = trv("Đã sao chép", "Copied");
            return;
        }
        if (obj.workspace !== undefined) {
            s.task_info = {};
            s.tasks = [];
            s.relations = [];
            s.agent_config = {};
            s.activity_log = [];
            filterHistory = [];
            recent = [];
            searches = {};
            scrolls = {};
            tabs = [0, 3, 1];
            s.models = "";
            s.secret = "";
            saved = JSON.parse(prefs.favorites)[obj.workspace] || [];
            workspaceChangedByUser();
        }
        for (let k in obj)
            if (k !== "for_page")
                s[k] = obj[k];
        if (obj.workspace !== undefined) {
            ready = true;
            if (!qaDir)
                restoreLayout(prefs.lastLayout, false);
        }
    }
    Timer {
        running: true
        repeat: true
        interval: desk.minimized ? 400 : s.busy ? 33 : 45
        onTriggered: {
            for (let i = 0; i < 24; ++i) {
                let v = backend.poll();
                if (!v)
                    break;
                desk.patch(JSON.parse(v));
            }
        }
    }
    function saveLayout(name) {
        let map = JSON.parse(prefs.layoutsJson);
        map[name] = {
            tabs: tabs,
            page: s.page,
            slim: s.slim,
            panel: s.panel,
            bottom: s.bottom,
            floating: floating,
            log: floatingLog,
            widths: workspace.dimensions(),
            density: prefs.density
        };
        prefs.layoutsJson = JSON.stringify(map);
        prefs.lastLayout = name;
        layoutName = name;
    }
    function restoreLayout(name, reset) {
        let index = layouts.indexOf(name);
        let cfg = reset ? null : JSON.parse(prefs.layoutsJson)[name];
        layoutName = name;
        prefs.lastLayout = name;
        if (!cfg && !reset && name === "Default")
            return;
        s.slim = cfg ? cfg.slim : index === 2 || index === 3;
        s.bottom = cfg ? cfg.bottom : index === 1 || index === 4;
        s.panel = cfg ? cfg.panel : true;
        floating = cfg ? cfg.floating : false;
        floatingLog = cfg ? cfg.log : false;
        tabs = cfg ? cfg.tabs : [[0, 3, 1], [1, 2, 8], [3, 13, 9], [4, 3, 13], [5, 11, 6], [7, 9, 8], [0, 3, 1]][Math.max(index, 0)];
        if (cfg)
            prefs.density = cfg.density;
        workspace.resizePanels(cfg ? cfg.widths : []);
        go(cfg ? cfg.page : tabs[0]);
    }
    Component.onCompleted: {
        if (!qaDir && prefs.winWidth >= 640) {
            width = Math.min(prefs.winWidth, Screen.desktopAvailableWidth);
            height = Math.min(prefs.winHeight, Screen.desktopAvailableHeight);
            if (prefs.full)
                showMaximized();
        }
    }
    onClosing: function (event) {
        if (ready && !qaDir) {
            saveLayout(layoutName);
            act("save");
            prefs.full = visibility === Window.Maximized;
            if (visibility === Window.Windowed) {
                prefs.winWidth = width;
                prefs.winHeight = height;
            }
        }
        floating = false;
        floatingLog = false;
    }
    Item {
        id: graphics
    }
    Item {
        id: captureRoot
        anchors.fill: parent
        Rectangle {
            id: wallpaper
            anchors.fill: parent
            color: th.bg
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop {
                    position: 0
                    color: Qt.tint(th.bg, Qt.alpha(th.accent, s.light ? 0.15 : 0.13))
                }
                GradientStop {
                    position: 0.32
                    color: th.bg
                }
                GradientStop {
                    position: 1
                    color: Qt.tint(th.bg, Qt.alpha(th.info, 0.055))
                }
            }
        }
        ColumnLayout {
            anchors.fill: parent
            spacing: 0
            TitleBar {
                Layout.fillWidth: true
                Layout.fillHeight: false
                Layout.preferredHeight: desk.height < 550 ? 38 : 50
            }
            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.margins: desk.narrow ? 4 : 8
                spacing: 8
                Sidebar {
                    Layout.fillHeight: true
                }
                WorkspaceLayout {
                    id: workspace
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.minimumWidth: 0
                    Layout.minimumHeight: 0
                }
            }
            RowLayout {
                Layout.fillWidth: true
                Layout.maximumHeight: 24
                Layout.preferredHeight: 24
                Layout.leftMargin: 16
                Layout.rightMargin: 16
                spacing: 12
                Rectangle {
                    width: 7
                    height: 7
                    radius: 4
                    color: s.busy ? th.warn : th.accent
                }
                GlassButton {
                    visible: s.busy && s.batch
                    implicitHeight: 22
                    text: s.paused ? "Resume" : "Pause"
                    onClicked: desk.act("pause")
                }
                GlassButton {
                    visible: s.busy
                    implicitHeight: 22
                    text: "Stop"
                    onClicked: desk.act("cancel")
                }
                Txt {
                    size: 11
                    text: s.activity
                    Layout.maximumWidth: 220
                }
                Txt {
                    size: 11
                    secondary: true
                    text: s.workspace + "   /   " + desk.layoutName
                    Layout.fillWidth: true
                }
                Txt {
                    size: 11
                    mono: true
                    text: desk.count + " / " + desk.frames + " packets"
                    visible: desk.frames > 0 && !desk.narrow
                    secondary: true
                }
                Txt {
                    size: 11
                    text: "CPU  " + s.cpu + "     RAM  " + s.ram
                    mono: true
                    secondary: true
                }
                Txt {
                    size: 11
                    color: th.active
                    text: desk.software ? "Software" : ["Ultra Glass", "Balanced", "Performance"][prefs.quality]
                    visible: !desk.narrow
                }
            }
        }
        DropArea {
            anchors.fill: parent
            enabled: !s.busy && s.dialog === 0 && !paletteBox.opened
            onDropped: function (drop) {
                let paths = [];
                for (let url of drop.urls) {
                    let path = packetModel.local(url);
                    if (path)
                        paths.push(path);
                }
                if (paths.length) {
                    desk.act(s.page === 15 ? "preview" : "drop", JSON.stringify(paths));
                    drop.acceptProposedAction();
                }
            }
            Rectangle {
                anchors.fill: parent
                visible: parent.containsDrag
                color: Qt.alpha(th.accent, 0.13)
                border.width: 2
                border.color: th.accent
            }
        }
        Palette {
            id: paletteBox
        }
        Actions {
            id: dialogs
        }
        GlassPanel {
            id: toast
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 36
            anchors.horizontalCenter: parent.horizontalCenter
            visible: !!s.notice
            z: 50
            width: Math.min(parent.width - 40, Math.max(240, message.implicitWidth + 64))
            height: message.height + 24
            Txt {
                id: message
                anchors.centerIn: parent
                width: parent.width - 36
                text: s.notice
                wrapMode: Text.Wrap
                size: 12
            }
            Connections {
                target: s
                function onNoticeChanged() {
                    dismiss.restart();
                }
            }
            Timer {
                id: dismiss
                interval: 4000
                onTriggered: s.notice = ""
            }
            TapHandler {
                onTapped: s.notice = ""
            }
        }
        Repeater {
            model: [Qt.LeftEdge, Qt.TopEdge, Qt.RightEdge, Qt.BottomEdge, Qt.LeftEdge | Qt.TopEdge, Qt.RightEdge | Qt.TopEdge, Qt.LeftEdge | Qt.BottomEdge, Qt.RightEdge | Qt.BottomEdge]
            MouseArea {
                required property int modelData
                required property int index
                z: 100
                enabled: desk.visibility === Window.Windowed
                width: modelData & (Qt.LeftEdge | Qt.RightEdge) ? (index >= 4 ? 9 : 4) : desk.width
                height: modelData & (Qt.TopEdge | Qt.BottomEdge) ? (index >= 4 ? 9 : 4) : desk.height
                x: modelData & Qt.RightEdge ? desk.width - width : 0
                y: modelData & Qt.BottomEdge ? desk.height - height : 0
                cursorShape: index >= 4 ? (index === 4 || index === 7 ? Qt.SizeFDiagCursor : Qt.SizeBDiagCursor) : index % 2 ? Qt.SizeVerCursor : Qt.SizeHorCursor
                onPressed: desk.startSystemResize(modelData)
            }
        }
        Shortcut {
            sequence: "Ctrl+K"
            onActivated: paletteBox.open()
        }
        Shortcut {
            sequence: "Ctrl+B"
            onActivated: s.slim = !s.slim
        }
        Shortcut {
            sequence: "Ctrl+J"
            onActivated: s.bottom = !s.bottom
        }
        Shortcut {
            sequence: "Ctrl+O"
            enabled: !s.busy
            onActivated: desk.act("import")
        }
        Shortcut {
            sequence: "Ctrl+N"
            onActivated: {
                desk.go(1);
                desk.act("new-chat");
            }
        }
        Shortcut {
            sequence: "Ctrl+Shift+N"
            onActivated: {
                s.draft = "";
                s.dialog = 2;
            }
        }
        Shortcut {
            sequence: "Ctrl+L"
            onActivated: desk.go(1)
        }
        Shortcut {
            sequence: "Ctrl+,"
            onActivated: desk.go(12)
        }
        Shortcut {
            sequence: "Ctrl+F"
            onActivated: {
                if (s.page !== 3)
                    desk.go(8);
                desk.searchRequested();
            }
        }
        Shortcut {
            sequence: "Ctrl+S"
            onActivated: {
                desk.saveLayout(desk.layoutName);
                desk.act("save");
            }
        }
        Shortcut {
            sequence: "Ctrl+W"
            onActivated: desk.closeTab(s.page)
        }
        Shortcut {
            sequence: "Ctrl+Return"
            enabled: s.page === 1 && !s.busy && s.dialog === 0
            onActivated: desk.act("send", s.question)
        }
        Shortcut {
            sequence: "F11"
            onActivated: visibility === Window.FullScreen ? showNormal() : showFullScreen()
        }
        Shortcut {
            sequence: "Escape"
            enabled: !s.dialog && !paletteBox.opened
            onActivated: {
                if (s.busy)
                    desk.act("cancel");
                else
                    maximizedPanel = 0;
            }
        }
    }
    Loader {
        active: !!qaDir
        source: qaDir.includes("/exposure-qa") ? "ExposureQA.qml" : qaDir.endsWith("/qt-stress") ? "LargeQA.qml" : "QA.qml"
    }
}
