import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../glass"
import "../controls"

Rectangle {
    id: page
    color: th.base
    radius: th.space.panel
    border.color: th.line
    clip: true
    property string picked: s.task_info.task?.id || ""
    readonly property var task: s.task_info.task || {}
    property bool archived: false
    property bool live: ["Running", "Queued", "Paused"].includes(task.state)
    property var reviewers: []
    readonly property var visibleTasks: {
        const needle = search.text.trim().toLowerCase();
        const state = statusFilter.visible && statusFilter.currentIndex > 0 ? statusFilter.currentText : "";
        return s.tasks.filter(t => (t.state === "Archived") === page.archived
                              && (!state || t.state === state)
                              && (t.name + " " + t.id + " " + t.agents.join(" ")).toLowerCase().includes(needle));
    }
    function request(action, id = picked, name = "") {
        desk.act("review", JSON.stringify({
            action: action,
            id: id,
            name: name
        }));
    }
    function create() {
        nameInput.clear();
        description.clear();
        terms.clear();
        reviewers = [s.role || "Orchestrator"];
        scope.currentIndex = 0;
        createBox.open();
    }
    onVisibleChanged: if (visible && desk.ready)
        request("list")
    Timer {
        interval: 850
        repeat: true
        running: page.visible && !s.busy && !desk.minimized && s.tasks.some(t => ["Queued", "Running"].includes(t.state))
        onTriggered: page.request("list")
    }
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 14
        spacing: 10
        RowLayout {
            Layout.fillWidth: true
            Txt {
                text: desk.names[14]
                size: 19
                strong: true
                Layout.fillWidth: true
            }
            IconButton {
                glyph: "refresh-cw"
                onClicked: page.request("list")
            }
            GlassButton {
                glyph: "plus"
                primary: true
                text: desk.trv("Tạo tác vụ", "New task")
                onClicked: page.create()
            }
        }
        RowLayout {
            Layout.fillWidth: true
            SearchField {
                id: search
                Layout.fillWidth: true
                placeholderText: desk.trv("Tên, mã hoặc agent", "Name, ID or agent")
            }
            ComboBoxControl {
                id: statusFilter
                visible: page.width >= 660 && !page.archived
                Layout.preferredWidth: 142
                model: [desk.trv("Mọi trạng thái", "All statuses"), "Queued", "Running", "Paused", "Completed", "Failed", "Cancelled"]
                Accessible.name: desk.trv("Lọc trạng thái", "Filter by status")
            }
            SegmentedControl {
                options: [desk.trv("Hiện tại", "Current"), desk.trv("Lưu trữ", "Archived")]
                current: page.archived ? 1 : 0
                onChosen: i => page.archived = i === 1
            }
        }
        Rectangle {
            Layout.fillWidth: true
            color: th.raised
            height: 32
            radius: 6
            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 10
                anchors.rightMargin: 10
                Txt {
                    text: "ID   /   " + desk.trv("Tên", "Name")
                    Layout.fillWidth: true
                    secondary: true
                    size: 11
                }
                Txt {
                    text: "Agent"
                    visible: page.width > 680
                    Layout.preferredWidth: 142
                    secondary: true
                    size: 11
                }
                Txt {
                    text: desk.trv("Trạng thái", "Status")
                    Layout.preferredWidth: 106
                    secondary: true
                    size: 11
                }
                Txt {
                    text: desk.trv("Tiến độ", "Progress")
                    Layout.preferredWidth: 100
                    secondary: true
                    size: 11
                }
                Txt {
                    text: "Findings"
                    Layout.preferredWidth: 66
                    secondary: true
                    size: 11
                }
            }
        }
        ListView {
            id: tasks
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            model: page.visibleTasks
            ScrollBar.vertical: ScrollBar {}
            delegate: Rectangle {
                id: line
                required property var modelData
                width: tasks.width
                height: 54
                radius: 8
                color: page.picked === modelData.id ? th.selected : mouse.hovered ? th.raised : "transparent"
                HoverHandler {
                    id: mouse
                }
                TapHandler {
                    onTapped: page.request("list", line.modelData.id)
                }
                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 10
                    anchors.rightMargin: 10
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2
                        Txt {
                            Layout.fillWidth: true
                            strong: true
                            text: line.modelData.name
                        }
                        Txt {
                            Layout.fillWidth: true
                            mono: true
                            secondary: true
                            size: 10
                            text: line.modelData.id.slice(0, 8) + "  ·  " + line.modelData.scope
                        }
                    }
                    Txt {
                        visible: page.width > 680
                        Layout.preferredWidth: 142
                        text: line.modelData.agents.join(", ")
                        size: 12
                    }
                    StatusBadge {
                        Layout.preferredWidth: 106
                        text: line.modelData.state
                        tone: text === "Failed" ? th.critical : text === "Completed" ? th.accent : text === "Paused" ? th.warn : th.info
                    }
                    ColumnLayout {
                        Layout.preferredWidth: 100
                        Txt {
                            text: line.modelData.done + " / " + line.modelData.total
                            size: 11
                            mono: true
                        }
                        Rectangle {
                            width: 90
                            height: 4
                            radius: 2
                            color: th.line
                            Rectangle {
                                color: th.accent
                                height: 4
                                radius: 2
                                width: parent.width * line.modelData.done / Math.max(1, line.modelData.total)
                                Behavior on width {
                                    NumberAnimation {
                                        duration: th.motion.panel
                                    }
                                }
                            }
                        }
                    }
                    Txt {
                        Layout.preferredWidth: 66
                        text: line.modelData.findings
                        mono: true
                    }
                }
            }
            Column {
                anchors.centerIn: parent
                visible: !tasks.count
                spacing: 10
                Glyph {
                    anchors.horizontalCenter: parent.horizontalCenter
                    name: "list-checks"
                    extent: 32
                    color: th.active
                }
                Txt {
                    text: s.tasks.length ? desk.trv("Không có tác vụ phù hợp", "No matching tasks") : desk.trv("Rà soát các bằng chứng đã nhập", "Review imported evidence")
                    secondary: true
                }
            }
        }
        Flow {
            visible: !!page.picked && page.visibleTasks.some(t => t.id === page.picked)
            Layout.fillWidth: true
            spacing: 5
            GlassButton {
                text: page.task.state === "Paused" ? desk.trv("Tiếp tục", "Resume") : desk.trv("Tạm dừng", "Pause")
                tip: page.task.state === "Paused" ? desk.trv("Giữ kết quả đã lưu và rà soát phần còn lại", "Keep committed results and review remaining documents") : ""
                visible: page.live
                onClicked: page.request(page.task.state === "Paused" ? "resume" : "pause")
            }
            GlassButton {
                text: "Cancel"
                visible: page.live
                onClicked: page.request("cancel")
            }
            GlassButton {
                text: desk.trv("Chạy lại", "Retry")
                tip: desk.trv("Rà soát từ đầu và thay kết quả cũ", "Restart from the first document and replace existing results")
                visible: !page.live
                onClicked: page.request("retry")
            }
            GlassButton {
                text: "Duplicate"
                onClicked: page.request("duplicate")
            }
            GlassButton {
                text: "Rename"
                onClicked: {
                    renameInput.text = page.task.name;
                    rename.open();
                }
            }
            GlassButton {
                text: "Archive"
                visible: !page.live && !page.archived
                onClicked: page.request("archive")
            }
            GlassButton {
                glyph: "download"
                tip: "Export JSON"
                onClicked: page.request("export")
            }
            GlassButton {
                glyph: "trash-2"
                visible: !page.live
                onClicked: remove.open()
            }
            GlassButton {
                glyph: "panel-right"
                tip: "Task detail"
                onClicked: {
                    s.panel = true;
                    if (desk.width < 1000)
                        desk.floating = true;
                }
            }
        }
        Txt {
            text: desk.trv("Rà soát cục bộ trên chỉ mục đã che dữ liệu. Không tự gọi AI.", "Local review of masked, indexed text. No automatic AI calls.")
            Layout.fillWidth: true
            secondary: true
            size: 11
        }
    }
    GlassDialog {
        id: createBox
        width: Math.min(600, desk.width - 36)
        height: Math.min(550, desk.height - 32)
        ColumnLayout {
            anchors.fill: parent
            spacing: 10
            Txt {
                text: desk.trv("Tác vụ rà soát", "Evidence review")
                strong: true
                size: 17
            }
            GlassInput {
                id: nameInput
                Layout.fillWidth: true
                maximumLength: 80
                placeholderText: desk.trv("Tên nhiệm vụ", "Task name")
            }
            GlassInput {
                id: description
                Layout.fillWidth: true
                maximumLength: 1024
                placeholderText: desk.trv("Mô tả", "Description")
            }
            RowLayout {
                Layout.fillWidth: true
                ComboBoxControl {
                    id: scope
                    model: ["All", "Network", "Wireless", "Threat", "Audit", "Knowledge"]
                    Layout.preferredWidth: 144
                }
                GlassInput {
                    id: terms
                    Layout.fillWidth: true
                    maximumLength: 128
                    placeholderText: desk.trv("Tìm chuỗi trong nguồn (tùy chọn)", "Literal text to count (optional)")
                }
            }
            Txt {
                text: desk.trv("Agent phụ trách rà soát", "Assigned reviewers")
                secondary: true
            }
            ListView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                model: s.roles
                delegate: ToggleSwitch {
                    width: ListView.view.width
                    text: modelData
                    checked: page.reviewers.includes(modelData)
                    onClicked: page.reviewers = checked ? page.reviewers.concat([modelData]) : page.reviewers.filter(a => a !== modelData)
                }
            }
            RowLayout {
                Layout.fillWidth: true
                Txt {
                    text: s.workspace + " · " + page.reviewers.length + " agents"
                    Layout.fillWidth: true
                    secondary: true
                }
                GlassButton {
                    text: desk.trv("Tạo và chạy", "Create and run")
                    primary: true
                    enabled: !!nameInput.text.trim() && page.reviewers.length > 0
                    onClicked: {
                        desk.act("review", JSON.stringify({
                            action: "create",
                            name: nameInput.text,
                            description: description.text,
                            scope: scope.currentText,
                            terms: terms.text,
                            agents: page.reviewers
                        }));
                        page.archived = false;
                        statusFilter.currentIndex = 0;
                        search.clear();
                        createBox.close();
                    }
                }
            }
        }
    }
    GlassDialog {
        id: rename
        width: 400
        height: 150
        ColumnLayout {
            anchors.fill: parent
            GlassInput {
                id: renameInput
                Layout.fillWidth: true
                maximumLength: 80
            }
            GlassButton {
                text: "Rename"
                onClicked: {
                    page.request("rename", page.picked, renameInput.text);
                    rename.close();
                }
            }
        }
    }
    GlassDialog {
        id: remove
        width: 400
        height: 150
        ColumnLayout {
            anchors.fill: parent
            Txt {
                text: desk.trv("Xóa tác vụ và nhật ký riêng?", "Delete this task and its log?")
            }
            GlassButton {
                text: "Delete"
                onClicked: {
                    page.request("delete");
                    remove.close();
                }
            }
        }
    }
}
