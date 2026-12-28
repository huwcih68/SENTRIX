import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"
import "../charts"

Rectangle {
    id: page
    color: th.base
    radius: th.space.panel
    border.color: th.line
    clip: true
    property bool home: s.page === 0
    property bool tight: width < 720
    property int pad: tight ? 12 : 20
    property bool slimHeight: height < 490
    function reload() {
        s.offset = 0;
        desk.act("search", s.query);
    }
    Connections {
        target: desk
        function onSearchRequested() {
            search.forceActiveFocus();
            search.selectAll();
        }
    }
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: page.pad
        spacing: page.slimHeight ? 8 : 16
        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 3
                Txt {
                    visible: !page.slimHeight
                    Layout.fillWidth: true
                    text: s.workspace.toUpperCase() + "   /   " + (s.page === 0 ? "WORKSPACE" : s.page === 2 ? "AGENTS" : "SENTRIX")
                    size: 10
                    font.letterSpacing: 1.35
                    color: th.active
                    strong: true
                }
                Txt {
                    text: desk.names[s.page]
                    size: page.tight ? 18 : 23
                    strong: true
                    Layout.fillWidth: true
                }
            }
            GlassButton {
                visible: s.page === 0
                glyph: "messages-square"
                text: page.tight ? "AI" : desk.names[1]
                onClicked: desk.go(1)
            }
            GlassButton {
                visible: s.page === 0 || s.page === 9 || s.page === 8 || s.page === 4 || s.page === 7 || s.page === 6
                glyph: "file-up"
                text: desk.trv("Nhập tệp", "Import files")
                primary: true
                enabled: !s.busy
                onClicked: desk.act("import")
            }
            GlassButton {
                visible: s.page === 2
                glyph: "plus"
                text: desk.trv("Tạo agent", "New agent")
                primary: true
                onClicked: {
                    s.agent_config = {};
                    s.draft = "";
                    s.base_role = "Orchestrator";
                    s.prompt = "";
                    s.profile_id = "";
                    s.custom_model = "";
                    s.dialog = 12;
                }
            }
            GlassButton {
                visible: s.page === 5
                glyph: "list-checks"
                text: desk.trv("Quy tắc", "Rules")
                onClicked: desk.act("rules")
            }
            GlassButton {
                visible: s.page === 8
                glyph: "database"
                text: page.tight ? "Index" : "Ollama index"
                onClicked: s.dialog = 14
            }
            ComboBoxControl {
                id: format
                visible: s.page === 10
                model: ["PDF", "DOCX", "HTML", "Markdown", "JSON", "CSV"]
                Layout.preferredWidth: page.tight ? 112 : 145
            }
            GlassButton {
                visible: s.page === 10
                primary: true
                text: desk.trv("Xuất", "Export")
                glyph: "download"
                enabled: Number(s.counts[0]) > 0 && !s.busy
                onClicked: desk.act("export", format.currentText)
            }
        }
        RowLayout {
            visible: page.home
            Layout.fillWidth: true
            spacing: 8
            Repeater {
                model: [9, 5, 5, 1]
                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    implicitHeight: page.slimHeight ? 60 : 86
                    radius: th.space.panel
                    color: th.surface
                    border.color: th.line
                    property color hue: [th.info, th.warn, th.critical, th.violet][index]
                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: page.slimHeight ? 8 : 12
                        spacing: 4
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 7
                            Glyph {
                                visible: !page.tight
                                name: ["folder-lock", "shield-alert", "triangle-alert", "cpu"][index]
                                extent: 15
                                color: hue
                            }
                            Txt {
                                Layout.fillWidth: true
                                size: page.tight ? 11 : 12
                                secondary: true
                                text: [desk.names[9], desk.trv("Phát hiện", "Findings"), "Critical", "AI tokens"][index]
                            }
                        }
                        Txt {
                            size: page.slimHeight ? 18 : 24
                            strong: true
                            mono: true
                            text: s.counts[index]
                            Layout.fillWidth: true
                        }
                    }
                    HoverHandler {
                        id: hover
                    }
                    TapHandler {
                        onTapped: {
                            desk.go(modelData);
                            if (index === 2) {
                                s.filter = "Critical";
                                page.reload();
                            }
                        }
                    }
                }
            }
        }
        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(230, page.height * 0.31)
            visible: page.home && !page.slimHeight
            radius: th.space.panel
            color: th.surface
            border.color: th.line
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 6
                RowLayout {
                    Layout.fillWidth: true
                    Glyph {
                        name: "activity"
                        color: th.active
                    }
                    Txt {
                        text: desk.trv("Tải hệ thống", "System load")
                        strong: true
                        Layout.fillWidth: true
                    }
                    Txt {
                        text: "CPU  " + (s.cpu || "—")
                        mono: true
                        color: th.active
                        size: 12
                    }
                    Txt {
                        text: "RAM  " + (s.ram || "—")
                        mono: true
                        secondary: true
                        size: 12
                        Layout.leftMargin: 10
                    }
                }
                Series {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    values: s.samples
                    ceiling: 100
                    unit: "%"
                }
                Txt {
                    Layout.alignment: Qt.AlignRight
                    text: desk.trv("Mỗi 2 giây  ·  tối đa 3 phút", "Every 2 seconds  ·  up to 3 minutes")
                    size: 10
                    secondary: true
                }
            }
        }
        RowLayout {
            visible: page.home
            Layout.fillWidth: true
            Txt {
                strong: true
                size: 15
                text: desk.trv("Bằng chứng gần đây", "Recent evidence")
                Layout.fillWidth: true
            }
            GlassButton {
                text: desk.trv("Xem tất cả", "View all")
                glyph: "arrow-right"
                plain: true
                onClicked: desk.go(9)
            }
        }
        RowLayout {
            visible: !page.home
            Layout.fillWidth: true
            spacing: 8
            SearchField {
                id: search
                Layout.fillWidth: true
                text: s.query
                placeholderText: s.page === 8 ? desk.trv("Tìm nội dung trong tài liệu…", "Search indexed documents…") : desk.trv("Tìm trong danh sách…", "Search this list…")
                onTextChanged: if (activeFocus)
                    s.query = text
                onAccepted: {
                    s.query = text;
                    page.reload();
                }
            }
            ComboBoxControl {
                visible: s.page === 5
                Layout.preferredWidth: page.tight ? 92 : 138
                model: ["All", "Critical", "High", "Medium", "Low", "Informational"]
                currentIndex: Math.max(0, model.indexOf(s.filter.split("|")[0]))
                displayText: currentIndex ? currentText : desk.trv("Mức độ", "Severity")
                onActivated: {
                    s.filter = currentText + "|" + (s.filter.split("|")[1] || "All");
                    page.reload();
                }
            }
            ComboBoxControl {
                visible: s.page === 5
                Layout.preferredWidth: page.tight ? 108 : 146
                model: ["All", "Open", "Investigating", "Confirmed", "False Positive", "Resolved"]
                currentIndex: Math.max(0, model.indexOf(s.filter.split("|")[1]))
                displayText: currentIndex ? currentText : desk.trv("Trạng thái", "Status")
                onActivated: {
                    s.filter = (s.filter.split("|")[0] || "All") + "|" + currentText;
                    page.reload();
                }
            }
            IconButton {
                glyph: "search"
                onClicked: page.reload()
            }
        }
        Rectangle {
            Layout.fillWidth: true
            height: 1
            color: th.line
        }
        ListView {
            id: list
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: page.visible ? s.rows : []
            ScrollBar.vertical: ScrollBar {}
            onContentYChanged: if (moving)
                desk.scrolls[s.page] = contentY
            onCountChanged: if (count)
                Qt.callLater(() => contentY = Math.min(Math.max(0, contentHeight - height), desk.scrolls[s.page] || 0))
            delegate: Rectangle {
                required property var modelData
                required property int index
                width: list.width - 6
                height: page.slimHeight ? 46 : 58
                radius: 8
                color: rowMouse.containsMouse ? th.raised : "transparent"
                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 8
                    anchors.rightMargin: 8
                    spacing: 12
                    Rectangle {
                        width: 34
                        height: 34
                        radius: 10
                        color: Qt.alpha(th.tone(modelData.tag), 0.11)
                        Glyph {
                            anchors.centerIn: parent
                            name: s.page === 2 ? (s.agent_meta[modelData.title]?.avatar || "workflow") : s.page === 5 ? "shield-alert" : modelData.tag === "Network" ? "activity" : modelData.tag === "Wireless" ? "wifi" : "file-text"
                            color: s.light ? th.active : th.tone(modelData.tag)
                        }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 3
                        Txt {
                            Layout.fillWidth: true
                            strong: true
                            size: 13
                            text: modelData.title
                        }
                        Txt {
                            Layout.fillWidth: true
                            size: 11
                            secondary: true
                            text: modelData.hint
                            mono: s.page === 7
                        }
                    }
                    StatusBadge {
                        visible: !!modelData.tag
                        text: modelData.tag
                        Layout.maximumWidth: 122
                    }
                    Glyph {
                        name: "chevron-right"
                        extent: 14
                    }
                }
                MouseArea {
                    id: rowMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                    onClicked: function (e) {
                        if (s.page === 2)
                            s.role = modelData.title;
                        if (e.button === Qt.RightButton)
                            context.popup();
                        else
                            desk.act("open", modelData.key);
                    }
                }
                GlassMenu {
                    id: context
                    Action {
                        text: desk.trv("Mở chi tiết", "Open details")
                        onTriggered: desk.act("open", modelData.key)
                    }
                    Action {
                        text: desk.trv("Đưa vào hội thoại", "Add to chat")
                        onTriggered: desk.sendContext(modelData.title + " · " + modelData.hint)
                    }
                    Action {
                        text: "Copy"
                        onTriggered: packetModel.copy(modelData.title + "\n" + modelData.hint)
                    }
                }
            }
            Column {
                visible: list.count === 0 && list.height > 52
                anchors.centerIn: parent
                spacing: 6
                Glyph {
                    visible: list.height > 90
                    name: desk.icons[s.page]
                    extent: 28
                    color: th.muted
                    anchors.horizontalCenter: parent.horizontalCenter
                }
                Txt {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: s.query ? desk.trv("Không có kết quả", "No results") : desk.trv("Chưa có dữ liệu", "No data yet")
                    secondary: true
                }
                Txt {
                    visible: !s.query && s.page !== 11 && list.height > 100
                    size: 11
                    secondary: true
                    text: desk.trv("Kéo tệp PCAP, nhật ký hoặc tài liệu vào đây", "Drop a capture, log or document here")
                }
            }
        }
        RowLayout {
            visible: s.total > 25 && !page.home
            Layout.fillWidth: true
            Txt {
                Layout.fillWidth: true
                text: (s.offset + 1) + " – " + Math.min(s.total, s.offset + 25) + "  /  " + s.total
                mono: true
                secondary: true
            }
            IconButton {
                glyph: "arrow-left"
                enabled: s.offset >= 25
                onClicked: {
                    s.offset -= 25;
                    desk.act("view");
                }
            }
            IconButton {
                glyph: "arrow-right"
                enabled: s.offset + 25 < s.total
                onClicked: {
                    s.offset += 25;
                    desk.act("view");
                }
            }
        }
    }
}
