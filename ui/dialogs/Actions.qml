import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../controls"
import "../glass"

GlassDialog {
    id: box
    property int kind: s.dialog
    readonly property int highlighted: content.selectionEnd - content.selectionStart
    function highlightSource() {
        if (kind === 18) {
            content.forceActiveFocus();
            content.select(s.source_start, s.source_end);
        }
    }
    onKindChanged: if (kind === 18) Qt.callLater(highlightSource)
    onOpened: highlightSource()
    property bool reading: [4, 5, 7, 8, 11, 18].includes(kind)
    property bool editing: [2, 6, 12, 14, 16].includes(kind)
    readonly property var titles: ["", "Workspace", desk.trv("Tạo workspace", "New workspace"), desk.trv("Hội thoại", "Conversations"), s.detail_title, s.detail_title, desk.trv("Đổi tên", "Rename"), s.detail_title, "Rules", desk.trv("Xóa bằng chứng?", "Remove evidence?"), desk.trv("Xóa hội thoại?", "Delete conversation?"), s.detail_title, "Agent", "", desk.trv("Chỉ mục ngữ nghĩa", "Semantic index"), desk.trv("Xóa khóa API?", "Delete API key?"), "Packet comment", desk.trv("Xóa agent?", "Delete agent?")]
    width: Math.min(desk.width - 44, reading ? 820 : 560)
    height: Math.min(desk.height - 44, reading || kind === 12 ? 610 : [1, 3, 12].includes(kind) ? 450 : kind === 14 ? 286 : 198)
    Connections {
        target: s
        function onDialogChanged() {
            if (s.dialog) {
                box.open();
                if (box.editing)
                    Qt.callLater(() => draft.forceActiveFocus());
            } else
                box.close();
        }
    }
    onClosed: if (!opened)
        s.dialog = 0
    function confirm() {
        switch (kind) {
        case 2:
            desk.act("create", s.draft);
            break;
        case 6:
            desk.act("rename", s.draft);
            break;
        case 7:
            desk.act("approve");
            break;
        case 9:
            desk.act("remove");
            break;
        case 10:
            desk.act("delete");
            break;
        case 12:
            desk.act("profile", s.draft);
            break;
        case 14:
            desk.act("embed");
            break;
        case 15:
            desk.act("del-key");
            break;
        case 16:
            let copy = Object.assign({}, desk.comments);
            copy[desk.packet.no] = s.draft;
            desk.comments = copy;
            s.dialog = 0;
            break;
        case 17:
            desk.act("delete-profile");
            break;
        }
    }
    ColumnLayout {
        anchors.fill: parent
        spacing: 12
        RowLayout {
            Layout.fillWidth: true
            Txt {
                text: box.kind === 18 ? s.detail_title : box.titles[box.kind] || ""
                size: 17
                strong: true
                Layout.fillWidth: true
            }
            IconButton {
                glyph: "x"
                onClicked: s.dialog = 0
            }
        }
        ListView {
            visible: [1, 3].includes(box.kind)
            clip: true
            Layout.fillWidth: true
            Layout.fillHeight: true
            model: box.kind === 1 ? s.spaces : s.threads
            delegate: GlassButton {
                width: ListView.view.width
                text: modelData.title
                plain: true
                active: box.kind === 1 ? !!modelData.tag : !!modelData.hint
                onClicked: desk.act(box.kind === 1 ? "switch" : "thread", modelData.key)
            }
        }
        Txt {
            visible: box.kind === 15
            Layout.fillWidth: true
            wrapMode: Text.WrapAnywhere
            maximumLineCount: 3
            text: s.providerRoute + "  ·  " + s.endpoint + "\n" + desk.trv("Xóa khóa trong kho hệ điều hành cho mọi workspace dùng chung hồ sơ và URL này.", "Remove the OS key for every workspace using this profile and URL.")
        }
        Txt {
            visible: box.kind === 14
            text: desk.trv("Gửi các đoạn văn bản đến Ollama trên máy này để tạo chỉ mục. Nội dung có thể nhạy cảm.", "Send text chunks to this computer’s Ollama service for indexing. Content may be sensitive.")
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            secondary: true
        }
        GlassInput {
            id: draft
            Layout.fillWidth: true
            visible: box.editing
            placeholderText: box.kind === 14 ? "Ollama embedding model" : box.kind === 16 ? "Comment" : desk.trv("Tên", "Name")
            text: box.kind === 14 ? s.embedding : s.draft
            onTextEdited: if (box.kind === 14)
                s.embedding = text
            else
                s.draft = text
            onAccepted: if (box.editing && !s.busy)
                box.confirm()
        }
        ComboBoxControl {
            visible: box.kind === 12
            Layout.fillWidth: true
            model: s.builtin_roles
            currentIndex: Math.max(0, model.indexOf(s.base_role))
            onActivated: s.base_role = currentText
        }
        GlassInput {
            visible: box.kind === 12
            Layout.fillWidth: true
            text: s.custom_model
            placeholderText: "Model ID"
            onTextEdited: s.custom_model = text
        }
        RowLayout {
            visible: box.kind === 12
            Layout.fillWidth: true
            ComboBoxControl {
                model: ["Default"].concat(s.provider_routes)
                currentIndex: Math.max(0, model.indexOf(s.agent_config.provider || "Default"))
                onActivated: s.agent_config.provider = currentIndex ? currentText : ""
            }
            ComboBoxControl {
                model: ["workflow", "shield-check", "activity", "wifi", "logs", "library"]
                currentIndex: Math.max(0, model.indexOf(s.agent_config.avatar))
                onActivated: s.agent_config.avatar = currentText
            }
            Txt {
                text: "Read-only"
                secondary: true
                size: 11
            }
        }
        GlassInput {
            visible: box.kind === 12
            Layout.fillWidth: true
            text: s.agent_config.description || ""
            placeholderText: "Description"
            onTextEdited: s.agent_config.description = text
        }
        GlassInput {
            visible: box.kind === 12
            Layout.fillWidth: true
            text: s.agent_config.parameters || ""
            placeholderText: "Temperature / context / token budget / timeout"
            onTextEdited: s.agent_config.parameters = text
        }
        GlassInput {
            visible: box.kind === 12
            Layout.fillWidth: true
            text: s.agent_config.memory || ""
            placeholderText: "Agent notes · included in prompts"
            onTextEdited: s.agent_config.memory = text
        }
        ScrollView {
            visible: box.kind === 12 || box.reading
            clip: true
            Layout.fillWidth: true
            Layout.fillHeight: true
            TextArea {
                id: content
                readOnly: box.kind !== 12
                persistentSelection: true
                selectionColor: th.accent
                selectedTextColor: th.black
                onTextChanged: {
                    if (activeFocus && box.kind === 12)
                        s.prompt = text;
                    if (box.kind === 18)
                        Qt.callLater(box.highlightSource);
                }
                selectByMouse: true
                wrapMode: TextEdit.Wrap
                textFormat: TextEdit.PlainText
                color: th.ink
                font.family: th.type.mono
                font.pixelSize: 13
                text: box.kind === 12 ? s.prompt : s.detail
                placeholderText: "Instructions"
                background: Rectangle {
                    radius: 10
                    color: th.base
                }
            }
        }
        Item {
            visible: !box.reading && ![1, 3, 12].includes(box.kind)
            Layout.fillHeight: true
        }
        Flow {
            Layout.fillWidth: true
            spacing: 6
            GlassButton {
                visible: box.kind === 1
                glyph: "plus"
                text: desk.trv("Tạo mới", "Create")
                primary: true
                onClicked: {
                    s.draft = "";
                    s.dialog = 2;
                }
            }
            GlassButton {
                visible: box.kind === 3
                glyph: "plus"
                text: desk.trv("Hội thoại mới", "New chat")
                onClicked: {
                    s.dialog = 0;
                    desk.act("new-chat");
                }
            }
            GlassButton {
                visible: box.reading
                glyph: "files"
                text: "Copy"
                onClicked: packetModel.copy(s.detail)
            }
            GlassButton {
                visible: box.kind === 5
                glyph: "file-search"
                text: desk.trv("Nguồn", "Source")
                onClicked: desk.act("trace-source")
            }
            GlassButton {
                visible: box.kind === 4 && s.capture_record
                glyph: "activity"
                text: desk.trv("Xem gói tin", "View packets")
                onClicked: desk.act("reopen-capture")
            }
            GlassButton {
                visible: box.kind === 4
                glyph: "file-text"
                text: "Text"
                onClicked: desk.act("text")
            }
            GlassButton {
                visible: box.kind === 4
                glyph: "trash-2"
                onClicked: s.dialog = 9
            }
            GlassButton {
                visible: [4, 5, 11].includes(box.kind)
                text: "AI"
                glyph: "messages-square"
                onClicked: desk.sendContext(s.detail_title + "\n" + s.detail)
            }
            ComboBoxControl {
                id: status
                visible: box.kind === 5
                model: ["Open", "Investigating", "Confirmed", "False Positive", "Resolved"]
                currentIndex: Math.max(0, model.indexOf(s.current_status))
            }
            GlassButton {
                visible: box.kind === 5
                text: desk.trv("Cập nhật", "Update")
                primary: true
                onClicked: desk.act("status", status.currentText)
            }
            ComboBoxControl {
                id: rule
                visible: box.kind === 8
                model: ["Sigma", "YARA", "IOC", "CVE"]
            }
            GlassButton {
                visible: box.kind === 8
                text: desk.trv("Nhập quy tắc", "Import rule")
                onClicked: desk.act("add-rule", rule.currentText)
            }
            GlassButton {
                visible: box.kind === 8
                text: desk.trv("Xóa cuối", "Remove last")
                onClicked: desk.act("remove-rule")
            }
            GlassButton {
                visible: box.kind === 12 && !!s.profile_id
                glyph: "trash-2"
                onClicked: s.dialog = 17
            }
            GlassButton {
                visible: box.editing || [7, 9, 10, 15, 17].includes(box.kind)
                enabled: !s.busy
                primary: true
                text: box.kind === 7 ? desk.trv("Duyệt và gửi", "Approve and send") : desk.trv("Xác nhận", "Confirm")
                onClicked: box.confirm()
            }
            GlassButton {
                visible: !box.reading || box.kind === 7
                text: desk.trv("Đóng", "Close")
                onClicked: s.dialog = 0
            }
        }
    }
}
